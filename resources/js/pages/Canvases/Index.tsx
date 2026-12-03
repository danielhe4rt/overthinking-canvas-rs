import { Link, usePoll, useRemember } from '@inertiajs/react';
import { useMemo } from 'react';

import { bandFor } from '@/components/bands';
import AccountMenu from '@/components/AccountMenu';
import Brand from '@/components/Brand';
import CanvasThumb from '@/components/CanvasThumb';
import { formatDay, plural, searchable } from '@/components/format';
import PersonDots from '@/components/PersonDots';
import SearchField from '@/components/SearchField';
import SectionNav from '@/components/SectionNav';
import TeamSwitcher from '@/components/TeamSwitcher';
import PaperLayout from '@/layouts/PaperLayout';
import type { CanvasIndexProps, CanvasSummary, Person } from '@/types/canvas';
import { useTeamPath } from '@/lib/team';
import { tint } from '@/lib/tint';

type Facet = 'kind' | 'project' | 'tag' | 'person';

type Filters = Record<Facet, string | null>;

const noFilters: Filters = { kind: null, project: null, tag: null, person: null };

const facetLabel: Record<Facet, string> = { kind: 'type', project: 'project', tag: 'tag', person: 'person' };

function collectFacets(canvases: CanvasSummary[]) {
    const kinds = new Set<string>();
    const projects = new Set<string>();
    const tags = new Set<string>();
    const people = new Map<string, Person>();

    for (const canvas of canvases) {
        if (canvas.kind) kinds.add(canvas.kind);
        if (canvas.project) projects.add(canvas.project);
        canvas.tags.forEach((tag) => tags.add(tag));
        canvas.people.forEach((person) => people.set(person.id, person));
    }

    const sorted = (values: Set<string>) => [...values].sort((a, b) => a.localeCompare(b, 'en-US'));

    return {
        kind: sorted(kinds).map((value) => ({ value, label: value })),
        project: sorted(projects).map((value) => ({ value, label: value })),
        tag: sorted(tags).map((value) => ({ value, label: `#${value}` })),
        person: [...people.values()]
            .sort((a, b) => a.name.localeCompare(b.name, 'en-US'))
            .map((person) => ({ value: person.id, label: person.name, color: person.color })),
    };
}

function matches(canvas: CanvasSummary, terms: string[], filters: Filters) {
    const passesFilters =
        (!filters.kind || canvas.kind === filters.kind) &&
        (!filters.project || canvas.project === filters.project) &&
        (!filters.tag || canvas.tags.includes(filters.tag)) &&
        (!filters.person || canvas.people.some((person) => person.id === filters.person));

    if (!passesFilters) {
        return false;
    }

    const haystack = searchable(
        canvas.title,
        canvas.summary,
        canvas.kind,
        canvas.project,
        ...canvas.tags,
        ...canvas.people.map((person) => person.name),
    );

    return terms.every((term) => haystack.includes(term));
}

export default function Index({ canvases }: CanvasIndexProps) {
    usePoll(10000, { only: ['canvases'] });

    const [query, setQuery] = useRemember('', 'canvases.query');
    const [filters, setFilters] = useRemember<Filters>(noFilters, 'canvases.filters');

    const facets = useMemo(() => collectFacets(canvases), [canvases]);
    const terms = searchable(query).split(/\s+/).filter(Boolean);
    const visible = canvases.filter((canvas) => matches(canvas, terms, filters));
    const openQuestions = canvases.reduce((sum, canvas) => sum + canvas.open_questions, 0);
    const isNarrowed = terms.length > 0 || Object.values(filters).some(Boolean);

    function toggle(facet: Facet, value: string) {
        setFilters((current) => ({ ...current, [facet]: current[facet] === value ? null : value }));
    }

    function clearAll() {
        setQuery('');
        setFilters(noFilters);
    }

    const bar = (
        <>
            <div className="pill h-11">
                <Brand note={plural(canvases.length, 'canvas', 'canvases')} />
            </div>
            <TeamSwitcher />
            {canvases.length > 0 && (
                <SearchField
                    value={query}
                    onChange={setQuery}
                    label="Search canvases"
                    placeholder="Search by title, summary, tag, project, or person"
                />
            )}
            <span className="flex-1" />
            <SectionNav current="canvases" openQuestions={openQuestions} />
            <AccountMenu />
        </>
    );

    return (
        <PaperLayout bar={bar}>
            <h1 className="sr-only">Canvases</h1>

            {canvases.length === 0 ? (
                <EmptyState />
            ) : (
                <>
                    <FacetBar facets={facets} filters={filters} onToggle={toggle} />

                    {isNarrowed && (
                        <p className="mt-4 flex items-center gap-3 font-mono text-xs text-ink-3" aria-live="polite">
                            {visible.length} of {plural(canvases.length, 'canvas', 'canvases')}
                            <button type="button" className="btn px-2 py-1 font-sans text-xs" onClick={clearAll}>
                                Clear
                            </button>
                        </p>
                    )}

                    {visible.length === 0 ? (
                        <div className="mt-16 text-center">
                            <p className="text-xl font-bold tracking-tight">Nothing matches this search.</p>
                            <button type="button" className="btn btn-solid mt-4" onClick={clearAll}>
                                Clear search and filters
                            </button>
                        </div>
                    ) : (
                        <ul className="mt-6 grid grid-cols-[repeat(auto-fill,minmax(min(100%,320px),1fr))] gap-6">
                            {visible.map((canvas) => (
                                <li key={canvas.slug} className="flex">
                                    <CanvasCard canvas={canvas} />
                                </li>
                            ))}
                        </ul>
                    )}
                </>
            )}
        </PaperLayout>
    );
}

type FacetOption = { value: string; label: string; color?: string };

function FacetBar({
    facets,
    filters,
    onToggle,
}: {
    facets: Record<Facet, FacetOption[]>;
    filters: Filters;
    onToggle: (facet: Facet, value: string) => void;
}) {
    const used = (Object.keys(facets) as Facet[]).filter((facet) => facets[facet].length > 0);

    if (used.length === 0) {
        return null;
    }

    return (
        <div className="scroll-thin flex gap-2.5 max-sm:-mx-3.5 max-sm:overflow-x-auto max-sm:mask-r-from-[calc(100%-40px)] max-sm:px-3.5 max-sm:pb-3 sm:flex-wrap">
            {used.map((facet) => (
                <div
                    key={facet}
                    role="group"
                    aria-label={`Filter by ${facetLabel[facet]}`}
                    className="pill scroll-thin shrink-0 gap-1 sm:max-w-full sm:overflow-x-auto"
                >
                    <span className="shrink-0 px-2 font-mono text-[11px] font-semibold text-ink-3">
                        {facetLabel[facet]}
                    </span>
                    {facets[facet].map((option) => (
                        <button
                            key={option.value}
                            type="button"
                            className="fchip shrink-0"
                            aria-pressed={filters[facet] === option.value}
                            onClick={() => onToggle(facet, option.value)}
                            style={option.color ? { color: tint(option.color) } : undefined}
                        >
                            {option.color && <span className="size-2 rounded-full bg-current" aria-hidden="true" />}
                            <span className={option.color ? 'text-ink' : undefined}>{option.label}</span>
                        </button>
                    ))}
                </div>
            ))}
        </div>
    );
}

function CanvasCard({ canvas }: { canvas: CanvasSummary }) {
    const teamPath = useTeamPath();
    const counts = [
        plural(canvas.frame_count, 'frame', 'frames'),
        plural(canvas.action_count, 'action', 'actions'),
        `v${canvas.current_version}`,
    ].join(' · ');

    return (
        <Link
            href={teamPath(`/c/${canvas.slug}`)}
            className="flex w-full flex-col overflow-hidden rounded-frame border border-line-2 bg-card shadow-frame transition-[box-shadow,scale] duration-150 ease-out hover:shadow-lift motion-safe:active:scale-[0.99]"
        >
            <span className="h-2 shrink-0" style={{ background: bandFor(canvas.people, canvas.slug) }} />
            <span className="block border-b border-line">
                <CanvasThumb canvas={canvas} />
            </span>
            <span className="flex flex-1 flex-col gap-3 p-5">
                <span className="flex items-baseline justify-between gap-3">
                    <span className="text-lg leading-tight font-bold tracking-tight text-pretty">{canvas.title}</span>
                    <span className="shrink-0 font-mono text-xs text-ink-3">{formatDay(canvas.date)}</span>
                </span>

                {(canvas.kind || canvas.project) && (
                    <span className="flex flex-wrap gap-1.5">
                        {canvas.kind && <span className="chip">{canvas.kind}</span>}
                        {canvas.project && <span className="chip border-dashed">{canvas.project}</span>}
                    </span>
                )}

                {canvas.summary && <span className="line-clamp-2 text-sm text-ink-2">{canvas.summary}</span>}

                {canvas.tags.length > 0 && (
                    <span className="flex flex-wrap gap-x-2 gap-y-1 font-mono text-[11px] text-ink-3">
                        {canvas.tags.map((tag) => (
                            <span key={tag}>#{tag}</span>
                        ))}
                    </span>
                )}

                <span className="mt-auto flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-line pt-3">
                    <PersonDots people={canvas.people} />
                    <span className="font-mono text-[11px] text-ink-3">{counts}</span>
                    {canvas.open_questions > 0 && (
                        <span className="st st-open ml-auto">
                            {plural(canvas.open_questions, 'open question', 'open questions')}
                        </span>
                    )}
                </span>
            </span>
        </Link>
    );
}

function EmptyState() {
    const teamPath = useTeamPath();

    return (
        <section className="mx-auto mt-[12vh] max-w-lg text-center">
            <h2 className="text-3xl font-extrabold tracking-tight">No canvases yet.</h2>
            <p className="mt-3 text-ink-2">Ask the agent in Claude Code:</p>
            <p className="mt-3 -rotate-1 font-hand text-4xl leading-tight font-bold">“make a canvas about …”</p>
            <p className="mt-6 text-sm text-ink-3">When the agent publishes it, the canvas shows up here on its own.</p>
            <Link href={teamPath('/settings/agent')} className="btn btn-solid mt-6">
                Connect an agent to this team
            </Link>
        </section>
    );
}
