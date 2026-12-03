import { useState } from 'react';

import { TargetIcon } from '@/components/icons';
import NewQuestionForm, { type Draft } from '@/components/viewer/NewQuestionForm';
import QuestionCard from '@/components/viewer/QuestionCard';
import type { Question, QuestionStatus } from '@/types/canvas';

type Props = {
    slug: string;
    version: number;
    questions: Question[];
    draft: Draft | null;
    anchorFilter: string | null;
    expanded: number | null;
    onAsk: (draft: Draft) => void;
    onCloseDraft: () => void;
    onClearFilter: () => void;
    onToggle: (question: Question) => void;
    onFocus: (question: Question) => void;
};

const groups: { status: QuestionStatus; title: string }[] = [
    { status: 'open', title: 'Open' },
    { status: 'answered', title: 'Answered' },
    { status: 'resolved', title: 'Resolved' },
];

export default function QuestionsPanel({
    slug,
    version,
    questions,
    draft,
    anchorFilter,
    expanded,
    onAsk,
    onCloseDraft,
    onClearFilter,
    onToggle,
    onFocus,
}: Props) {
    const shown = anchorFilter
        ? questions.filter((question) => question.located && question.anchor === anchorFilter)
        : questions;
    const filteredItem = anchorFilter ? shown[0] : undefined;
    const [showResolved, setShowResolved] = useState(false);
    const expandedIsResolved = shown.some((question) => question.id === expanded && question.status === 'resolved');

    if (expandedIsResolved && !showResolved) {
        setShowResolved(true);
    }

    return (
        <div className="grid grid-cols-1 gap-5 p-3.5">
            {draft && (
                <NewQuestionForm key={draft.anchor} slug={slug} version={version} draft={draft} onDone={onCloseDraft} />
            )}

            {anchorFilter && (
                <div className="grid grid-cols-1 gap-2 rounded-2xl border border-dashed border-line-2 p-3">
                    <p className="text-xs text-ink-3">Questions on this item</p>
                    {filteredItem && (
                        <span className="anchor-tag justify-self-start">
                            <TargetIcon width={12} height={12} className="shrink-0" />
                            <span className="truncate">{filteredItem.label}</span>
                        </span>
                    )}
                    <div className="flex gap-1">
                        {filteredItem && !draft && (
                            <button
                                type="button"
                                className="btn px-2.5"
                                onClick={() =>
                                    onAsk({
                                        anchor: filteredItem.anchor,
                                        label: filteredItem.label,
                                        frame_id: filteredItem.frame_id,
                                    })
                                }
                            >
                                Ask again here
                            </button>
                        )}
                        <button type="button" className="btn ml-auto px-2.5" onClick={onClearFilter}>
                            Show all
                        </button>
                    </div>
                </div>
            )}

            {questions.length === 0 && !draft && (
                <div className="px-1 py-6 text-center">
                    <p className="font-semibold">No questions on this canvas.</p>
                    <p className="mt-2 font-hand text-2xl leading-tight text-ink-2 touch-only:hidden">
                        hover over an item and click “ask”
                    </p>
                    <p className="mt-2 hidden font-hand text-2xl leading-tight text-ink-2 touch-only:block">
                        press and hold an item, then tap “ask”
                    </p>
                    <p className="mt-3 text-xs text-ink-3 touch-only:hidden">
                        Or hold <Kbd>Alt</Kbd> and click the item.
                    </p>
                </div>
            )}

            {questions.length > 0 && !draft && !anchorFilter && (
                <p className="text-xs text-ink-3">
                    <span className="touch-only:hidden">
                        To ask, hover over a canvas item and click “ask”, or use <Kbd>Alt</Kbd>
                        +click.
                    </span>
                    <span className="hidden touch-only:inline">To ask, press and hold an item on the canvas.</span>
                </p>
            )}

            {groups.map(({ status, title }) => {
                const inGroup = shown.filter((question) => question.status === status);

                if (inGroup.length === 0) {
                    return null;
                }

                const list = (
                    <ul className="mt-2.5 grid gap-2">
                        {inGroup.map((question) => (
                            <li key={question.id}>
                                <QuestionCard
                                    slug={slug}
                                    question={question}
                                    expanded={expanded === question.id}
                                    onToggle={() => onToggle(question)}
                                    onFocus={() => onFocus(question)}
                                />
                            </li>
                        ))}
                    </ul>
                );

                if (status === 'resolved' && !anchorFilter) {
                    return (
                        <section key={status} aria-label={title}>
                            <h3>
                                <button
                                    type="button"
                                    className="kicker flex items-center gap-2 rounded-lg py-0.5"
                                    aria-expanded={showResolved}
                                    onClick={() => setShowResolved((current) => !current)}
                                >
                                    <span
                                        aria-hidden="true"
                                        className={`inline-block transition-transform ${showResolved ? 'rotate-90' : ''}`}
                                    >
                                        ›
                                    </span>
                                    {title} <span className="text-ink-2">{inGroup.length}</span>
                                </button>
                            </h3>
                            {showResolved && list}
                        </section>
                    );
                }

                return (
                    <section key={status} aria-label={title}>
                        <h3 className="kicker flex items-center gap-2">
                            {title} <span className="text-ink-2">{inGroup.length}</span>
                        </h3>
                        {list}
                    </section>
                );
            })}
        </div>
    );
}

function Kbd({ children }: { children: string }) {
    return (
        <kbd className="rounded-md border border-b-2 border-line-2 bg-raised px-1.5 font-mono text-[10px] font-semibold text-ink-2">
            {children}
        </kbd>
    );
}
