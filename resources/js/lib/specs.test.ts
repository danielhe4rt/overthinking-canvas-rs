import { describe, expect, test } from 'vite-plus/test';

import type { Decision, Decisions, Freeze, Spec, SpecScenario, TimelineEvent } from '@/types/specs';
import {
    buildTree,
    dayKey,
    filterTimeline,
    parseAt,
    scenarioTotals,
    sortTimeline,
    timelineDays,
    verdictsAsOf,
    featureMap,
    fileLines,
    highlightFeatureLine,
    highlightMarkdown,
    matchesFilter,
    moduleDir,
    modulesOf,
    nextOpenSpec,
    nextRelease,
    planFreeze,
    rolesMdMap,
    scenarioTags,
    scopeTag,
    specMdMap,
    specStatus,
    tally,
    workFor,
} from './specs';

const specMd = `---
id: CHK-01
title: Hold tickets while paying
module: checkout
roles: [Buyer]
depends_on: []
---

## Why
Two people must not pay for the last ticket.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Buyer | Hold tickets | Hold more than 6 |

## Rules
- **RN-01** A hold lasts 10 minutes.
- **RN-02** At most 6 tickets per order.

## Flow
### State
\`\`\`mermaid
stateDiagram-v2
  [*] --> held
\`\`\`

## Out of scope
- Seat maps.
`;

const feature = `@CHK-01
Feature: Hold tickets while paying
    In order to not sell a ticket twice
    As a Buyer
    I want to hold the tickets while I pay

    @S1 @RN-01
    Scenario: Hold with stock
        Given the batch "Floor" has 3 tickets
        Then the hold ends in 10 minutes

    @S2 @RN-02 @v1
    Scenario: Too many tickets
        When the buyer asks for 7 tickets
        Then the hold is refused
`;

function scenario(id: string, rules: string[] = [], tags: string[] = []): SpecScenario {
    return { id, title: `Scenario ${id}`, rules, tags, steps: [{ keyword: 'Given', text: 'something' }] };
}

function spec(id: string, module: string, scenarios: SpecScenario[]): Spec {
    return {
        id,
        title: `Spec ${id}`,
        module,
        folder: `app-modules/${module}/docs/specs/${id.toLowerCase()}`,
        created_at: '2026-12-01T18:14:06',
        roles: [],
        depends_on: [],
        why: '',
        role_table: [],
        rules: [],
        diagrams: [],
        out_of_scope: [],
        history: [],
        story: null,
        background: [],
        scenarios,
        files: { spec_md: specMd, feature },
    };
}

const decided = (verdict: Decision['verdict'], reason: Decision['reason'] = null): Decision => ({
    verdict,
    reason,
    note: null,
    answer: null,
    answered_at: null,
});

const auth = spec('AUTH-01', 'auth', [scenario('S1', ['RN-01']), scenario('S2', ['RN-02'])]);
const checkout = spec('CHK-01', 'checkout', [
    scenario('S1', ['RN-01', 'RN-03']),
    scenario('S2', ['RN-02'], ['@S2', '@RN-02', '@v1', '@slow']),
    scenario('S3'),
]);
const events = spec('EVT-01', 'auth', [scenario('S1')]);

describe('tally and status', () => {
    const decisions: Decisions = { 'CHK-01/S1': decided('in'), 'CHK-01/S2': decided('out', 'backlog') };

    test('counts each verdict and the scenarios without one', () => {
        expect(tally([auth, checkout], decisions)).toEqual({ in: 1, out: 1, doubt: 0, open: 3, total: 5 });
    });

    test('a spec is open, mixed, in doubt, accepted or out', () => {
        expect(specStatus(auth, decisions)).toBe('open');
        expect(specStatus(checkout, decisions)).toBe('mixed');
        expect(specStatus(checkout, { ...decisions, 'CHK-01/S3': decided('doubt') })).toBe('doubt');
        expect(specStatus(checkout, { ...decisions, 'CHK-01/S3': decided('in') })).toBe('accepted');
        expect(
            specStatus(auth, { 'AUTH-01/S1': decided('out', 'discard'), 'AUTH-01/S2': decided('out', 'backlog') }),
        ).toBe('out');
    });

    test('modules keep the order of their first spec', () => {
        expect(modulesOf([auth, checkout, events]).map((module) => [module.name, module.specs.length])).toEqual([
            ['auth', 2],
            ['checkout', 1],
        ]);
        expect(moduleDir(modulesOf([auth, events])[0])).toBe('app-modules/auth/docs/specs');
    });
});

describe('what a verdict means in code', () => {
    test('crosses the verdict with the coverage', () => {
        expect(workFor('implemented', decided('in')).label).toBe('Keep');
        expect(workFor('partial', decided('in')).label).toBe('Finish');
        expect(workFor('missing', decided('in')).label).toBe('Build');
        expect(workFor('implemented', decided('out')).label).toBe('Remove');
        expect(workFor('partial', decided('out')).label).toBe('Remove');
        expect(workFor('missing', decided('out')).label).toBe('Nothing');
    });

    test('a doubt asks to decide, no verdict asks to review, no check counts as missing', () => {
        expect(workFor('implemented', decided('doubt')).kind).toBe('decide');
        expect(workFor('partial', undefined).kind).toBe('review');
        expect(workFor(null, decided('in')).kind).toBe('build');
    });
});

describe('scope tags', () => {
    test('In takes the release, Out goes to the backlog unless discarded', () => {
        expect(scopeTag(decided('in'), 'v2')).toBe('@v2');
        expect(scopeTag(decided('out', null), 'v1')).toBe('@backlog');
        expect(scopeTag(decided('out', 'discard'), 'v1')).toBe('@discard');
        expect(scopeTag(decided('doubt'), 'v1')).toBeNull();
        expect(scopeTag(undefined, 'v1')).toBeNull();
    });

    test('the frozen tag replaces the one written in the file', () => {
        const [, second] = checkout.scenarios;
        const freeze: Freeze = { release: 'v1', created_at: '', tags: { 'CHK-01/S2': '@backlog' } };

        expect(scenarioTags(checkout, second, null)).toEqual(['@S2', '@RN-02', '@slow', '@v1']);
        expect(scenarioTags(checkout, second, freeze)).toEqual(['@S2', '@RN-02', '@slow', '@backlog']);
    });

    test('the next release counts up from the last freeze', () => {
        expect(nextRelease(null)).toBe('v1');
        expect(nextRelease({ release: 'v3', created_at: '', tags: {} })).toBe('v4');
        expect(nextRelease({ release: 'mvp', created_at: '', tags: {} })).toBe('mvp');
    });
});

describe('freeze diff', () => {
    test('lists the tag lines that change, per file, and skips doubts', () => {
        const decisions: Decisions = {
            'CHK-01/S1': decided('in'),
            'CHK-01/S2': decided('out', 'discard'),
            'CHK-01/S3': decided('doubt'),
        };
        const plan = planFreeze([auth, checkout], decisions, null, 'v1');

        expect(plan.doubts).toEqual(['CHK-01/S3']);
        expect(plan.changes).toBe(2);
        expect(plan.files).toEqual([
            {
                spec: 'CHK-01',
                path: 'app-modules/checkout/docs/specs/chk-01/scenarios.feature',
                lines: [
                    { anchor: 'CHK-01/S1', before: '    @S1 @RN-01 @RN-03', after: '    @S1 @RN-01 @RN-03 @v1' },
                    { anchor: 'CHK-01/S2', before: '    @S2 @RN-02 @slow', after: '    @S2 @RN-02 @slow @discard' },
                ],
            },
        ]);
    });

    test('nothing changes when the decisions match the last freeze', () => {
        const decisions: Decisions = { 'AUTH-01/S1': decided('in'), 'AUTH-01/S2': decided('out') };
        const freeze: Freeze = {
            release: 'v1',
            created_at: '',
            tags: { 'AUTH-01/S1': '@v1', 'AUTH-01/S2': 'backlog' },
        };

        expect(planFreeze([auth], decisions, freeze, 'v1').changes).toBe(0);
        expect(planFreeze([auth], {}, freeze, 'v1').files[0].lines[0]).toEqual({
            anchor: 'AUTH-01/S1',
            before: '    @S1 @RN-01 @v1',
            after: '    @S1 @RN-01',
        });
    });
});

describe('sidebar', () => {
    const coverage = {
        'AUTH-01/S1': { status: 'implemented' as const, evidence: [], note: null },
        'AUTH-01/S2': { status: 'partial' as const, evidence: [], note: null },
    };

    test('filters by open scenarios, doubts and gaps in code', () => {
        const decisions: Decisions = { 'AUTH-01/S1': decided('doubt'), 'AUTH-01/S2': decided('in') };

        expect(matchesFilter(auth, 'open', decisions, coverage)).toBe(false);
        expect(matchesFilter(auth, 'doubt', decisions, coverage)).toBe(true);
        expect(matchesFilter(auth, 'gaps', decisions, coverage)).toBe(true);
        expect(matchesFilter(auth, 'gaps', decisions, { ...coverage, 'AUTH-01/S2': coverage['AUTH-01/S1'] })).toBe(
            false,
        );
    });

    test('N goes to the next spec with an open scenario and wraps around', () => {
        const decisions: Decisions = {
            'CHK-01/S1': decided('in'),
            'CHK-01/S2': decided('in'),
            'CHK-01/S3': decided('in'),
        };

        expect(nextOpenSpec([auth, checkout, events], 'AUTH-01', decisions)?.id).toBe('EVT-01');
        expect(nextOpenSpec([auth, checkout, events], 'EVT-01', decisions)?.id).toBe('AUTH-01');
        expect(nextOpenSpec([checkout], 'CHK-01', decisions)).toBeNull();
    });
});

describe('repository files', () => {
    test('builds a folder tree in the order of the paths', () => {
        const tree = buildTree(['docs/specs/roles.md', 'docs/specs/a/spec.md', 'docs/specs/a/scenarios.feature']);

        expect(tree).toHaveLength(1);
        expect(tree[0].children[0].children.map((node) => [node.name, node.file])).toEqual([
            ['roles.md', true],
            ['a', false],
        ]);
        expect(tree[0].children[0].children[1].children.map((node) => node.path)).toEqual([
            'docs/specs/a/spec.md',
            'docs/specs/a/scenarios.feature',
        ]);
    });

    test('maps each section of spec.md to its lines', () => {
        expect(specMdMap(fileLines(specMd))).toEqual([
            { from: 1, to: 7, label: 'Sidebar and header', target: 'top' },
            { from: 9, to: 10, label: 'Why', target: 'why' },
            { from: 12, to: 15, label: 'Roles', target: 'roles' },
            { from: 17, to: 19, label: 'Business rules', target: 'rules' },
            { from: 21, to: 26, label: 'Flow', target: 'flow' },
            { from: 28, to: 29, label: 'Out of scope', target: 'oos' },
        ]);
    });

    test('maps the story and each scenario of the feature to its lines', () => {
        expect(featureMap(fileLines(feature))).toEqual([
            { from: 1, to: 5, label: 'Story under Why', target: 'why' },
            { from: 7, to: 10, label: 'S1 Hold with stock', target: 'sc-S1' },
            { from: 12, to: 15, label: 'S2 Too many tickets', target: 'sc-S2' },
        ]);
    });

    test('maps the role table of roles.md', () => {
        const lines = ['# Roles', '', '| Role | Who | How |', '| --- | --- | --- |', '| Buyer | Pays | Session |', ''];

        expect(rolesMdMap(lines)).toEqual([{ from: 3, to: 5, label: 'Role cards in every spec', target: 'roles' }]);
    });
});

describe('highlighting', () => {
    test('a step keeps its keyword, strings and tags apart, and an email is not a tag', () => {
        expect(highlightFeatureLine('        Given "ana@example.com" logs in as bia@example.com')).toEqual([
            { text: '        ' },
            { text: 'Given', kind: 'kw' },
            { text: ' ' },
            { text: '"ana@example.com"', kind: 'str' },
            { text: ' logs in as bia@example.com' },
        ]);
    });

    test('scope tags get their own color', () => {
        expect(highlightFeatureLine('    @S1 @RN-01 @v1 @backlog @discard').filter((token) => token.kind)).toEqual([
            { text: '@S1', kind: 'tag' },
            { text: '@RN-01', kind: 'tag' },
            { text: '@v1', kind: 'in' },
            { text: '@backlog', kind: 'backlog' },
            { text: '@discard', kind: 'out' },
        ]);
    });

    test('markdown marks the frontmatter, headings, tables, rule ids and mermaid code', () => {
        const lines = highlightMarkdown(fileLines(specMd));

        expect(lines[0]).toEqual([{ text: '---', kind: 'dim' }]);
        expect(lines[1]).toEqual([{ text: 'id', kind: 'key' }, { text: ': CHK-01' }]);
        expect(lines[8]).toEqual([{ text: '## Why', kind: 'h' }]);
        expect(lines[13][0]).toEqual({ text: '|', kind: 'dim' });
        expect(lines[17]).toEqual([
            { text: '- ' },
            { text: '**', kind: 'dim' },
            { text: 'RN-01', kind: 'id' },
            { text: '**', kind: 'dim' },
            { text: ' A hold lasts 10 minutes.' },
        ]);
        expect(lines[23]).toEqual([{ text: 'stateDiagram-v2', kind: 'code' }]);
        expect(lines[25]).toEqual([{ text: '```', kind: 'dim' }]);
    });
});

const event = (at: string, kind: TimelineEvent['kind'], more: Partial<TimelineEvent> = {}): TimelineEvent => ({
    at,
    kind,
    spec: null,
    anchor: null,
    text: null,
    refs: [],
    verdict: null,
    reason: null,
    by: null,
    check: null,
    ...more,
});

describe('timeline', () => {
    const events = [
        event('2026-12-05T22:13:48.85+00:00', 'checked'),
        event('2026-12-02T09:57', 'changed', { spec: 'ENG-03' }),
        event('2026-12-01T18:14:06', 'created', { spec: 'ENG-03' }),
        event('2026-12-01T18:14:06', 'created', { spec: 'CNV-01' }),
        event('2026-12-03', 'changed', { spec: 'CNV-01' }),
        event('2026-12-05T22:20:00Z', 'decided', { anchor: 'CNV-01/S1', spec: 'CNV-01', verdict: 'in' }),
        event('2026-12-05T22:21:00Z', 'decided', { anchor: 'ENG-03/S2', spec: 'ENG-03', verdict: 'doubt' }),
        event('2026-12-05T22:22:00Z', 'cleared', { anchor: 'CNV-01/S1', spec: 'CNV-01' }),
        event('not a date', 'changed', { spec: 'CNV-01' }),
    ];
    const entries = sortTimeline(events);

    test('repo times read as local time and a bare day sorts at the end of that day', () => {
        expect(parseAt('2026-12-01T18:14:06').time.getHours()).toBe(18);
        expect(parseAt('2026-12-03')).toEqual({ time: new Date(2026, 11, 3, 23, 59, 59), dayOnly: true });
    });

    test('entries sort by time, then kind, then spec, and a bad time is dropped', () => {
        expect(entries.map((entry) => `${entry.kind}:${entry.spec ?? entry.anchor ?? ''}`)).toEqual([
            'created:CNV-01',
            'created:ENG-03',
            'changed:ENG-03',
            'changed:CNV-01',
            'checked:',
            'decided:CNV-01',
            'decided:ENG-03',
            'cleared:CNV-01',
        ]);
    });

    test('the days run from the first entry to the last, the empty ones included', () => {
        const days = timelineDays(entries);

        expect(days[0]).toBe('2026-12-01');
        expect(days.at(-1)).toBe(dayKey(entries.at(-1)!.time));
        expect(days).toContain('2026-12-04');
        expect(timelineDays([])).toEqual([]);
    });

    test('the module filter keeps the checks', () => {
        const moduleOf = { 'CNV-01': 'canvases', 'ENG-03': 'engine' };
        const engine = filterTimeline(
            entries,
            'engine',
            new Set(['created', 'changed', 'checked', 'decisions']),
            moduleOf,
        );

        expect(engine.map((entry) => entry.kind)).toEqual(['created', 'changed', 'checked', 'decided']);
        expect(filterTimeline(entries, null, new Set(['decisions']), moduleOf)).toHaveLength(3);
    });

    test('totals count the scenarios each spec has today, and decisions replay up to a point', () => {
        expect(scenarioTotals(entries, { 'CNV-01': 7, 'ENG-03': 8 })).toEqual([7, 15, 15, 15, 15, 15, 15, 15]);
        expect(verdictsAsOf(entries, 6)).toEqual({ 'CNV-01/S1': 'in', 'ENG-03/S2': 'doubt' });
        expect(verdictsAsOf(entries, 7)).toEqual({ 'ENG-03/S2': 'doubt' });
    });
});
