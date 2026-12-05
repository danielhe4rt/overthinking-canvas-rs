import { useEffect, useState } from 'react';

import { useTheme } from '@/lib/theme';

type Drawn = { key: string; svg: string | null };

const drawings = new Map<string, string | null>();
let loading: Promise<(typeof import('mermaid'))['default']> | null = null;
let queue: Promise<unknown> = Promise.resolve();
let sequence = 0;

function cssVar(name: string) {
    return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

function themeVariables() {
    return {
        background: 'transparent',
        primaryColor: cssVar('--color-card'),
        primaryBorderColor: cssVar('--color-ink-3'),
        primaryTextColor: cssVar('--color-ink'),
        secondaryColor: cssVar('--color-blue-bg'),
        tertiaryColor: cssVar('--color-paper'),
        attributeBackgroundColorOdd: cssVar('--color-card'),
        attributeBackgroundColorEven: cssVar('--color-paper'),
        rowOdd: cssVar('--color-card'),
        rowEven: cssVar('--color-paper'),
        lineColor: cssVar('--color-ink-2'),
        textColor: cssVar('--color-ink'),
        actorBkg: cssVar('--color-card'),
        actorBorder: cssVar('--color-ink-3'),
        actorTextColor: cssVar('--color-ink'),
        signalColor: cssVar('--color-ink-2'),
        signalTextColor: cssVar('--color-ink'),
        labelBoxBkgColor: cssVar('--color-card'),
        noteBkgColor: cssVar('--color-yellow-bg'),
        noteTextColor: cssVar('--color-ink'),
        edgeLabelBackground: cssVar('--color-paper'),
        fontSize: '14px',
    };
}

/** Renders one diagram at a time: mermaid keeps its theme in one global config. */
function draw(source: string): Promise<string | null> {
    loading ??= import('mermaid').then((module) => module.default);

    const next = queue.then(async () => {
        const mermaid = await loading!;
        const id = `sp-mermaid-${++sequence}`;

        mermaid.initialize({
            startOnLoad: false,
            theme: 'base',
            securityLevel: 'strict',
            fontFamily: 'Geist, ui-sans-serif, system-ui',
            themeVariables: themeVariables(),
        });

        try {
            return (await mermaid.render(id, source)).svg;
        } catch {
            document.getElementById(`d${id}`)?.remove();

            return null;
        }
    });

    queue = next.catch(() => null);

    return next.catch(() => null);
}

export default function Mermaid({ source }: { source: string }) {
    const { dark } = useTheme();
    const key = `${dark ? 'dark' : 'light'}|${source}`;
    const [drawn, setDrawn] = useState<Drawn | null>(() =>
        drawings.has(key) ? { key, svg: drawings.get(key) ?? null } : null,
    );

    useEffect(() => {
        if (drawings.has(key)) {
            setDrawn({ key, svg: drawings.get(key) ?? null });

            return;
        }

        let current = true;

        void draw(source).then((svg) => {
            drawings.set(key, svg);
            if (current) setDrawn({ key, svg });
        });

        return () => {
            current = false;
        };
    }, [key, source]);

    if (drawn?.key !== key) {
        return <div className="sp-skeleton" aria-label="Drawing the diagram" />;
    }

    if (drawn.svg === null) {
        return <SourceLines source={source} />;
    }

    return <div role="img" aria-label="Diagram" dangerouslySetInnerHTML={{ __html: drawn.svg }} />;
}

export function SourceLines({ source }: { source: string }) {
    return (
        <pre className="sp-code">
            {source.split('\n').map((line, index) => (
                <span key={index} className="sp-ln">
                    {line}
                </span>
            ))}
        </pre>
    );
}
