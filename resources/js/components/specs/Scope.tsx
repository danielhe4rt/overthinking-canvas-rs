import { plural } from '@/components/format';
import TimeAgo from '@/components/TimeAgo';
import { Bar } from '@/components/specs/Code';
import { useSpecs } from '@/components/specs/context';
import { anchorOf, coverageOf, moduleDir, nextRelease, planFreeze, tally, type WorkKind } from '@/lib/specs';
import type { Coverage, Decision, Spec, SpecScenario } from '@/types/specs';

const columns: Coverage[] = ['implemented', 'partial', 'missing'];

const cells: Record<'in' | 'out', Record<Coverage, [WorkKind, string, string]>> = {
    in: {
        implemented: ['keep', 'Keep', 'Done. Add tests where the agent found none.'],
        partial: ['finish', 'Finish', 'Code exists but breaks a rule.'],
        missing: ['build', 'Build', 'New work for this release.'],
    },
    out: {
        implemented: ['remove', 'Remove', 'The code does it. The release must not.'],
        partial: ['remove', 'Remove', 'Half built. Delete it.'],
        missing: ['none', 'Nothing', 'Never built. No cost.'],
    },
};

type Row = { spec: Spec; scenario: SpecScenario; decision: Decision | undefined };

export default function Scope({ onFreeze }: { onFreeze: () => void }) {
    const { product, specs, modules, decisions, coverage, freeze, repo, check } = useSpecs();
    const counts = tally(specs, decisions);
    const release = nextRelease(freeze);
    const changes = freeze ? planFreeze(specs, decisions, freeze, freeze.release).changes : 0;
    const matrix = { in: {} as Record<Coverage, number>, out: {} as Record<Coverage, number> };

    for (const spec of specs) {
        for (const scenario of spec.scenarios) {
            const anchor = anchorOf(spec, scenario);
            const verdict = decisions[anchor]?.verdict;
            const status = coverageOf(coverage, anchor)?.status ?? 'missing';

            if (verdict === 'in' || verdict === 'out') {
                matrix[verdict][status] = (matrix[verdict][status] ?? 0) + 1;
            }
        }
    }

    return (
        <div className="sp-wrap" style={{ maxWidth: 1080 }}>
            <div className="sp-eyebrow">
                <span>{product.name}</span>
                <span>/</span>
                <span>product scope</span>
            </div>
            <h1 className="sp-title">Scope by module</h1>
            <p className="sp-lead">
                Each scenario marked In enters the release. Out goes to the backlog or is discarded. The scope is the
                same in every repo. The coverage comes from the check of the repo you pick at the top.
            </p>

            <div className="sp-stats">
                <div className="sp-card sp-stat">
                    <b>{counts.total}</b>
                    <small>scenarios in {plural(specs.length, 'spec', 'specs')}</small>
                </div>
                <div className="sp-card sp-stat">
                    <b className="text-mint-ink">{counts.in}</b>
                    <small>in</small>
                </div>
                <div className="sp-card sp-stat">
                    <b className="text-red">{counts.out}</b>
                    <small>out</small>
                </div>
                <div className="sp-card sp-stat">
                    <b className="text-yellow-ink">{counts.doubt}</b>
                    <small>doubts</small>
                </div>
                <div className="sp-card sp-stat">
                    <b>{counts.open}</b>
                    <small>not reviewed</small>
                </div>
            </div>

            <div className="sp-card sp-freeze">
                <p>
                    {freeze ? (
                        <>
                            <b>
                                {freeze.release} frozen <TimeAgo value={freeze.created_at} />.
                            </b>{' '}
                            {changes > 0
                                ? `${plural(changes, 'scenario', 'scenarios')} changed since. Freeze again to store the new tags.`
                                : 'The tags match this page.'}
                        </>
                    ) : (
                        <>
                            <b>Nothing frozen yet.</b> Freezing stores <span className="sp-mono">@{release}</span>,{' '}
                            <span className="sp-mono">@backlog</span> and <span className="sp-mono">@discard</span>. The
                            agent writes them into each scenarios.feature and commits them.
                        </>
                    )}
                </p>
                <button type="button" className="sp-btn is-solid" onClick={onFreeze}>
                    {freeze ? 'Freeze again' : `Freeze scope ${release}`}
                </button>
            </div>

            {check.warnings.length > 0 && (
                <ul className="sp-warnings mt-3.5" aria-label="Check warnings">
                    {check.warnings.map((warning) => (
                        <li key={warning}>{warning}</li>
                    ))}
                </ul>
            )}

            <h2 className="sp-h2">
                Decisions crossed with {repo}
                <span className="sp-src">check @ {check.commit}</span>
            </h2>
            <div className="sp-matrix">
                <div />
                <div className="sp-hd-cell">Implemented</div>
                <div className="sp-hd-cell">Partial</div>
                <div className="sp-hd-cell">Missing</div>
                {(['in', 'out'] as const).map((verdict) => (
                    <MatrixRow key={verdict} verdict={verdict} counts={matrix[verdict]} />
                ))}
            </div>

            <h2 className="sp-h2">Modules</h2>
            <div className="sp-mods">
                {modules.map((module) => {
                    const moduleCounts = tally(module.specs, decisions);
                    const rows: Row[] = module.specs.flatMap((spec) =>
                        spec.scenarios.map((scenario) => ({
                            spec,
                            scenario,
                            decision: decisions[anchorOf(spec, scenario)],
                        })),
                    );
                    const pick = (keep: (decision: Decision | undefined) => boolean) =>
                        rows.filter((row) => keep(row.decision));

                    return (
                        <div key={module.name} className="sp-card sp-mod">
                            <div className="sp-mod-h">
                                <b>{module.name}</b>
                                <span>
                                    {plural(module.specs.length, 'spec', 'specs')} ·{' '}
                                    {moduleCounts.total - moduleCounts.open}/{moduleCounts.total} decided
                                </span>
                                <code>{moduleDir(module)}</code>
                            </div>
                            <Bar counts={moduleCounts} />
                            <div className="sp-cols">
                                <Column kind="in" title="Enters the release" rows={pick((d) => d?.verdict === 'in')} />
                                <Column
                                    kind="backlog"
                                    title="Backlog"
                                    rows={pick((d) => d?.verdict === 'out' && d.reason !== 'discard')}
                                    withNote
                                />
                                <Column
                                    kind="out"
                                    title="Discarded"
                                    rows={pick((d) => d?.verdict === 'out' && d.reason === 'discard')}
                                    withNote
                                />
                                <Column
                                    kind="doubt"
                                    title="Doubts"
                                    rows={pick((d) => d?.verdict === 'doubt')}
                                    withNote
                                />
                            </div>
                            {moduleCounts.open > 0 && (
                                <p className="sp-hint mt-3">
                                    {plural(moduleCounts.open, 'scenario', 'scenarios')} not reviewed yet.
                                </p>
                            )}
                        </div>
                    );
                })}
            </div>
        </div>
    );
}

function MatrixRow({ verdict, counts }: { verdict: 'in' | 'out'; counts: Partial<Record<Coverage, number>> }) {
    return (
        <>
            <div className={`sp-rh ${verdict === 'in' ? 'text-mint-ink' : 'text-red'}`}>
                {verdict === 'in' ? 'In' : 'Out'}
            </div>
            {columns.map((status) => {
                const [kind, label, text] = cells[verdict][status];

                return (
                    <div key={status} className="sp-cell">
                        <span className={`sp-label-tag is-${kind}`}>{label}</span>
                        <span className="sp-num">{counts[status] ?? 0}</span>
                        <p>{text}</p>
                    </div>
                );
            })}
        </>
    );
}

function Column({
    kind,
    title,
    rows,
    withNote = false,
}: {
    kind: string;
    title: string;
    rows: Row[];
    withNote?: boolean;
}) {
    const { coverage, openSpec } = useSpecs();

    return (
        <div className={`sp-col is-${kind}`}>
            <h4>
                {title}
                <span className="sp-c">{rows.length}</span>
            </h4>
            {rows.length === 0 ? (
                <span className="sp-empty">none</span>
            ) : (
                <ul>
                    {rows.map(({ spec, scenario, decision }) => {
                        const anchor = anchorOf(spec, scenario);
                        const status = coverageOf(coverage, anchor)?.status ?? 'not checked';

                        return (
                            <li key={anchor}>
                                <button type="button" onClick={() => openSpec(spec.id, `sc-${scenario.id}`)}>
                                    <small>
                                        {anchor} · {status}
                                    </small>
                                    {scenario.title}
                                    {withNote && decision?.note && (
                                        <small className="sp-col-note">{decision.note}</small>
                                    )}
                                </button>
                            </li>
                        );
                    })}
                </ul>
            )}
        </div>
    );
}
