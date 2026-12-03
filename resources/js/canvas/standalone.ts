import './canvas.css';
import { createBridge } from './bridge';
import { renderCanvas } from './render';
import { languages, localize, pickLang, saveLang } from './i18n';
import { mountCanvas, readHash } from './runtime';
import type { CanvasHandle, CanvasView } from './runtime';
import { onThemeChange } from './theme';
import type { CanvasPayload } from './types';

declare global {
    interface Window {
        __canvas?: CanvasHandle;
    }
}

function readPayload(): CanvasPayload {
    const source = document.getElementById('canvas-payload');
    if (!source?.textContent) throw new Error('missing <script id="canvas-payload">');
    return JSON.parse(source.textContent) as CanvasPayload;
}

function wantsCheck(payload: CanvasPayload): boolean {
    const hash = readHash();
    return (
        payload.check === true ||
        new URLSearchParams(location.search).get('check') === '1' ||
        hash.target === 'check' ||
        hash.flags.has('check')
    );
}

function showError(error: unknown) {
    const message = error instanceof Error ? error.message : String(error);
    const box = document.createElement('pre');
    box.className = 'oc-error';
    box.textContent = `The canvas did not open.\n\n${message}`;
    document.body.prepend(box);
    document.documentElement.dataset.error = message;
}

function start() {
    const payload = readPayload();
    const check = wantsCheck(payload);
    const transcript = payload.transcript ?? null;
    const bridge = payload.embed ? createBridge({ slug: payload.slug, version: payload.version }) : null;
    let shownLang = pickLang(payload.document, payload.lang);
    let mounted: { handle: CanvasHandle; nodes: ChildNode[]; detach: (() => void) | null } | null = null;

    function show(lang: string, view?: CanvasView) {
        shownLang = lang;
        if (mounted) {
            mounted.detach?.();
            mounted.handle.destroy();
            mounted.nodes.forEach((node) => node.remove());
        }
        const before = new Set(document.body.childNodes);
        const { html, data, warnings } = renderCanvas(localize(payload.document, lang), { transcript });
        document.body.insertAdjacentHTML('afterbegin', html);
        const nodes = [...document.body.childNodes].filter((node) => !before.has(node));
        const handle = mountCanvas(document.body, {
            data,
            transcript,
            embed: Boolean(payload.embed),
            badges: payload.badges ?? {},
            onAsk: bridge?.onAsk,
            onDetail: bridge?.onDetail,
            onOpen: bridge?.onOpen,
            onImage: bridge?.onImage,
            onPicked: bridge?.onPicked,
            onPickCancel: bridge?.onPickCancel,
            warnings,
            check,
            languages: languages(payload.document),
            lang,
            onLang: (next) => {
                saveLang(next);
                show(next, handle.view());
            },
            view,
        });
        const current = { handle, nodes, detach: null as (() => void) | null };
        mounted = current;
        window.__canvas = handle;
        void handle.ready.then(() => {
            if (mounted !== current) return;
            current.detach = bridge?.attach(handle) ?? null;
            if (check) document.documentElement.dataset.report = JSON.stringify(handle.report());
        });
    }

    show(shownLang);
    onThemeChange(() => show(shownLang, mounted?.handle.view()));
}

try {
    start();
} catch (error) {
    showError(error);
}
