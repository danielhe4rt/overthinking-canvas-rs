import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Toast from '@/components/Toast';

type Props = {
    title: string;
    kicker?: string;
    lead?: ReactNode;
    band?: string;
    children: ReactNode;
    footer?: ReactNode;
};

/** A single card on the dotted paper, for the pages a visitor sees before entering a team. */
export default function AuthLayout({
    title,
    kicker = 'overthinking-canvas',
    lead,
    band = 'bg-linear-90 from-[#e57a1f] to-[#7c5cff]',
    children,
    footer,
}: Props) {
    return (
        <div className="paper grid min-h-dvh place-items-center px-5 py-10">
            <Head title={title} />
            <div className="w-full max-w-[420px]">
                <main className="enter overflow-hidden rounded-frame border border-line-2 bg-card shadow-frame">
                    <span aria-hidden="true" className={`block h-2 ${band}`} />
                    <div className="grid gap-5 p-6 sm:p-7">
                        <header className="grid gap-2">
                            <p className="kicker">{kicker}</p>
                            <h1 className="text-[26px] leading-tight font-bold tracking-tight text-balance">{title}</h1>
                            {lead && <p className="text-ink-2 text-pretty">{lead}</p>}
                        </header>
                        {children}
                    </div>
                </main>
                {footer && <div className="mt-4 text-center text-sm text-ink-2">{footer}</div>}
            </div>
            <Toast />
        </div>
    );
}

export function Field({
    label,
    error,
    hint,
    children,
}: {
    label: string;
    error?: string;
    hint?: ReactNode;
    children: ReactNode;
}) {
    return (
        <label className="grid gap-1.5">
            <span className="text-sm font-semibold">{label}</span>
            {children}
            {error ? (
                <span className="text-xs text-red">{error}</span>
            ) : (
                hint && <span className="text-xs text-ink-3">{hint}</span>
            )}
        </label>
    );
}
