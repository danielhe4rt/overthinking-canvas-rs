import type {
    Coverage,
    CoverageItem,
    Decision,
    Decisions,
    Freeze,
    Spec,
    SpecScenario,
    TimelineEvent,
    TimelineKind,
    Verdict,
} from '@/types/specs';

export type Tally = { in: number; out: number; doubt: number; open: number; total: number };

export type SpecStatus = 'open' | 'mixed' | 'doubt' | 'accepted' | 'out';

export type WorkKind = 'keep' | 'finish' | 'build' | 'remove' | 'none' | 'decide' | 'review';

export type Filter = 'all' | 'open' | 'doubt' | 'gaps';

export type Module = { name: string; specs: Spec[] };

export const anchorOf = (spec: Spec, item: { id: string }) => `${spec.id}/${item.id}`;

export function modulesOf(specs: Spec[]): Module[] {
    const modules = new Map<string, Module>();

    for (const spec of specs) {
        const module = modules.get(spec.module) ?? { name: spec.module, specs: [] };

        module.specs.push(spec);
        modules.set(spec.module, module);
    }

    return [...modules.values()];
}

export function tally(specs: Spec[], decisions: Decisions): Tally {
    const counts: Tally = { in: 0, out: 0, doubt: 0, open: 0, total: 0 };

    for (const spec of specs) {
        for (const scenario of spec.scenarios) {
            counts[decisions[anchorOf(spec, scenario)]?.verdict ?? 'open']++;
            counts.total++;
        }
    }

    return counts;
}

export function specStatus(spec: Spec, decisions: Decisions): SpecStatus {
    const counts = tally([spec], decisions);

    if (counts.doubt > 0) return 'doubt';
    if (counts.open === counts.total) return 'open';
    if (counts.open > 0) return 'mixed';

    return counts.out === counts.total ? 'out' : 'accepted';
}

export function coverageOf(coverage: Record<string, CoverageItem>, anchor: string): CoverageItem | null {
    return coverage[anchor] ?? null;
}

const work: Record<string, [WorkKind, string]> = {
    'in:implemented': ['keep', 'Keep'],
    'in:partial': ['finish', 'Finish'],
    'in:missing': ['build', 'Build'],
    'out:implemented': ['remove', 'Remove'],
    'out:partial': ['remove', 'Remove'],
    'out:missing': ['none', 'Nothing'],
};

/** What a verdict asks of the code. A scenario the agent did not check counts as missing. */
export function workFor(coverage: Coverage | null, decision: Decision | undefined): { kind: WorkKind; label: string } {
    if (!decision) return { kind: 'review', label: 'Review' };
    if (decision.verdict === 'doubt') return { kind: 'decide', label: 'Decide' };

    const [kind, label] = work[`${decision.verdict}:${coverage ?? 'missing'}`];

    return { kind, label };
}

export const normalizeTag = (tag: string) => (tag.startsWith('@') ? tag : `@${tag}`);

export function scopeTag(decision: Decision | undefined, release: string): string | null {
    if (decision?.verdict === 'in') return normalizeTag(release);
    if (decision?.verdict === 'out') return decision.reason === 'discard' ? '@discard' : '@backlog';

    return null;
}

export type TagKind = 'in' | 'backlog' | 'out' | 'tag';

export function tagKind(tag: string, releases: string[] = []): TagKind {
    if (tag === '@backlog') return 'backlog';
    if (tag === '@discard') return 'out';
    if (/^@v\d+(\.\d+)*$/.test(tag) || releases.some((release) => normalizeTag(release) === tag)) return 'in';

    return 'tag';
}

const isScopeTag = (tag: string, releases: string[]) => tagKind(tag, releases) !== 'tag';

/** The tag line of a scenario without its scope tag: `@S2 @RN-01` plus any other tag the file has. */
export function baseTags(scenario: SpecScenario, releases: string[] = []): string[] {
    const own = [normalizeTag(scenario.id), ...scenario.rules.map(normalizeTag)];
    const extra = scenario.tags.map(normalizeTag).filter((tag) => !own.includes(tag) && !isScopeTag(tag, releases));

    return [...own, ...extra];
}

/** The tags shown on a scenario card: the frozen scope tag wins over the one written in the file. */
export function scenarioTags(spec: Spec, scenario: SpecScenario, freeze: Freeze | null): string[] {
    const releases = freeze ? [freeze.release] : [];
    const frozen = freeze?.tags[anchorOf(spec, scenario)];
    const written = scenario.tags.map(normalizeTag).find((tag) => isScopeTag(tag, releases));
    const scope = frozen ? normalizeTag(frozen) : written;

    return scope ? [...baseTags(scenario, releases), scope] : baseTags(scenario, releases);
}

export type DiffLine = { anchor: string; before: string; after: string };

export type FileDiff = { spec: string; path: string; lines: DiffLine[] };

export type FreezePlan = { files: FileDiff[]; changes: number; doubts: string[] };

export const featurePath = (spec: Spec) => `${spec.folder.replace(/\/$/, '')}/scenarios.feature`;

/** The tag lines a freeze would rewrite, per scenarios.feature. Doubts change nothing and block the freeze. */
export function planFreeze(specs: Spec[], decisions: Decisions, freeze: Freeze | null, release: string): FreezePlan {
    const releases = [release, ...(freeze ? [freeze.release] : [])];
    const files: FileDiff[] = [];
    const doubts: string[] = [];

    for (const spec of specs) {
        const lines: DiffLine[] = [];

        for (const scenario of spec.scenarios) {
            const anchor = anchorOf(spec, scenario);
            const decision = decisions[anchor];

            if (decision?.verdict === 'doubt') {
                doubts.push(anchor);
                continue;
            }

            const previous = freeze?.tags[anchor] ? normalizeTag(freeze.tags[anchor]) : null;
            const next = scopeTag(decision, release);

            if (previous !== next) {
                const base = baseTags(scenario, releases);
                const line = (tag: string | null) => `    ${(tag ? [...base, tag] : base).join(' ')}`;

                lines.push({ anchor, before: line(previous), after: line(next) });
            }
        }

        if (lines.length > 0) {
            files.push({ spec: spec.id, path: featurePath(spec), lines });
        }
    }

    return { files, doubts, changes: files.reduce((sum, file) => sum + file.lines.length, 0) };
}

export function nextRelease(freeze: Freeze | null): string {
    if (!freeze) return 'v1';

    const number = /^v(\d+)$/.exec(freeze.release)?.[1];

    return number ? `v${Number(number) + 1}` : freeze.release;
}

export function hasCodeGap(spec: Spec, coverage: Record<string, CoverageItem>): boolean {
    return spec.scenarios.some((scenario) => coverageOf(coverage, anchorOf(spec, scenario))?.status !== 'implemented');
}

export function matchesFilter(
    spec: Spec,
    filter: Filter,
    decisions: Decisions,
    coverage: Record<string, CoverageItem>,
): boolean {
    if (filter === 'open') return tally([spec], decisions).open > 0;
    if (filter === 'doubt') return specStatus(spec, decisions) === 'doubt';
    if (filter === 'gaps') return hasCodeGap(spec, coverage);

    return true;
}

/** The next spec after `current`, wrapping around, that still has a scenario without a verdict. */
export function nextOpenSpec(specs: Spec[], current: string, decisions: Decisions): Spec | null {
    const start = specs.findIndex((spec) => spec.id === current);
    const ordered = [...specs.slice(start + 1), ...specs.slice(0, Math.max(start, 0))];

    return ordered.find((spec) => tally([spec], decisions).open > 0) ?? null;
}

export function commonDir(paths: string[]): string {
    if (paths.length === 0) return '';

    const split = paths.map((path) => path.split('/').filter(Boolean));
    const shared: string[] = [];

    for (let index = 0; index < split[0].length; index++) {
        const segment = split[0][index];
        const everyPathHasIt = split.every((parts) => parts[index] === segment);

        if (!everyPathHasIt) break;
        shared.push(segment);
    }

    return shared.join('/');
}

/** Where the specs of a module live: the folder their spec folders share. */
export function moduleDir(module: Module): string {
    const parents = module.specs.map((spec) => spec.folder.split('/').slice(0, -1).join('/'));

    return commonDir(parents);
}

export type TreeNode = { name: string; path: string; file: boolean; children: TreeNode[] };

/** A folder tree from file paths, in the order the paths come. */
export function buildTree(paths: string[]): TreeNode[] {
    const root: TreeNode = { name: '', path: '', file: false, children: [] };

    for (const path of paths) {
        const parts = path.split('/').filter(Boolean);
        let node = root;

        parts.forEach((name, index) => {
            const isFile = index === parts.length - 1;
            const childPath = parts.slice(0, index + 1).join('/');
            let child = node.children.find((candidate) => candidate.name === name && candidate.file === isFile);

            if (!child) {
                child = { name, path: childPath, file: isFile, children: [] };
                node.children.push(child);
            }

            node = child;
        });
    }

    return root.children;
}

export function fileLines(text: string): string[] {
    return text.replace(/\r\n?/g, '\n').replace(/\n$/, '').split('\n');
}

export type TokenKind = 'kw' | 'str' | 'tag' | 'dim' | 'key' | 'h' | 'id' | 'code' | 'in' | 'backlog' | 'out';

export type Token = { text: string; kind?: TokenKind };

const featureKeyword =
    /^(\s*)(Feature:|Background:|Scenario Outline:|Scenario:|Examples:|Given|When|Then|And|But|In order to|As an?|I want)(?=\s|$)/;

export function highlightFeatureLine(raw: string, releases: string[] = []): Token[] {
    const tokens: Token[] = [];
    let rest = raw;
    const keyword = featureKeyword.exec(raw);

    if (keyword) {
        if (keyword[1]) tokens.push({ text: keyword[1] });
        tokens.push({ text: keyword[2], kind: 'kw' });
        rest = raw.slice(keyword[0].length);
    }

    const pattern = /"[^"]*"|(?<=^|\s)@[\w.-]+/g;
    let last = 0;

    for (const match of rest.matchAll(pattern)) {
        const at = match.index ?? 0;

        if (at > last) tokens.push({ text: rest.slice(last, at) });

        const text = match[0];

        tokens.push({ text, kind: text.startsWith('"') ? 'str' : tagKind(text, releases) });
        last = at + text.length;
    }

    if (last < rest.length) tokens.push({ text: rest.slice(last) });

    return tokens;
}

function markdownLine(raw: string): Token[] {
    if (/^#{1,6} /.test(raw)) return [{ text: raw, kind: 'h' }];

    if (raw.startsWith('|')) {
        return raw
            .split(/(\|)/)
            .filter(Boolean)
            .map((text) => (text === '|' ? { text, kind: 'dim' } : { text }));
    }

    const rule = /\*\*(RN-\d+)\*\*/.exec(raw);

    if (!rule) return [{ text: raw }];

    const at = rule.index;

    return [
        ...(at > 0 ? [{ text: raw.slice(0, at) }] : []),
        { text: '**', kind: 'dim' },
        { text: rule[1], kind: 'id' },
        { text: '**', kind: 'dim' },
        ...(at + rule[0].length < raw.length ? [{ text: raw.slice(at + rule[0].length) }] : []),
    ];
}

export function highlightMarkdown(lines: string[]): Token[][] {
    const closesFront = lines[0] === '---' ? lines.indexOf('---', 1) : -1;
    let fence = false;

    return lines.map((raw, index) => {
        if (closesFront > 0 && index <= closesFront) {
            if (index === 0 || index === closesFront) return [{ text: raw, kind: 'dim' }];

            const key = /^(\w+):/.exec(raw);

            return key ? [{ text: key[1], kind: 'key' }, { text: raw.slice(key[1].length) }] : [{ text: raw }];
        }

        if (raw.startsWith('```')) {
            fence = !fence;

            return [{ text: raw, kind: 'dim' }];
        }

        return fence ? [{ text: raw, kind: 'code' }] : markdownLine(raw);
    });
}

export type LineMap = { from: number; to: number; label: string; target: string };

const sections: Record<string, [string, string]> = {
    Why: ['Why', 'why'],
    Roles: ['Roles', 'roles'],
    Rules: ['Business rules', 'rules'],
    Flow: ['Flow', 'flow'],
    'Out of scope': ['Out of scope', 'oos'],
};

function lastFilled(lines: string[], from: number, to: number): number {
    let end = to;

    while (end > from && lines[end].trim() === '') end--;

    return end;
}

/** Line ranges of spec.md, 1-based, and the part of the page each one fills. */
export function specMdMap(lines: string[]): LineMap[] {
    const map: LineMap[] = [];
    const closesFront = lines[0] === '---' ? lines.indexOf('---', 1) : -1;

    if (closesFront > 0) {
        map.push({ from: 1, to: closesFront + 1, label: 'Sidebar and header', target: 'top' });
    }

    const headings = lines.flatMap((line, index) => (line.startsWith('## ') ? [index] : []));

    headings.forEach((start, position) => {
        const section = sections[lines[start].slice(3).trim()];
        const next = headings[position + 1] ?? lines.length;

        if (section) {
            map.push({
                from: start + 1,
                to: lastFilled(lines, start, next - 1) + 1,
                label: section[0],
                target: section[1],
            });
        }
    });

    return map;
}

/** Line ranges of scenarios.feature: the story, then one range per scenario with its tag line. */
export function featureMap(lines: string[]): LineMap[] {
    const starts = lines.flatMap((line, index) => {
        if (!/^\s*Scenario( Outline)?:/.test(line)) return [];

        return [index > 0 && lines[index - 1].trim().startsWith('@') ? index - 1 : index];
    });
    const map: LineMap[] = [];

    if (starts.length === 0 || starts[0] > 0) {
        const end = lastFilled(lines, 0, (starts[0] ?? lines.length) - 1);

        map.push({ from: 1, to: end + 1, label: 'Story under Why', target: 'why' });
    }

    starts.forEach((start, position) => {
        const end = lastFilled(lines, start, (starts[position + 1] ?? lines.length) - 1);
        const block = lines.slice(start, end + 1);
        const id = /(?<=^|\s)@(S\d+)\b/.exec(block[0])?.[1] ?? null;
        const title = block.find((line) => /^\s*Scenario/.test(line))?.replace(/^\s*Scenario( Outline)?:\s*/, '') ?? '';

        map.push({
            from: start + 1,
            to: end + 1,
            label: id ? `${id} ${title}` : title,
            target: id ? `sc-${id}` : 'scenarios',
        });
    });

    return map;
}

export function rolesMdMap(lines: string[]): LineMap[] {
    const first = lines.findIndex((line) => line.startsWith('|'));

    if (first < 0) return [];

    let last = first;

    while (last + 1 < lines.length && lines[last + 1].startsWith('|')) last++;

    return [{ from: first + 1, to: last + 1, label: 'Role cards in every spec', target: 'roles' }];
}

export type TimelineEntry = TimelineEvent & { time: Date; dayOnly: boolean };

export type EventGroup = 'created' | 'changed' | 'checked' | 'decisions';

const kindOrder: Record<TimelineKind, number> = {
    created: 0,
    changed: 1,
    checked: 2,
    decided: 3,
    cleared: 4,
    answered: 5,
};

export const groupOf = (kind: TimelineKind): EventGroup =>
    kind === 'decided' || kind === 'cleared' || kind === 'answered' ? 'decisions' : kind;

/** A repo time has no offset and reads as local time. A bare day sorts at the end of that day. */
export function parseAt(at: string): { time: Date; dayOnly: boolean } {
    if (/^\d{4}-\d{2}-\d{2}$/.test(at)) return { time: new Date(`${at}T23:59:59`), dayOnly: true };

    return { time: new Date(at), dayOnly: false };
}

export function sortTimeline(events: TimelineEvent[]): TimelineEntry[] {
    return events
        .map((event) => ({ ...event, ...parseAt(event.at) }))
        .filter((entry) => !Number.isNaN(entry.time.getTime()))
        .sort(
            (left, right) =>
                left.time.getTime() - right.time.getTime() ||
                kindOrder[left.kind] - kindOrder[right.kind] ||
                (left.spec ?? '').localeCompare(right.spec ?? ''),
        );
}

const pad = (value: number) => String(value).padStart(2, '0');

export const dayKey = (date: Date) => `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;

/** Every local day from the first entry to the last, the empty ones included. */
export function timelineDays(entries: TimelineEntry[]): string[] {
    if (entries.length === 0) return [];

    const last = dayKey(entries[entries.length - 1].time);
    const day = new Date(entries[0].time);
    const days: string[] = [];

    day.setHours(12, 0, 0, 0);
    while (days.length < 3660) {
        const key = dayKey(day);

        days.push(key);
        if (key === last) break;
        day.setDate(day.getDate() + 1);
    }

    return days;
}

/** A check covers every module, so the module filter keeps it. */
export function filterTimeline(
    entries: TimelineEntry[],
    module: string | null,
    groups: Set<EventGroup>,
    moduleOf: Record<string, string>,
): TimelineEntry[] {
    return entries.filter((entry) => {
        const inModule = module === null || entry.kind === 'checked' || moduleOf[entry.spec ?? ''] === module;

        return inModule && groups.has(groupOf(entry.kind));
    });
}

/** The scenarios specified up to each entry, counting the scenarios each spec has today. */
export function scenarioTotals(entries: TimelineEntry[], scenariosOf: Record<string, number>): number[] {
    let total = 0;

    return entries.map((entry) => {
        if (entry.kind === 'created') total += scenariosOf[entry.spec ?? ''] ?? 0;

        return total;
    });
}

/** The verdict of each anchor after replaying the decision log up to `index`. */
export function verdictsAsOf(entries: TimelineEntry[], index: number): Record<string, Verdict> {
    const verdicts: Record<string, Verdict> = {};

    for (const entry of entries.slice(0, index + 1)) {
        if (!entry.anchor) continue;
        if (entry.kind === 'decided' && entry.verdict) verdicts[entry.anchor] = entry.verdict;
        if (entry.kind === 'cleared') delete verdicts[entry.anchor];
    }

    return verdicts;
}
