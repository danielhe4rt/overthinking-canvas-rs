import { useState } from 'react';

import TimeAgo from '@/components/TimeAgo';
import { CoveragePill, Tokens } from '@/components/specs/Code';
import { evidenceLabel, roleColor, useSpecs } from '@/components/specs/context';
import Mermaid, { SourceLines } from '@/components/specs/Mermaid';
import { anchorOf, coverageOf, featurePath, highlightFeatureLine, scenarioTags, tagKind } from '@/lib/specs';
import type { Coverage, CoverageItem, Decision, Spec, SpecScenario } from '@/types/specs';

export default function Review({
    spec,
    focus,
    onFocus,
}: {
    spec: Spec;
    focus: number;
    onFocus: (index: number) => void;
}) {
    const { coverage, specs, openSpec, openFile } = useSpecs();
    const statuses = spec.scenarios.map((scenario) => coverageOf(coverage, anchorOf(spec, scenario))?.status ?? null);
    const count = (status: Coverage) => statuses.filter((value) => value === status).length;
    const unchecked = statuses.filter((value) => value === null).length;
    const folder = spec.folder.replace(/\/$/, '');

    return (
        <div className="sp-wrap">
            <div className="sp-eyebrow" id="top">
                <span>{spec.module}</span>
                <span>/</span>
                <button type="button" onClick={() => openFile(`${folder}/spec.md`)}>
                    {folder}/spec.md
                </button>
                <span>·</span>
                <button type="button" onClick={() => openFile(featurePath(spec))}>
                    scenarios.feature
                </button>
            </div>
            <h1 className="sp-title">{spec.title}</h1>
            <div className="sp-meta">
                <span className="sp-pill sp-mono">{spec.id}</span>
                <CoveragePill status="implemented" label={`${count('implemented')} implemented`} />
                <CoveragePill status="partial" label={`${count('partial')} partial`} />
                <CoveragePill status="missing" label={`${count('missing')} missing`} />
                {unchecked > 0 && <CoveragePill status={null} label={`${unchecked} not checked`} />}
                {spec.depends_on.map((id) => {
                    const known = specs.some((candidate) => candidate.id === id);

                    return known ? (
                        <button key={id} type="button" className="sp-pill" onClick={() => openSpec(id)}>
                            depends on {id}
                        </button>
                    ) : (
                        <span key={id} className="sp-pill">
                            depends on {id}
                        </span>
                    );
                })}
            </div>

            <h2 className="sp-h2" id="why">
                Why<span className="sp-src">spec.md ## Why</span>
            </h2>
            <div className="sp-card sp-why">
                <span className="sp-label">the problem this spec solves</span>
                <p>{spec.why}</p>
                {spec.story && (
                    <dl className="sp-story">
                        <dt>In order to</dt>
                        <dd>{spec.story.in_order_to}</dd>
                        <dt>As a</dt>
                        <dd>{spec.story.as_a}</dd>
                        <dt>I want</dt>
                        <dd>{spec.story.i_want}</dd>
                    </dl>
                )}
            </div>

            <Roles spec={spec} />
            <Flow key={spec.id} spec={spec} />
            <Rules spec={spec} />

            {spec.out_of_scope.length > 0 && (
                <>
                    <h2 className="sp-h2" id="oos">
                        Out of scope<span className="sp-src">spec.md ## Out of scope</span>
                    </h2>
                    <div className="sp-card">
                        <ul className="sp-oos">
                            {spec.out_of_scope.map((item) => (
                                <li key={item}>{item}</li>
                            ))}
                        </ul>
                    </div>
                </>
            )}

            <h2 className="sp-h2" id="scenarios">
                Scenarios <span className="sp-n">decide each one</span>
                <span className="sp-src">scenarios.feature</span>
            </h2>
            {spec.scenarios.map((scenario, index) => (
                <ScenarioCard
                    key={scenario.id}
                    spec={spec}
                    scenario={scenario}
                    focused={index === focus}
                    onFocus={() => onFocus(index)}
                />
            ))}
        </div>
    );
}

function Roles({ spec }: { spec: Spec }) {
    const { check } = useSpecs();

    return (
        <>
            <h2 className="sp-h2" id="roles">
                Roles <span className="sp-n">{spec.role_table.length}</span>
                <span className="sp-src">spec.md ## Roles</span>
            </h2>
            <div className="sp-roles">
                {spec.role_table.map((role) => (
                    <div key={role.name} className="sp-card sp-role">
                        <div className="sp-role-h">
                            <span className="sp-avatar" style={{ background: roleColor(role.name, check.roles) }}>
                                {role.name.charAt(0)}
                            </span>
                            <div>
                                <b>{role.name}</b>
                                <small>{check.roles.find((known) => known.name === role.name)?.who}</small>
                            </div>
                        </div>
                        <ul className="sp-perm">
                            {role.can.map((item) => (
                                <li key={`can-${item}`} className="is-can">
                                    {item}
                                </li>
                            ))}
                            {role.cannot.map((item) => (
                                <li key={`cannot-${item}`} className="is-cannot">
                                    {item}
                                </li>
                            ))}
                        </ul>
                    </div>
                ))}
            </div>
        </>
    );
}

function Flow({ spec }: { spec: Spec }) {
    const [kind, setKind] = useState(spec.diagrams[0]?.kind ?? null);
    const [showSource, setShowSource] = useState(false);
    const diagram = spec.diagrams.find((candidate) => candidate.kind === kind) ?? spec.diagrams[0];

    if (!diagram) return null;

    return (
        <>
            <h2 className="sp-h2" id="flow">
                Flow<span className="sp-src">spec.md ## Flow</span>
            </h2>
            <div className="sp-card sp-diagram">
                <div className="sp-diagram-h">
                    <span>### {diagram.kind}</span>
                    <div className="sp-seg" role="group" aria-label="Diagram">
                        {spec.diagrams.map((candidate) => (
                            <button
                                key={candidate.kind}
                                type="button"
                                aria-pressed={candidate.kind === diagram.kind && !showSource}
                                onClick={() => {
                                    setKind(candidate.kind);
                                    setShowSource(false);
                                }}
                            >
                                {candidate.kind}
                            </button>
                        ))}
                        <button type="button" aria-pressed={showSource} onClick={() => setShowSource(!showSource)}>
                            Source
                        </button>
                    </div>
                </div>
                <div className="sp-mermaid">
                    {showSource ? <SourceLines source={diagram.source} /> : <Mermaid source={diagram.source} />}
                </div>
            </div>
        </>
    );
}

function EvidenceList({ item, anchor, subject }: { item: CoverageItem | null; anchor: string; subject: string }) {
    const { openEvidence } = useSpecs();

    if (!item || item.evidence.length === 0) return null;

    return (
        <div className="sp-ev-list">
            {item.evidence.map((evidence, index) => (
                <button
                    key={`${evidence.path}-${evidence.line}-${index}`}
                    type="button"
                    className="sp-ev"
                    onClick={() => openEvidence({ evidence, anchor, note: item.note, subject })}
                >
                    {evidenceLabel(evidence)}
                </button>
            ))}
        </div>
    );
}

function Rules({ spec }: { spec: Spec }) {
    const { coverage } = useSpecs();

    return (
        <>
            <h2 className="sp-h2" id="rules">
                Business rules <span className="sp-n">{spec.rules.length}</span>
                <span className="sp-src">spec.md ## Rules</span>
            </h2>
            <div className="sp-card overflow-x-auto">
                <table className="sp-rules">
                    <thead>
                        <tr>
                            <th>ID</th>
                            <th>Rule</th>
                            <th>Code</th>
                            <th>Evidence</th>
                        </tr>
                    </thead>
                    <tbody>
                        {spec.rules.map((rule) => {
                            const anchor = anchorOf(spec, rule);
                            const item = coverageOf(coverage, anchor);

                            return (
                                <tr key={rule.id}>
                                    <td className="sp-rid">{rule.id}</td>
                                    <td>{rule.text}</td>
                                    <td>
                                        <CoveragePill status={item?.status ?? null} />
                                    </td>
                                    <td>
                                        {item?.evidence.length ? (
                                            <EvidenceList item={item} anchor={anchor} subject={rule.text} />
                                        ) : (
                                            <span className="sp-hint">none</span>
                                        )}
                                        {item?.note && <span className="sp-ev-note">{item.note}</span>}
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>
        </>
    );
}

const verdicts = [
    { id: 'in', label: 'In', key: 'I' },
    { id: 'out', label: 'Out', key: 'O' },
    { id: 'doubt', label: 'Doubt', key: 'D' },
] as const;

function ScenarioCard({
    spec,
    scenario,
    focused,
    onFocus,
}: {
    spec: Spec;
    scenario: SpecScenario;
    focused: boolean;
    onFocus: () => void;
}) {
    const { coverage, decisions, freeze, toggleVerdict, copyAnchor } = useSpecs();
    const anchor = anchorOf(spec, scenario);
    const decision = decisions[anchor];
    const item = coverageOf(coverage, anchor);
    const releases = freeze ? [freeze.release] : [];
    const background = spec.background.length
        ? ['Background:', ...spec.background.map((step) => `    ${step.keyword} ${step.text}`), '']
        : [];
    const gherkin = [
        ...background,
        `Scenario: ${scenario.title}`,
        ...scenario.steps.map((step) => `    ${step.keyword} ${step.text}`),
    ];

    return (
        <article
            id={`sc-${scenario.id}`}
            className={`sp-card sp-scenario ${decision ? `is-${decision.verdict}` : ''} ${focused ? 'is-focus' : ''}`}
            aria-label={`${anchor} ${scenario.title}`}
        >
            <div className="sp-sc-h">
                <button type="button" className="sp-anchor" title="Copy anchor" onClick={() => copyAnchor(anchor)}>
                    {anchor}
                </button>
                <b>{scenario.title}</b>
                <CoveragePill status={item?.status ?? null} />
                <div className="sp-verdict" role="group" aria-label={`Verdict for ${anchor}`}>
                    {verdicts.map((verdict) => (
                        <button
                            key={verdict.id}
                            type="button"
                            className={`is-${verdict.id}`}
                            aria-pressed={decision?.verdict === verdict.id}
                            onClick={() => {
                                onFocus();
                                toggleVerdict(anchor, verdict.id);
                            }}
                        >
                            {verdict.label}
                            <kbd>{verdict.key}</kbd>
                        </button>
                    ))}
                </div>
            </div>
            <div className="sp-tags">
                {scenarioTags(spec, scenario, freeze).map((tag) => {
                    const kind = tagKind(tag, releases);

                    return (
                        <span key={tag} className={kind === 'tag' ? undefined : `sp-${kind}`}>
                            {tag}
                        </span>
                    );
                })}
            </div>
            <div className="sp-gherkin">
                {gherkin.map((line, index) => (
                    <span key={index}>
                        {index > 0 && '\n'}
                        <Tokens tokens={highlightFeatureLine(line, releases)} />
                    </span>
                ))}
            </div>
            <div className="sp-sc-f">
                <div>
                    <div className="sp-lbl">Evidence in code</div>
                    {item?.evidence.length ? (
                        <EvidenceList item={item} anchor={anchor} subject={scenario.title} />
                    ) : (
                        <span className="sp-hint">No evidence found</span>
                    )}
                </div>
                <div>
                    <div className="sp-lbl">Agent check</div>
                    <div className="sp-note">
                        {item?.note ?? (item ? '' : 'The agent did not check this scenario.')}
                    </div>
                </div>
            </div>
            {decision && decision.verdict !== 'in' && (
                <Decide key={decision.verdict} anchor={anchor} decision={decision} status={item?.status ?? null} />
            )}
        </article>
    );
}

function Decide({ anchor, decision, status }: { anchor: string; decision: Decision; status: Coverage | null }) {
    const { setReason, setNote, accept } = useSpecs();

    if (decision.verdict === 'out') {
        const reason = decision.reason ?? 'backlog';

        return (
            <div className="sp-decide is-out">
                <div className="sp-radio" role="radiogroup" aria-label="Where does it go?">
                    <span className="sp-hint">Where does it go?</span>
                    {(['backlog', 'discard'] as const).map((option) => (
                        <button
                            key={option}
                            type="button"
                            role="radio"
                            aria-checked={reason === option}
                            onClick={() => setReason(anchor, option)}
                        >
                            {option === 'backlog' ? 'Backlog' : 'Discard'}
                        </button>
                    ))}
                </div>
                <input
                    className="sp-input"
                    data-note={anchor}
                    value={decision.note ?? ''}
                    onChange={(event) => setNote(anchor, event.target.value)}
                    placeholder="Why is it out? (optional)"
                    aria-label={`Why ${anchor} is out`}
                />
                {status !== 'missing' && status !== null && (
                    <span className="sp-hint">The code already does this. Out means the code must be removed.</span>
                )}
            </div>
        );
    }

    return (
        <div className="sp-decide is-doubt">
            <textarea
                className="sp-input"
                rows={2}
                data-note={anchor}
                value={decision.note ?? ''}
                onChange={(event) => setNote(anchor, event.target.value)}
                placeholder="What is unclear?"
                aria-label={`What is unclear about ${anchor}`}
            />
            {decision.answer ? (
                <div className="sp-reply">
                    <span className="sp-who" aria-hidden="true">
                        oc
                    </span>
                    <div>
                        <small>
                            agent · answered{' '}
                            {decision.answered_at ? <TimeAgo value={decision.answered_at} /> : 'in the last check'}
                        </small>
                        <p className="whitespace-pre-line">{decision.answer}</p>
                        <div className="sp-reply-actions">
                            <button type="button" className="sp-btn is-solid" onClick={() => accept(anchor)}>
                                Accept, mark In
                            </button>
                        </div>
                    </div>
                </div>
            ) : (
                <span className="sp-hint">
                    The doubt becomes a question pinned to this scenario. The agent answers it in the next check.
                </span>
            )}
        </div>
    );
}
