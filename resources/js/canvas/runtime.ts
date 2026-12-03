import { anchorLabel, frameIdOf, pointerGet } from './anchors';
import { esc } from './blocks';
import { mountCharts } from './charts';
import type { MountedCharts } from './charts';
import { createLightbox, waitImages } from './gallery';
import { attachIntake } from './intake';
import { NO_HISTORY, mountLab } from './labview';
import type { MountedLab } from './labview';
import { currentTheme, toggleTheme, token } from './theme';
import type {
    AgentLabBlock,
    AskInfo,
    CanvasData,
    ChartBlock,
    CheckReport,
    DetailInfo,
    LabHistory,
    Link,
    ResolvedPerson,
    TranscriptBlock,
} from './types';

export interface MountOptions {
    data: CanvasData;
    transcript?: TranscriptBlock[] | null;
    embed?: boolean;
    badges?: Record<string, number>;
    labs?: Record<string, LabHistory>;
    onAsk?: (ask: AskInfo) => void;
    onDetail?: (detail: DetailInfo) => void;
    onOpen?: (anchor: string) => void;
    onImage?: (file: File, target: string | null) => void;
    onPicked?: (picked: AskInfo) => void;
    onPickCancel?: () => void;
    warnings?: string[];
    check?: boolean;
    languages?: string[];
    lang?: string;
    onLang?: (lang: string) => void;
    view?: CanvasView;
}

export interface CanvasView {
    cam: Camera;
    scroll: number;
}

export interface Rect {
    x: number;
    y: number;
    w: number;
    h: number;
}

export interface Camera {
    x: number;
    y: number;
    z: number;
}

export interface LinkLabel extends Rect {
    link: Link;
}

export interface CanvasHandle {
    ready: Promise<void>;
    focus: (anchor: string) => boolean;
    setBadges: (badges: Record<string, number>) => void;
    pick: (active: boolean) => void;
    openTranscript: (ts: string) => void;
    view: () => CanvasView;
    report: () => CheckReport;
    destroy: () => void;
    bounds: () => Rect;
    rectOf: (id: string) => Rect;
    camFor: (rect: Rect, pad?: number) => Camera;
    cam: Camera;
    order: string[];
    linkLabels: LinkLabel[];
}

export interface HashState {
    target: string;
    flags: Set<string>;
}

type Mode = 'list' | 'canvas';
type Interact = 'explore' | 'ask';
type Point = [number, number];

interface Store {
    done: Record<string, boolean>;
    pos: Record<string, { x: number; y: number }>;
    mode?: Mode;
    sig?: string;
}

interface TourEntry {
    frame: string;
    from?: number;
    to?: number;
    label?: string;
}

const ZMIN = 0.05;
const IMAGE_TIMEOUT = 4000;
const ZMAX = 2.5;
const FLASH_MS = 1800;
const INTERACT_KEY = 'oc.interact';

function loadInteract(): Interact {
    try {
        return localStorage.getItem(INTERACT_KEY) === 'ask' ? 'ask' : 'explore';
    } catch {
        return 'explore';
    }
}

function saveInteract(interact: Interact) {
    try {
        localStorage.setItem(INTERACT_KEY, interact);
    } catch {
        // The mode still works for this visit.
    }
}

export function readHash(): HashState {
    let raw = location.hash.slice(1);
    try {
        raw = decodeURIComponent(raw);
    } catch {
        raw = location.hash.slice(1);
    }
    const [target = '', ...flags] = raw.split('&');
    return { target, flags: new Set(flags) };
}

function loadStore(key: string, sig: string): Store {
    try {
        const saved = JSON.parse(localStorage.getItem(key) ?? '{}') as Partial<Store> | null;
        return {
            done: saved?.done ?? {},
            pos: saved?.sig === sig ? (saved.pos ?? {}) : {},
            mode: saved?.mode === 'list' || saved?.mode === 'canvas' ? saved.mode : undefined,
            sig,
        };
    } catch {
        return { done: {}, pos: {}, sig };
    }
}

const sanitizeBadges = (badges: Record<string, number> | undefined): Record<string, number> =>
    Object.fromEntries(
        Object.entries(badges ?? {}).filter(([anchor, n]) => anchor.startsWith('/frames/') && Number(n) > 0),
    );

const round = (value: number, digits: number) => Number(value.toFixed(digits));
const capture = (el: Element, pointerId: number) => {
    try {
        el.setPointerCapture(pointerId);
        return true;
    } catch {
        return false;
    }
};
const pt = (p: Point) => `${p[0]},${p[1]}`;

export function mountCanvas(root: HTMLElement, options: MountOptions): CanvasHandle {
    const { data } = options;
    const doc = root.ownerDocument;
    const embed = Boolean(options.embed);
    const TX = options.transcript ?? [];
    const PEOPLE: Record<string, ResolvedPerson> = { ...data.people, none: data.noneOwner };
    const GAP = data.gap || 150;
    const controller = new AbortController();
    const { signal } = controller;
    const timers = new Set<number>();
    const runtimeWarnings = new Set<string>();
    let anim = 0;
    let mmReq = 0;

    const $ = <T extends Element = HTMLElement>(selector: string) => root.querySelector<T>(selector);
    const $$ = <T extends Element = HTMLElement>(selector: string) => [...root.querySelectorAll<T>(selector)];
    const need = <T extends Element = HTMLElement>(selector: string): T => {
        const el = root.querySelector<T>(selector);
        if (!el) throw new Error(`canvas engine: missing ${selector}`);
        return el;
    };
    function on<E extends Event>(
        target: EventTarget,
        type: string,
        handler: (event: E) => void,
        opts: AddEventListenerOptions = {},
    ) {
        target.addEventListener(type, handler as EventListener, { ...opts, signal });
    }
    const later = (fn: () => void, ms: number) => {
        const id = window.setTimeout(() => {
            timers.delete(id);
            fn();
        }, ms);
        timers.add(id);
        return id;
    };
    const elementOf = (target: EventTarget | null) => (target instanceof Element ? target : null);

    root.classList.add('oc');
    root.classList.toggle('oc-embed', embed);
    const vp = need('#viewport');
    const world = need('#world');
    const barTop = need('.bar-top');
    const nav = need('#nav');
    const frameList = $$('section.frame');
    if (!frameList.length) throw new Error('canvas engine: no frames');
    const frames = new Map(frameList.map((f) => [f.dataset.id ?? '', f]));
    const order = frameList.map((f) => f.dataset.id ?? '');
    const frameOf = (id: string): HTMLElement => frames.get(id) ?? frameList[0];

    const hash = readHash();
    const thumb = hash.target === 'thumb';
    const ephemeral = thumb || Boolean(options.check);
    const sig = frameList.map((f) => `${f.dataset.id}:${f.style.width}`).join('|');
    const KEY = `canvas:${data.slug}`;
    const store: Store = ephemeral ? { done: {}, pos: {}, sig } : loadStore(KEY, sig);
    const save = () => {
        if (ephemeral) return;
        try {
            localStorage.setItem(KEY, JSON.stringify(store));
        } catch {
            return;
        }
    };
    const reduce = matchMedia('(prefers-reduced-motion:reduce)').matches;
    const mq = matchMedia('(max-width:760px)');
    if (thumb) root.classList.add('thumb');
    let mode: Mode = hash.target === 'lista' ? 'list' : (store.mode ?? (mq.matches ? 'list' : 'canvas'));
    root.classList.toggle('list', mode === 'list');
    const isList = () => root.classList.contains('list');
    const today = () => {
        const n = new Date();
        return new Date(n.getFullYear(), n.getMonth(), n.getDate());
    };
    const isoDay = (iso: string) => {
        const [y, m, d] = iso.split('-').map(Number);
        return new Date(y, m - 1, d);
    };
    let tourI = -1;
    let booted = false;
    let touched = false;

    const layer = doc.createElement('div');
    layer.className = 'oc-layer';
    const ring = doc.createElement('div');
    ring.className = 'oc-ring';
    ring.hidden = true;
    const pill = doc.createElement('button');
    pill.type = 'button';
    pill.className = 'oc-pill';
    pill.textContent = 'ask';
    pill.hidden = true;
    let picking = false;
    let interact: Interact = loadInteract();
    const explores = () => embed && interact === 'explore' && !picking;
    layer.append(ring, pill);
    world.appendChild(layer);

    function measureBar() {
        root.style.setProperty('--barh', `${barTop.offsetHeight}px`);
    }

    function setMode(next: Mode, persist: boolean) {
        mode = next;
        const list = next === 'list';
        if (list && tourI >= 0) tourStop();
        root.classList.toggle('list', list);
        need('#b-mode-l').textContent = list ? 'Canvas mode' : 'Reading mode';
        need('#b-mode-s').textContent = list ? 'Canvas' : 'List';
        frameList.forEach((f) => f.classList.remove('focus'));
        if (persist) {
            store.mode = next;
            save();
        }
        measureBar();
        hideHover();
        if (list) {
            vp.scrollTop = 0;
            syncScale();
        } else {
            placeAll();
            fitAll(0);
        }
        layoutBadges();
    }

    function hydrateDates() {
        const t = today();
        $$('[data-until]').forEach((el) => {
            const v = Math.round((isoDay(el.dataset.until ?? '').getTime() - t.getTime()) / 864e5);
            el.textContent = v < 0 ? 'ok' : String(v);
        });
        $$('.due[data-due]').forEach((el) => {
            if (isoDay(el.dataset.due ?? '') <= t && !el.classList.contains('dl')) el.classList.add('today');
        });
        $$('.tl').forEach((tl) => {
            if (tl.dataset.today !== '1') return;
            const dd = (t.getTime() - isoDay(tl.dataset.start ?? '').getTime()) / 864e5;
            if (dd < 0 || dd > Number(tl.dataset.days)) return;
            const px = Number(tl.dataset.px);
            const left = Number(tl.dataset.left);
            tl.insertAdjacentHTML(
                'beforeend',
                `<div class="tl-today" style="left:${left + dd * px + px * 0.5}px"><span>today</span></div>`,
            );
            const listEl = tl.nextElementSibling;
            if (!listEl) return;
            const next = [...listEl.children].find(
                (li) => li instanceof HTMLElement && isoDay(li.dataset.date ?? '') > t,
            );
            const marker = '<li class="today"><span>today</span></li>';
            if (next) next.insertAdjacentHTML('beforebegin', marker);
            else listEl.insertAdjacentHTML('beforeend', marker);
        });
    }

    function progress() {
        const items = $$('.item');
        if (!items.length) return;
        let done = 0;
        [...new Set(items.map((li) => li.dataset.owner ?? ''))].forEach((key) => {
            const mine = items.filter((li) => li.dataset.owner === key);
            const d = mine.filter((li) => store.done[li.dataset.id ?? '']).length;
            done += d;
            const count = $(`[data-cnt="${CSS.escape(key)}"]`);
            if (count) count.textContent = `${d}/${mine.length}`;
            const bar = $(`[data-prog="${CSS.escape(key)}"]`);
            if (bar) bar.style.transform = `scaleX(${d / mine.length})`;
        });
        const p = Math.round((done / items.length) * 100);
        $('[data-ring]')?.style.setProperty('--p', String(p));
        const label = $('[data-ring-t]');
        if (label) label.textContent = `${p}%`;
    }

    $$('.item').forEach((li) => {
        const cb = li.querySelector('input');
        if (!cb) return;
        const id = li.dataset.id ?? '';
        cb.checked = Boolean(store.done[id]);
        li.classList.toggle('done', cb.checked);
        on(cb, 'change', () => {
            store.done[id] = cb.checked;
            li.classList.toggle('done', cb.checked);
            save();
            progress();
        });
        on(li, 'click', (e) => {
            const t = elementOf(e.target);
            if (t !== cb && !t?.closest('.anc')) {
                cb.checked = !cb.checked;
                cb.dispatchEvent(new Event('change'));
            }
        });
    });

    function warnOnce(message: string) {
        runtimeWarnings.add(message);
    }

    function autoRows(): string[][] {
        const sizes = order.map((id) => ({ id, w: frameOf(id).offsetWidth, h: frameOf(id).offsetHeight }));
        const area = sizes.reduce((s, f) => s + (f.w + GAP) * (f.h + GAP), 0);
        const target = Math.max(Math.sqrt(area * 1.6), ...sizes.map((f) => f.w));
        const rows: string[][] = [];
        let row: string[] = [];
        let width = 0;
        sizes.forEach((f) => {
            if (row.length && width + GAP + f.w > target) {
                rows.push(row);
                row = [];
                width = 0;
            }
            width += (row.length ? GAP : 0) + f.w;
            row.push(f.id);
        });
        if (row.length) rows.push(row);
        return rows;
    }

    function resolveRows(): string[][] {
        if (!data.rows) return autoRows();
        const seen = new Set<string>();
        const rows = data.rows
            .map((row) =>
                row.filter((id) => {
                    const fresh = frames.has(id) && !seen.has(id);
                    seen.add(id);
                    return fresh;
                }),
            )
            .filter((row) => row.length);
        const missing = order.filter((id) => !seen.has(id));
        if (missing.length) {
            warnOnce(`layout.rows: frames not in any row: ${missing.join(', ')}`);
            rows.push(missing);
        }
        return rows;
    }

    function defaultLayout() {
        const rows = resolveRows();
        const pos: Record<string, { x: number; y: number }> = {};
        let y = 0;
        const rowW = (row: string[]) => row.reduce((s, id) => s + frameOf(id).offsetWidth, 0) + GAP * (row.length - 1);
        const maxW = Math.max(...rows.map(rowW));
        rows.forEach((row) => {
            let x = (maxW - rowW(row)) / 2;
            let h = 0;
            row.forEach((id) => {
                pos[id] = { x, y };
                x += frameOf(id).offsetWidth + GAP;
                h = Math.max(h, frameOf(id).offsetHeight);
            });
            y += h + GAP;
        });
        return pos;
    }

    function placeAll() {
        const def = defaultLayout();
        frames.forEach((f, id) => {
            const p = store.pos[id] ?? def[id] ?? { x: 0, y: 0 };
            f.style.left = `${p.x}px`;
            f.style.top = `${p.y}px`;
        });
        drawLinks();
    }

    function rectOf(id: string): Rect {
        const f = frameOf(id);
        return { x: f.offsetLeft, y: f.offsetTop, w: f.offsetWidth, h: f.offsetHeight };
    }

    function bounds(): Rect {
        let x1 = 1e9;
        let y1 = 1e9;
        let x2 = -1e9;
        let y2 = -1e9;
        order.forEach((id) => {
            const r = rectOf(id);
            x1 = Math.min(x1, r.x);
            y1 = Math.min(y1, r.y);
            x2 = Math.max(x2, r.x + r.w);
            y2 = Math.max(y2, r.y + r.h);
        });
        return { x: x1, y: y1, w: x2 - x1, h: y2 - y1 };
    }

    const links = data.links.filter((link) => {
        const known = frames.has(link.from) && frames.has(link.to);
        if (!known) warnOnce(`link "${link.label}" points to a frame that does not exist`);
        return known;
    });
    const linkLabels: LinkLabel[] = [];
    const linkGroup = need('#linkg');

    function drawLinks() {
        const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
        let h = '';
        linkLabels.length = 0;
        links.forEach((link) => {
            const a = rectOf(link.from);
            const b = rectOf(link.to);
            const acx = a.x + a.w / 2;
            const acy = a.y + a.h / 2;
            const bcx = b.x + b.w / 2;
            const bcy = b.y + b.h / 2;
            let s: Point;
            let e: Point;
            let c1: Point;
            let c2: Point;
            if (b.y > a.y + a.h) {
                s = [clamp(bcx, a.x + 60, a.x + a.w - 60), a.y + a.h];
                e = [clamp(acx, b.x + 60, b.x + b.w - 60), b.y];
                const k = Math.max(60, (e[1] - s[1]) / 2);
                c1 = [s[0], s[1] + k];
                c2 = [e[0], e[1] - k];
            } else if (a.y > b.y + b.h) {
                s = [clamp(bcx, a.x + 60, a.x + a.w - 60), a.y];
                e = [clamp(acx, b.x + 60, b.x + b.w - 60), b.y + b.h];
                const k = Math.max(60, (s[1] - e[1]) / 2);
                c1 = [s[0], s[1] - k];
                c2 = [e[0], e[1] + k];
            } else if (b.x > a.x + a.w) {
                s = [a.x + a.w, clamp(bcy, a.y + 60, a.y + a.h - 60)];
                e = [b.x, clamp(acy, b.y + 60, b.y + b.h - 60)];
                const k = Math.max(40, (e[0] - s[0]) / 2);
                c1 = [s[0] + k, s[1]];
                c2 = [e[0] - k, e[1]];
            } else {
                s = [a.x, clamp(bcy, a.y + 60, a.y + a.h - 60)];
                e = [b.x + b.w, clamp(acy, b.y + 60, b.y + b.h - 60)];
                const k = Math.max(40, (s[0] - e[0]) / 2);
                c1 = [s[0] - k, s[1]];
                c2 = [e[0] + k, e[1]];
            }
            const mx = (s[0] + 3 * c1[0] + 3 * c2[0] + e[0]) / 8;
            const my = (s[1] + 3 * c1[1] + 3 * c2[1] + e[1]) / 8;
            const tw = link.label.length * 11 + 24;
            linkLabels.push({ link, x: mx - tw / 2, y: my - 20, w: tw, h: 36 });
            h += `<path d="M${pt(s)} C${pt(c1)} ${pt(c2)} ${pt(e)}" marker-end="url(#ah)"/>`;
            h += `<rect class="lbl-bg" x="${mx - tw / 2}" y="${my - 20}" width="${tw}" height="36" rx="10"/><text x="${mx}" y="${my + 8}" text-anchor="middle">${esc(link.label)}</text>`;
        });
        linkGroup.innerHTML = h;
    }

    const cam: Camera = { x: 0, y: 0, z: 1 };
    const zoomLabel = need('#z-val');

    function syncScale() {
        layer.style.setProperty('--iz', String(isList() ? 1 : 1 / cam.z));
    }

    function apply() {
        world.style.transform = `translate(${cam.x}px,${cam.y}px) scale(${cam.z})`;
        let g = 24 * cam.z;
        while (g < 14) g *= 2;
        vp.style.backgroundSize = `${g}px ${g}px`;
        vp.style.backgroundPosition = `${cam.x}px ${cam.y}px`;
        zoomLabel.textContent = `${Math.round(cam.z * 100)}%`;
        syncScale();
        requestMini();
    }

    function zoomAt(sx: number, sy: number, factor: number) {
        const nz = Math.max(ZMIN, Math.min(ZMAX, cam.z * factor));
        const k = nz / cam.z;
        cam.x = sx - (sx - cam.x) * k;
        cam.y = sy - (sy - cam.y) * k;
        cam.z = nz;
        apply();
    }

    function flyTo(target: Camera, ms = 650) {
        cancelAnimationFrame(anim);
        if (reduce || ms === 0) {
            Object.assign(cam, target);
            apply();
            return;
        }
        const from = { ...cam };
        const t0 = performance.now();
        const ease = (p: number) => 1 - Math.pow(1 - p, 4);
        const step = (now: number) => {
            const p = Math.min(1, (now - t0) / ms);
            const e = ease(p);
            cam.z = Math.exp(Math.log(from.z) + (Math.log(target.z) - Math.log(from.z)) * e);
            const fcx = (innerWidth / 2 - from.x) / from.z;
            const fcy = (innerHeight / 2 - from.y) / from.z;
            const tcx = (innerWidth / 2 - target.x) / target.z;
            const tcy = (innerHeight / 2 - target.y) / target.z;
            cam.x = innerWidth / 2 - (fcx + (tcx - fcx) * e) * cam.z;
            cam.y = innerHeight / 2 - (fcy + (tcy - fcy) * e) * cam.z;
            apply();
            if (p < 1) anim = requestAnimationFrame(step);
        };
        step(t0);
    }

    const keyboardFlyMs = 380;

    function camFor(r: Rect, pad = 70): Camera {
        const top = thumb ? 20 : (barTop.offsetHeight || 56) + 24;
        const bot = mq.matches ? 64 : 20;
        const left = thumb || nav.classList.contains('hidden') || innerWidth < 900 ? 20 : 268;
        const right = 20;
        const vw = innerWidth - left - right - pad * 2;
        const vh = innerHeight - top - bot - pad * 2;
        const z = Math.max(ZMIN, Math.min(1.4, Math.min(vw / r.w, vh / r.h)));
        return { z, x: left + pad + (vw - r.w * z) / 2 - r.x * z, y: top + pad + (vh - r.h * z) / 2 - r.y * z };
    }

    const fitAll = (ms?: number) => flyTo(camFor(bounds(), 40), ms);

    function markCurrent(id: string) {
        $$('.nav button[data-id]').forEach((b) => b.classList.toggle('cur', b.dataset.id === id));
        if (!isList()) frameList.forEach((f) => f.classList.toggle('focus', f.dataset.id === id));
    }

    function focusFrame(id: string, ms?: number, p0 = 0, p1 = 1) {
        markCurrent(id);
        if (isList()) {
            frameOf(id).scrollIntoView({ behavior: reduce ? 'auto' : 'smooth', block: 'start' });
            return;
        }
        const r = rectOf(id);
        flyTo(camFor({ x: r.x + r.w * p0, y: r.y, w: r.w * (p1 - p0), h: r.h }), ms);
    }

    const ptrs = new Map<number, { x: number; y: number }>();
    let pan: { sx: number; sy: number; ox: number; oy: number } | null = null;
    let pinch: { d: number; cx: number; cy: number } | null = null;
    let drag: { f: HTMLElement; id: string; sx: number; sy: number; ox: number; oy: number } | null = null;
    let moved = 0;
    const interactive = (target: EventTarget | null) =>
        elementOf(target)?.closest('input,button,a,label,.item,.ui,pre,.anc,.shot-img,.lab') != null;

    on<PointerEvent>(vp, 'pointerdown', (e) => {
        if (isList() || interactive(e.target)) return;
        hideHover();
        ptrs.set(e.pointerId, { x: e.clientX, y: e.clientY });
        capture(vp, e.pointerId);
        moved = 0;
        if (ptrs.size === 2) {
            const [a, b] = [...ptrs.values()];
            pinch = { d: Math.hypot(a.x - b.x, a.y - b.y), cx: (a.x + b.x) / 2, cy: (a.y + b.y) / 2 };
            pan = null;
            drag = null;
            return;
        }
        const header = elementOf(e.target)?.closest('.fh');
        const frame = header?.parentElement;
        if (frame) {
            drag = {
                f: frame,
                id: frame.dataset.id ?? '',
                sx: e.clientX,
                sy: e.clientY,
                ox: frame.offsetLeft,
                oy: frame.offsetTop,
            };
            return;
        }
        cancelAnimationFrame(anim);
        pan = { sx: e.clientX, sy: e.clientY, ox: cam.x, oy: cam.y };
        vp.classList.add('panning');
    });

    on<PointerEvent>(vp, 'pointermove', (e) => {
        if (!ptrs.has(e.pointerId)) return;
        ptrs.set(e.pointerId, { x: e.clientX, y: e.clientY });
        if (pinch && ptrs.size === 2) {
            const [a, b] = [...ptrs.values()];
            const d = Math.hypot(a.x - b.x, a.y - b.y);
            const cx = (a.x + b.x) / 2;
            const cy = (a.y + b.y) / 2;
            cam.x += cx - pinch.cx;
            cam.y += cy - pinch.cy;
            zoomAt(cx, cy, d / pinch.d);
            pinch = { d, cx, cy };
            return;
        }
        if (drag) {
            const dx = (e.clientX - drag.sx) / cam.z;
            const dy = (e.clientY - drag.sy) / cam.z;
            moved = Math.abs(dx) + Math.abs(dy);
            drag.f.style.left = `${drag.ox + dx}px`;
            drag.f.style.top = `${drag.oy + dy}px`;
            drawLinks();
            requestMini();
            layoutBadges();
            return;
        }
        if (pan) {
            moved = Math.abs(e.clientX - pan.sx) + Math.abs(e.clientY - pan.sy);
            cam.x = pan.ox + e.clientX - pan.sx;
            cam.y = pan.oy + e.clientY - pan.sy;
            apply();
        }
    });

    function endPtr(e: PointerEvent) {
        ptrs.delete(e.pointerId);
        if (drag && moved > 2) {
            store.pos[drag.id] = { x: drag.f.offsetLeft, y: drag.f.offsetTop };
            save();
        }
        if (ptrs.size < 2) pinch = null;
        if (ptrs.size === 0) {
            pan = null;
            drag = null;
            vp.classList.remove('panning');
        }
    }
    on<PointerEvent>(vp, 'pointerup', endPtr);
    on<PointerEvent>(vp, 'pointercancel', endPtr);

    let activeLab: Element | null = null;
    on<PointerEvent>(
        root,
        'pointerdown',
        (e) => {
            activeLab = elementOf(e.target)?.closest('.lab') ?? null;
        },
        { capture: true },
    );
    /** The wheel scrolls inside a lab once the reader clicked it, or when it fills the screen. */
    function scrollsInLab(e: WheelEvent): boolean {
        const zooms = e.ctrlKey || e.metaKey;
        const lab = elementOf(e.target)?.closest('.lab');
        if (zooms || !lab) return false;
        const fillsTheScreen = lab.getBoundingClientRect().width > innerWidth * 0.5;
        if (lab !== activeLab && !fillsTheScreen) return false;
        let el = elementOf(e.target);
        while (el && el !== lab) {
            const scrolls = el.scrollHeight > el.clientHeight + 1 && getComputedStyle(el).overflowY === 'auto';
            if (scrolls) return true;
            el = el.parentElement;
        }
        return false;
    }

    on<WheelEvent>(
        vp,
        'wheel',
        (e) => {
            if (isList() || scrollsInLab(e)) return;
            e.preventDefault();
            cancelAnimationFrame(anim);
            hideHover();
            if (e.ctrlKey || e.metaKey) {
                zoomAt(e.clientX, e.clientY, Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.0045)));
            } else {
                const m = e.deltaMode ? 30 : 1;
                cam.x -= e.deltaX * m;
                cam.y -= e.deltaY * m;
                apply();
            }
        },
        { passive: false },
    );

    on<MouseEvent>(vp, 'dblclick', (e) => {
        if (isList() || interactive(e.target)) return;
        const frame = elementOf(e.target)?.closest<HTMLElement>('.frame');
        if (frame) {
            focusFrame(frame.dataset.id ?? '');
            return;
        }
        const z = Math.min(ZMAX, cam.z * 1.8);
        flyTo(
            { z, x: e.clientX - (e.clientX - cam.x) * (z / cam.z), y: e.clientY - (e.clientY - cam.y) * (z / cam.z) },
            350,
        );
    });

    const minimap = need<HTMLCanvasElement>('#minimap');
    const mctx = minimap.getContext('2d');
    let mmMap = { s: 1, ox: 0, oy: 0 };

    function requestMini() {
        if (!mmReq && !isList()) mmReq = requestAnimationFrame(drawMini);
    }

    function drawMini() {
        mmReq = 0;
        if (!mctx) return;
        const dpr = devicePixelRatio || 1;
        const W = 220;
        const H = 150;
        if (minimap.width !== W * dpr) {
            minimap.width = W * dpr;
            minimap.height = H * dpr;
            minimap.style.width = `${W}px`;
            minimap.style.height = `${H}px`;
        }
        mctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        mctx.clearRect(0, 0, W, H);
        const b = bounds();
        const m = 300;
        const bw = b.w + m * 2;
        const bh = b.h + m * 2;
        const s = Math.min(W / bw, H / bh);
        const ox = (W - bw * s) / 2 - (b.x - m) * s;
        const oy = (H - bh * s) / 2 - (b.y - m) * s;
        mmMap = { s, ox, oy };
        const cardFill = token('card');
        const cardStroke = token('stroke');
        const red = token('red');
        frames.forEach((f, id) => {
            const r = rectOf(id);
            const band = f.querySelector('.band');
            mctx.fillStyle = cardFill;
            mctx.strokeStyle = cardStroke;
            mctx.fillRect(ox + r.x * s, oy + r.y * s, r.w * s, r.h * s);
            mctx.strokeRect(ox + r.x * s + 0.5, oy + r.y * s + 0.5, r.w * s, r.h * s);
            if (band) {
                const bg = getComputedStyle(band).backgroundColor;
                mctx.fillStyle = bg !== 'rgba(0, 0, 0, 0)' ? bg : token('mint');
                mctx.fillRect(ox + r.x * s, oy + r.y * s, r.w * s, 3);
            }
        });
        const vx = -cam.x / cam.z;
        const vy = -cam.y / cam.z;
        const vw = innerWidth / cam.z;
        const vh = innerHeight / cam.z;
        mctx.strokeStyle = red;
        mctx.lineWidth = 1.5;
        mctx.strokeRect(ox + vx * s, oy + vy * s, vw * s, vh * s);
        mctx.fillStyle = `${red}14`;
        mctx.fillRect(ox + vx * s, oy + vy * s, vw * s, vh * s);
    }

    on<PointerEvent>(minimap, 'pointerdown', (e) => {
        const r = minimap.getBoundingClientRect();
        const go = (ev: PointerEvent) => {
            const wx = (ev.clientX - r.left - mmMap.ox) / mmMap.s;
            const wy = (ev.clientY - r.top - mmMap.oy) / mmMap.s;
            cam.x = innerWidth / 2 - wx * cam.z;
            cam.y = innerHeight / 2 - wy * cam.z;
            apply();
        };
        go(e);
        capture(minimap, e.pointerId);
        const move = (ev: PointerEvent) => go(ev);
        const up = () => {
            minimap.removeEventListener('pointermove', move);
            minimap.removeEventListener('pointerup', up);
        };
        minimap.addEventListener('pointermove', move, { signal });
        minimap.addEventListener('pointerup', up, { signal });
    });

    order.forEach((id) => {
        const f = frameOf(id);
        const button = doc.createElement('button');
        button.dataset.id = id;
        button.innerHTML = `<b>${esc(f.querySelector('.num')?.textContent ?? '')}</b>${esc(f.dataset.title ?? '')}`;
        on(button, 'click', () => {
            focusFrame(id);
            if (mq.matches || (isList() && innerWidth < 1300)) setNav(false);
        });
        nav.appendChild(button);
    });
    const navButton = need('#b-nav');
    function setNav(open: boolean) {
        nav.classList.toggle('hidden', !open);
        navButton.classList.toggle('on', open);
    }
    on(navButton, 'click', () => setNav(nav.classList.contains('hidden')));
    setNav(!mq.matches);

    const ownerKeys = new Set($$('[data-owner]').map((el) => el.dataset.owner ?? ''));
    const ownerOrder = [...Object.keys(data.people), 'none'].filter((k) => ownerKeys.has(k) && PEOPLE[k]);
    let filter = 'all';
    if (ownerOrder.length > 1) {
        const filters = need('#filters');
        filters.hidden = false;
        filters.innerHTML =
            '<button class="fchip on" data-f="all" style="color:var(--ink)">All</button>' +
            ownerOrder
                .map(
                    (k) =>
                        `<button class="fchip" data-f="${esc(k)}" style="color:${esc(PEOPLE[k].color)}"><span class="dot"></span>${esc(PEOPLE[k].name)}</button>`,
                )
                .join('');
        on(filters, 'click', (e) => {
            const chip = elementOf(e.target)?.closest<HTMLElement>('.fchip');
            if (!chip) return;
            filter = chip.dataset.f === filter ? 'all' : (chip.dataset.f ?? 'all');
            $$('.fchip').forEach((c) => c.classList.toggle('on', c.dataset.f === filter));
            $$('.fb [data-owner], .frame[data-owner]').forEach((el) =>
                el.classList.toggle('dim', filter !== 'all' && el.dataset.owner !== filter),
            );
            if (filter === 'all') return;
            const counts = order
                .map((id): [string, number] => [
                    id,
                    frameOf(id).querySelectorAll(`[data-owner="${CSS.escape(filter)}"]`).length,
                ])
                .sort((a, b) => b[1] - a[1]);
            if (counts[0][1]) focusFrame(counts[0][0]);
        });
    }

    const tour: TourEntry[] = (data.tour.length ? data.tour : order)
        .map((t) => (typeof t === 'string' ? { frame: t } : t))
        .filter((t) => {
            const known = frames.has(t.frame);
            if (!known) warnOnce(`tour: frame "${t.frame}" does not exist`);
            return known;
        });
    const tourBar = need('#tour');
    const tourButton = need('#b-tour');
    function tourGo(i: number, ms?: number) {
        tourI = (i + tour.length) % tour.length;
        const t = tour[tourI];
        need('#t-title').innerHTML =
            `${esc(t.label ?? frameOf(t.frame).dataset.title ?? '')}<small>${tourI + 1} of ${tour.length}</small>`;
        focusFrame(t.frame, ms, t.from ?? 0, t.to ?? 1);
    }
    function tourStart() {
        if (!tour.length) return;
        tourBar.classList.add('show');
        tourButton.classList.add('on');
        tourGo(0);
    }
    function tourStop() {
        tourI = -1;
        tourBar.classList.remove('show');
        tourButton.classList.remove('on');
        frameList.forEach((f) => f.classList.remove('focus'));
    }
    on(tourButton, 'click', () => (tourI < 0 ? tourStart() : tourStop()));
    on(need('#t-prev'), 'click', () => tourGo(tourI - 1));
    on(need('#t-next'), 'click', () => tourGo(tourI + 1));
    on(need('#t-exit'), 'click', tourStop);

    const drawer = need('#drawer');
    const drawerBody = need('#drBody');
    let txRendered = false;
    let txI = 0;
    function renderTx() {
        if (txRendered) return;
        drawerBody.innerHTML = TX.map(
            (b, i) =>
                `<div class="blk" data-i="${i}"><h5>${esc(b.t)}</h5>${b.lines
                    .map(
                        ([speaker, said]) =>
                            `<p>${speaker ? `<b style="color:${esc(PEOPLE[speaker]?.color ?? 'var(--ink-2)')}">${esc(PEOPLE[speaker]?.name ?? speaker)}</b>` : ''}${esc(said)}</p>`,
                    )
                    .join('')}</div>`,
        ).join('');
        txRendered = true;
    }
    function showBlk(i: number) {
        if (!TX.length) return;
        txI = Math.max(0, Math.min(TX.length - 1, i));
        $$('.blk').forEach((b) => b.classList.toggle('on', Number(b.dataset.i) === txI));
        need('#drTitle').textContent = `Transcript · ${TX[txI].t}`;
        drawerBody.querySelector(`.blk[data-i="${txI}"]`)?.scrollIntoView({ block: 'start' });
    }
    function openTx(ts: string) {
        renderTx();
        const found = TX.findIndex((b) => b.t === ts);
        drawer.hidden = false;
        showBlk(found >= 0 ? found : 0);
    }
    const closeTx = () => {
        drawer.hidden = true;
    };
    on(need('#dr-close'), 'click', closeTx);
    on(need('#dr-prev'), 'click', () => showBlk(txI - 1));
    on(need('#dr-next'), 'click', () => showBlk(txI + 1));

    const toastEl = need('#toast');
    let toastTimer = 0;
    function toast(message: string) {
        toastEl.textContent = message;
        toastEl.classList.add('show');
        clearTimeout(toastTimer);
        toastTimer = later(() => toastEl.classList.remove('show'), 2200);
    }
    async function copyText(text: string, message: string) {
        try {
            await navigator.clipboard.writeText(text);
            toast(message);
        } catch {
            const ta = doc.createElement('textarea');
            ta.value = text;
            root.appendChild(ta);
            ta.select();
            const copied = doc.execCommand('copy');
            ta.remove();
            toast(copied ? message : 'Could not copy. Select the text and use Ctrl+C');
        }
    }
    on<MouseEvent>(root, 'click', (e) => {
        const t = elementOf(e.target);
        const ts = t?.closest<HTMLElement>('[data-ts]');
        if (ts && TX.length) {
            e.preventDefault();
            openTx(ts.dataset.ts ?? '');
            return;
        }
        const copy = t?.closest<HTMLElement>('[data-copy]');
        const source = copy ? $(`#${CSS.escape(copy.dataset.copy ?? '')}`) : null;
        if (source) void copyText(source.innerText, 'Text copied');
    });

    if (data.actions.length || data.exports.length) {
        const copyButton = need('#b-copy');
        copyButton.hidden = false;
        on(copyButton, 'click', () => {
            let out = `# ${data.title}\n`;
            if (data.actions.length) {
                out += '\n## Actions\n';
                [...new Set(data.actions.map((a) => a.owner))].forEach((k) => {
                    out += `\n### ${PEOPLE[k]?.full ?? PEOPLE[k]?.name ?? k}\n`;
                    data.actions
                        .filter((a) => a.owner === k)
                        .forEach((a) => {
                            out += `- [${store.done[a.id] ? 'x' : ' '}] ${a.text}${a.due ? ` (${a.due})` : ''}\n`;
                        });
                });
            }
            data.exports.forEach((x) => {
                out += `\n## ${x.label}\n${x.items.map((i) => `- ${i}`).join('\n')}\n`;
            });
            void copyText(out.replace(/\*\*|==|`/g, ''), 'Copied as Markdown');
        });
    }

    on(need('#b-fit'), 'click', () => {
        frameList.forEach((f) => f.classList.remove('focus'));
        fitAll();
    });
    on(need('#z-in'), 'click', () => zoomAt(innerWidth / 2, innerHeight / 2, 1.25));
    on(need('#z-out'), 'click', () => zoomAt(innerWidth / 2, innerHeight / 2, 0.8));
    on(need('#b-reset'), 'click', () => {
        store.pos = {};
        save();
        placeAll();
        fitAll();
        layoutBadges();
        toast('Original layout restored');
    });
    on(need('#b-mode'), 'click', () => setMode(isList() ? 'canvas' : 'list', true));

    on<KeyboardEvent>(window, 'keydown', (e) => {
        if (e.key === 'Escape') hideHover();
        if (e.key === 'Escape' && !drawer.hidden) {
            closeTx();
            return;
        }
        if (elementOf(e.target)?.closest('input,textarea,.lab') || isList()) return;
        const k = e.key;
        if (k === 'f' || k === 'F' || k === '0') fitAll(keyboardFlyMs);
        else if (k === 't' || k === 'T') {
            if (tourI < 0) tourStart();
            else tourStop();
        } else if (k === 'Escape' && tourI >= 0) tourStop();
        else if (tourI >= 0 && (k === 'ArrowRight' || k === ' ' || k === 'PageDown')) {
            e.preventDefault();
            tourGo(tourI + 1, keyboardFlyMs);
        } else if (tourI >= 0 && (k === 'ArrowLeft' || k === 'PageUp')) {
            e.preventDefault();
            tourGo(tourI - 1, keyboardFlyMs);
        } else if (k === '+' || k === '=') zoomAt(innerWidth / 2, innerHeight / 2, 1.25);
        else if (k === '-') zoomAt(innerWidth / 2, innerHeight / 2, 0.8);
    });

    const readingOrder = [...new Set([...tour.map((t) => t.frame), ...order])];
    readingOrder.forEach((id, i) => {
        frameOf(id).style.order = String(i);
    });

    for (const type of ['pointerdown', 'wheel', 'keydown']) {
        on(
            window,
            type,
            () => {
                touched = true;
            },
            { capture: true, passive: true },
        );
    }
    on(window, 'resize', () => {
        measureBar();
        if (!isList() && !touched) fitAll(0);
        requestMini();
        if (hovered) showHover(hovered);
        layoutBadges();
    });

    const scale = () => (isList() ? 1 : cam.z);
    function worldRect(el: Element): Rect {
        const r = el.getBoundingClientRect();
        const w = world.getBoundingClientRect();
        const s = scale();
        return { x: (r.left - w.left) / s, y: (r.top - w.top) / s, w: r.width / s, h: r.height / s };
    }
    const visible = (el: Element) => el.getClientRects().length > 0;

    function findAnchor(anchor: string): HTMLElement | null {
        let pointer = anchor;
        while (/^\/frames\/\d+/.test(pointer)) {
            const found = $$(`[data-anchor="${CSS.escape(pointer)}"]`);
            const match = found.find(visible) ?? found[0];
            if (match) return match;
            pointer = pointer.replace(/\/[^/]*$/, '');
        }
        return null;
    }

    let hovered: HTMLElement | null = null;
    function showHover(el: HTMLElement) {
        hovered = el;
        pill.textContent = picking ? 'point here' : explores() && detailOf(el) ? 'details' : 'ask';
        const r = worldRect(el);
        ring.style.left = `${r.x}px`;
        ring.style.top = `${r.y}px`;
        ring.style.width = `${r.w}px`;
        ring.style.height = `${r.h}px`;
        pill.style.left = `${r.x + r.w}px`;
        pill.style.top = `${r.y}px`;
        ring.hidden = false;
        pill.hidden = false;
    }
    function hideHover() {
        hovered = null;
        ring.hidden = true;
        pill.hidden = true;
    }

    function flash(el: HTMLElement) {
        if (!visible(el)) return;
        const r = worldRect(el);
        const mark = doc.createElement('div');
        mark.className = 'oc-flash';
        mark.style.left = `${r.x}px`;
        mark.style.top = `${r.y}px`;
        mark.style.width = `${r.w}px`;
        mark.style.height = `${r.h}px`;
        layer.appendChild(mark);
        later(() => mark.remove(), FLASH_MS);
    }

    function ask(el: HTMLElement) {
        const anchor = el.dataset.anchor ?? '';
        const info = { anchor, label: anchorLabel(data.document, anchor), frame_id: frameIdOf(data.document, anchor) };
        if (picking) {
            setPick(false);
            options.onPicked?.(info);
        } else {
            options.onAsk?.(info);
        }
        hideHover();
        flash(el);
    }

    const detailOf = (el: HTMLElement | null) => (el ? data.details[el.dataset.anchor ?? ''] : undefined);

    function detailTarget(from: Element | null): HTMLElement | null {
        let el = from?.closest<HTMLElement>('[data-anchor]') ?? null;
        while (el && !detailOf(el)) el = el.parentElement?.closest<HTMLElement>('[data-anchor]') ?? null;
        return el && world.contains(el) ? el : null;
    }

    function openDetail(el: HTMLElement) {
        const view = detailOf(el);
        if (!view) return;
        const anchor = el.dataset.anchor ?? '';
        options.onDetail?.({
            anchor,
            label: anchorLabel(data.document, anchor),
            frame_id: frameIdOf(data.document, anchor),
            ...view,
        });
        hideHover();
        flash(el);
    }

    function setPick(active: boolean) {
        if (picking === active) return;
        picking = active;
        root.classList.toggle('oc-picking', active);
        hideHover();
        if (active) toast('Click the item to point to it · Esc cancels');
    }

    function layoutMarks() {
        layer.querySelectorAll('.oc-mark').forEach((m) => m.remove());
        if (!booted || !embed || interact !== 'explore') return;
        Object.keys(data.details).forEach((anchor) => {
            const found = $$(`[data-anchor="${CSS.escape(anchor)}"]`);
            found.forEach((el) => el.classList.add('has-detail'));
            const el = found.find(visible);
            if (!el) return;
            const r = worldRect(el);
            const mark = doc.createElement('span');
            mark.className = 'oc-mark';
            mark.style.left = `${r.x}px`;
            mark.style.top = `${r.y}px`;
            layer.appendChild(mark);
        });
    }

    let badgeMap = sanitizeBadges(options.badges);
    function layoutBadges() {
        layer.querySelectorAll('.oc-badge').forEach((b) => b.remove());
        layoutMarks();
        if (!booted) return;
        const grouped = new Map<HTMLElement, { anchor: string; n: number }>();
        Object.entries(badgeMap).forEach(([anchor, n]) => {
            const el = findAnchor(anchor);
            if (!el) return;
            const seen = grouped.get(el);
            if (seen) seen.n += n;
            else grouped.set(el, { anchor, n });
        });
        grouped.forEach(({ anchor, n }, el) => {
            if (!visible(el)) return;
            const r = worldRect(el);
            const badge = doc.createElement('button');
            badge.type = 'button';
            badge.className = 'oc-badge';
            badge.textContent = n > 99 ? '99+' : String(n);
            badge.title = n === 1 ? '1 question' : `${n} questions`;
            badge.dataset.anchorRef = anchor;
            badge.style.left = `${r.x + r.w}px`;
            badge.style.top = `${r.y}px`;
            layer.appendChild(badge);
        });
    }
    on<MouseEvent>(layer, 'click', (e) => {
        const badge = elementOf(e.target)?.closest<HTMLElement>('.oc-badge');
        if (!badge) return;
        e.stopPropagation();
        options.onOpen?.(badge.dataset.anchorRef ?? '');
    });

    let downAt: { x: number; y: number } | null = null;
    on<PointerEvent>(
        root,
        'pointerdown',
        (e) => {
            downAt = { x: e.clientX, y: e.clientY };
        },
        { capture: true },
    );
    const dragged = (e: MouseEvent) => downAt !== null && Math.hypot(e.clientX - downAt.x, e.clientY - downAt.y) > 6;

    function attachLongPress() {
        const holdMs = 450;
        const slop = 8;
        let press: { id: number; x: number; y: number; timer: number } | null = null;
        let heldUntil = 0;

        const cancel = () => {
            if (press) clearTimeout(press.timer);
            press = null;
        };

        on<PointerEvent>(root, 'pointerdown', (e) => {
            if (e.pointerType !== 'touch' || thumb) return;
            const t = elementOf(e.target);
            if (t?.closest('.oc-pill')) return;
            hideHover();
            cancel();
            const pinchingOrOnControls = ptrs.size > 1 || t?.closest('.ui') != null;
            if (pinchingOrOnControls) return;
            const el = t?.closest<HTMLElement>('[data-anchor]');
            if (!el || !world.contains(el)) return;
            press = {
                id: e.pointerId,
                x: e.clientX,
                y: e.clientY,
                timer: later(() => {
                    press = null;
                    heldUntil = Date.now() + 600;
                    doc.getSelection()?.removeAllRanges();
                    showHover(el);
                }, holdMs),
            };
        });
        on<PointerEvent>(root, 'pointermove', (e) => {
            const movedAway =
                press && e.pointerId === press.id && Math.hypot(e.clientX - press.x, e.clientY - press.y) > slop;
            if (movedAway) cancel();
        });
        on(root, 'pointerup', cancel);
        on(root, 'pointercancel', cancel);
        on<MouseEvent>(root, 'contextmenu', (e) => {
            if (Date.now() < heldUntil) e.preventDefault();
        });
        on<MouseEvent>(
            root,
            'click',
            (e) => {
                const justHeld = Date.now() < heldUntil && !elementOf(e.target)?.closest('.oc-pill');
                if (!justHeld) return;
                e.preventDefault();
                e.stopPropagation();
            },
            { capture: true },
        );
    }

    if (embed) {
        const touchOnly = matchMedia('(hover: none)').matches;
        $('#help')?.insertAdjacentHTML('beforeend', '<span id="help-interact"></span>');
        const interactBar = need('#interact');
        interactBar.hidden = false;
        const setInteract = (next: Interact) => {
            interact = next;
            saveInteract(next);
            root.classList.toggle('oc-explore', next === 'explore');
            interactBar.querySelectorAll<HTMLElement>('[data-interact]').forEach((b) => {
                const on = b.dataset.interact === next;
                b.classList.toggle('on', on);
                b.setAttribute('aria-pressed', String(on));
            });
            const askHint = touchOnly ? 'press and hold an item to ask' : '<kbd>Alt</kbd>+click to ask';
            const hint =
                next === 'explore'
                    ? ` · click an item with a blue dot for details · ${askHint}`
                    : ` · click an item to ask`;
            const helpInteract = $('#help-interact');
            if (helpInteract) helpInteract.innerHTML = hint;
            hideHover();
            layoutMarks();
        };
        setInteract(interact);
        on<MouseEvent>(interactBar, 'click', (e) => {
            const button = elementOf(e.target)?.closest<HTMLElement>('[data-interact]');
            if (button) setInteract(button.dataset.interact === 'ask' ? 'ask' : 'explore');
        });
        attachLongPress();
        on<PointerEvent>(root, 'pointermove', (e) => {
            if (e.pointerType === 'touch' || thumb) return;
            if (ptrs.size) {
                if (hovered) hideHover();
                return;
            }
            const t = elementOf(e.target);
            if (!t || t.closest('.oc-pill')) return;
            const el = (explores() ? detailTarget(t) : null) ?? t.closest<HTMLElement>('[data-anchor]');
            if (el === hovered) return;
            if (el && world.contains(el)) showHover(el);
            else hideHover();
        });
        on(root, 'pointerleave', hideHover);
        on<KeyboardEvent>(window, 'keydown', (e) => {
            if (e.key !== 'Escape' || !picking) return;
            setPick(false);
            options.onPickCancel?.();
        });
        attachIntake(root, { signal, onImage: (file, target) => options.onImage?.(file, target), toast });
        on<MouseEvent>(pill, 'click', (e) => {
            e.stopPropagation();
            if (!hovered) return;
            if (explores() && detailOf(hovered)) openDetail(hovered);
            else ask(hovered);
        });
        let swallowClick = false;
        on<PointerEvent>(
            root,
            'pointerup',
            (e) => {
                if (!picking || dragged(e)) return;
                const hit = doc.elementFromPoint(e.clientX, e.clientY);
                if (!hit || hit.closest('.ui,.oc-pill')) return;
                const el = hit.closest<HTMLElement>('[data-anchor]');
                if (!el || !world.contains(el)) return;
                swallowClick = true;
                later(() => {
                    swallowClick = false;
                }, 400);
                ask(el);
            },
            { capture: true },
        );
        on<MouseEvent>(
            root,
            'click',
            (e) => {
                const outsideUi = !elementOf(e.target)?.closest('.ui,.oc-pill');
                if ((picking || swallowClick) && outsideUi) {
                    e.preventDefault();
                    e.stopPropagation();
                    swallowClick = false;
                    return;
                }
                const hit = doc.elementFromPoint(e.clientX, e.clientY);
                const t = hit && root.contains(hit) ? hit : elementOf(e.target);
                const onControl = t?.closest('a,button,input,label,select,textarea,summary,.ui,.oc-layer') != null;
                if (!t || (!e.altKey && (onControl || dragged(e)))) return;
                if (!e.altKey && explores()) {
                    const target = detailTarget(t);
                    if (!target) return;
                    e.preventDefault();
                    e.stopPropagation();
                    openDetail(target);
                    return;
                }
                if (!e.altKey && interact !== 'ask') return;
                const el = t.closest<HTMLElement>('[data-anchor]');
                if (!el || !world.contains(el)) return;
                e.preventDefault();
                e.stopPropagation();
                ask(el);
            },
            { capture: true },
        );
    }

    const lightbox = createLightbox(root, signal, (pointer) => focus(pointer));
    on<MouseEvent>(world, 'click', (e) => {
        const t = elementOf(e.target);
        const jump = t?.closest<HTMLElement>('button[data-to]');
        if (jump) {
            e.preventDefault();
            focus(jump.dataset.to ?? '');
            return;
        }
        const shot = t?.closest('.shot-img')?.closest<HTMLElement>('.shot');
        if (shot && !dragged(e)) lightbox.open(shot);
    });
    on<KeyboardEvent>(world, 'keydown', (e) => {
        if (e.key !== 'Enter' && e.key !== ' ') return;
        const shot = elementOf(e.target)?.closest('.shot-img')?.closest<HTMLElement>('.shot');
        if (!shot) return;
        e.preventDefault();
        lightbox.open(shot);
    });

    const labs: MountedLab[] = [];
    function mountLabs() {
        $$('.lab[data-anchor]').forEach((el) => {
            const pointer = el.dataset.anchor ?? '';
            const lab = pointerGet(data.document, pointer) as AgentLabBlock | undefined;
            if (!lab) return;
            labs.push(
                mountLab(el, {
                    lab,
                    pointer,
                    history: options.labs?.[lab.id] ?? NO_HISTORY,
                    signal,
                    later,
                    instant: reduce || thumb || Boolean(options.check),
                    onRender: () => {
                        if (!booted) return;
                        hideHover();
                        layoutBadges();
                    },
                }),
            );
        });
    }

    let pendingFocus: string | null = null;
    function focus(anchor: string): boolean {
        if (!booted) {
            pendingFocus = anchor;
            return true;
        }
        labs.forEach((lab) => lab.reveal(anchor));
        const el = findAnchor(anchor);
        if (!el) return false;
        const id = el.closest<HTMLElement>('section.frame')?.dataset.id ?? '';
        touched = true;
        if (tourI >= 0) tourStop();
        if (isList()) {
            markCurrent(id);
            el.scrollIntoView({ behavior: reduce ? 'auto' : 'smooth', block: 'center' });
            later(() => flash(el), reduce ? 0 : 450);
            return true;
        }
        const frameZoom = camFor(rectOf(id)).z;
        if (frameZoom >= 0.45 || el.matches('section.frame')) {
            focusFrame(id);
        } else {
            const r = worldRect(el);
            const w = Math.max(r.w + 160, 900);
            const h = Math.max(r.h + 160, 560);
            markCurrent(id);
            flyTo(camFor({ x: r.x + r.w / 2 - w / 2, y: r.y + r.h / 2 - h / 2, w, h }, 40));
        }
        later(() => flash(el), reduce ? 0 : 700);
        return true;
    }

    function setBadges(badges: Record<string, number>) {
        badgeMap = sanitizeBadges(badges);
        layoutBadges();
    }

    function report(): CheckReport {
        const b = bounds();
        const rects = order.map((id) => ({ id, r: rectOf(id) }));
        const hit = (p: Rect, q: Rect) => p.x < q.x + q.w && q.x < p.x + p.w && p.y < q.y + q.h && q.y < p.y + p.h;
        const overlaps: [string, string][] = [];
        rects.forEach((p, i) =>
            rects.slice(i + 1).forEach((q) => {
                if (hit(p.r, q.r)) overlaps.push([p.id, q.id]);
            }),
        );
        const candidates: { el: HTMLElement; frame: string }[] = [];
        frameList.forEach((f) => {
            [f, ...f.querySelectorAll<HTMLElement>('*')].forEach((el) => {
                if (el instanceof HTMLElement && el.clientWidth > 0 && el.scrollWidth > el.clientWidth + 2) {
                    candidates.push({ el, frame: f.dataset.id ?? '' });
                }
            });
        });
        const overflow = candidates
            .filter((c) => !candidates.some((o) => o.el !== c.el && c.el.contains(o.el)))
            .map((c) => ({
                frame: c.frame,
                anchor: c.el.closest<HTMLElement>('[data-anchor]')?.dataset.anchor ?? '',
                scroll: c.el.scrollWidth,
                client: c.el.clientWidth,
            }));
        const cut: CheckReport['cut_labels'] = [];
        linkLabels.forEach((label) =>
            rects.forEach(({ id, r }) => {
                if (hit(label, r))
                    cut.push({ label: label.link.label, from: label.link.from, to: label.link.to, frame: id });
            }),
        );
        return {
            booted,
            viewport: { w: innerWidth, h: innerHeight },
            frames: order.length,
            overview_zoom: round(camFor(b, 40).z, 3),
            aspect: round(b.w / b.h, 2),
            overlaps,
            overflow,
            cut_labels: cut,
            warnings: [...new Set([...(options.warnings ?? []), ...runtimeWarnings])],
        };
    }

    let resolveReady: () => void = () => undefined;
    const ready = new Promise<void>((resolve) => {
        resolveReady = resolve;
    });

    function boot() {
        if (booted || signal.aborted) return;
        booted = true;
        setMode(mode, false);
        if (frames.has(hash.target)) {
            touched = true;
            if (isList()) frameOf(hash.target).scrollIntoView({ block: 'start' });
            else focusFrame(hash.target, 0);
        }
        restoreView();
        doc.documentElement.dataset.booted = '1';
        layoutBadges();
        if (pendingFocus) {
            const anchor = pendingFocus;
            pendingFocus = null;
            focus(anchor);
        }
        resolveReady();
    }

    function restoreView() {
        const view = options.view;
        if (!view) return;
        touched = true;
        if (isList()) {
            vp.scrollTop = view.scroll;
            return;
        }
        Object.assign(cam, view.cam);
        apply();
    }

    function currentView(): CanvasView {
        return { cam: { ...cam }, scroll: vp.scrollTop };
    }

    const langs = options.languages ?? [];
    if (langs.length > 1) {
        const langBar = need('#langs');
        langBar.hidden = false;
        langBar.innerHTML = langs
            .map((lang) => {
                const on = lang === options.lang;
                return `<button class="btn${on ? ' on' : ''}" data-lang="${esc(lang)}" aria-pressed="${on}">${esc(lang.toUpperCase())}</button>`;
            })
            .join('');
        on<MouseEvent>(langBar, 'click', (e) => {
            const lang = elementOf(e.target)?.closest<HTMLElement>('[data-lang]')?.dataset.lang;
            if (lang && lang !== options.lang) options.onLang?.(lang);
        });
    }
    if (options.lang) doc.documentElement.lang = options.lang;

    const themeButton = need('#b-theme');
    themeButton.hidden = embed;
    function labelThemeButton() {
        const next = currentTheme() === 'dark' ? 'Light' : 'Dark';
        need('#b-theme-l').textContent = `${next} theme`;
        need('#b-theme-s').textContent = next;
    }
    labelThemeButton();
    on(themeButton, 'click', toggleTheme);

    const lamp = need('#lamp');
    on<PointerEvent>(vp, 'pointermove', (e) => {
        lamp.style.transform = `translate(${e.clientX}px, ${e.clientY}px)`;
    });

    function destroy() {
        controller.abort();
        lightbox.close();
        charts?.destroy();
        charts = null;
        cancelAnimationFrame(anim);
        cancelAnimationFrame(mmReq);
        timers.forEach((id) => clearTimeout(id));
        timers.clear();
        layer.remove();
        root.classList.remove('oc', 'oc-embed', 'list', 'thumb');
    }

    let charts: MountedCharts | null = null;
    const pause = (ms: number) => new Promise<void>((resolve) => later(resolve, ms));
    const fontsReady = Promise.race([doc.fonts.ready.then(() => undefined), pause(1500)]);
    const imagesReady = waitImages($$<HTMLImageElement>('.shot img'), IMAGE_TIMEOUT, warnOnce, signal);
    const chartFigures = $$('figure.chart[data-anchor]');
    async function drawCharts() {
        charts?.destroy();
        charts = null;
        const mounted = await mountCharts(
            chartFigures,
            (anchor) => pointerGet(data.document, anchor) as ChartBlock | undefined,
            data.people,
            warnOnce,
            true,
        );
        if (signal.aborted) mounted.destroy();
        else charts = mounted;
    }
    const chartsReady = chartFigures.length ? fontsReady.then(drawCharts) : Promise.resolve();

    let drawnTheme = currentTheme();
    let redraw = chartsReady;
    on(window, 'oc:theme', () => {
        if (currentTheme() === drawnTheme) return;
        drawnTheme = currentTheme();
        labelThemeButton();
        requestMini();
        if (chartFigures.length) redraw = redraw.then(() => (signal.aborted ? undefined : drawCharts()));
    });

    mountLabs();
    hydrateDates();
    progress();
    void Promise.all([fontsReady, imagesReady, chartsReady]).then(boot, boot);
    later(boot, 8000);

    return {
        ready,
        focus,
        setBadges,
        pick: setPick,
        openTranscript: openTx,
        view: currentView,
        report,
        destroy,
        bounds,
        rectOf,
        camFor,
        cam,
        order,
        linkLabels,
    };
}
