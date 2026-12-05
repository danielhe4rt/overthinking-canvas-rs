import { useState } from 'react';
import { renderToString } from 'react-dom/server';
import { beforeEach, describe, expect, test, vi } from 'vite-plus/test';

import type { SpecIndexProps, SpecShowProps } from '@/types/specs';

const remembered = new Map<string, unknown>();

vi.mock('@inertiajs/react', () => ({
    Link: ({ href, children, className }: { href: string; children: unknown; className?: string }) => (
        <a href={href} className={className}>
            {children as never}
        </a>
    ),
    router: { post: vi.fn(), get: vi.fn() },
    usePage: () => ({
        props: {
            team: { slug: 'acme', name: 'Acme', personal: false, role: 'member' },
            teams: [],
            auth: { user: null },
        },
        flash: {},
    }),
    useRemember: <T,>(initial: T, key: string) => useState<T>((remembered.get(key) as T) ?? initial),
}));

const { default: Show } = await import('./Show');
const { default: Index } = await import('./Index');

const specMd = `---
id: CHK-01
title: Hold tickets while paying
module: checkout
roles: [Buyer]
depends_on: [EVT-02]
---

## Why
Two people must not pay for the last ticket.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Buyer | Hold tickets | Hold more than 6 |

## Rules
- **RN-01** A hold lasts 10 minutes.

## Flow
### State
\`\`\`mermaid
stateDiagram-v2
  [*] --> held
\`\`\`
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

    @S2 @RN-01
    Scenario: Hold expires
        Given the hold "R-81" ended at 10:10
        Then the batch gets 2 tickets back
`;

const props: SpecShowProps = {
    product: { slug: 'ticketing', name: 'Ticketing' },
    repos: [
        { repo: 'ticketing', commit: '9f3c2a1aa', stack: 'laravel', checked_at: '2026-12-05 10:00:00' },
        { repo: 'ticketing-rs', commit: 'c41d07e00', stack: 'rust', checked_at: '2026-12-04 10:00:00' },
    ],
    repo: 'ticketing',
    check: {
        repo: 'ticketing',
        commit: '9f3c2a1aa',
        stack: 'laravel',
        checked_at: '2026-12-05 10:00:00',
        warnings: ['CHK-01: fewer than 3 scenarios'],
        roles: [{ name: 'Buyer', who: 'Who buys tickets', identified_by: 'Session' }],
        roles_md:
            '# Roles\n\n| Role | Who | How it is identified |\n| --- | --- | --- |\n| Buyer | Who buys tickets | Session |\n',
        specs: [
            {
                id: 'CHK-01',
                title: 'Hold tickets while paying',
                module: 'checkout',
                folder: 'app-modules/checkout/docs/specs/reserve-tickets',
                created_at: '2026-11-20T10:00:00',
                roles: ['Buyer'],
                depends_on: ['EVT-02'],
                why: 'Two people must not pay for the last ticket.',
                role_table: [{ name: 'Buyer', can: ['Hold tickets'], cannot: ['Hold more than 6'] }],
                rules: [{ id: 'RN-01', text: 'A hold lasts 10 minutes.' }],
                diagrams: [{ kind: 'State', source: 'stateDiagram-v2\n  [*] --> held' }],
                out_of_scope: ['Seat maps.'],
                history: [{ at: '2026-11-20', text: 'Created. S1.', refs: ['S1'] }],
                story: {
                    in_order_to: 'not sell a ticket twice',
                    as_a: 'Buyer',
                    i_want: 'to hold the tickets while I pay',
                },
                background: [{ keyword: 'Given', text: 'the event "Noite Jazz" is published' }],
                scenarios: [
                    {
                        id: 'S1',
                        title: 'Hold with stock',
                        rules: ['RN-01'],
                        tags: ['@S1', '@RN-01'],
                        steps: [
                            { keyword: 'Given', text: 'the batch "Floor" has 3 tickets' },
                            { keyword: 'Then', text: 'the hold ends in 10 minutes' },
                        ],
                    },
                    {
                        id: 'S2',
                        title: 'Hold expires',
                        rules: ['RN-01'],
                        tags: ['@S2', '@RN-01'],
                        steps: [{ keyword: 'Given', text: 'the hold "R-81" ended at 10:10' }],
                    },
                ],
                files: { spec_md: specMd, feature },
            },
        ],
    },
    coverage: {
        'CHK-01/S1': {
            status: 'implemented',
            evidence: [
                {
                    path: 'app-modules/checkout/src/Actions/ReserveTickets.php',
                    line: 44,
                    snippet: { start: 43, lines: ['$taken = 0;', 'throw_if($taken === 0, SoldOut::class);'] },
                },
            ],
            note: 'Conditional UPDATE and a concurrency test.',
        },
        'CHK-01/RN-01': { status: 'partial', evidence: [], note: 'Only the front end checks it.' },
    },
    decisions: {
        'CHK-01/S1': { verdict: 'in', reason: null, note: null, answer: null, answered_at: null },
        'CHK-01/S2': {
            verdict: 'doubt',
            reason: null,
            note: 'Is 10 minutes enough?',
            answer: 'The code uses 10 minutes. Keep it.',
            answered_at: '2026-12-05 11:00:00',
        },
    },
    freeze: { release: 'v1', created_at: '2026-12-04 09:00:00', tags: { 'CHK-01/S1': '@v1' } },
};

function render(view?: string) {
    remembered.clear();
    if (view) remembered.set('specs.ticketing.view', view);

    return renderToString(<Show {...props} />);
}

describe('Specs/Show', () => {
    beforeEach(() => remembered.clear());

    test('Review shows the spec, the scenario cards, the answer and the rail', () => {
        const html = render();

        expect(html).toContain('Hold tickets while paying');
        expect(html).toContain('CHK-01/S1');
        expect(html).toContain('@v1');
        expect(html).toContain('ReserveTickets.php:44');
        expect(html).toContain('The code uses 10 minutes. Keep it.');
        expect(html).toContain('Accept, mark In');
        expect(html).toMatch(/What it means in (<!-- -->)?ticketing/);
        expect(html).toContain('>Keep<');
        expect(html).toContain('ticketing-rs');
    });

    test('Scope shows the matrix and the doubt that blocks the freeze', () => {
        const html = render('scope');

        expect(html).toContain('Scope by module');
        expect(html).toContain('Freeze again');
        expect(html).toContain('doubt blocks');
        expect(html).toContain('CHK-01: fewer than 3 scenarios');
    });

    test('Repository shows the tree, the raw spec.md and the map of its parts', () => {
        const html = render('repo');

        expect(html).toContain('roles.md');
        expect(html).toContain('reserve-tickets/');
        expect(html).toContain('Where each part shows up');
        expect(html).toContain('Business rules');
        expect(html).toContain('RN-01');
    });
});

describe('Specs/Index', () => {
    test('lists each product with its repos and counts', () => {
        const index: SpecIndexProps = {
            products: [
                {
                    slug: 'ticketing',
                    name: 'Ticketing',
                    repos: [{ repo: 'ticketing', commit: '9f3c2a1aa', checked_at: '2026-12-05 10:00:00' }],
                    specs: 8,
                    scenarios: 30,
                    decided: 12,
                    doubts: 2,
                },
            ],
        };
        const html = renderToString(<Index {...index} />);

        expect(html).toContain('/t/acme/specs/ticketing');
        expect(html).toContain('12/30 decided');
        expect(html).toContain('2 doubts');
    });
});
