import type { CanvasHandle } from './runtime';
import type { AskInfo, DetailInfo, HostMessage, PickedInfo } from './types';

export interface Bridge {
    onAsk: (ask: AskInfo) => void;
    onDetail: (detail: DetailInfo) => void;
    onOpen: (anchor: string) => void;
    onImage: (file: File, target: string | null) => void;
    onPicked: (picked: PickedInfo) => void;
    onPickCancel: () => void;
    attach: (handle: CanvasHandle) => () => void;
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null;

export function hostMessage(value: unknown): HostMessage | null {
    if (!isRecord(value) || value.source !== 'oc-host') return null;
    if (value.type === 'badges' && isRecord(value.badges)) {
        const badges = Object.fromEntries(
            Object.entries(value.badges).filter((entry): entry is [string, number] => typeof entry[1] === 'number'),
        );
        return { source: 'oc-host', type: 'badges', badges };
    }
    if (value.type === 'focus' && typeof value.anchor === 'string') {
        return { source: 'oc-host', type: 'focus', anchor: value.anchor };
    }
    if (value.type === 'transcript' && typeof value.ts === 'string') {
        return { source: 'oc-host', type: 'transcript', ts: value.ts };
    }
    if (value.type === 'pick' || value.type === 'pick-cancel') return { source: 'oc-host', type: value.type };
    return null;
}

export function createBridge(meta: { slug: string; version: number }): Bridge {
    const host = window.parent;
    const targetOrigin = location.origin === 'null' ? '*' : location.origin;
    const post = (message: Record<string, unknown>) => {
        if (host === window) return;
        host.postMessage({ source: 'oc-canvas', ...message }, targetOrigin);
    };

    return {
        onAsk: (ask) => post({ type: 'ask', anchor: ask.anchor, label: ask.label, frame_id: ask.frame_id }),
        onDetail: (detail) => post({ type: 'detail', ...detail }),
        onOpen: (anchor) => post({ type: 'open', anchor }),
        onImage: (file, target) => post({ type: 'image', file, target }),
        onPicked: (picked) =>
            post({ type: 'picked', anchor: picked.anchor, label: picked.label, frame_id: picked.frame_id }),
        onPickCancel: () => post({ type: 'pick-cancel' }),
        attach(handle) {
            const receive = (event: MessageEvent) => {
                if (event.origin !== location.origin || event.source !== host) return;
                const message = hostMessage(event.data);
                if (message?.type === 'badges') handle.setBadges(message.badges);
                if (message?.type === 'focus') handle.focus(message.anchor);
                if (message?.type === 'transcript') handle.openTranscript(message.ts);
                if (message?.type === 'pick') handle.pick(true);
                if (message?.type === 'pick-cancel') handle.pick(false);
            };
            window.addEventListener('message', receive);
            post({ type: 'ready', slug: meta.slug, version: meta.version });
            return () => window.removeEventListener('message', receive);
        },
    };
}
