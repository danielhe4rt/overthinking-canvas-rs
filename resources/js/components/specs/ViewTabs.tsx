import { type KeyboardEvent, useEffect, useLayoutEffect, useRef, useState } from 'react';

import type { View } from '@/components/specs/context';

const views: { id: View; label: string }[] = [
    { id: 'review', label: 'Review' },
    { id: 'scope', label: 'Scope' },
    { id: 'repo', label: 'Repository' },
    { id: 'timeline', label: 'Timeline' },
];

/** Two identical rows of tabs: the top one is the active pill, clipped to the selected tab. */
export default function ViewTabs({ view, onChange }: { view: View; onChange: (view: View) => void }) {
    const root = useRef<HTMLDivElement>(null);
    const pill = useRef<HTMLDivElement>(null);
    const current = useRef(view);
    const [ready, setReady] = useState(false);

    function moveTo(target: View) {
        const tabs = root.current;
        const button = tabs?.querySelector<HTMLButtonElement>(`[role="tab"][data-view="${target}"]`);

        if (!tabs || !button || !pill.current) return;

        const left = button.offsetLeft;
        const right = tabs.offsetWidth - left - button.offsetWidth;

        pill.current.style.clipPath = `inset(3px ${right}px 3px ${left}px round 9px)`;
    }

    useLayoutEffect(() => {
        current.current = view;
        moveTo(view);
    }, [view]);

    useEffect(() => {
        const follow = () => moveTo(current.current);
        const frame = requestAnimationFrame(() => setReady(true));

        window.addEventListener('resize', follow);
        void document.fonts?.ready.then(follow);

        return () => {
            cancelAnimationFrame(frame);
            window.removeEventListener('resize', follow);
        };
    }, []);

    function moveWithArrows(event: KeyboardEvent<HTMLDivElement>) {
        if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;

        const step = event.key === 'ArrowRight' ? 1 : views.length - 1;
        const next = views[(views.findIndex((item) => item.id === view) + step) % views.length].id;

        onChange(next);
        root.current?.querySelector<HTMLButtonElement>(`[role="tab"][data-view="${next}"]`)?.focus();
    }

    return (
        <div ref={root} className={`sp-tabs ${ready ? 'is-ready' : ''}`}>
            <div className="sp-tab-row" role="tablist" aria-label="Views" onKeyDown={moveWithArrows}>
                {views.map((item) => (
                    <button
                        key={item.id}
                        type="button"
                        role="tab"
                        data-view={item.id}
                        aria-selected={item.id === view}
                        tabIndex={item.id === view ? 0 : -1}
                        onClick={() => onChange(item.id)}
                    >
                        {item.label}
                    </button>
                ))}
            </div>
            <div ref={pill} className="sp-tab-row is-active" aria-hidden="true">
                {views.map((item) => (
                    <button key={item.id} type="button" tabIndex={-1}>
                        {item.label}
                    </button>
                ))}
            </div>
        </div>
    );
}
