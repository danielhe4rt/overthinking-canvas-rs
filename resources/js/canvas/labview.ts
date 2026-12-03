import { esc, md } from './blocks';
import {
    cellText,
    decide,
    diffLabs,
    diffLines,
    labAt,
    recordedCutoffs,
    rowText,
    score,
    shifts,
    staleRuns,
    summarize,
} from './lab';
import type { Cutoffs, Decision, LabChange, LineChange, Score, VariantShift, Verdict } from './lab';
import type {
    AgentLabBlock,
    LabCase,
    LabHistory,
    LabHistoryEntry,
    LabOption,
    LabStep,
    LabValues,
    LabVariant,
} from './types';

export const LAB_HEIGHT = 860;
const TYPING_MS = 650;

const TABS = {
    path: 'Path',
    answers: 'Answers',
    prompt: 'Prompt',
    raw: 'Raw',
    compare: 'Compare',
    board: 'Scoreboard',
    history: 'History',
} as const;
type Tab = keyof typeof TABS;

export interface LabState {
    caseId: string;
    variantId: string;
    cutoffs: Cutoffs;
    tab: Tab;
    replies: LabOption[];
    typing: boolean;
    noticed: boolean;
    against: string;
    from: number;
    to: number;
}

interface Scene {
    lab: AgentLabBlock;
    pointer: string;
    state: LabState;
    history: LabHistory;
    scene: LabCase;
    variant: LabVariant;
    decision: Decision;
}

export const NO_HISTORY: LabHistory = { parts: [], entries: [] };

const before = (lab: AgentLabBlock, variantId: string): string => {
    const index = lab.variants.findIndex((variant) => variant.id === variantId);
    return lab.variants[index - 1]?.id ?? lab.variants.find((variant) => variant.id !== variantId)?.id ?? '';
};

/** Opens on the last variant, at the first case it gets wrong. */
export function initialState(lab: AgentLabBlock, history: LabHistory = NO_HISTORY): LabState {
    const variant = lab.variants[lab.variants.length - 1];
    const cutoffs = recordedCutoffs(lab);
    const { cases } = score(lab, variant, cutoffs);
    const first = lab.cases.find((scene) => cases[scene.id] === 'fail') ?? lab.cases[0];
    const last = history.entries.length - 1;
    return {
        caseId: first.id,
        variantId: variant.id,
        cutoffs,
        tab: 'path',
        replies: [],
        typing: false,
        noticed: false,
        against: before(lab, variant.id),
        from: Math.max(0, last - 1),
        to: Math.max(0, last),
    };
}

function sceneOf(lab: AgentLabBlock, pointer: string, state: LabState, history: LabHistory): Scene {
    const scene = lab.cases.find((candidate) => candidate.id === state.caseId) ?? lab.cases[0];
    const variant = lab.variants.find((candidate) => candidate.id === state.variantId) ?? lab.variants[0];
    return { lab, pointer, state, history, scene, variant, decision: decide(lab, scene, variant, state.cutoffs) };
}

const at = (pointer: string) => ` data-anchor="${esc(pointer)}"`;
const act = (name: string, value: string | number = '') =>
    ` data-lab-act="${name}" data-value="${esc(value)}" data-key="${esc(`${name}:${value}`)}"`;
const chip = (tone: string, text: string) => `<span class="lab-chip ${tone}">${esc(text)}</span>`;
const seconds = (ms: number) => `${(ms / 1000).toFixed(1)} s`;
const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`;
const lines = (text: string) => esc(text).replace(/\n/g, '<br>');
const usedCutoffs = ({ lab, variant }: Scene) =>
    (lab.cutoffs ?? []).filter((cutoff) => variant.cutoffs?.includes(cutoff.id));

const VERDICT: Record<Verdict['state'], { tone: string; word: string; mark: string }> = {
    pass: { tone: 'ok', word: 'right', mark: '✓' },
    fail: { tone: 'bad', word: 'wrong', mark: '✕' },
    open: { tone: 'mute', word: 'no answer key', mark: '–' },
    missing: { tone: 'mute', word: 'not recorded', mark: '·' },
};

/** The net of fixed and broken cases: a new case is not a gain. */
function delta(shift: VariantShift | undefined): string {
    const gain = shift ? shift.fixed.length - shift.broke.length : 0;
    if (gain === 0) return '';
    return `<i class="lab-delta ${gain > 0 ? 'up' : 'down'}">${gain > 0 ? '+' : '−'}${Math.abs(gain)}</i>`;
}

const scoreText = (value: Score | null) => (value ? `${value.pass}/${value.total}` : '–');

/* The phone */

function feedHtml(s: Scene): string {
    const { decision, state, scene } = s;
    const person = scene.messages
        .map(
            (message) =>
                `<div class="lab-msg in">${lines(message.text)}${message.time ? `<time>${esc(message.time)}</time>` : ''}</div>`,
        )
        .join('');
    if (state.typing) return `${person}<div class="lab-typing" aria-label="typing"><i></i><i></i><i></i></div>`;

    const said = (text: string) => `<div class="lab-msg out">${lines(text)}</div>`;
    const system = (text: string) => `<p class="lab-sys">${esc(text)}</p>`;
    const asks = decision.asks;
    const answered = state.replies
        .map(
            (reply, i) =>
                `${said(asks[i]?.text ?? '')}<div class="lab-msg in">${esc(reply.label)}</div>${outcome(reply)}`,
        )
        .join('');
    const open = asks[state.replies.length];
    const buttons = open?.options.length
        ? `<div class="lab-quick">${open.options.map((option, i) => `<button type="button"${act('reply', i)}>${esc(option.label)}</button>`).join('')}</div>`
        : '';
    const closing = () => {
        if (!decision.run) return system('No recording of this variant for this case.');
        if (asks.length) return '';
        return decision.run.reply ? said(decision.run.reply) : system('The recording has no reply.');
    };
    const tail = open ? `${said(open.text)}${buttons}` : closing();
    const hint = buttons ? ' Tap one of the answers.' : '';
    const notice = state.noticed ? system(`This is a recording: no model is connected.${hint}`) : '';

    function outcome(reply: LabOption): string {
        if (reply.values) return system(`Written: ${rowText(s.lab, reply.values)}`);
        return reply.note ? `<p class="lab-sys">${md(reply.note)}</p>` : system('Nothing is written.');
    }

    return `${person}${answered}${tail}${notice}`;
}

function phoneHtml(s: Scene): string {
    const agent = s.lab.agent ?? { name: 'Agent' };
    const initials = agent.initials ?? agent.name.slice(0, 1).toUpperCase();
    const restart = `<button type="button" class="lab-restart"${act('restart')}>Restart</button>`;
    return `<div class="lab-phone"><div class="lab-screen">
<div class="lab-who"><span class="lab-av" aria-hidden="true">${esc(initials)}</span><div><b>${esc(agent.name)}</b>${agent.place ? `<small>${esc(agent.place)}</small>` : ''}</div>${restart}</div>
<div class="lab-feed lab-scroll" data-part="feed" aria-live="polite">${feedHtml(s)}</div>
<form class="lab-comp"><input name="message" aria-label="Message" placeholder="Message" autocomplete="off"><button>Send</button></form>
</div></div>`;
}

function casesHtml(s: Scene): string {
    const { cases } = score(s.lab, s.variant, s.state.cutoffs);
    const options = s.lab.cases
        .map(
            (scene) =>
                `<option value="${esc(scene.id)}"${scene.id === s.scene.id ? ' selected' : ''}>${VERDICT[cases[scene.id]].mark} ${esc(plainMd(scene.title))}</option>`,
        )
        .join('');
    return `<label class="lab-pick"><span>Recorded case</span><select data-lab-select="case" data-key="case">${options}</select></label>`;
}

const plainMd = (text: string) => text.replace(/\*\*|==|~~|`/g, '').replace(/\[([^\]]+)\]\([^)]*\)/g, '$1');

/* The right column */

function headHtml(s: Scene): string {
    const { decision, scene, state, lab } = s;
    const index = lab.cases.indexOf(scene);
    const extra = state.replies.filter((reply) => reply.values).length;
    const { tone, word } = VERDICT[decision.verdict.state];
    const reasons = decision.verdict.state === 'fail' ? `: ${decision.verdict.reasons.join(', ')}` : '';
    const counters: [string, string | number, string][] = [
        ['Rows written', decision.written.length + extra, ''],
        ['Questions', decision.asks.length, decision.asks.length ? 'ask' : ''],
        ['Not in the key', scene.expected ? decision.wrong : '–', decision.wrong ? 'bad' : ''],
        ['Recorded time', decision.run ? seconds(decision.ms) : '–', ''],
    ];
    const cells = counters
        .map(([label, value, mark]) => `<div class="${mark}"><b>${esc(value)}</b><span>${label}</span></div>`)
        .join('');
    return `<div class="lab-case"${at(`${s.pointer}/cases/${index}`)}><p class="lab-title">${md(scene.title)}</p>${chip(tone, `${word}${reasons}`)}${scene.note ? `<p class="lab-mut">${md(scene.note)}</p>` : ''}</div><div class="lab-counts">${cells}</div>`;
}

function variantsHtml(s: Scene): string {
    const { lab, state, history } = s;
    const previous = history.entries.length > 1 ? labAt(history, history.entries[history.entries.length - 2]) : null;
    const recorded = recordedCutoffs(lab);
    const untouched = Object.keys(recorded).every((id) => recorded[id] === state.cutoffs[id]);
    const old = previous && untouched ? shifts(previous, lab) : [];
    const buttons = lab.variants
        .map((variant, i) => {
            const now = score(lab, variant, state.cutoffs);
            const shift = old.find((candidate) => candidate.id === variant.id);
            return `<button type="button" aria-pressed="${variant.id === s.variant.id}"${at(`${s.pointer}/variants/${i}`)}${act('variant', variant.id)}><span>${esc(variant.label)}</span><b>${scoreText(now)}</b>${delta(shift)}</button>`;
        })
        .join('');
    return `<div class="lab-seg" role="group" aria-label="Variant">${buttons}</div>${s.variant.text ? `<p class="lab-mut">${md(s.variant.text)}</p>` : ''}${staleHtml(s)}`;
}

function staleHtml({ history, variant, lab }: Scene): string {
    const stale = staleRuns(history, variant.id);
    if (!stale) return '';
    const total = lab.runs?.filter((run) => run.variant === variant.id).length ?? 0;
    return `<p class="lab-stale">${chip('ask', 'old recordings')} ${stale} of ${plural(total, 'recording')} came from an older prompt.</p>`;
}

function knobsHtml(s: Scene): string {
    const cutoffs = s.lab.cutoffs ?? [];
    if (!cutoffs.length) return '';
    const used = usedCutoffs(s);
    const sliders = cutoffs
        .map((cutoff) => {
            const idle = !used.includes(cutoff);
            const value = s.state.cutoffs[cutoff.id] ?? cutoff.value;
            return `<label class="lab-knob${idle ? ' idle' : ''}"><span>${esc(cutoff.label)} cutoff</span><output>${value}</output><input type="range" min="0" max="100" value="${value}" data-lab-cutoff="${esc(cutoff.id)}" data-key="${esc(`cutoff:${cutoff.id}`)}"${idle ? ' disabled' : ''}></label>`;
        })
        .join('');
    const note = used.length ? '' : '<p class="lab-mut">This variant has no cutoff: it writes every row.</p>';
    return `<div class="lab-sliders">${sliders}<button type="button" class="lab-reset"${act('reset')} hidden>Recorded cutoffs</button></div>${note}`;
}

const cutoffsMoved = (lab: AgentLabBlock, cutoffs: Cutoffs) =>
    (lab.cutoffs ?? []).some((cutoff) => cutoffs[cutoff.id] !== cutoff.value);

function tabsHtml(s: Scene): string {
    const badges: Partial<Record<Tab, number>> = { answers: s.decision.asks.length, history: s.history.entries.length };
    const buttons = (Object.keys(TABS) as Tab[])
        .map((tab) => {
            const badge = badges[tab] ? `<i>${badges[tab]}</i>` : '';
            return `<button type="button" role="tab" aria-selected="${tab === s.state.tab}"${act('tab', tab)}>${TABS[tab]}${badge}</button>`;
        })
        .join('');
    return `<div class="lab-tabs" role="tablist">${buttons}</div>`;
}

/* Panes */

function meter(label: string, value: number, cutoff?: number): string {
    const low = cutoff !== undefined && value < cutoff;
    const mark = cutoff === undefined ? '' : `<u style="left:${cutoff}%"></u>`;
    return `<div class="lab-sig${low ? ' low' : ''}"><span>${esc(label)}</span><span class="lab-meter"><b style="width:${value}%"></b>${mark}</span><span>${Math.round(value)}</span></div>`;
}

const step = (tone: string, title: string, side: string, body: string) =>
    `<li class="lab-step ${tone}"><header><b>${esc(title)}</b><span>${esc(side)}</span></header>${body}</li>`;
const card = (body: string) => `<div class="lab-card">${body}</div>`;

const STEP_SIDE: Record<NonNullable<LabStep['kind']>, string> = {
    llm: 'LLM',
    decisions: 'Decisions API',
    code: 'Code',
};

function stepSide(recorded: LabStep): string {
    const tokens =
        recorded.tokens_in === undefined && recorded.tokens_out === undefined
            ? ''
            : `${recorded.tokens_in ?? 0} + ${recorded.tokens_out ?? 0} tokens`;
    return [
        recorded.kind ? STEP_SIDE[recorded.kind] : '',
        recorded.model ?? '',
        tokens,
        recorded.ms === undefined ? '' : seconds(recorded.ms),
    ]
        .filter(Boolean)
        .join(', ');
}

function outputTable(s: Scene): string {
    const { lab, decision, state, scene } = s;
    const cells = (values: LabValues) =>
        lab.columns
            .map(
                (column) =>
                    `<td${column.align === 'right' ? ' class="r"' : ''}>${esc(cellText(values[column.key], column.suffix))}</td>`,
            )
            .join('');
    const head = lab.columns
        .map((column) => `<th${column.align === 'right' ? ' class="r"' : ''}>${esc(column.label)}</th>`)
        .join('');
    const drafted = decision.rows
        .filter((row) => !row.held)
        .map((row) => {
            const key =
                row.right === null
                    ? chip('mute', 'no key')
                    : row.right
                      ? chip('ok', 'matches')
                      : chip('bad', 'differs');
            return `<tr>${cells(row.values)}<td>draft</td><td>${key}</td></tr>`;
        });
    const replied = state.replies
        .filter((reply) => reply.values)
        .map(
            (reply) =>
                `<tr>${cells(reply.values ?? {})}<td>answer</td><td>${chip('mute', 'after the question')}</td></tr>`,
        );
    const rows = [...drafted, ...replied].join('');
    const table = rows
        ? `<table class="lab-table"><thead><tr>${head}<th>Source</th><th>Answer key</th></tr></thead><tbody>${rows}</tbody></table>`
        : '<p class="lab-mut">No row.</p>';
    const key = scene.expected
        ? [...scene.expected.rows.map((row) => expectedText(lab, row)), ...(scene.expected.ask ? ['ask'] : [])].join(
              '; ',
          ) || 'write nothing and ask nothing'
        : 'none';
    return card(`${table}<p class="lab-mut">Answer key: ${esc(key)}</p>`);
}

const expectedText = (lab: AgentLabBlock, values: LabValues) =>
    lab.columns
        .filter((column) => column.key in values)
        .map((column) => cellText(values[column.key], column.suffix))
        .join(', ');

function pathPane(s: Scene): string {
    const { decision, scene, lab } = s;
    const items = [
        step(
            '',
            'Message',
            plural(scene.messages.length, 'message'),
            card(scene.messages.map((message) => lines(message.text)).join('<hr>')),
        ),
    ];
    if (scene.context?.length) {
        const body = scene.context.map((item) => `<p><b>${esc(item.label)}</b> ${md(item.text)}</p>`).join('');
        items.push(step('', 'What else the agent receives', '', card(body)));
    }
    if (!decision.run) {
        items.push(step('off', 'No recording', '', card('This variant did not run on this case yet.')));
        return `<ol class="lab-path">${items.join('')}</ol>`;
    }
    (decision.run.steps ?? []).forEach((recorded) => {
        const text = recorded.text ? `<p>${md(recorded.text)}</p>` : '';
        const signals = (recorded.signals ?? []).map((signal) => meter(signal.label, signal.value)).join('');
        const body = text || signals ? card(`${text}${signals}`) : '';
        items.push(step(recorded.kind ? `by-${recorded.kind}` : '', recorded.title, stepSide(recorded), body));
    });
    if (decision.rows.length) {
        const body = decision.rows
            .map((row) => {
                const signals = row.signals.map((signal) => meter(signal.label, signal.value, signal.cutoff)).join('');
                return card(
                    `<p><b>${esc(rowText(lab, row.values))}</b>${row.note ? ` <span class="lab-mut">${md(row.note)}</span>` : ''}</p>${signals}`,
                );
            })
            .join('');
        const scored = decision.rows.some((row) => row.signals.length > 0);
        items.push(step(scored ? '' : 'off', 'Drafted rows', scored ? 'score against the cutoff' : 'no score', body));
    }

    const verdicts = decision.rows.map((row) => {
        const low = row.signals.filter((signal) => signal.low).map((signal) => signal.label.toLowerCase());
        const why = low.length ? ` <span class="lab-mut">${esc(low.join(' and '))} below the cutoff</span>` : '';
        return `<p>${row.held ? chip('ask', 'ask') : chip('ok', 'write')} ${esc(rowText(lab, row.values))}${why}</p>`;
    });
    const always = (decision.run.asks ?? []).map((ask) => `<p>${chip('ask', 'ask')} ${esc(ask.text)}</p>`);
    const ruled = [...verdicts, ...always].join('') || '<p class="lab-mut">Nothing to write and nothing to ask.</p>';
    items.push(step(decision.asks.length ? 'ask' : 'ok', 'Decision', '', card(ruled)));
    items.push(
        step(
            decision.wrong ? 'bad' : 'ok',
            'Output',
            s.state.replies.length ? 'after the answer' : 'before any answer',
            outputTable(s),
        ),
    );
    const run = lab.runs?.indexOf(decision.run) ?? -1;
    return `<ol class="lab-path"${run >= 0 ? at(`${s.pointer}/runs/${run}`) : ''}>${items.join('')}</ol>`;
}

function answersPane(s: Scene): string {
    const { decision, scene, lab } = s;
    if (!decision.asks.length) {
        const missing =
            decision.run && scene.expected?.ask
                ? `<p>${chip('bad', 'should ask')} The answer key wants a question here.</p>`
                : '';
        return card(`<p>No question in this variant.</p>${missing}`);
    }
    return decision.asks
        .map((ask, i) => {
            const rows = ask.options
                .map((option) => {
                    const result = option.values
                        ? `${chip('ok', 'write')} ${esc(rowText(lab, option.values))}`
                        : `${chip('mute', 'nothing')} ${option.note ? md(option.note) : ''}`;
                    return `<tr><td>${esc(option.label)}</td><td>${result}</td></tr>`;
                })
                .join('');
            const table = rows
                ? `<table class="lab-table"><thead><tr><th>Answer</th><th>What it writes</th></tr></thead><tbody>${rows}</tbody></table>`
                : '<p class="lab-mut">A free answer.</p>';
            const queued = i ? chip('mute', 'after the one before') : '';
            return card(`<p><b>${esc(ask.text)}</b> ${queued}</p><p class="lab-mut">${esc(ask.why)}</p>${table}`);
        })
        .join('');
}

const diffRow = ({ kind, text }: LineChange) =>
    `<span class="${kind}">${kind === 'add' ? '+ ' : kind === 'del' ? '- ' : '  '}${esc(text)}</span>`;
const CONTEXT = 2;

/** Keeps a few equal lines around each change and says how many it left out. */
function foldSame(changes: LineChange[]): (LineChange | number)[] {
    const near = changes.map((_, i) =>
        changes.slice(Math.max(0, i - CONTEXT), i + CONTEXT + 1).some((change) => change.kind !== 'same'),
    );
    return changes.reduce<(LineChange | number)[]>((kept, change, i) => {
        const last = kept[kept.length - 1];
        if (near[i]) kept.push(change);
        else if (typeof last === 'number') kept[kept.length - 1] = last + 1;
        else kept.push(1);
        return kept;
    }, []);
}

function diffBlock(old: string, now: string, whole = false): string {
    const changes = diffLines(old, now);
    const rows = (whole ? changes : foldSame(changes)).map((row) =>
        typeof row === 'number' ? `<span class="skip">${plural(row, 'equal line')}</span>` : diffRow(row),
    );
    return `<pre class="lab-diff">${rows.join('\n')}</pre>`;
}

function promptPane(s: Scene): string {
    const { lab, variant, state, decision } = s;
    const other = lab.variants.find((candidate) => candidate.id === state.against && candidate.id !== variant.id);
    const options = lab.variants
        .filter((candidate) => candidate.id !== variant.id)
        .map(
            (candidate) =>
                `<option value="${esc(candidate.id)}"${candidate.id === other?.id ? ' selected' : ''}>${esc(candidate.label)}</option>`,
        )
        .join('');
    const picker =
        lab.variants.length > 1
            ? `<label class="lab-pick row"><span>Difference from</span><select data-lab-select="against" data-key="against"><option value="">none</option>${options}</select></label>`
            : '';
    const prompt = variant.prompt ?? '';
    const own = !prompt
        ? '<p class="lab-mut">This variant has no prompt on record.</p>'
        : other
          ? diffBlock(other.prompt ?? '', prompt, true)
          : `<pre>${esc(prompt)}</pre>`;
    const inputs = (decision.run?.steps ?? [])
        .filter((recorded) => recorded.input)
        .map((recorded) => `<h4>${esc(recorded.title)}</h4><pre>${esc(recorded.input)}</pre>`)
        .join('');
    return `<div class="lab-row"><h4>System prompt</h4>${picker}</div>${own}${inputs}`;
}

function rawPane({ decision }: Scene): string {
    if (!decision.run) return card('<p class="lab-mut">No recording.</p>');
    const steps = (decision.run.steps ?? [])
        .map((recorded) => {
            const output =
                recorded.output === undefined ? 'no raw output on record' : JSON.stringify(recorded.output, null, 2);
            return `<div class="lab-row"><h4>${esc(recorded.title)}</h4><span class="lab-mut">${esc(stepSide(recorded))}</span></div><pre>${esc(output)}</pre>`;
        })
        .join('');
    const totals = `${decision.tokensIn} + ${decision.tokensOut} tokens, ${seconds(decision.ms)}`;
    return `${steps || card('<p class="lab-mut">No step on record.</p>')}<p class="lab-mut">Total: ${totals}</p>`;
}

function comparePane(s: Scene): string {
    const rows = s.lab.variants
        .map((variant) => {
            const d = decide(s.lab, s.scene, variant, s.state.cutoffs);
            const { tone, word } = VERDICT[d.verdict.state];
            const written = d.written.map((values) => esc(rowText(s.lab, values))).join('<br>') || 'nothing';
            return `<tr class="${variant.id === s.variant.id ? 'on' : ''}"><td><button type="button" class="lab-link"${act('variant', variant.id)}>${esc(variant.label)}</button></td><td>${d.run ? written : ''}</td><td class="r">${d.run ? d.asks.length : ''}</td><td class="r">${d.run ? seconds(d.ms) : ''}</td><td>${chip(tone, word)}</td></tr>`;
        })
        .join('');
    return card(
        `<table class="lab-table"><thead><tr><th>Variant</th><th>Writes</th><th class="r">Asks</th><th class="r">Time</th><th>Result</th></tr></thead><tbody>${rows}</tbody></table>`,
    );
}

function boardPane(s: Scene): string {
    const { lab, state } = s;
    const scores = lab.variants.map((variant) => score(lab, variant, state.cutoffs));
    const head = lab.variants
        .map((variant, i) => `<th class="c"><span>${esc(variant.label)}</span><b>${scoreText(scores[i])}</b></th>`)
        .join('');
    const rows = lab.cases
        .map((scene, n) => {
            const cells = lab.variants
                .map((variant, i) => {
                    const { tone, word, mark } = VERDICT[scores[i].cases[scene.id]];
                    const on = scene.id === s.scene.id && variant.id === s.variant.id;
                    return `<td class="c"><button type="button" class="lab-mark ${tone}${on ? ' on' : ''}" title="${esc(`${variant.label}: ${word}`)}" aria-label="${esc(`${plainMd(scene.title)}, ${variant.label}: ${word}`)}"${act('cell', `${scene.id}/${variant.id}`)}>${mark}</button></td>`;
                })
                .join('');
            return `<tr${at(`${s.pointer}/cases/${n}`)}><td>${md(scene.title)}</td>${cells}</tr>`;
        })
        .join('');
    const moved = cutoffsMoved(lab, state.cutoffs)
        ? '<p class="lab-mut">With the cutoffs you moved, not the recorded ones.</p>'
        : '';
    return card(
        `<table class="lab-table lab-board"><thead><tr><th>Case</th>${head}</tr></thead><tbody>${rows}</tbody></table>${moved}`,
    );
}

/* History */

const timelines = new WeakMap<
    LabHistory,
    { labs: AgentLabBlock[]; items: { summary: string; shifts: VariantShift[] }[] }
>();

function timelineOf(history: LabHistory) {
    const known = timelines.get(history);
    if (known) return known;
    const labs = history.entries.map((entry) => labAt(history, entry));
    const items = labs.map((lab, i) => {
        const old = labs[i - 1] ?? null;
        const summary = old
            ? summarize(diffLabs(old, lab))
            : `${plural(lab.variants.length, 'variant')}, ${plural(lab.cases.length, 'case')}, ${plural(lab.runs?.length ?? 0, 'run')}`;
        return { summary, shifts: shifts(old, lab) };
    });
    const timeline = { labs, items };
    timelines.set(history, timeline);
    return timeline;
}

function when(at: string): string {
    const date = new Date(at);
    if (Number.isNaN(date.getTime())) return at;
    const two = (n: number) => String(n).padStart(2, '0');
    return `${two(date.getDate())}/${two(date.getMonth() + 1)} ${two(date.getHours())}:${two(date.getMinutes())}`;
}

const authorName = (author: string) => (author === 'me' ? 'person' : author);

function shiftHtml(shift: VariantShift, quiet: boolean): string {
    const moved = shift.before?.pass !== shift.after?.pass || shift.before?.total !== shift.after?.total;
    const flips = shift.fixed.length + shift.broke.length > 0;
    if (quiet && !moved && !flips) return '';
    const from = shift.before && moved ? `${scoreText(shift.before)} → ` : '';
    const list = (word: string, tone: string, titles: string[]) =>
        titles.map((title) => `<small>${chip(tone, word)} ${esc(plainMd(title))}</small>`).join('');
    return `<div class="lab-shift"><span>${esc(shift.label)}</span><b>${from}${scoreText(shift.after)}</b>${delta(shift)}${list('broke', 'bad', shift.broke)}${list('fixed', 'ok', shift.fixed)}</div>`;
}

function changeHtml(change: LabChange): string {
    const tone = { added: 'ok', removed: 'bad', changed: 'ask' }[change.kind];
    const fields = change.fields
        .map((field) => `<h5>${esc(field.name)}</h5>${diffBlock(field.before, field.after)}`)
        .join('');
    const head = `${chip(tone, change.kind)} <span class="lab-mut">${change.part}</span> <b>${esc(plainMd(change.label))}</b>`;
    return fields
        ? `<details class="lab-card"${change.part === 'run' ? '' : ' open'}><summary>${head}</summary>${fields}</details>`
        : card(head);
}

function entryHtml(entry: LabHistoryEntry, i: number, s: Scene): string {
    const { items } = timelineOf(s.history);
    const side = i === s.state.to ? ' to' : i === s.state.from ? ' from' : '';
    const impact = items[i].shifts.map((shift) => shiftHtml(shift, i > 0)).join('');
    return `<li class="lab-entry${side}"><button type="button"${act('entry', i)}><header><b>v${entry.version}</b><span>${esc(authorName(entry.author))}, ${esc(when(entry.at))}</span></header><p>${entry.note ? esc(entry.note) : '<span class="lab-mut">no note</span>'}</p><span class="lab-mut">${esc(items[i].summary)}</span>${impact}</button></li>`;
}

function historyPane(s: Scene): string {
    const { entries } = s.history;
    if (!entries.length) {
        return card(
            '<p>This file carries no history.</p><p class="lab-mut">Open the canvas in the app, or set export_history in the lab to export it.</p>',
        );
    }
    const list = entries.map((entry, i) => entryHtml(entry, i, s)).reverse();
    const options = (chosen: number) =>
        entries
            .map((entry, i) => `<option value="${i}"${i === chosen ? ' selected' : ''}>v${entry.version}</option>`)
            .join('');
    const { labs } = timelineOf(s.history);
    const { from, to } = s.state;
    const changes = diffLabs(labs[from], labs[to]);
    const impact = shifts(labs[from], labs[to])
        .map((shift) => shiftHtml(shift, false))
        .join('');
    const body =
        from === to
            ? card('<p class="lab-mut">Pick two different versions.</p>')
            : `${card(impact)}${changes.map(changeHtml).join('') || card('<p class="lab-mut">No difference.</p>')}`;
    const pick = `<div class="lab-versions"><select data-lab-select="from" data-key="from" aria-label="Older version">${options(from)}</select><button type="button"${act('swap')} aria-label="Swap the versions">⇄</button><select data-lab-select="to" data-key="to" aria-label="Newer version">${options(to)}</select><span class="lab-mut">${esc(summarize(changes) || 'no difference')}</span></div>`;
    return `<div class="lab-hist"><ol class="lab-timeline">${list.join('')}</ol><div class="lab-compare">${entries.length > 1 ? `${pick}${body}` : card('<p class="lab-mut">The next addition shows here as a difference.</p>')}</div></div>`;
}

const PANES: Record<Tab, (s: Scene) => string> = {
    path: pathPane,
    answers: answersPane,
    prompt: promptPane,
    raw: rawPane,
    compare: comparePane,
    board: boardPane,
    history: historyPane,
};

export function labHtml(
    lab: AgentLabBlock,
    pointer: string,
    state: LabState = initialState(lab),
    history: LabHistory = NO_HISTORY,
): string {
    const s = sceneOf(lab, pointer, state, history);
    const note = lab.note ? `<p class="lab-note">${md(lab.note)}</p>` : '';
    return `<section class="lab-left" aria-label="Test phone"><div data-part="cases">${casesHtml(s)}</div>${phoneHtml(s)}</section>
<section class="lab-right" aria-label="What the agent did"><h3>${md(lab.title)}</h3><div data-part="variants">${variantsHtml(s)}</div><div data-part="head">${headHtml(s)}</div><div data-part="knobs">${knobsHtml(s)}</div><div data-part="tabs">${tabsHtml(s)}</div><div class="lab-pane lab-scroll" role="tabpanel" data-part="pane">${PANES[state.tab](s)}</div>${note}</section>`;
}

export interface LabHost {
    lab: AgentLabBlock;
    pointer: string;
    history: LabHistory;
    signal: AbortSignal;
    later: (run: () => void, ms: number) => unknown;
    instant: boolean;
    onRender: () => void;
}

export interface MountedLab {
    root: HTMLElement;
    reveal: (anchor: string) => void;
}

export function mountLab(root: HTMLElement, host: LabHost): MountedLab {
    const { lab, pointer, history, signal } = host;
    let state = initialState(lab, history);
    let typingTurn = 0;

    const part = (name: string) => root.querySelector<HTMLElement>(`[data-part="${name}"]`);
    const fill = (name: string, html: string) => {
        const target = part(name);
        if (target && target.innerHTML !== html) target.innerHTML = html;
    };

    function render(parts = ['cases', 'feed', 'variants', 'head', 'knobs', 'tabs', 'pane']) {
        const s = sceneOf(lab, pointer, state, history);
        const html: Record<string, (scene: Scene) => string> = {
            cases: casesHtml,
            feed: feedHtml,
            variants: variantsHtml,
            head: headHtml,
            knobs: knobsHtml,
            tabs: tabsHtml,
            pane: PANES[state.tab],
        };
        const focused = root.contains(document.activeElement) ? document.activeElement : null;
        const key = focused instanceof HTMLElement ? focused.dataset.key : undefined;
        parts.forEach((name) => fill(name, html[name](s)));
        const reset = root.querySelector<HTMLElement>('.lab-reset');
        if (reset) reset.hidden = !cutoffsMoved(lab, state.cutoffs);
        if (key && document.activeElement !== focused) {
            root.querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"]`)?.focus({ preventScroll: true });
        }
        const feed = part('feed');
        if (feed && parts.includes('feed')) feed.scrollTop = feed.scrollHeight;
        host.onRender();
    }

    function update(change: Partial<LabState>, parts?: string[]) {
        const restartsChat = ['caseId', 'variantId', 'cutoffs'].some((field) => field in change);
        const changesPane = ['caseId', 'variantId', 'tab'].some((field) => field in change);
        const conversation = restartsChat ? { replies: [], noticed: false, typing: false } : {};
        state = { ...state, ...conversation, ...change };
        render(parts);
        const pane = part('pane');
        if (changesPane && pane) pane.scrollTop = 0;
    }

    function withTyping(change: Partial<LabState>) {
        const turn = ++typingTurn;
        if (host.instant) {
            update(change);
            return;
        }
        update({ ...change, typing: true });
        host.later(() => {
            if (turn === typingTurn && !signal.aborted) update({ typing: false }, ['feed']);
        }, TYPING_MS);
    }

    const pickVariant = (variantId: string) => ({ variantId, against: before(lab, variantId) });

    /** On a narrow screen the difference is under the timeline, out of sight. */
    function showDifference() {
        const timeline = root.querySelector<HTMLElement>('.lab-timeline');
        const difference = root.querySelector<HTMLElement>('.lab-compare');
        if (!timeline || !difference) return;
        const isStacked = difference.offsetTop >= timeline.offsetTop + timeline.offsetHeight;
        if (isStacked) difference.scrollIntoView({ behavior: host.instant ? 'auto' : 'smooth', block: 'start' });
    }

    const actions: Record<string, (value: string) => void> = {
        variant: (value) => withTyping(pickVariant(value)),
        tab: (value) => update({ tab: value as Tab }, ['tabs', 'pane']),
        restart: () => withTyping({ caseId: state.caseId, replies: [], noticed: false }),
        reset: () => update({ cutoffs: recordedCutoffs(lab) }),
        cell: (value) => {
            const [caseId, variantId] = value.split('/');
            withTyping({ caseId, ...pickVariant(variantId) });
        },
        reply: (value) => {
            const { decision } = sceneOf(lab, pointer, state, history);
            const option = decision.asks[state.replies.length]?.options[Number(value)];
            if (option) withTyping({ replies: [...state.replies, option], noticed: false });
        },
        entry: (value) => {
            update({ from: Math.max(0, Number(value) - 1), to: Number(value) }, ['pane']);
            showDifference();
        },
        swap: () => update({ from: state.to, to: state.from }, ['pane']),
    };

    root.addEventListener(
        'click',
        (e) => {
            const target = e.target instanceof Element ? e.target.closest<HTMLElement>('[data-lab-act]') : null;
            if (target && !e.altKey) actions[target.dataset.labAct ?? '']?.(target.dataset.value ?? '');
        },
        { signal },
    );
    root.addEventListener(
        'change',
        (e) => {
            if (!(e.target instanceof HTMLSelectElement)) return;
            const { value } = e.target;
            const select = e.target.dataset.labSelect;
            if (select === 'case') withTyping({ caseId: value });
            if (select === 'against') update({ against: value }, ['pane']);
            if (select === 'from') update({ from: Number(value) }, ['pane']);
            if (select === 'to') update({ to: Number(value) }, ['pane']);
        },
        { signal },
    );
    root.addEventListener(
        'input',
        (e) => {
            if (!(e.target instanceof HTMLInputElement)) return;
            const id = e.target.dataset.labCutoff;
            if (!id) return;
            const output = e.target.parentElement?.querySelector('output');
            if (output) output.value = e.target.value;
            typingTurn++;
            update({ cutoffs: { ...state.cutoffs, [id]: Number(e.target.value) } }, [
                'cases',
                'feed',
                'variants',
                'head',
                'tabs',
                'pane',
            ]);
        },
        { signal },
    );
    root.addEventListener(
        'submit',
        (e) => {
            e.preventDefault();
            if (e.target instanceof HTMLFormElement) e.target.reset();
            update({ noticed: true }, ['feed']);
        },
        { signal },
    );

    function reveal(anchor: string) {
        const rest = anchor.startsWith(`${pointer}/`) ? anchor.slice(pointer.length + 1).split('/') : [];
        const [list, index] = rest;
        const scene = list === 'cases' ? lab.cases[Number(index)] : undefined;
        const variant = list === 'variants' ? lab.variants[Number(index)] : undefined;
        const run = list === 'runs' ? lab.runs?.[Number(index)] : undefined;
        if (scene) update({ caseId: scene.id });
        if (variant) update(pickVariant(variant.id));
        if (run) update({ caseId: run.case, ...pickVariant(run.variant), tab: 'path' });
    }

    render();

    return { root, reveal };
}
