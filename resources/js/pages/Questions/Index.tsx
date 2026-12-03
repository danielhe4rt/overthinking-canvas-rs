import { Link, usePoll, useRemember } from '@inertiajs/react';

import { bandFor } from '@/components/bands';
import AccountMenu from '@/components/AccountMenu';
import Brand from '@/components/Brand';
import { formatDay, plural, searchable } from '@/components/format';
import { TargetIcon } from '@/components/icons';
import SearchField from '@/components/SearchField';
import SectionNav from '@/components/SectionNav';
import TeamSwitcher from '@/components/TeamSwitcher';
import StatusPill from '@/components/StatusPill';
import TimeAgo from '@/components/TimeAgo';
import PaperLayout from '@/layouts/PaperLayout';
import type { QuestionIndexProps, QuestionStatus, QuestionWithCanvas } from '@/types/canvas';
import { useTeamPath } from '@/lib/team';

type StatusFilter = QuestionStatus | 'all';

const statusFilters: { value: StatusFilter; label: string; empty: string }[] = [
    { value: 'open', label: 'Open', empty: 'No open questions.' },
    { value: 'answered', label: 'Answered', empty: 'No answered questions wait for you.' },
    { value: 'resolved', label: 'Resolved', empty: 'No resolved questions yet.' },
    { value: 'all', label: 'All', empty: 'No questions yet.' },
];

type CanvasGroup = QuestionWithCanvas['canvas'] & { questions: QuestionWithCanvas[] };

function groupByCanvas(questions: QuestionWithCanvas[]): CanvasGroup[] {
    const groups = new Map<string, CanvasGroup>();

    for (const question of questions) {
        const group = groups.get(question.canvas.slug) ?? { ...question.canvas, questions: [] };

        group.questions.push(question);
        groups.set(question.canvas.slug, group);
    }

    return [...groups.values()];
}

function questionText(question: QuestionWithCanvas) {
    return searchable(
        question.label,
        question.body,
        question.canvas.title,
        question.frame_id,
        ...question.replies.map((reply) => reply.body),
    );
}

export default function Index({ questions }: QuestionIndexProps) {
    usePoll(10000, { only: ['questions'] });

    const [status, setStatus] = useRemember<StatusFilter>('open', 'questions.status');
    const [query, setQuery] = useRemember('', 'questions.query');

    const terms = searchable(query).split(/\s+/).filter(Boolean);
    const countFor = (value: StatusFilter) =>
        value === 'all' ? questions.length : questions.filter((question) => question.status === value).length;
    const visible = questions.filter((question) => {
        const inStatus = status === 'all' || question.status === status;

        return inStatus && terms.every((term) => questionText(question).includes(term));
    });
    const groups = groupByCanvas(visible);
    const current = statusFilters.find((filter) => filter.value === status) ?? statusFilters[0];

    const bar = (
        <>
            <div className="pill h-11">
                <Brand />
            </div>
            <TeamSwitcher />
            {questions.length > 0 && (
                <SearchField
                    value={query}
                    onChange={setQuery}
                    label="Search questions"
                    placeholder="Search questions and replies"
                />
            )}
            <span className="flex-1" />
            <SectionNav current="questions" openQuestions={countFor('open')} />
            <AccountMenu />
        </>
    );

    return (
        <PaperLayout bar={bar}>
            <div className="mx-auto max-w-[880px]">
                <div className="flex flex-wrap items-end justify-between gap-4">
                    <h1 className="text-4xl font-extrabold tracking-tight">Questions</h1>
                    <div
                        role="group"
                        aria-label="Filter by status"
                        className="pill scroll-thin max-w-full overflow-x-auto"
                    >
                        {statusFilters.map((filter) => (
                            <button
                                key={filter.value}
                                type="button"
                                className="btn shrink-0"
                                aria-pressed={status === filter.value}
                                onClick={() => setStatus(filter.value)}
                            >
                                {filter.label}
                                <span className="font-mono text-[11px] opacity-60">{countFor(filter.value)}</span>
                            </button>
                        ))}
                    </div>
                </div>

                {groups.length === 0 ? (
                    <EmptyState
                        title={terms.length > 0 ? 'Nothing matches this search.' : current.empty}
                        showAll={status !== 'all' && questions.length > 0}
                        onShowAll={() => {
                            setStatus('all');
                            setQuery('');
                        }}
                        firstTime={questions.length === 0}
                    />
                ) : (
                    <div className="mt-8 grid gap-6">
                        {groups.map((group) => (
                            <CanvasQuestions key={group.slug} group={group} />
                        ))}
                    </div>
                )}
            </div>
        </PaperLayout>
    );
}

function CanvasQuestions({ group }: { group: CanvasGroup }) {
    const teamPath = useTeamPath();
    const day = group.slug.slice(0, 10);

    return (
        <section
            aria-label={group.title}
            className="overflow-hidden rounded-frame border border-line-2 bg-card shadow-frame"
        >
            <span aria-hidden="true" className="block h-2" style={{ background: bandFor(group.people, group.slug) }} />
            <header className="flex flex-wrap items-baseline gap-x-3.5 gap-y-1 border-b border-line px-5 py-4">
                <h2 className="text-xl leading-tight font-bold tracking-tight">
                    <Link href={teamPath(`/c/${group.slug}`)} className="hover:underline hover:underline-offset-4">
                        {group.title}
                    </Link>
                </h2>
                {/^\d{4}-\d{2}-\d{2}$/.test(day) && (
                    <span className="font-mono text-xs text-ink-3">{formatDay(day)}</span>
                )}
                <span className="ml-auto font-mono text-xs text-ink-3">
                    {plural(group.questions.length, 'question', 'questions')}
                </span>
            </header>
            <ul className="grid grid-cols-1 gap-2 p-3">
                {group.questions.map((question) => (
                    <li key={question.id}>
                        <QuestionRow question={question} />
                    </li>
                ))}
            </ul>
        </section>
    );
}

function QuestionRow({ question }: { question: QuestionWithCanvas }) {
    const teamPath = useTeamPath();
    const lastReply = question.replies.at(-1);

    return (
        <Link
            href={teamPath(`/c/${question.canvas.slug}?v=${question.version_number}&q=${question.id}`)}
            className="grid grid-cols-1 gap-2 rounded-2xl border border-line-2 bg-raised p-4 transition-[border-color,scale] duration-150 ease-out hover:border-ink-3 motion-safe:active:scale-[0.99]"
        >
            <span className="flex items-center gap-2">
                <StatusPill status={question.status} />
                <span className="anchor-tag min-w-0">
                    <TargetIcon width={12} height={12} className="shrink-0" />
                    <span className="truncate">{question.label}</span>
                </span>
                <span className="ml-auto shrink-0 font-mono text-[11px] text-ink-3">v{question.version_number}</span>
            </span>
            <span className="line-clamp-2 text-[15px]">{question.body}</span>
            <span className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-ink-3">
                <TimeAgo value={question.created_at} />
                {question.replies.length > 0 && <span>{plural(question.replies.length, 'reply', 'replies')}</span>}
                {lastReply?.author === 'agent' && question.status === 'answered' && (
                    <span className="font-semibold text-mint-ink">the agent replied</span>
                )}
            </span>
        </Link>
    );
}

function EmptyState({
    title,
    showAll,
    onShowAll,
    firstTime,
}: {
    title: string;
    showAll: boolean;
    onShowAll: () => void;
    firstTime: boolean;
}) {
    return (
        <div className="mt-16 text-center">
            <p className="text-xl font-bold tracking-tight">{title}</p>
            {firstTime && (
                <p className="mx-auto mt-3 max-w-sm font-hand text-2xl leading-tight text-ink-2">
                    open a canvas, point at an item, and click “ask”
                </p>
            )}
            {showAll && (
                <button type="button" className="btn btn-solid mt-4" onClick={onShowAll}>
                    Show all
                </button>
            )}
        </div>
    );
}
