import { searchable } from '@/components/format';
import { Bar } from '@/components/specs/Code';
import { useSpecs } from '@/components/specs/context';
import { type Filter, matchesFilter, moduleDir, specStatus, tally } from '@/lib/specs';
import type { Spec } from '@/types/specs';

const filters: { id: Filter; label: string }[] = [
    { id: 'all', label: 'All' },
    { id: 'open', label: 'Open' },
    { id: 'doubt', label: 'Doubts' },
    { id: 'gaps', label: 'Gaps in code' },
];

const legend = [
    ['is-open', 'Not reviewed'],
    ['is-mixed', 'In progress'],
    ['is-doubt', 'Has doubts'],
    ['is-accepted', 'All decided, some in'],
    ['is-out', 'All out'],
];

function specText(spec: Spec) {
    return searchable(spec.id, spec.title, spec.folder, ...spec.scenarios.map((scenario) => scenario.title));
}

export default function Sidebar({
    query,
    onQuery,
    filter,
    onFilter,
    current,
}: {
    query: string;
    onQuery: (query: string) => void;
    filter: Filter;
    onFilter: (filter: Filter) => void;
    current: string | null;
}) {
    const { modules, decisions, coverage, openSpec } = useSpecs();
    const terms = searchable(query).split(/\s+/).filter(Boolean);
    const visible = (spec: Spec) =>
        terms.every((term) => specText(spec).includes(term)) && matchesFilter(spec, filter, decisions, coverage);
    const shown = modules
        .map((module) => ({ module, specs: module.specs.filter(visible) }))
        .filter((entry) => entry.specs.length > 0);

    return (
        <aside className="sp-side scroll-thin" aria-label="Specs">
            <input
                type="search"
                className="sp-search"
                value={query}
                onChange={(event) => onQuery(event.target.value)}
                onKeyDown={(event) => event.key === 'Escape' && onQuery('')}
                placeholder="Search specs and scenarios"
                aria-label="Search specs and scenarios"
                autoComplete="off"
            />
            <div className="sp-filters" role="group" aria-label="Filter specs">
                {filters.map((item) => (
                    <button
                        key={item.id}
                        type="button"
                        className="sp-chip"
                        aria-pressed={filter === item.id}
                        onClick={() => onFilter(item.id)}
                    >
                        {item.label}
                    </button>
                ))}
            </div>
            <nav aria-label="Modules">
                {shown.length === 0 && <p className="sp-hint px-2">No spec matches.</p>}
                {shown.map(({ module, specs }) => {
                    const counts = tally(module.specs, decisions);

                    return (
                        <div key={module.name} className="sp-module">
                            <div className="sp-module-h">
                                {module.name}
                                <span className="sp-count">
                                    {counts.total - counts.open}/{counts.total}
                                </span>
                            </div>
                            <div className="sp-module-path">{moduleDir(module)}</div>
                            <Bar counts={counts} />
                            {specs.map((spec) => (
                                <button
                                    key={spec.id}
                                    type="button"
                                    className="sp-spec-link"
                                    aria-current={spec.id === current}
                                    onClick={() => openSpec(spec.id)}
                                >
                                    <i className={`sp-dot is-${specStatus(spec, decisions)}`} aria-hidden="true" />
                                    <span>
                                        <span className="sp-sid">{spec.id}</span>
                                        <span className="sp-st">{spec.title}</span>
                                    </span>
                                </button>
                            ))}
                        </div>
                    );
                })}
            </nav>
            <div className="sp-legend" aria-label="Legend">
                {legend.map(([status, label]) => (
                    <span key={status}>
                        <i className={`sp-dot ${status}`} aria-hidden="true" />
                        {label}
                    </span>
                ))}
            </div>
        </aside>
    );
}
