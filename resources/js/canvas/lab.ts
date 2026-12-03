import type {
    AgentLabBlock,
    LabAsk,
    LabCase,
    LabCell,
    LabHistory,
    LabHistoryEntry,
    LabOption,
    LabRun,
    LabValues,
    LabVariant,
} from './types';

export type Cutoffs = Record<string, number>;

export interface LabSignal {
    id: string;
    label: string;
    value: number;
    cutoff: number;
    low: boolean;
}

export interface DecidedRow {
    values: LabValues;
    note?: string;
    signals: LabSignal[];
    held: boolean;
    right: boolean | null;
}

export interface OpenAsk {
    text: string;
    options: LabOption[];
    why: string;
}

export interface Decision {
    run: LabRun | undefined;
    rows: DecidedRow[];
    written: LabValues[];
    asks: OpenAsk[];
    wrong: number;
    ms: number;
    tokensIn: number;
    tokensOut: number;
    verdict: Verdict;
}

/** `pass` and `fail` against the answer key; `open` without one; `missing` without a run. */
export interface Verdict {
    state: 'pass' | 'fail' | 'open' | 'missing';
    reasons: string[];
}

export interface Score {
    pass: number;
    total: number;
    /** Verdict state by case id. */
    cases: Record<string, Verdict['state']>;
}

export const recordedCutoffs = (lab: AgentLabBlock): Cutoffs =>
    Object.fromEntries((lab.cutoffs ?? []).map((cutoff) => [cutoff.id, cutoff.value]));

export const runOf = (lab: AgentLabBlock, caseId: string, variantId: string): LabRun | undefined =>
    lab.runs?.find((run) => run.case === caseId && run.variant === variantId);

export function cellText(cell: LabCell | undefined, suffix = ''): string {
    if (cell === null || cell === undefined || cell === '') return 'empty';
    return `${String(cell)}${suffix}`;
}

export const rowText = (lab: AgentLabBlock, values: LabValues): string =>
    lab.columns.map((column) => cellText(values[column.key], column.suffix)).join(', ');

const sameCell = (a: LabCell | undefined, b: LabCell | undefined): boolean => {
    const left = a ?? '';
    const right = b ?? '';
    const bothNumeric = left !== '' && right !== '' && !Number.isNaN(Number(left)) && !Number.isNaN(Number(right));
    return bothNumeric ? Number(left) === Number(right) : String(left) === String(right);
};

const rowMatches = (row: LabValues, expected: LabValues): boolean =>
    Object.keys(expected).every((key) => sameCell(row[key], expected[key]));

interface KeyMatch {
    matched: boolean[];
    missing: LabValues[];
}

/** Pairs each written row with at most one row of the answer key, the strictest rows of the key first. */
function matchRows(written: LabValues[], expected: LabValues[]): KeyMatch {
    const candidates = expected.map((row) => written.flatMap((other, i) => (rowMatches(other, row) ? [i] : [])));
    const holder = new Map<number, number>();
    const assign = (key: number, seen: Set<number>): boolean =>
        candidates[key].some((i) => {
            if (seen.has(i)) return false;
            seen.add(i);
            const current = holder.get(i);
            const free = current === undefined || assign(current, seen);
            if (free) holder.set(i, key);
            return free;
        });
    const missing = expected.filter((_, key) => !assign(key, new Set()));
    return { matched: written.map((_, i) => holder.has(i)), missing };
}

function askOf(ask: LabAsk, why: string): OpenAsk {
    return { text: ask.text, options: ask.options ?? [], why };
}

export function decide(lab: AgentLabBlock, scene: LabCase, variant: LabVariant, cutoffs: Cutoffs): Decision {
    const run = runOf(lab, scene.id, variant.id);
    const obeyed = (lab.cutoffs ?? []).filter((cutoff) => variant.cutoffs?.includes(cutoff.id));
    const rows: DecidedRow[] = (run?.rows ?? []).map((row) => {
        const signals = obeyed
            .filter((cutoff) => row.signals?.[cutoff.id] !== undefined)
            .map((cutoff) => {
                const value = row.signals?.[cutoff.id] ?? 0;
                const limit = cutoffs[cutoff.id] ?? cutoff.value;
                return { id: cutoff.id, label: cutoff.label, value, cutoff: limit, low: value < limit };
            });
        return {
            values: row.values,
            note: row.note,
            signals,
            held: signals.some((signal) => signal.low),
            right: null,
        };
    });

    const writtenRows = rows.filter((row) => !row.held);
    const written = writtenRows.map((row) => row.values);
    const heldAsks = rows.flatMap((row, i) => {
        if (!row.held) return [];
        const low = row.signals.filter((signal) => signal.low).map((signal) => signal.label.toLowerCase());
        const why = `${low.join(' and ')} below the cutoff`;
        const ask = run?.rows?.[i].ask ?? {
            text: `Can you confirm: ${rowText(lab, row.values)}?`,
            options: [
                { label: 'Yes, that is right', values: row.values },
                { label: 'No, I will correct it', note: 'The row stays out until it is corrected.' },
            ],
        };
        return [askOf(ask, why)];
    });
    const asks = [...heldAsks, ...(run?.asks ?? []).map((ask) => askOf(ask, 'the agent always asks this'))];

    const reasons: string[] = [];
    let wrong = 0;
    if (scene.expected) {
        const { matched, missing } = matchRows(written, scene.expected.rows);
        writtenRows.forEach((row, i) => {
            row.right = matched[i];
        });
        wrong = matched.filter((hit) => !hit).length;
        if (wrong) reasons.push(`${wrong} ${wrong === 1 ? 'row' : 'rows'} not in the answer key`);
        if (missing.length) reasons.push(`${missing.length} expected ${missing.length === 1 ? 'row' : 'rows'} missing`);
        if (scene.expected.ask && !asks.length) reasons.push('it should ask');
        if (!scene.expected.ask && asks.length) reasons.push('it should not ask');
    }

    const steps = run?.steps ?? [];
    const sum = (pick: (step: (typeof steps)[number]) => number | undefined) =>
        steps.reduce((total, step) => total + (pick(step) ?? 0), 0);
    const state = !run ? 'missing' : !scene.expected ? 'open' : reasons.length ? 'fail' : 'pass';

    return {
        run,
        rows,
        written,
        asks,
        wrong,
        ms: sum((step) => step.ms),
        tokensIn: sum((step) => step.tokens_in),
        tokensOut: sum((step) => step.tokens_out),
        verdict: { state, reasons: run ? reasons : ['no recording'] },
    };
}

/** How many cases with an answer key and a recording the variant gets right. */
export function score(lab: AgentLabBlock, variant: LabVariant, cutoffs: Cutoffs): Score {
    const cases = Object.fromEntries(
        lab.cases.map((scene) => [scene.id, decide(lab, scene, variant, cutoffs).verdict.state]),
    );
    const states = Object.values(cases);
    const pass = states.filter((state) => state === 'pass').length;
    return { pass, total: pass + states.filter((state) => state === 'fail').length, cases };
}

export function labAt(history: LabHistory, entry: LabHistoryEntry): AgentLabBlock {
    const part = (index: number) => history.parts[index];
    return {
        ...(part(entry.settings) as AgentLabBlock),
        variants: entry.variants.map((i) => part(i) as LabVariant),
        cases: entry.cases.map((i) => part(i) as LabCase),
        runs: entry.runs.map((i) => part(i) as LabRun),
    };
}

export interface VariantShift {
    id: string;
    label: string;
    before: Score | null;
    after: Score | null;
    fixed: string[];
    broke: string[];
}

/** How each variant scores on both sides, with the cutoffs each side recorded. */
export function shifts(before: AgentLabBlock | null, after: AgentLabBlock): VariantShift[] {
    const ids = [
        ...after.variants.map((variant) => variant.id),
        ...(before?.variants ?? [])
            .map((variant) => variant.id)
            .filter((id) => after.variants.every((variant) => variant.id !== id)),
    ];
    const scoreIn = (lab: AgentLabBlock | null, id: string) => {
        const variant = lab?.variants.find((candidate) => candidate.id === id);
        return lab && variant ? score(lab, variant, recordedCutoffs(lab)) : null;
    };
    const titleOf = (id: string) =>
        [...after.cases, ...(before?.cases ?? [])].find((scene) => scene.id === id)?.title ?? id;

    return ids.map((id) => {
        const old = scoreIn(before, id);
        const now = scoreIn(after, id);
        const flipped = (from: string, to: string) =>
            old && now
                ? Object.keys(now.cases)
                      .filter((key) => old.cases[key] === from && now.cases[key] === to)
                      .map(titleOf)
                : [];
        const label = [...after.variants, ...(before?.variants ?? [])].find((variant) => variant.id === id)?.label;
        return {
            id,
            label: label ?? id,
            before: old,
            after: now,
            fixed: flipped('fail', 'pass'),
            broke: flipped('pass', 'fail'),
        };
    });
}

/** How many recordings of the variant are from before its prompt last changed. */
export function staleRuns(history: LabHistory, variantId: string): number {
    const part = (index: number) => history.parts[index];
    const promptIn = (entry: LabHistoryEntry) =>
        entry.variants.map((i) => part(i) as LabVariant).find((variant) => variant.id === variantId)?.prompt;
    const { entries } = history;
    const changed = entries.findLastIndex(
        (entry, i) => i > 0 && promptIn(entries[i - 1]) !== undefined && promptIn(entries[i - 1]) !== promptIn(entry),
    );
    if (changed < 0) return 0;
    const old = new Set(entries[changed - 1].runs);
    return entries[entries.length - 1].runs.filter((i) => old.has(i) && (part(i) as LabRun).variant === variantId)
        .length;
}

export type LineChange = { kind: 'same' | 'add' | 'del'; text: string };
const DIFF_CELLS = 1_000_000;

/** Line by line difference (longest common subsequence). Very long texts come back as one swap. */
export function diffLines(before: string, after: string): LineChange[] {
    const a = before === '' ? [] : before.split('\n');
    const b = after === '' ? [] : after.split('\n');
    const all = (lines: string[], kind: LineChange['kind']) => lines.map((text): LineChange => ({ kind, text }));
    if (a.length * b.length > DIFF_CELLS) return [...all(a, 'del'), ...all(b, 'add')];

    const width = b.length + 1;
    const longest = new Uint32Array((a.length + 1) * width);
    for (let i = a.length - 1; i >= 0; i--) {
        for (let j = b.length - 1; j >= 0; j--) {
            longest[i * width + j] =
                a[i] === b[j]
                    ? longest[(i + 1) * width + j + 1] + 1
                    : Math.max(longest[(i + 1) * width + j], longest[i * width + j + 1]);
        }
    }

    const changes: LineChange[] = [];
    let i = 0;
    let j = 0;
    while (i < a.length && j < b.length) {
        if (a[i] === b[j]) {
            changes.push({ kind: 'same', text: a[i] });
            i++;
            j++;
        } else if (longest[(i + 1) * width + j] >= longest[i * width + j + 1]) {
            changes.push({ kind: 'del', text: a[i++] });
        } else {
            changes.push({ kind: 'add', text: b[j++] });
        }
    }
    return [...changes, ...all(a.slice(i), 'del'), ...all(b.slice(j), 'add')];
}

export interface LabChange {
    kind: 'added' | 'removed' | 'changed';
    part: 'cutoff' | 'variant' | 'case' | 'run' | 'settings';
    label: string;
    /** Fields that differ, as text on both sides. */
    fields: { name: string; before: string; after: string }[];
}

const LABELS: Record<string, string> = { expected: 'answer key', rows: 'drafted rows', text: 'description' };

const shown = (value: unknown): string => {
    if (value === undefined) return '';
    return typeof value === 'string' ? value : JSON.stringify(value, null, 2);
};

/** Compares JSON values whatever the order of their keys. */
const canonical = (value: unknown): string =>
    JSON.stringify(value, (_, node: unknown) =>
        typeof node === 'object' && node !== null && !Array.isArray(node)
            ? Object.fromEntries(Object.entries(node).sort(([a], [b]) => (a < b ? -1 : 1)))
            : node,
    ) ?? '';

function changedFields(before: object, after: object): LabChange['fields'] {
    const old = before as Record<string, unknown>;
    const now = after as Record<string, unknown>;
    return [...new Set([...Object.keys(old), ...Object.keys(now)])]
        .filter((key) => canonical(old[key]) !== canonical(now[key]))
        .map((key) => ({ name: LABELS[key] ?? key, before: shown(old[key]), after: shown(now[key]) }));
}

function diffList<T extends object>(
    part: LabChange['part'],
    before: T[],
    after: T[],
    keyOf: (item: T) => string,
    labelOf: (item: T) => string,
): LabChange[] {
    const old = new Map(before.map((item) => [keyOf(item), item]));
    const now = new Map(after.map((item) => [keyOf(item), item]));
    const current = after.flatMap((item): LabChange[] => {
        const previous = old.get(keyOf(item));
        if (!previous) return [{ kind: 'added', part, label: labelOf(item), fields: [] }];
        const fields = changedFields(previous, item);
        return fields.length ? [{ kind: 'changed', part, label: labelOf(item), fields }] : [];
    });
    const removed = before
        .filter((item) => !now.has(keyOf(item)))
        .map((item): LabChange => ({ kind: 'removed', part, label: labelOf(item), fields: [] }));
    return [...current, ...removed];
}

const PART_KEYS = new Set(['variants', 'cases', 'runs', 'cutoffs']);
const settingsOf = (lab: AgentLabBlock): object =>
    Object.fromEntries(Object.entries(lab).filter(([key]) => !PART_KEYS.has(key)));

/** What is different from one version of the lab to another, the settings first. */
export function diffLabs(before: AgentLabBlock, after: AgentLabBlock): LabChange[] {
    const named = (list: { id: string }[], id: string, field: 'title' | 'label') =>
        (list.find((item) => item.id === id) as Record<string, string> | undefined)?.[field] ?? id;
    const runLabel = (run: LabRun) =>
        `${named([...after.cases, ...before.cases], run.case, 'title')} / ${named([...after.variants, ...before.variants], run.variant, 'label')}`;
    const settings = changedFields(settingsOf(before), settingsOf(after));

    return [
        ...(settings.length
            ? [{ kind: 'changed' as const, part: 'settings' as const, label: 'Lab settings', fields: settings }]
            : []),
        ...diffList(
            'cutoff',
            before.cutoffs ?? [],
            after.cutoffs ?? [],
            (item) => item.id,
            (item) => item.label,
        ),
        ...diffList(
            'variant',
            before.variants,
            after.variants,
            (item) => item.id,
            (item) => item.label,
        ),
        ...diffList(
            'case',
            before.cases,
            after.cases,
            (item) => item.id,
            (item) => item.title,
        ),
        ...diffList('run', before.runs ?? [], after.runs ?? [], (item) => `${item.case}\n${item.variant}`, runLabel),
    ];
}

/** "1 case added, 2 runs changed": one line for the timeline. */
export function summarize(changes: LabChange[]): string {
    const groups = new Map<string, number>();
    changes.forEach(({ part, kind }) => groups.set(`${part} ${kind}`, (groups.get(`${part} ${kind}`) ?? 0) + 1));
    return [...groups]
        .map(([group, n]) => {
            const [part, kind] = group.split(' ');
            if (part === 'settings') return 'settings changed';
            return `${n} ${part}${n === 1 ? '' : 's'} ${kind}`;
        })
        .join(', ');
}
