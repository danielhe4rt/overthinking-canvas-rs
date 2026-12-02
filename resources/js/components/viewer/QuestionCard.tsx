import { Form, Link } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { plural } from '@/components/format';
import { TargetIcon } from '@/components/icons';
import StatusPill from '@/components/StatusPill';
import TimeAgo from '@/components/TimeAgo';
import { submitOnModEnter } from '@/components/viewer/NewQuestionForm';
import type { Question, Reply } from '@/types/canvas';
import { useTeamPath } from '@/lib/team';

type Props = {
    slug: string;
    question: Question;
    expanded: boolean;
    onToggle: () => void;
    onFocus: () => void;
};

export default function QuestionCard({ slug, question, expanded, onToggle, onFocus }: Props) {
    const teamPath = useTeamPath();

    const { id, label, body, status, located, replies, version_number: askedIn } = question;
    const threadId = `question-${id}-thread`;
    const card = useRef<HTMLElement>(null);

    useEffect(() => {
        if (expanded) {
            card.current?.scrollIntoView({ block: 'nearest' });
        }
    }, [expanded]);

    return (
        <article
            ref={card}
            className={`rounded-2xl border bg-white transition-shadow ${
                expanded ? 'border-ink-3 shadow-pill' : 'border-line-2'
            }`}
        >
            <button
                type="button"
                onClick={onToggle}
                aria-expanded={expanded}
                aria-controls={threadId}
                className="grid grid-cols-1 w-full gap-2 rounded-2xl p-3.5 text-left hover:bg-[#1d1b1705]"
            >
                <span className="flex items-center gap-2">
                    <span className={`anchor-tag min-w-0 ${located ? '' : 'border-dashed bg-transparent'}`}>
                        <TargetIcon width={12} height={12} className="shrink-0" />
                        <span className="truncate">{label}</span>
                    </span>
                    <StatusPill status={status} />
                    <span className="ml-auto shrink-0 font-mono text-[11px] text-ink-3" title="Question version">
                        v{askedIn}
                    </span>
                </span>
                <span className={`text-sm whitespace-pre-wrap ${expanded ? '' : 'line-clamp-3'}`}>{body}</span>
                <span className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-ink-3">
                    <TimeAgo value={question.created_at} />
                    {replies.length > 0 && <span>{plural(replies.length, 'reply', 'replies')}</span>}
                    {!located && <span className="text-yellow-ink">not in this version</span>}
                </span>
            </button>

            {expanded && (
                <div id={threadId} className="grid grid-cols-1 gap-3 border-t border-line p-3.5">
                    {!located && (
                        <p className="rounded-xl bg-yellow-bg px-3 py-2.5 text-sm text-yellow-ink">
                            This item does not exist in this version.{' '}
                            <Link
                                href={teamPath(`/c/${slug}?v=${askedIn}&q=${id}`)}
                                className="font-semibold underline underline-offset-2"
                            >
                                Open v{askedIn}
                            </Link>
                        </p>
                    )}

                    {replies.length > 0 && (
                        <ol className="grid grid-cols-1 gap-2" aria-label="Replies">
                            {replies.map((reply) => (
                                <li key={reply.id}>
                                    <ReplyBubble reply={reply} />
                                </li>
                            ))}
                        </ol>
                    )}

                    {status !== 'resolved' && <ReplyForm slug={slug} questionId={id} />}

                    <div className="flex items-center gap-2">
                        {located && (
                            <button type="button" className="btn px-2.5" onClick={onFocus}>
                                <TargetIcon width={14} height={14} />
                                Show on canvas
                            </button>
                        )}
                        {status === 'resolved' ? (
                            <Link
                                href={teamPath(`/c/${slug}/questions/${id}/resolution`)}
                                method="delete"
                                as="button"
                                preserveScroll
                                className="btn ml-auto px-2.5"
                            >
                                Reopen
                            </Link>
                        ) : (
                            <Link
                                href={teamPath(`/c/${slug}/questions/${id}/resolution`)}
                                method="post"
                                as="button"
                                preserveScroll
                                className="btn ml-auto px-2.5 text-mint-ink"
                            >
                                Resolve
                            </Link>
                        )}
                    </div>
                </div>
            )}
        </article>
    );
}

function ReplyBubble({ reply }: { reply: Reply }) {
    const fromAgent = reply.author === 'agent';

    return (
        <div
            className={
                fromAgent
                    ? 'rounded-xl border-l-4 border-mint bg-mint-bg/60 py-2.5 pr-3 pl-3'
                    : 'ml-6 rounded-xl border border-line-2 bg-paper px-3 py-2.5'
            }
        >
            <p className="flex items-center gap-2 text-xs text-ink-3">
                <span className={`font-mono text-[11px] font-semibold ${fromAgent ? 'text-mint-ink' : 'text-ink-2'}`}>
                    {fromAgent ? 'agent' : 'me'}
                </span>
                <TimeAgo value={reply.created_at} />
                {reply.version_number !== null && <span className="font-mono">in v{reply.version_number}</span>}
            </p>
            <p className="mt-1 text-sm whitespace-pre-wrap select-text">{reply.body}</p>
        </div>
    );
}

function ReplyForm({ slug, questionId }: { slug: string; questionId: number }) {
    const teamPath = useTeamPath();
    const fieldId = `reply-${questionId}`;

    return (
        <Form
            action={teamPath(`/c/${slug}/questions/${questionId}/replies`)}
            method="post"
            options={{ preserveScroll: true }}
            resetOnSuccess
            className="grid grid-cols-1 gap-2"
        >
            {({ errors, processing }) => (
                <>
                    <label htmlFor={fieldId} className="sr-only">
                        Your reply
                    </label>
                    <textarea
                        id={fieldId}
                        name="body"
                        rows={2}
                        required
                        maxLength={4000}
                        onKeyDown={submitOnModEnter}
                        aria-invalid={errors.body ? true : undefined}
                        aria-describedby={errors.body ? `${fieldId}-error` : undefined}
                        placeholder="Reply"
                        className="field"
                    />
                    {errors.body && (
                        <p id={`${fieldId}-error`} className="text-xs text-red">
                            {errors.body}
                        </p>
                    )}
                    <button type="submit" className="btn btn-solid justify-self-end" disabled={processing}>
                        {processing ? 'Sending…' : 'Reply'}
                    </button>
                </>
            )}
        </Form>
    );
}
