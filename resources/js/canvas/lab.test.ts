import { readFileSync } from 'node:fs';
import { describe, expect, test } from 'vite-plus/test';

import { decide, diffLabs, diffLines, labAt, recordedCutoffs, score, shifts, staleRuns, summarize } from './lab';
import type { AgentLabBlock, CanvasDocument, LabHistory, LabValues } from './types';

const minimal = JSON.parse(
    readFileSync(new URL('../../canvas/examples/minimal.json', import.meta.url), 'utf8'),
) as CanvasDocument;

const lab = (): AgentLabBlock =>
    structuredClone(
        minimal.frames.flatMap((frame) => frame.body).find((block) => block.type === 'agentlab') as AgentLabBlock,
    );

const decided = (block: AgentLabBlock, caseIndex: number, variantIndex: number, cutoffs = recordedCutoffs(block)) =>
    decide(block, block.cases[caseIndex], block.variants[variantIndex], cutoffs);

function withRows(written: LabValues[], expected: LabValues[], ask = false) {
    const block = lab();
    block.cases[0].expected = { rows: expected, ask };
    block.runs = [{ case: 'clear', variant: 'plain', rows: written.map((values) => ({ values })) }];
    return decided(block, 0, 0).verdict;
}

describe('the decision of a run', () => {
    test('a row below a cutoff of the variant becomes a question', () => {
        const { written, asks, verdict } = decided(lab(), 1, 1);

        expect(written).toEqual([]);
        expect(asks[0].text).toBe('Monday works. Which hour do you prefer?');
        expect(asks[0].why).toBe('confidence and verifier below the cutoff');
        expect(verdict.state).toBe('pass');
    });

    test('a variant without cutoffs writes every row', () => {
        const { written, verdict } = decided(lab(), 1, 0);

        expect(written).toHaveLength(1);
        expect(verdict.state).toBe('fail');
        expect(verdict.reasons).toEqual(['1 row not in the answer key', 'it should ask']);
    });

    test('moving the cutoffs changes the decision', () => {
        expect(decided(lab(), 1, 1, { confidence: 0, verifier: 0 }).verdict.state).toBe('fail');
        expect(decided(lab(), 0, 1, { confidence: 99, verifier: 0 }).verdict.reasons).toEqual([
            '1 expected row missing',
            'it should not ask',
        ]);
    });

    test('a held row without a question of its own asks for a confirmation', () => {
        const block = lab();
        delete block.runs?.[3].rows?.[0].ask;

        const [ask] = decided(block, 1, 1).asks;

        expect(ask.text).toBe('Can you confirm: Check-up, Mon, 09:00?');
        expect(ask.options).toHaveLength(2);
    });

    test('a case without a recording or without a key has no score', () => {
        const block = lab();
        delete block.cases[0].expected;
        block.runs = block.runs?.slice(0, 1);

        expect(decided(block, 0, 0).verdict.state).toBe('open');
        expect(decided(block, 1, 0).verdict.state).toBe('missing');
        expect(score(block, block.variants[0], {})).toMatchObject({ pass: 0, total: 0 });
    });
});

describe('the answer key', () => {
    test('checks only the columns it names and reads 8 and "8.0" as the same number', () => {
        expect(withRows([{ service: 'Cleaning', hour: '8.0' }], [{ hour: 8 }]).state).toBe('pass');
    });

    test('one row does not answer for two', () => {
        expect(withRows([{ service: 'A' }], [{ service: 'A' }, { service: 'A' }]).reasons).toEqual([
            '1 expected row missing',
        ]);
    });

    test('a loose row of the key does not take the only match of a strict one', () => {
        const verdict = withRows(
            [
                { service: 'A', day: 'Mon' },
                { service: 'A', day: 'Tue' },
            ],
            [{ service: 'A' }, { service: 'A', day: 'Mon' }],
        );

        expect(verdict.state).toBe('pass');
    });

    test('an empty cell is not zero', () => {
        expect(withRows([{ hour: null }], [{ hour: 0 }]).state).toBe('fail');
    });
});

describe('the history', () => {
    const before = lab();
    const after = lab();
    after.variants[0].prompt = `${before.variants[0].prompt}\nNever guess the hour.`;
    after.cases.push({ id: 'two', title: 'Two services', messages: [{ text: 'Both.' }] });
    after.runs = after.runs?.map((run) =>
        run.case === 'no-hour' && run.variant === 'plain' ? { ...run, rows: [], asks: [{ text: 'Which hour?' }] } : run,
    );

    test('rebuilds a version from its shared parts', () => {
        const { variants, cases, runs = [], ...settings } = before;
        const parts = [settings, ...variants, ...cases, ...runs];
        const history: LabHistory = {
            parts,
            entries: [
                {
                    version: 1,
                    author: 'agent',
                    note: null,
                    at: '2026-12-01T10:00:00Z',
                    settings: 0,
                    variants: [1, 2],
                    cases: [3, 4],
                    runs: [5, 6, 7, 8],
                },
            ],
        };

        expect(labAt(history, history.entries[0])).toEqual(before);
    });

    test('tells what changed', () => {
        const changes = diffLabs(before, after);

        expect(changes.map(({ kind, part, label }) => `${kind} ${part}: ${label}`)).toEqual([
            'changed variant: LLM only',
            'added case: Two services',
            'changed run: No hour in the message / LLM only',
        ]);
        expect(changes[0].fields.map((field) => field.name)).toEqual(['prompt']);
        expect(summarize(changes)).toBe('1 variant changed, 1 case added, 1 run changed');
        expect(diffLabs(before, lab())).toEqual([]);
    });

    test('the order of the keys is not a change', () => {
        const shuffled = lab();
        shuffled.variants = shuffled.variants.map(
            (variant) => Object.fromEntries(Object.entries(variant).reverse()) as unknown as typeof variant,
        );

        expect(diffLabs(before, shuffled)).toEqual([]);
    });

    test('tells which cases were fixed and which broke', () => {
        const [plain] = shifts(before, after);
        const [back] = shifts(after, before);

        expect([plain.before?.pass, plain.after?.pass]).toEqual([1, 2]);
        expect(plain.fixed).toEqual(['No hour in the message']);
        expect(back.broke).toEqual(['No hour in the message']);
    });

    test('counts the recordings that are older than the prompt', () => {
        const prompt = (text: string) => ({ id: 'plain', label: 'LLM only', prompt: text });
        const run = (caseId: string, ms: number) => ({
            case: caseId,
            variant: 'plain',
            steps: [{ title: 'Draft', ms }],
        });
        const entry = { version: 1, author: 'agent', note: null, at: '', settings: 0, cases: [] };
        const history: LabHistory = {
            parts: [{}, prompt('old'), prompt('new'), run('a', 1), run('b', 1), run('a', 2)],
            entries: [
                { ...entry, variants: [1], runs: [3, 4] },
                { ...entry, variants: [2], runs: [3, 4] },
                { ...entry, variants: [2], runs: [5, 4] },
            ],
        };

        expect(staleRuns(history, 'plain')).toBe(1);
        expect(staleRuns({ ...history, entries: history.entries.slice(0, 2) }, 'plain')).toBe(2);
        expect(staleRuns({ ...history, entries: history.entries.slice(0, 1) }, 'plain')).toBe(0);
    });

    test('compares texts line by line', () => {
        expect(diffLines('a\nb\nc', 'a\nc\nd').map(({ kind, text }) => `${kind} ${text}`)).toEqual([
            'same a',
            'del b',
            'same c',
            'add d',
        ]);
        expect(diffLines('', 'a')).toEqual([{ kind: 'add', text: 'a' }]);
    });
});
