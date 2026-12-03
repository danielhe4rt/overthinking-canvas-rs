import { useId } from 'react';

import { palette } from '@/components/bands';
import { useTheme } from '@/lib/theme';
import { tint } from '@/lib/tint';
import type { CanvasSummary } from '@/types/canvas';

const width = 160;
const height = 100;
const margin = 12;
const gap = 5;

function seeded(text: string) {
    let state = 2166136261;

    for (const char of text) {
        state = Math.imul(state ^ char.charCodeAt(0), 16777619);
    }

    return () => {
        state = Math.imul(state ^ (state >>> 15), 2246822507);
        state = Math.imul(state ^ (state >>> 13), 3266489909);
        state ^= state >>> 16;

        return (state >>> 0) / 4294967296;
    };
}

function sketch(canvas: CanvasSummary) {
    const random = seeded(canvas.slug);
    const count = Math.min(Math.max(canvas.frame_count, 1), 15);
    const columns = Math.max(1, Math.round(Math.sqrt(count * 1.6)));
    const rows = Math.ceil(count / columns);
    const cellWidth = (width - margin * 2 - gap * (columns - 1)) / columns;
    const cellHeight = (height - margin * 2 - gap * (rows - 1)) / rows;
    const bands = canvas.people.length > 0 ? canvas.people.map((person) => person.color) : palette;

    return Array.from({ length: count }, (_, index) => {
        const row = Math.floor(index / columns);
        const column = index % columns;
        const inRow = Math.min(columns, count - row * columns);
        const shift = ((columns - inRow) * (cellWidth + gap)) / 2;
        const w = cellWidth * (0.78 + random() * 0.22);
        const h = cellHeight * (0.6 + random() * 0.4);

        return {
            x: margin + shift + column * (cellWidth + gap) + (cellWidth - w) / 2,
            y: margin + row * (cellHeight + gap) + (cellHeight - h) / 2,
            w,
            h,
            band: bands[Math.floor(random() * bands.length)],
            lines: 1 + Math.floor(random() * 3),
        };
    });
}

export default function CanvasThumb({ canvas }: { canvas: CanvasSummary }) {
    const pattern = useId();
    const { dark } = useTheme();

    const darkThumb = dark ? canvas.thumb_dark_url : null;

    if (canvas.thumb_url) {
        return (
            <img
                src={darkThumb ?? canvas.thumb_url}
                alt=""
                loading="lazy"
                className={`aspect-[16/10] w-full bg-paper object-cover object-top ${darkThumb ? '' : 'thumb-shot'}`}
            />
        );
    }

    return (
        <svg viewBox={`0 0 ${width} ${height}`} className="aspect-[16/10] w-full" aria-hidden="true">
            <defs>
                <pattern id={pattern} width="6" height="6" patternUnits="userSpaceOnUse">
                    <circle cx="3" cy="3" r="0.45" className="fill-dots" />
                </pattern>
            </defs>
            <rect width={width} height={height} className="fill-paper" />
            <rect width={width} height={height} fill={`url(#${pattern})`} />
            {sketch(canvas).map((frame, index) => (
                <g key={index}>
                    <rect
                        x={frame.x}
                        y={frame.y}
                        width={frame.w}
                        height={frame.h}
                        rx="2.2"
                        className="fill-card stroke-line-2"
                        strokeWidth="0.5"
                    />
                    <rect
                        x={frame.x}
                        y={frame.y}
                        width={frame.w}
                        height="1.6"
                        rx="0.8"
                        style={{ fill: tint(frame.band) }}
                    />
                    {Array.from({ length: frame.lines }, (_, line) => (
                        <rect
                            key={line}
                            x={frame.x + 2.5}
                            y={frame.y + 5 + line * 3.2}
                            width={Math.max(frame.w * (line === 0 ? 0.55 : 0.75) - 5, 2)}
                            height="1"
                            rx="0.5"
                            className={line === 0 ? 'fill-ink/40' : 'fill-ink/15'}
                        />
                    ))}
                </g>
            ))}
        </svg>
    );
}
