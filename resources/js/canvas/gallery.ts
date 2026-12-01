import { esc } from './blocks';

const hostOf = (src: string) => {
    try {
        return new URL(src).hostname;
    } catch {
        return src;
    }
};

function markMissing(img: HTMLImageElement) {
    const shot = img.closest<HTMLElement>('.shot');
    const box = img.closest<HTMLElement>('.shot-img');
    if (!shot || !box || shot.classList.contains('missing')) return;
    shot.classList.add('missing');
    const ratio = img.width && img.height ? ` style="aspect-ratio:${img.width}/${img.height}"` : '';
    box.outerHTML = `<div class="shot-miss"${ratio}><b>A imagem não carregou</b><small>${esc(hostOf(img.src))}</small></div>`;
}

export function waitImages(
    imgs: HTMLImageElement[],
    timeoutMs: number,
    warn: (message: string) => void,
    signal: AbortSignal,
): Promise<void> {
    const settle = (img: HTMLImageElement) =>
        new Promise<void>((resolve) => {
            const fail = () => {
                warn(`imagem não carregou: ${img.src}`);
                markMissing(img);
                resolve();
            };
            const decoded = () => {
                img.decode().then(resolve, resolve);
            };
            img.addEventListener('error', fail, { once: true, signal });
            if (img.complete) {
                if (img.naturalWidth === 0) fail();
                else decoded();
                return;
            }
            img.addEventListener('load', decoded, { once: true, signal });
        });
    const all = Promise.all(imgs.map(settle)).then(() => undefined);
    const timeout = new Promise<void>((resolve) => {
        const id = window.setTimeout(() => {
            const late = imgs.filter((img) => !img.complete);
            if (late.length) warn(`${late.length} imagem(ns) passou(aram) de ${timeoutMs / 1000} s pra carregar`);
            resolve();
        }, timeoutMs);
        signal.addEventListener('abort', () => clearTimeout(id));
    });
    return Promise.race([all, timeout]);
}

export interface Lightbox {
    open: (shot: HTMLElement) => void;
    close: () => void;
    isOpen: () => boolean;
}

export function createLightbox(root: HTMLElement, signal: AbortSignal, onTarget: (pointer: string) => void): Lightbox {
    const need = <T extends HTMLElement>(id: string) => {
        const el = root.querySelector<T>(`#${id}`);
        if (!el) throw new Error(`motor do canvas: falta #${id}`);
        return el;
    };
    const box = need('lightbox');
    const stage = need('lb-stage');
    const img = need<HTMLImageElement>('lb-img');
    const count = need('lb-count');
    const caption = need('lb-cap');
    const chip = need('lb-to');
    const closeButton = need('lb-close');
    const listen = <E extends Event>(target: EventTarget, type: string, fn: (e: E) => void, capture = false) =>
        target.addEventListener(type, fn as EventListener, { signal, capture });

    let shots: HTMLElement[] = [];
    let index = 0;
    let returnFocus: HTMLElement | null = null;

    function show(i: number) {
        index = (i + shots.length) % shots.length;
        const shot = shots[index];
        const source = shot.querySelector('img');
        if (!source) return;
        img.src = source.currentSrc || source.src;
        img.alt = source.alt;
        caption.innerHTML = shot.querySelector('.cap')?.innerHTML ?? '';
        chip.replaceChildren();
        const to = shot.querySelector('.shot-to');
        if (to) chip.append(to.cloneNode(true));
        count.textContent = `${index + 1} / ${shots.length}`;
        box.classList.toggle('single', shots.length < 2);
    }

    function open(shot: HTMLElement) {
        shots = [...root.querySelectorAll<HTMLElement>('.shot:not(.missing)')];
        const at = shots.indexOf(shot);
        if (at < 0) return;
        returnFocus = root.ownerDocument.activeElement instanceof HTMLElement ? root.ownerDocument.activeElement : null;
        box.hidden = false;
        root.classList.add('lb-open');
        show(at);
        closeButton.focus({ preventScroll: true });
    }

    function close() {
        if (box.hidden) return;
        box.hidden = true;
        root.classList.remove('lb-open');
        img.removeAttribute('src');
        returnFocus?.focus({ preventScroll: true });
    }

    listen(need('lb-prev'), 'click', () => show(index - 1));
    listen(need('lb-next'), 'click', () => show(index + 1));
    listen(closeButton, 'click', close);
    listen<MouseEvent>(box, 'click', (e) => {
        const target = e.target instanceof Element ? e.target : null;
        const jump = target?.closest<HTMLElement>('.shot-to[data-to]');
        if (jump) {
            e.preventDefault();
            close();
            onTarget(jump.dataset.to ?? '');
            return;
        }
        if (target === box || target === stage) close();
    });
    let swipe: { x: number; y: number } | null = null;
    listen<PointerEvent>(stage, 'pointerdown', (e) => {
        swipe = { x: e.clientX, y: e.clientY };
    });
    listen<PointerEvent>(stage, 'pointerup', (e) => {
        if (!swipe) return;
        const dx = e.clientX - swipe.x;
        const dy = e.clientY - swipe.y;
        swipe = null;
        if (Math.abs(dx) > 50 && Math.abs(dx) > Math.abs(dy) * 1.5) show(index + (dx < 0 ? 1 : -1));
    });
    listen<KeyboardEvent>(
        window,
        'keydown',
        (e) => {
            if (box.hidden) return;
            const keys: Record<string, () => void> = {
                Escape: close,
                ArrowLeft: () => show(index - 1),
                ArrowRight: () => show(index + 1),
            };
            const action = keys[e.key];
            if (action) {
                e.preventDefault();
                action();
            }
            if (e.key !== 'Tab') e.stopPropagation();
        },
        true,
    );

    return { open, close, isOpen: () => !box.hidden };
}
