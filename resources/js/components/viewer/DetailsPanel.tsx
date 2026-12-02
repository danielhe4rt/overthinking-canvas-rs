import type { MouseEvent } from 'react';

import { TargetIcon } from '@/components/icons';

export type DetailView = {
    anchor: string;
    label: string;
    frame_id: string;
    title: string;
    body: string;
    refs: string;
};

type Props = {
    detail: DetailView | null;
    onFocus: (anchor: string) => void;
    onAsk: (detail: DetailView) => void;
    onTranscript: (ts: string) => void;
};

export default function DetailsPanel({ detail, onFocus, onAsk, onTranscript }: Props) {
    if (!detail) {
        return (
            <p className="p-5 text-center text-sm text-ink-3">
                In Explore mode, click an item with a blue dot to read its details here.
            </p>
        );
    }

    function openTimestamp(event: MouseEvent<HTMLDivElement>) {
        const timestamp = (event.target as HTMLElement).closest<HTMLElement>('[data-ts]');

        if (timestamp?.dataset.ts) {
            onTranscript(timestamp.dataset.ts);
        }
    }

    return (
        <article key={detail.anchor} className="swap grid grid-cols-1 gap-3 p-3.5">
            <button
                type="button"
                className="anchor-tag justify-self-start"
                onClick={() => onFocus(detail.anchor)}
                title="Show on the canvas"
            >
                <TargetIcon width={12} height={12} className="shrink-0" />
                <span className="truncate">{detail.label}</span>
            </button>
            <h2 className="text-base leading-snug font-semibold" dangerouslySetInnerHTML={{ __html: detail.title }} />
            <div
                className="detail-body"
                onClick={openTimestamp}
                dangerouslySetInnerHTML={{
                    __html: detail.body + (detail.refs ? `<div class="refs">${detail.refs}</div>` : ''),
                }}
            />
            <div className="flex gap-1">
                <button type="button" className="btn px-2.5" onClick={() => onFocus(detail.anchor)}>
                    Show on canvas
                </button>
                <button type="button" className="btn px-2.5" onClick={() => onAsk(detail)}>
                    Ask about this
                </button>
            </div>
        </article>
    );
}
