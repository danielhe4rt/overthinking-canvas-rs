import { type RefObject, useCallback, useEffect, useEffectEvent } from 'react';

import type { CanvasMessage, HostMessage } from '@/types/bridge';

function isCanvasMessage(data: unknown): data is CanvasMessage {
    if (typeof data !== 'object' || data === null) {
        return false;
    }

    const message = data as Record<string, unknown>;

    if (message.source !== 'oc-canvas') {
        return false;
    }

    switch (message.type) {
        case 'ready':
            return true;
        case 'ask':
        case 'picked':
            return typeof message.anchor === 'string' && typeof message.label === 'string';
        case 'detail':
            return (
                typeof message.anchor === 'string' &&
                typeof message.label === 'string' &&
                typeof message.title === 'string' &&
                typeof message.body === 'string' &&
                typeof message.refs === 'string'
            );
        case 'open':
            return typeof message.anchor === 'string';
        case 'image':
            return message.file instanceof Blob;
        case 'pick-cancel':
            return true;
        default:
            return false;
    }
}

export function useCanvasBridge(
    frame: RefObject<HTMLIFrameElement | null>,
    onMessage: (message: CanvasMessage) => void,
): (message: HostMessage) => void {
    const receive = useEffectEvent(onMessage);

    useEffect(() => {
        function listen(event: MessageEvent) {
            const fromOurCanvas =
                event.origin === window.location.origin && event.source === frame.current?.contentWindow;

            if (fromOurCanvas && isCanvasMessage(event.data)) {
                receive(event.data);
            }
        }

        window.addEventListener('message', listen);

        return () => window.removeEventListener('message', listen);
    }, [frame]);

    return useCallback(
        (message: HostMessage) => frame.current?.contentWindow?.postMessage(message, window.location.origin),
        [frame],
    );
}
