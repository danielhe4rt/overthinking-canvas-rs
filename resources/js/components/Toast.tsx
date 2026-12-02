import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import type { Flash } from '@/types/shared';

const visibleFor = 4000;

/** The one-line notice a form leaves after it saves, or the reason it refused. */
export default function Toast() {
    const flash = usePage().flash as Flash;
    const message = flash.error ?? flash.toast ?? null;
    const isError = Boolean(flash.error);
    const [shown, setShown] = useState<string | null>(message);

    useEffect(() => {
        setShown(message);
        if (!message) {
            return;
        }

        const timer = window.setTimeout(() => setShown(null), visibleFor);

        return () => window.clearTimeout(timer);
    }, [message, flash]);

    if (!shown) {
        return null;
    }

    return (
        <p
            role={isError ? 'alert' : 'status'}
            className={`enter pill fixed bottom-5 left-1/2 z-50 max-w-[calc(100vw-2rem)] -translate-x-1/2 px-4 py-2.5 text-sm font-medium ${
                isError ? 'border-red/40 text-red' : 'text-ink'
            }`}
        >
            <span aria-hidden="true" className={`size-2 shrink-0 rounded-full ${isError ? 'bg-red' : 'bg-mint'}`} />
            {shown}
        </p>
    );
}
