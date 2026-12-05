import { type KeyboardEvent, type PointerEvent, useEffect, useMemo, useRef, useState } from 'react';

import { plural } from '@/components/format';
import { useSpecs } from '@/components/specs/context';
import {
    dayKey,
    type EventGroup,
    filterTimeline,
    scenarioTotals,
    sortTimeline,
    type TimelineEntry,
    timelineDays,
    verdictsAsOf,
} from '@/lib/specs';
import type { Spec, Timeline as TimelineData } from '@/types/specs';

const groups: { id: EventGroup; label: string }[] = [
    { id: 'created', label: 'Specs' },
    { id: 'changed', label: 'Changes' },
    { id: 'checked', label: 'Checks' },
    { id: 'decisions', label: 'Decisions' },
];

const lanes = { changed: 'Changes', checked: 'Checks', decisions: 'Decisions' } as const;

const chart = {
    height: 300,
    top: 12,
    bottom: 200,
    left: 46,
    right: 16,
    lane: { changed: 228, checked: 252, decisions: 276 },
};

const dayLabel = (key: string) =>
    new Date(`${key}T12:00:00`).toLocaleDateString('en-GB', { weekday: 'short', day: '2-digit', month: 'short' });

/** A history line has minutes, a folder has seconds, a bare day has no time. */
function clock(entry: TimelineEntry) {
    if (entry.dayOnly) return 'that day';

    const hasSeconds = entry.at.length !== 16;

    return entry.time.toLocaleTimeString('en-GB', {
        hour: '2-digit',
        minute: '2-digit',
        ...(hasSeconds ? { second: '2-digit' } : {}),
    });
}

const folderName = (spec: Spec) => spec.folder.replace(/\/$/, '').split('/').pop() ?? spec.folder;

function verdictLabel(entry: TimelineEntry) {
    if (entry.kind === 'cleared') return 'Cleared';
    if (entry.kind === 'answered') return 'Answered';
    if (entry.verdict === 'out') return `Out, ${entry.reason ?? 'backlog'}`;

    return entry.verdict === 'in' ? 'In' : 'Doubt';
}

function describe(entry: TimelineEntry, total: number, specs: Record<string, Spec>) {
    const when = `${dayLabel(dayKey(entry.time))} ${clock(entry)}`;
    const title = entry.spec ? (specs[entry.spec]?.title ?? entry.spec) : '';

    if (entry.kind === 'created') return `${when}: ${entry.spec} ${title} added, ${total} scenarios`;
    if (entry.kind === 'changed') return `${when}: ${entry.spec} changed. ${entry.text ?? ''}`;
    if (entry.kind === 'checked') return `${when}: check at ${entry.check?.commit}`;

    return `${when}: ${entry.anchor} ${verdictLabel(entry)}`;
}

type Layout = { columns: { day: string; x: number; width: number; count: number }[]; xs: number[] };

/** One column per day; a day without entries is narrower. Entries of a day spread in order. */
function layout(entries: TimelineEntry[], days: string[], width: number): Layout {
    const byDay = new Map(days.map((day) => [day, [] as number[]]));

    entries.forEach((entry, index) => byDay.get(dayKey(entry.time))?.push(index));

    const weight = (day: string) => (byDay.get(day)?.length ? 1 : 0.45);
    const unit =
        (width - chart.left - chart.right) /
        Math.max(
            days.reduce((sum, day) => sum + weight(day), 0),
            1,
        );
    const xs: number[] = Array.from({ length: entries.length }, () => chart.left);
    const columns: Layout['columns'] = [];
    let x = chart.left;

    for (const day of days) {
        const list = byDay.get(day) ?? [];
        const columnWidth = unit * weight(day);

        list.forEach((index, order) => {
            xs[index] = x + columnWidth * 0.04 + columnWidth * 0.92 * ((order + 0.5) / list.length);
        });
        columns.push({ day, x, width: columnWidth, count: list.length });
        x += columnWidth;
    }

    return { columns, xs };
}

export default function Timeline({ timeline }: { timeline: TimelineData | undefined }) {
    const { specs, openSpec } = useSpecs();
    const byId = useMemo(() => Object.fromEntries(specs.map((spec) => [spec.id, spec])), [specs]);
    const moduleOf = useMemo(() => Object.fromEntries(specs.map((spec) => [spec.id, spec.module])), [specs]);
    const scenariosOf = useMemo(
        () => Object.fromEntries(specs.map((spec) => [spec.id, spec.scenarios.length])),
        [specs],
    );
    const moduleNames = useMemo(() => [...new Set(specs.map((spec) => spec.module))].sort(), [specs]);

    const [module, setModule] = useState<string | null>(null);
    const [shown, setShown] = useState<Set<EventGroup>>(() => new Set(groups.map((group) => group.id)));
    const [asOf, setAsOf] = useState<number | null>(null);
    const [hover, setHover] = useState<number | null>(null);
    const [focusSpec, setFocusSpec] = useState<string | null>(null);
    const [width, setWidth] = useState(960);
    const plot = useRef<HTMLDivElement>(null);
    const dragging = useRef(false);

    const all = useMemo(() => sortTimeline(timeline?.events ?? []), [timeline]);
    const entries = useMemo(() => filterTimeline(all, module, shown, moduleOf), [all, module, shown, moduleOf]);
    const days = useMemo(() => timelineDays(entries), [entries]);
    const totals = useMemo(() => scenarioTotals(entries, scenariosOf), [entries, scenariosOf]);
    const index = entries.length === 0 ? -1 : Math.min(asOf ?? entries.length - 1, entries.length - 1);
    const { columns, xs } = useMemo(() => layout(entries, days, width), [entries, days, width]);

    useEffect(() => {
        const node = plot.current;

        if (!node) return;

        const observer = new ResizeObserver(([entry]) => setWidth(Math.max(entry.contentRect.width, 320)));

        observer.observe(node);

        return () => observer.disconnect();
    }, [timeline]);

    const filters = (
        <div className="sp-tl-filters">
            <span className="sp-hint">Module</span>
            {[null, ...moduleNames].map((name) => (
                <button
                    key={name ?? 'all'}
                    type="button"
                    className="sp-chip"
                    aria-pressed={module === name}
                    onClick={() => {
                        setModule(name);
                        setAsOf(null);
                    }}
                >
                    {name ?? 'All'}
                </button>
            ))}
            <span className="sp-tl-sep" aria-hidden="true" />
            <span className="sp-hint">Events</span>
            {groups.map((group) => (
                <button
                    key={group.id}
                    type="button"
                    className="sp-chip"
                    aria-pressed={shown.has(group.id)}
                    onClick={() => {
                        const next = new Set(shown);

                        if (next.has(group.id) && next.size > 1) next.delete(group.id);
                        else next.add(group.id);
                        setShown(next);
                        setAsOf(null);
                    }}
                >
                    {group.label}
                </button>
            ))}
        </div>
    );

    if (!timeline) {
        return <div className="sp-skeleton" aria-label="Loading the timeline" />;
    }

    if (entries.length === 0 || index < 0) {
        return (
            <div className="sp-tl">
                {filters}
                <p className="sp-placeholder">Nothing on the timeline for this filter.</p>
            </div>
        );
    }

    const current = entries[index];
    const done = entries.slice(0, index + 1);
    const created = done.filter((entry) => entry.kind === 'created');
    const lastCheck = done.filter((entry) => entry.kind === 'checked').at(-1)?.check ?? null;
    const verdicts = Object.values(verdictsAsOf(done, index));
    const decisionCount = done.filter((entry) => entry.kind === 'decided' || entry.kind === 'cleared').length;
    const max = (() => {
        const total = totals.at(-1) ?? 0;
        const tick = [5, 10, 20, 25, 50, 100, 200, 500].find((step) => total / step <= 4) ?? 1000;

        return { tick, top: Math.max(tick, Math.ceil(total / tick) * tick) };
    })();
    const y = (value: number) => chart.bottom - (value / max.top) * (chart.bottom - chart.top);
    const focus = byId[focusSpec ?? ''] ?? byId[entries.filter((entry) => entry.kind === 'changed').at(-1)?.spec ?? ''];

    function nearest(clientX: number) {
        const left = plot.current?.getBoundingClientRect().left ?? 0;
        const x = clientX - left;

        return xs.reduce((best, candidate, at) => (Math.abs(candidate - x) < Math.abs(xs[best] - x) ? at : best), 0);
    }

    function onPointerMove(event: PointerEvent<HTMLDivElement>) {
        const at = nearest(event.clientX);

        setHover(at);
        if (dragging.current) setAsOf(at);
    }

    function onPointerDown(event: PointerEvent<HTMLDivElement>) {
        dragging.current = true;
        event.currentTarget.setPointerCapture(event.pointerId);
        setAsOf(nearest(event.clientX));
    }

    function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
        const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, Home: -Infinity, End: Infinity };

        if (!(event.key in steps)) return;

        event.preventDefault();
        document.documentElement.dataset.input = 'keyboard';

        const next = Math.max(0, Math.min(entries.length - 1, index + steps[event.key]));

        setHover(null);
        setAsOf(next);
        document.querySelector(`[data-tl-row="${next}"]`)?.scrollIntoView({ block: 'nearest' });
    }

    const step = (points: [number, number][], end: number | null) =>
        points.reduce(
            (path, [px, py], at) => path + (at === 0 ? `M${chart.left} ${y(0)} H${px} V${py}` : ` H${px} V${py}`),
            '',
        ) + (end === null ? '' : ` H${end}`);
    const points = entries.map((_, at) => [xs[at], y(totals[at])] as [number, number]);
    const isLatest = index === entries.length - 1;
    const pastEnd = isLatest ? width - chart.right : null;
    const past = points.slice(0, index + 1);
    const future = points.slice(index);
    const hovered = hover === null ? null : entries[hover];

    const finalCreated = entries.filter((entry) => entry.kind === 'created');
    const moduleTotals = moduleNames
        .filter((name) => module === null || name === module)
        .map((name) => {
            const count = (list: TimelineEntry[]) =>
                list
                    .filter((entry) => moduleOf[entry.spec ?? ''] === name)
                    .reduce((sum, entry) => sum + (scenariosOf[entry.spec ?? ''] ?? 0), 0);

            return {
                name,
                specs: created.filter((entry) => moduleOf[entry.spec ?? ''] === name).length,
                scenarios: count(created),
                final: count(finalCreated),
            };
        });
    const widest = Math.max(...moduleTotals.map((row) => row.final), 1);
    const recent = created.slice(-9);

    return (
        <div className="sp-tl">
            {filters}

            <div className="sp-tl-heads">
                <div className="sp-card sp-tl-tile">
                    <b>{totals[index]}</b>
                    <small>
                        scenarios in <strong>{created.length}</strong> specs
                    </small>
                </div>
                <div className="sp-card sp-tl-tile">
                    <b>{new Set(created.map((entry) => dayKey(entry.time))).size}</b>
                    <small>days with new specs</small>
                </div>
                <div className="sp-card sp-tl-tile">
                    <b>
                        {lastCheck
                            ? `${Math.round((lastCheck.implemented / Math.max(lastCheck.implemented + lastCheck.partial + lastCheck.missing, 1)) * 100)}%`
                            : 'No check'}
                    </b>
                    <small>
                        {lastCheck ? (
                            <>
                                implemented at <strong>{lastCheck.commit.slice(0, 7)}</strong> ({lastCheck.implemented}{' '}
                                of {lastCheck.implemented + lastCheck.partial + lastCheck.missing})
                            </>
                        ) : (
                            'no spec_check before this point'
                        )}
                    </small>
                </div>
                <div className="sp-card sp-tl-tile">
                    <b>{decisionCount}</b>
                    <small>
                        {plural(decisionCount, 'decision', 'decisions')} logged ·{' '}
                        <strong>{verdicts.filter((verdict) => verdict === 'in').length}</strong> In ·{' '}
                        <strong>{verdicts.filter((verdict) => verdict === 'out').length}</strong> Out ·{' '}
                        <strong>{verdicts.filter((verdict) => verdict === 'doubt').length}</strong> Doubt
                    </small>
                </div>
            </div>

            <section className="sp-card sp-tl-chart" aria-label="Scenarios specified over time">
                <div className="sp-tl-chart-h">
                    <h2>Scenarios specified</h2>
                    <span className="sp-hint">
                        Each step is one spec, with the scenarios it has today. Drag, or focus and use the arrow keys.
                    </span>
                    <span className="sp-tl-asof">
                        {isLatest ? 'Showing ' : 'As of '}
                        <b>
                            {dayLabel(dayKey(current.time))} {clock(current)}
                        </b>
                        {isLatest ? ' (latest)' : ''}
                    </span>
                </div>
                <div
                    ref={plot}
                    className="sp-tl-plot"
                    tabIndex={0}
                    role="slider"
                    aria-label="Product as of"
                    aria-valuemin={1}
                    aria-valuemax={entries.length}
                    aria-valuenow={index + 1}
                    aria-valuetext={describe(current, totals[index], byId)}
                    onPointerMove={onPointerMove}
                    onPointerLeave={() => setHover(null)}
                    onPointerDown={onPointerDown}
                    onPointerUp={() => (dragging.current = false)}
                    onKeyDown={onKeyDown}
                >
                    <svg width="100%" height={chart.height} viewBox={`0 0 ${width} ${chart.height}`} aria-hidden="true">
                        {columns
                            .filter((column) => column.count === 0)
                            .map((column) => (
                                <rect
                                    key={column.day}
                                    className="sp-tl-empty"
                                    x={column.x + 2}
                                    y={chart.top}
                                    width={Math.max(column.width - 4, 0)}
                                    height={chart.bottom - chart.top}
                                    rx={8}
                                />
                            ))}
                        <g className="sp-tl-grid">
                            {Array.from({ length: max.top / max.tick + 1 }, (_, at) => at * max.tick).map((value) => (
                                <line
                                    key={value}
                                    x1={chart.left}
                                    x2={width - chart.right}
                                    y1={y(value)}
                                    y2={y(value)}
                                />
                            ))}
                            {columns.slice(1).map((column) => (
                                <line
                                    key={column.day}
                                    x1={column.x}
                                    x2={column.x}
                                    y1={chart.top}
                                    y2={chart.lane.decisions + 8}
                                />
                            ))}
                        </g>
                        {Array.from({ length: max.top / max.tick + 1 }, (_, at) => at * max.tick).map((value) => (
                            <text
                                key={value}
                                className="sp-tl-axis"
                                x={chart.left - 8}
                                y={y(value) + 4}
                                textAnchor="end"
                            >
                                {value}
                            </text>
                        ))}
                        {columns.map((column) => (
                            <text
                                key={column.day}
                                className={column.count ? 'sp-tl-day' : 'sp-tl-axis'}
                                x={column.x + column.width / 2}
                                y={chart.bottom + 14}
                                textAnchor="middle"
                            >
                                {dayLabel(column.day)}
                            </text>
                        ))}
                        {Object.entries(lanes).map(([lane, label]) => (
                            <text
                                key={lane}
                                className="sp-tl-axis"
                                x={chart.left - 8}
                                y={chart.lane[lane as keyof typeof lanes] + 4}
                                textAnchor="end"
                            >
                                {label}
                            </text>
                        ))}
                        <path
                            className="sp-tl-area"
                            d={`${step(past, pastEnd)} H${pastEnd ?? past.at(-1)![0]} V${y(0)} Z`}
                        />
                        <path className="sp-tl-line" d={step(past, pastEnd)} />
                        {future.length > 1 && (
                            <path
                                className="sp-tl-line is-after"
                                d={
                                    future.reduce(
                                        (path, [px, py], at) => path + (at === 0 ? `M${px} ${py}` : ` H${px} V${py}`),
                                        '',
                                    ) + ` H${width - chart.right}`
                                }
                            />
                        )}
                        {entries.map((entry, at) => {
                            const className = `${at > index ? 'is-after' : ''} ${at === hover ? 'is-hot' : ''}`;
                            const x = xs[at];

                            if (entry.kind === 'created') {
                                return (
                                    <circle
                                        key={at}
                                        className={`sp-tl-dot ${className}`}
                                        cx={x}
                                        cy={y(totals[at])}
                                        r={at === hover ? 5 : 3.5}
                                    />
                                );
                            }
                            if (entry.kind === 'changed') {
                                const ly = chart.lane.changed;

                                return (
                                    <rect
                                        key={at}
                                        className={`sp-tl-change ${className}`}
                                        x={x - 4}
                                        y={ly - 4}
                                        width={8}
                                        height={8}
                                        transform={`rotate(45 ${x} ${ly})`}
                                    />
                                );
                            }
                            if (entry.kind === 'checked') {
                                return (
                                    <rect
                                        key={at}
                                        className={`sp-tl-check ${className}`}
                                        x={x - 5}
                                        y={chart.lane.checked - 5}
                                        width={10}
                                        height={10}
                                        rx={2}
                                    />
                                );
                            }

                            return (
                                <circle
                                    key={at}
                                    className={`sp-tl-verdict ${className}`}
                                    data-verdict={entry.kind === 'decided' ? entry.verdict : entry.kind}
                                    cx={x}
                                    cy={chart.lane.decisions}
                                    r={5}
                                />
                            );
                        })}
                        {hover !== null && (
                            <line
                                className="sp-tl-cross"
                                x1={xs[hover]}
                                x2={xs[hover]}
                                y1={chart.top}
                                y2={chart.lane.decisions + 8}
                            />
                        )}
                        <line
                            className="sp-tl-scrub"
                            x1={xs[index]}
                            x2={xs[index]}
                            y1={chart.top - 4}
                            y2={chart.lane.decisions + 8}
                        />
                        <circle className="sp-tl-knob" cx={xs[index]} cy={y(totals[index])} r={6} />
                    </svg>
                    {hovered && hover !== null && (
                        <div
                            className="sp-tl-tip"
                            style={{
                                left: Math.min(Math.max(xs[hover] - 120, 0), width - 290),
                                top: Math.max(
                                    (hovered.kind === 'created'
                                        ? y(totals[hover])
                                        : chart.lane[
                                              hovered.kind === 'checked'
                                                  ? 'checked'
                                                  : hovered.kind === 'changed'
                                                    ? 'changed'
                                                    : 'decisions'
                                          ]) - 128,
                                    -40,
                                ),
                            }}
                        >
                            <span className="sp-hint">
                                {dayLabel(dayKey(hovered.time))} · {clock(hovered)}
                            </span>
                            <Tip entry={hovered} total={totals[hover]} specs={byId} />
                        </div>
                    )}
                </div>
            </section>

            <div className="sp-tl-cols">
                <section className="sp-card sp-tl-log" aria-label="Day log">
                    {timeline.undated.length > 0 && (
                        <p className="sp-tl-undated">
                            <b>Undated:</b> {timeline.undated.join(', ')}. Their folders have no date prefix, so they
                            are not on the chart.
                        </p>
                    )}
                    {days.map((day) => (
                        <Day
                            key={day}
                            day={day}
                            entries={entries}
                            index={index}
                            hover={hover}
                            specs={byId}
                            onAsOf={setAsOf}
                            onHover={setHover}
                            onSpec={(id) => setFocusSpec(id)}
                            onOpen={(id) => openSpec(id)}
                        />
                    ))}
                </section>

                <aside className="sp-tl-side">
                    <section className="sp-card sp-tl-panel">
                        <h3>By module</h3>
                        <p className="sp-hint">
                            Specs and scenarios as of {dayLabel(dayKey(current.time))} {clock(current)}. The bars share
                            one scale.
                        </p>
                        {moduleTotals.map((row) => (
                            <div key={row.name} className="sp-tl-mod">
                                <span>{row.name}</span>
                                <span className="sp-tl-bar">
                                    <i style={{ transform: `scaleX(${row.scenarios / widest})` }} />
                                </span>
                                <span>
                                    {row.specs} · {row.scenarios}
                                </span>
                            </div>
                        ))}
                    </section>
                    <section className="sp-card sp-tl-panel">
                        <h3>docs/specs/</h3>
                        <p className="sp-hint">Sorted like migrations: the date prefix is the order.</p>
                        <div className="sp-tl-ls">
                            {created.length > recent.length && (
                                <div className="sp-hint">… {created.length - recent.length} older folders</div>
                            )}
                            {recent.map((entry, at) => {
                                const spec = byId[entry.spec ?? ''];
                                const name = spec ? folderName(spec) : (entry.spec ?? '');

                                return (
                                    <button
                                        key={`${entry.spec}-${at}`}
                                        type="button"
                                        className={at === recent.length - 1 ? 'is-new' : ''}
                                        onClick={() => entry.spec && setFocusSpec(entry.spec)}
                                    >
                                        <span>{name.slice(0, 17)}</span>
                                        {name.slice(17)}/
                                    </button>
                                );
                            })}
                        </div>
                    </section>
                    {focus && (
                        <section className="sp-card sp-tl-panel">
                            <h3>History of {focus.id}</h3>
                            <p className="sp-hint">{focus.title}</p>
                            {focus.history.length > 0 ? (
                                <ul className="sp-tl-history">
                                    {focus.history.map((line, at) => (
                                        <li key={at}>
                                            <b>{line.at.replace('T', ' ')}</b> {line.text}
                                        </li>
                                    ))}
                                </ul>
                            ) : (
                                <p className="sp-hint">No change since it was created.</p>
                            )}
                            <button type="button" className="sp-chip" onClick={() => openSpec(focus.id)}>
                                Open in Review
                            </button>
                        </section>
                    )}
                </aside>
            </div>
        </div>
    );
}

function Tip({ entry, total, specs }: { entry: TimelineEntry; total: number; specs: Record<string, Spec> }) {
    const title = entry.spec ? (specs[entry.spec]?.title ?? '') : '';

    if (entry.kind === 'created') {
        return (
            <>
                <b>{total} scenarios</b>
                <span>
                    +{specs[entry.spec ?? '']?.scenarios.length ?? 0} · {entry.spec} {title}
                </span>
            </>
        );
    }
    if (entry.kind === 'changed') {
        return (
            <>
                <b>{entry.spec} changed</b>
                <span>{entry.text}</span>
            </>
        );
    }
    if (entry.kind === 'checked' && entry.check) {
        return (
            <>
                <b>{entry.check.implemented} implemented</b>
                <span>
                    {entry.check.partial} partial · {entry.check.missing} missing · {entry.check.commit.slice(0, 7)}
                </span>
            </>
        );
    }

    return (
        <>
            <b>
                {entry.anchor} · {verdictLabel(entry)}
            </b>
            <span>
                {title}
                {entry.by ? ` · ${entry.by}` : entry.kind === 'answered' ? ' · the agent' : ''}
            </span>
        </>
    );
}

type DayProps = {
    day: string;
    entries: TimelineEntry[];
    index: number;
    hover: number | null;
    specs: Record<string, Spec>;
    onAsOf: (index: number) => void;
    onHover: (index: number | null) => void;
    onSpec: (id: string) => void;
    onOpen: (id: string) => void;
};

function Day({ day, entries, index, hover, specs, onAsOf, onHover, onSpec, onOpen }: DayProps) {
    const items = entries.map((entry, at) => ({ entry, at })).filter(({ entry }) => dayKey(entry.time) === day);
    const created = items.filter(({ entry }) => entry.kind === 'created');
    const count = (kind: string) => items.filter(({ entry }) => entry.kind === kind).length;
    const last = items.at(-1)?.at;
    const batches: { key: string; items: typeof items }[] = [];

    for (const item of items) {
        const key = item.entry.kind === 'created' ? `created-${item.entry.at}` : `${item.entry.kind}-${item.at}`;
        const previous = batches.at(-1);

        if (previous && previous.key === key) previous.items.push(item);
        else batches.push({ key, items: [item] });
    }

    const summary = [
        created.length ? `+${created.length} ${created.length === 1 ? 'spec' : 'specs'}` : null,
        created.length
            ? `+${created.reduce((sum, { entry }) => sum + (specs[entry.spec ?? '']?.scenarios.length ?? 0), 0)} scenarios`
            : null,
        count('changed') ? plural(count('changed'), 'change', 'changes') : null,
        count('checked') ? plural(count('checked'), 'check', 'checks') : null,
        count('decided') + count('cleared') + count('answered')
            ? plural(count('decided') + count('cleared') + count('answered'), 'decision', 'decisions')
            : null,
    ].filter(Boolean);

    return (
        <div className={`sp-tl-day-block ${items.length ? '' : 'is-empty'}`}>
            <button
                type="button"
                className="sp-tl-day-h"
                disabled={last === undefined}
                onClick={() => last !== undefined && onAsOf(last)}
            >
                <b>{dayLabel(day)}</b>
                <span className="sp-hint">{summary.length ? summary.join(' · ') : 'No spec, check or decision'}</span>
            </button>
            {batches.map((batch) => (
                <div key={batch.key} className="sp-tl-batch">
                    {batch.items.length > 1 && (
                        <div className="sp-tl-batch-h">
                            <span>{clock(batch.items[0].entry)}</span>
                            <span>{batch.items.length} specs in one commit</span>
                        </div>
                    )}
                    {batch.items.map(({ entry, at }) => (
                        <button
                            key={at}
                            type="button"
                            data-tl-row={at}
                            className={`sp-tl-row ${at > index ? 'is-after' : ''} ${at === hover ? 'is-hot' : ''}`}
                            onMouseEnter={() => onHover(at)}
                            onMouseLeave={() => onHover(null)}
                            onClick={() => {
                                onAsOf(at);
                                if (entry.spec) onSpec(entry.spec);
                            }}
                            onDoubleClick={() => entry.spec && onOpen(entry.spec)}
                        >
                            <span className="sp-tl-time">{batch.items.length > 1 ? '' : clock(entry)}</span>
                            <span
                                className="sp-tl-mark"
                                data-kind={entry.kind}
                                data-verdict={entry.verdict ?? undefined}
                            />
                            <Row entry={entry} specs={specs} />
                        </button>
                    ))}
                </div>
            ))}
        </div>
    );
}

function Row({ entry, specs }: { entry: TimelineEntry; specs: Record<string, Spec> }) {
    const spec = specs[entry.spec ?? ''];

    if (entry.kind === 'created') {
        return (
            <>
                <code>{entry.spec}</code>
                <span className="sp-tl-what">
                    {spec?.title ?? entry.spec}
                    <small>{spec?.module}</small>
                </span>
                <span className="sp-tl-delta">+{spec?.scenarios.length ?? 0}</span>
            </>
        );
    }
    if (entry.kind === 'changed') {
        return (
            <>
                <code>{entry.spec}</code>
                <span className="sp-tl-what">{entry.text}</span>
                <span className="sp-tl-delta">changed</span>
            </>
        );
    }
    if (entry.kind === 'checked' && entry.check) {
        return (
            <>
                <code>{entry.check.commit.slice(0, 7)}</code>
                <span className="sp-tl-what">
                    spec_check
                    <small>
                        {entry.check.implemented} implemented · {entry.check.partial} partial · {entry.check.missing}{' '}
                        missing
                    </small>
                </span>
                <span className="sp-tl-delta">check</span>
            </>
        );
    }

    return (
        <>
            <code>{entry.anchor}</code>
            <span className="sp-tl-what">
                {entry.kind === 'answered' ? entry.text : (spec?.title ?? '')}
                <small>{entry.by ?? (entry.kind === 'answered' ? 'the agent' : '')}</small>
            </span>
            <span className="sp-tl-pill" data-verdict={entry.kind === 'decided' ? entry.verdict : entry.kind}>
                {verdictLabel(entry)}
            </span>
        </>
    );
}
