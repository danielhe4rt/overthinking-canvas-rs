import type { MouseEvent } from 'react';

import { Bar } from '@/components/specs/Code';
import { useSpecs } from '@/components/specs/context';
import { anchorOf, coverageOf, tally, workFor } from '@/lib/specs';
import type { Spec } from '@/types/specs';

function scrollToSection(event: MouseEvent<HTMLAnchorElement>, id: string) {
    event.preventDefault();
    document.getElementById(id)?.scrollIntoView({ block: 'start' });
}

export default function Rail({ spec }: { spec: Spec }) {
    const { decisions, coverage, repo, check } = useSpecs();
    const counts = tally([spec], decisions);
    const doubts = spec.scenarios.filter((scenario) => decisions[anchorOf(spec, scenario)]?.verdict === 'doubt');
    const outline = [
        ['why', 'Why', '## Why'],
        ['roles', 'Roles', '## Roles'],
        ['flow', 'Flow', '## Flow'],
        ['rules', 'Business rules', '## Rules'],
        ...(spec.out_of_scope.length > 0 ? [['oos', 'Out of scope', '## Out of scope']] : []),
        ['scenarios', 'Scenarios', '.feature'],
    ];

    return (
        <aside className="sp-rail scroll-thin" aria-label="Decision summary">
            <section>
                <h3>Decision</h3>
                <div className="sp-tally">
                    <div>
                        <b className="text-mint-ink">{counts.in}</b>
                        <small>In</small>
                    </div>
                    <div>
                        <b className="text-red">{counts.out}</b>
                        <small>Out</small>
                    </div>
                    <div>
                        <b className="text-yellow-ink">{counts.doubt}</b>
                        <small>Doubt</small>
                    </div>
                    <div>
                        <b>{counts.open}</b>
                        <small>Open</small>
                    </div>
                </div>
                <Bar counts={counts} />
            </section>

            <section>
                <h3>What it means in {repo}</h3>
                <ul className="sp-work">
                    {spec.scenarios.map((scenario) => {
                        const anchor = anchorOf(spec, scenario);
                        const work = workFor(coverageOf(coverage, anchor)?.status ?? null, decisions[anchor]);

                        return (
                            <li key={scenario.id}>
                                <span className={`sp-label-tag is-${work.kind}`}>{work.label}</span>
                                <span>
                                    {scenario.id} {scenario.title}
                                </span>
                            </li>
                        );
                    })}
                </ul>
            </section>

            {doubts.length > 0 && (
                <section>
                    <h3>Questions for the agent</h3>
                    <ul className="sp-work">
                        {doubts.map((scenario) => {
                            const decision = decisions[anchorOf(spec, scenario)];

                            return (
                                <li key={scenario.id}>
                                    <span className={`sp-label-tag ${decision.answer ? 'is-keep' : 'is-decide'}`}>
                                        {decision.answer ? 'Answered' : 'Waiting'}
                                    </span>
                                    <span>
                                        {scenario.id} {decision.note || 'No note yet'}
                                    </span>
                                </li>
                            );
                        })}
                    </ul>
                </section>
            )}

            {check.warnings.length > 0 && (
                <section>
                    <h3>Check warnings</h3>
                    <ul className="sp-warnings">
                        {check.warnings.map((warning) => (
                            <li key={warning}>{warning}</li>
                        ))}
                    </ul>
                </section>
            )}

            <section>
                <h3>On this page</h3>
                <nav className="sp-outline" aria-label="On this page">
                    {outline.map(([id, label, source]) => (
                        <a key={id} href={`#${id}`} onClick={(event) => scrollToSection(event, id)}>
                            {label} <small>{source}</small>
                        </a>
                    ))}
                </nav>
            </section>

            <section>
                <h3>Keys</h3>
                <div className="sp-keys">
                    <span>
                        <kbd>J</kbd> <kbd>K</kbd> next and previous scenario
                    </span>
                    <span>
                        <kbd>I</kbd> in · <kbd>O</kbd> out · <kbd>D</kbd> doubt
                    </span>
                    <span>
                        <kbd>C</kbd> copy anchor · <kbd>N</kbd> next open spec
                    </span>
                    <span>
                        <kbd>Esc</kbd> close panels
                    </span>
                </div>
            </section>
        </aside>
    );
}
