import type { KeyboardEvent } from 'react';
import { useEffect, useRef, useState } from 'react';

/** Open state for a menu that closes on a click outside, on Escape, and when the window loses focus. */
export function usePopover<Root extends HTMLElement = HTMLDivElement>() {
    const root = useRef<Root>(null);
    const trigger = useRef<HTMLButtonElement>(null);
    const [open, setOpen] = useState(false);

    useEffect(() => {
        if (!open) {
            return;
        }

        function closeOnOutsidePointer(event: PointerEvent) {
            if (!root.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        }

        function close() {
            setOpen(false);
        }

        document.addEventListener('pointerdown', closeOnOutsidePointer);
        window.addEventListener('blur', close);

        return () => {
            document.removeEventListener('pointerdown', closeOnOutsidePointer);
            window.removeEventListener('blur', close);
        };
    }, [open]);

    function onKeyDown(event: KeyboardEvent) {
        if (event.key === 'Escape' && open) {
            event.stopPropagation();
            setOpen(false);
            trigger.current?.focus();
        }
    }

    return { root, trigger, open, setOpen, onKeyDown };
}
