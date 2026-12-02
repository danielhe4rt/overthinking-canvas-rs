import type { ReactNode } from 'react';

import Toast from '@/components/Toast';

export default function PaperLayout({ bar, children }: { bar: ReactNode; children: ReactNode }) {
    return (
        <div className="paper min-h-dvh">
            <header className="sticky top-0 z-20 bg-linear-to-b from-paper from-70% to-paper/0 px-3.5 pt-3.5 pb-6">
                <div className="mx-auto flex max-w-[1320px] flex-wrap items-center gap-2.5">{bar}</div>
            </header>
            <main className="px-3.5 pb-16">
                <div className="mx-auto max-w-[1320px]">{children}</div>
            </main>
            <Toast />
        </div>
    );
}
