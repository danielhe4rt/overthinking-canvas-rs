import type {
    ActionRecord,
    ActionsBlock,
    BarsBlock,
    Block,
    CalloutBlock,
    CardsBlock,
    CellValue,
    ChartBlock,
    ChipsBlock,
    ColumnsBlock,
    Counter,
    CountersBlock,
    DecisionItem,
    DecisionsBlock,
    EntitiesBlock,
    EntityTable,
    ExportList,
    FlowBlock,
    FlowNode,
    Frame,
    FunnelBlock,
    GateState,
    GatesBlock,
    HeroBlock,
    HtmlBlock,
    ImageboardBlock,
    ImageItem,
    KickerBlock,
    Lane,
    LegendBlock,
    ListBlock,
    ListItem,
    MessageBlock,
    PeopleBlock,
    QuotesBlock,
    RefLink,
    Refs,
    ResolvedPerson,
    RisksBlock,
    SequenceBlock,
    StatsBlock,
    Status,
    StatusDef,
    StickiesBlock,
    Sticky,
    SvgBlock,
    TableBlock,
    TextBlock,
    TimelineBlock,
    TranscriptBlock,
} from './types';
import { MONO_EM, curve, layoutGraph, textWidth, wrap } from './graph';
import type { Placed, Point } from './graph';

export const PALETTE: Record<string, string> = {
    ink: '#1d1b17',
    red: '#d6453d',
    mint: '#2fae7c',
    navy: '#142447',
    blue: '#3567d6',
    yellow: '#e8c400',
    purple: '#7c5cff',
    orange: '#e57a1f',
    teal: '#109a8a',
    gray: '#8b847a',
    pink: '#e0569b',
    brown: '#8a5a2b',
};
export const NONE_OWNER: ResolvedPerson = {
    name: 'No owner',
    full: 'No owner',
    color: '#8b847a',
    initials: '?',
    role: 'needs someone',
};
const STICKY_BG: Record<string, string> = { yellow: '#fff1a8', pink: '#ffd6e0', blue: '#d5e6ff', green: '#d6f5e3' };
const STICKY_CYCLE = ['yellow', 'pink', 'blue', 'green'];
const ROTATIONS = [-1.6, 1.2, -0.8, 1.6, 0.6, -1.3, 1, -0.5, 1.4, -1, 0.8, -1.5, 1.1];
const FUNNEL_COLORS = ['#2a3f78', '#3567d6', '#1f8f9a', '#2fae7c', '#127150', '#0d5a40'];
const LEVELS: Record<string, string> = { high: 'high', medium: 'medium', low: 'low', ok: 'ok', info: 'new' };
const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const ISSUE_LIKE = /^(?:[A-Z][A-Z0-9]*-\d+|#\d+)$/;

export interface RenderContext {
    people: Record<string, ResolvedPerson>;
    refPatterns: { regex: RegExp; url: string; kind?: string }[];
    statuses: Record<string, StatusDef>;
    transcript: TranscriptBlock[] | null;
    transcriptTimes: Set<string>;
    warn: (message: string) => void;
    owners: Set<string>;
    exports: ExportList[];
    actions: ActionRecord[];
    counter: number;
    year: string;
    today: string;
    hasActions: boolean;
    frame: Frame;
    frames: Frame[];
    labelOf: (pointer: string) => string | null;
}

const ESCAPES: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' };
export const esc = (value: string | number | null | undefined): string =>
    String(value ?? '').replace(/[&<>"]/g, (c) => ESCAPES[c] ?? c);

export function md(value: string | number | null | undefined): string {
    const codes: string[] = [];
    let out = esc(value).replace(/`([^`]+)`/g, (_, code: string) => `\uE000${codes.push(code) - 1}\uE001`);
    out = out
        .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
        .replace(/==(.+?)==/g, '<span class="hl">$1</span>')
        .replace(/~~(.+?)~~/g, '<s>$1</s>')
        .replace(/\[([^\]]+)\]\((https?:[^)\s]+)\)/g, '<a href="$2" target="_blank" rel="noopener">$1</a>');
    return out.replace(/\uE000(\d+)\uE001/g, (_, i: string) => `<code>${codes[Number(i)]}</code>`);
}

export function color(
    value: string | undefined,
    people: Record<string, ResolvedPerson>,
    fallback = PALETTE.gray,
): string {
    if (!value) return fallback;
    const person = people[value];
    if (person) return person.color;
    return PALETTE[value] ?? value;
}

const at = (pointer: string) => ` data-anchor="${esc(pointer)}"`;
const root = (pointer: string, type: string) => `${at(pointer)} data-type="${type}"`;

function own(owner: string | undefined, ctx: RenderContext): string {
    if (!owner) return '';
    ctx.owners.add(owner);
    return ` data-owner="${esc(owner)}"`;
}

const refTokens = (refs: Refs | undefined): (string | RefLink)[] =>
    (Array.isArray(refs) ? refs : String(refs ?? '').split(/\s+/)).filter((r) => Boolean(r));

function refAnchor(ref: string | RefLink, ctx: RenderContext): string {
    if (typeof ref === 'object') {
        return `<a class="anc link" href="${esc(ref.url)}" target="_blank" rel="noopener">${esc(ref.label)}</a>`;
    }
    if (/^\d\d:\d\d:\d\d$/.test(ref)) {
        if (!ctx.transcript) return `<span class="anc doc">${esc(ref)}</span>`;
        if (!ctx.transcriptTimes.has(ref)) ctx.warn(`timestamp ${ref} does not exist in the transcript`);
        const shown = ref.startsWith('00:') ? ref.slice(3) : ref;
        return `<button class="anc ts" data-ts="${ref}" title="Open the transcript">${shown}</button>`;
    }
    if (/^https?:\/\//.test(ref)) {
        const shown = ref.replace(/^https?:\/\/(www\.)?/, '').replace(/\/$/, '');
        const short = shown.length > 40 ? `${shown.slice(0, 39)}…` : shown;
        return `<a class="anc link" href="${esc(ref)}" target="_blank" rel="noopener">${esc(short)}</a>`;
    }
    for (const pattern of ctx.refPatterns) {
        const match = ref.match(pattern.regex);
        if (match) {
            const url = pattern.url.replace(/\$(\d)/g, (_, i: string) => match[Number(i)] ?? '');
            return `<a class="anc ${pattern.kind ?? 'link'}" href="${esc(url)}" target="_blank" rel="noopener">${esc(ref)}</a>`;
        }
    }
    if (ISSUE_LIKE.test(ref))
        ctx.warn(`ref "${ref}" has no pattern in refs.patterns: it becomes a label without a link`);
    return `<span class="anc doc">${esc(ref)}</span>`;
}

export const refsHtml = (refs: Refs | undefined, ctx: RenderContext): string =>
    refTokens(refs)
        .map((ref) => refAnchor(ref, ctx))
        .join('');
const hasRefs = (refs: Refs | undefined) => refTokens(refs).length > 0;
const refsDiv = (refs: Refs | undefined, ctx: RenderContext) =>
    hasRefs(refs) ? `<div class="refs">${refsHtml(refs, ctx)}</div>` : '';
const refsInline = (refs: Refs | undefined, ctx: RenderContext) =>
    hasRefs(refs) ? `<span class="refs inline">${refsHtml(refs, ctx)}</span>` : '';
const pad2 = (n: number) => String(n).padStart(2, '0');
export const dayMonth = (iso: string): string => `${iso.slice(8, 10)}/${iso.slice(5, 7)}`;
export const plain = (value: string): string =>
    value
        .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
        .replace(/\*\*|==|~~|`/g, '')
        .replace(/\s+/g, ' ')
        .trim();

function dueDate(due: string | undefined, ctx: RenderContext): string {
    const iso = String(due ?? '').match(/^(\d{4})-(\d\d)-(\d\d)$/);
    if (iso) return iso[0];
    const short = String(due ?? '').match(/^(\d\d)\/(\d\d)$/);
    if (short) return `${ctx.year}-${short[2]}-${short[1]}`;
    return '';
}

export function statusOf(
    status: Status,
    ctx: RenderContext,
    defaults: Record<string, StatusDef> = {},
): { label: string; tone: string } {
    if (typeof status !== 'string') return { label: status.label, tone: status.tone ?? 'mute' };
    const known = ctx.statuses[status] ?? defaults[status];
    if (!known) ctx.warn(`status "${status}" is not in statuses`);
    return { label: known?.label ?? status, tone: known?.tone ?? 'mute' };
}

const pill = (status: Status, ctx: RenderContext, defaults?: Record<string, StatusDef>) => {
    const { label, tone } = statusOf(status, ctx, defaults);
    return `<span class="st ${esc(tone)}">${esc(label)}</span>`;
};

const daysBetween = (from: string, to: string) => Math.round((Date.parse(to) - Date.parse(from)) / 864e5);

type Renderer<T> = (block: T, ctx: RenderContext, pointer: string) => string;

const kicker: Renderer<KickerBlock> = (b, _ctx, p) => `<p class="kicker"${root(p, 'kicker')}>${md(b.text)}</p>`;

const text: Renderer<TextBlock> = (b, ctx, p) => {
    const paragraph = (attrs: string) => `<p class="txt ${b.tone ?? ''}"${attrs}>${md(b.text)}</p>`;
    if (!hasRefs(b.refs)) return paragraph(`${root(p, 'text')}${own(b.owner, ctx)}`);
    return `<div class="txtb"${root(p, 'text')}${own(b.owner, ctx)}>${paragraph('')}${refsDiv(b.refs, ctx)}</div>`;
};

const columns: Renderer<ColumnsBlock> = (b, ctx, p) => {
    const template = b.template ?? `repeat(${b.columns.length},1fr)`;
    const stacks = b.columns
        .map((column, c) => `<div class="stack">${renderBlocks(column, ctx, `${p}/columns/${c}`)}</div>`)
        .join('');
    return `<div class="cols-grid"${root(p, 'columns')} style="grid-template-columns:${esc(template)}">${stacks}</div>`;
};

const callout: Renderer<CalloutBlock> = (b, ctx, p) =>
    `<div class="callout ${b.tone ?? 'mint'}"${root(p, 'callout')}${own(b.owner, ctx)}>${b.title ? `<b>${md(b.title)}</b> ` : ''}${md(b.text)}${refsDiv(b.refs, ctx)}</div>`;

const cards: Renderer<CardsBlock> = (b, ctx, p) => {
    const boxes = b.items
        .map(
            (card, n) =>
                `<div class="box ${card.tone ?? ''}"${at(`${p}/items/${n}`)}${own(card.owner, ctx)}>${card.kind ? `<span class="kind">${md(card.kind)}</span>` : ''}${card.title ? `<b>${md(card.title)}</b>` : ''}${md(card.text ?? '')}${refsDiv(card.refs, ctx)}</div>`,
        )
        .join('');
    return `<div class="cards"${root(p, 'cards')} style="--cols:${b.cols ?? Math.min(b.items.length, 3)}">${boxes}</div>`;
};

const list: Renderer<ListBlock> = (b, ctx, p) => {
    const style = b.style ?? 'bullets';
    if (b.export) {
        ctx.exports.push({
            label: b.export,
            items: b.items.map((i) => [i.title, i.text].filter((x) => Boolean(x)).join(': ')),
        });
    }
    const item = (i: ListItem, n: number) => `${at(`${p}/items/${n}`)}${own(i.owner, ctx)}`;
    const body = (i: ListItem) =>
        `${i.title ? `<strong>${md(i.title)}</strong>${i.text ? ' ' : ''}` : ''}${md(i.text ?? '')}`;
    const attrs = root(p, 'list');
    if (style === 'checks') {
        return `<ul class="checks"${attrs}>${b.items.map((i, n) => `<li class="${i.tone ?? 'ok'}"${item(i, n)}><div>${body(i)}${refsDiv(i.refs, ctx)}</div></li>`).join('')}</ul>`;
    }
    if (style === 'steps') {
        return `<ol class="todo"${attrs}>${b.items.map((i, n) => `<li${item(i, n)}><div>${md(i.title ?? i.text)}${i.title && i.text ? `<small>${md(i.text)}</small>` : ''}${refsDiv(i.refs, ctx)}</div></li>`).join('')}</ol>`;
    }
    if (style === 'bullets') {
        return `<ul class="bul"${attrs}>${b.items.map((i, n) => `<li${item(i, n)}><div>${body(i)}${refsDiv(i.refs, ctx)}</div></li>`).join('')}</ul>`;
    }
    const variant = { numbered: '', squares: ' acc', open: ' prop' }[style];
    return `<ol class="decisions${variant}"${attrs}>${b.items
        .map(
            (i, n) =>
                `<li${item(i, n)}><div><h4>${md(i.title ?? i.text)}</h4>${i.title && i.text ? `<p>${md(i.text)}</p>` : ''}${refsDiv(i.refs, ctx)}</div></li>`,
        )
        .join('')}</ol>`;
};

const chips: Renderer<ChipsBlock> = (b, _ctx, p) =>
    `<div class="gl"${root(p, 'chips')}>${b.items
        .map((i, n) =>
            typeof i === 'string'
                ? `<span${at(`${p}/items/${n}`)}>${md(i)}</span>`
                : `<span${at(`${p}/items/${n}`)}>${i.from ? `<s>${esc(i.from)}</s> ` : ''}${md(i.text)}</span>`,
        )
        .join('')}</div>`;

const table: Renderer<TableBlock> = (b, ctx, p) => {
    const cell = (c: CellValue) => {
        if (c == null) return '<td></td>';
        if (typeof c !== 'object') return `<td>${md(c)}</td>`;
        const status = c.status ? pill(c.status, ctx) : '';
        return `<td${own(c.owner, ctx)}>${status}${c.text ? md(c.text) : ''}${refsInline(c.refs, ctx)}${c.small ? `<small>${md(c.small)}</small>` : ''}</td>`;
    };
    const head = b.columns
        .map((c) =>
            typeof c === 'string'
                ? `<th>${esc(c)}</th>`
                : `<th${c.width ? ` style="width:${esc(c.width)}"` : ''}>${esc(c.label)}</th>`,
        )
        .join('');
    const rows = b.rows.map((row, n) => `<tr${at(`${p}/rows/${n}`)}>${row.map(cell).join('')}</tr>`).join('');
    return `<div class="tbl-wrap"${root(p, 'table')}><table class="tbl"><thead><tr>${head}</tr></thead><tbody>${rows}</tbody></table></div>`;
};

const legend: Renderer<LegendBlock> = (b, ctx, p) => {
    const keys = b.keys ?? Object.keys(ctx.statuses);
    if (!keys.length) ctx.warn(`legend in "${ctx.frame.id}": statuses is empty`);
    const entries = keys
        .map((key, n) => {
            const meaning = ctx.statuses[key]?.text;
            return `<li${b.keys ? at(`${p}/keys/${n}`) : ''}>${pill(key, ctx)}${meaning ? `<span>${md(meaning)}</span>` : ''}</li>`;
        })
        .join('');
    return `<div class="legend"${root(p, 'legend')}>${b.title ? `<p class="kicker">${md(b.title)}</p>` : ''}<ul>${entries}</ul></div>`;
};

const DECISION_STATUSES: Record<string, StatusDef> = {
    decided: { label: 'decided', tone: 'ok' },
    recommended: { label: 'recommended', tone: 'info' },
    implicit: { label: 'implicit', tone: 'info' },
    conditional: { label: 'conditional', tone: 'warn' },
    open: { label: 'open', tone: 'warn' },
    superseded: { label: 'superseded', tone: 'mute' },
    divergent: { label: 'divergent', tone: 'bad' },
};

function whenLabel(when: string): string {
    const iso = when.match(/^(\d{4})-(\d\d)-(\d\d)(?:[ T](\d\d:\d\d))?$/);
    if (!iso) return when;
    return `${iso[3]}/${iso[2]}${iso[4] ? ` ${iso[4]}` : ''}`;
}

const decisions: Renderer<DecisionsBlock> = (b, ctx, p) => {
    const indexOf = new Map(b.items.flatMap((item, n) => (item.id ? [[item.id, n] as const] : [])));
    const replacing = new Map(
        b.items.flatMap((item, n) => (item.superseded_by ? [[item.superseded_by, n] as const] : [])),
    );
    const jump = (n: number, arrow: string) =>
        `<button type="button" class="jump" data-to="${esc(`${p}/items/${n}`)}">${arrow} ${md(plain(b.items[n].title))}</button>`;
    const states = b.items.map((item) => statusOf(item.status ?? 'decided', ctx, DECISION_STATUSES));
    const entry = (item: DecisionItem, n: number) => {
        const person = item.owner ? ctx.people[item.owner] : undefined;
        const who = person
            ? `<span class="who"><i style="background:${esc(person.color)}">${esc(person.initials)}</i>${esc(person.name)}</span>`
            : '';
        const replacedBy = item.superseded_by ? indexOf.get(item.superseded_by) : undefined;
        if (item.superseded_by && replacedBy === undefined) {
            ctx.warn(`decisions: superseded_by "${item.superseded_by}" is not an id in this block`);
        }
        const replaces = item.id ? replacing.get(item.id) : undefined;
        const links = [
            replacedBy === undefined ? '' : jump(replacedBy, 'replaced by'),
            replaces === undefined ? '' : jump(replaces, 'replaces'),
        ].join('');
        const gone = replacedBy !== undefined ? ' gone' : '';
        return `<li class="dec${gone}"${at(`${p}/items/${n}`)}${own(item.owner, ctx)}><div class="dw">${item.when ? `<span class="when">${esc(whenLabel(item.when))}</span>` : ''}${who}</div><div class="dm"><h4>${md(item.title)}</h4>${item.text ? `<p>${md(item.text)}</p>` : ''}${item.pick ? `<p class="pick"><b>Pick</b> ${md(item.pick)}</p>` : ''}${links ? `<div class="dl">${links}</div>` : ''}${refsDiv(item.refs, ctx)}</div><div class="ds"><span class="st ${esc(states[n].tone)}">${esc(states[n].label)}</span></div></li>`;
    };
    const counts = new Map<string, { label: string; tone: string; n: number }>();
    states.forEach((state) => {
        const seen = counts.get(state.label) ?? { ...state, n: 0 };
        counts.set(state.label, { ...seen, n: seen.n + 1 });
    });
    const summary = [...counts.values()]
        .map((c) => `<span class="st ${esc(c.tone)}">${c.n} ${esc(c.label)}</span>`)
        .join('');
    if (b.export) {
        ctx.exports.push({
            label: b.export,
            items: b.items.map((item, n) =>
                [
                    item.when ? whenLabel(item.when) : '',
                    item.owner ? ctx.people[item.owner]?.name : '',
                    `${plain(item.title)} [${states[n].label}]`,
                ]
                    .filter((part) => Boolean(part))
                    .join(' · '),
            ),
        });
    }
    return `<div class="dlog"${root(p, 'decisions')}><div class="dsum">${summary}</div><ol>${b.items.map(entry).join('')}</ol></div>`;
};

const FLOW = { label: 14.5, text: 12.5, edge: 12, lineLabel: 19, lineText: 16, padX: 16, padY: 12, min: 110, max: 240 };

interface SizedNode {
    node: FlowNode;
    index: number;
    label: string[];
    text: string[];
    width: number;
    height: number;
}

function sizeNode(node: FlowNode, index: number): SizedNode {
    const shape = node.shape ?? 'box';
    const inner = FLOW.max - FLOW.padX * 2;
    const label = wrap(plain(node.label), inner, FLOW.label);
    const text = node.text && shape !== 'dot' && shape !== 'diamond' ? wrap(plain(node.text), inner, FLOW.text) : [];
    const widest = Math.max(
        0,
        ...label.map((line) => textWidth(line, FLOW.label)),
        ...text.map((line) => textWidth(line, FLOW.text)),
    );
    if (shape === 'dot') {
        return {
            node,
            index,
            label,
            text,
            width: Math.max(28, widest + 8),
            height: 26 + label.length * FLOW.lineLabel,
        };
    }
    const height = FLOW.padY * 2 + label.length * FLOW.lineLabel + (text.length ? 4 + text.length * FLOW.lineText : 0);
    const width = Math.min(FLOW.max, Math.max(FLOW.min, widest + FLOW.padX * 2));
    if (shape === 'diamond')
        return { node, index, label, text, width: width * 1.45, height: Math.max(64, height * 1.6) };
    return { node, index, label, text, width, height };
}

const lines = (rows: string[], x: number, top: number, step: number, cls: string) =>
    rows
        .map(
            (row, i) =>
                `<text class="${cls}" x="${x}" y="${(top + i * step).toFixed(1)}" text-anchor="middle">${esc(row)}</text>`,
        )
        .join('');

function nodeSvg(sized: SizedNode, box: Placed): string {
    const { node, label, text } = sized;
    const tone = node.tone ?? '';
    const left = box.x - box.width / 2;
    const top = box.y - box.height / 2;
    const shape = node.shape ?? 'box';
    if (shape === 'dot') {
        return `<circle class="n dotn ${tone}" cx="${box.x}" cy="${top + 11}" r="9"/>${lines(label, box.x, top + 26 + 13, FLOW.lineLabel, 't3')}`;
    }
    const outline =
        shape === 'diamond'
            ? `<polygon class="n ${tone}" points="${box.x},${top} ${left + box.width},${box.y} ${box.x},${top + box.height} ${left},${box.y}"/>`
            : `<rect class="n ${tone}" x="${left}" y="${top}" width="${box.width}" height="${box.height}" rx="${shape === 'round' ? box.height / 2 : 12}"/>`;
    const content = label.length * FLOW.lineLabel + (text.length ? 4 + text.length * FLOW.lineText : 0);
    const start = box.y - content / 2;
    const textTop = start + label.length * FLOW.lineLabel + 4;
    return `${outline}${lines(label, box.x, start + 14.5, FLOW.lineLabel, 't1')}${lines(text, box.x, textTop + 12.5, FLOW.lineText, 't3 sub')}`;
}

/** Moves the end of an edge from the box dagre clipped it to onto the drawn shape. */
function attach(sized: SizedNode, box: Placed, toward: Point): Point {
    const shape = sized.node.shape ?? 'box';
    if (shape === 'diamond') {
        const dx = toward.x - box.x;
        const dy = toward.y - box.y;
        const reach = Math.abs(dx) / (box.width / 2) + Math.abs(dy) / (box.height / 2);
        return reach > 0 ? { x: box.x + dx / reach, y: box.y + dy / reach } : toward;
    }
    if (shape === 'dot') {
        const center = { x: box.x, y: box.y - box.height / 2 + 11 };
        const dx = toward.x - center.x;
        const dy = toward.y - center.y;
        const length = Math.hypot(dx, dy) || 1;
        return { x: center.x + (dx / length) * 10, y: center.y + (dy / length) * 10 };
    }
    return toward;
}

interface Bounds {
    minX: number;
    minY: number;
    maxX: number;
    maxY: number;
}

function grow(bounds: Bounds, x: number, y: number, w = 0, h = 0): void {
    bounds.minX = Math.min(bounds.minX, x);
    bounds.minY = Math.min(bounds.minY, y);
    bounds.maxX = Math.max(bounds.maxX, x + w);
    bounds.maxY = Math.max(bounds.maxY, y + h);
}

function diagramSvg(body: string, bounds: Bounds, label: string, ctx: RenderContext, where: string): string {
    const pad = 8;
    const width = Math.ceil(bounds.maxX - bounds.minX + pad * 2);
    const height = Math.ceil(bounds.maxY - bounds.minY + pad * 2);
    const room = (ctx.frame.width ?? 1200) - 56;
    if (width * 0.7 > room) {
        ctx.warn(
            `${where} is ${width}px wide and shrinks to ${Math.round((room / width) * 100)}% in the frame: widen the frame or change direction`,
        );
    }
    return `<svg viewBox="${Math.floor(bounds.minX - pad)} ${Math.floor(bounds.minY - pad)} ${width} ${height}" style="max-width:${width}px" role="img" aria-label="${esc(label)}">${body}</svg>`;
}

const flow: Renderer<FlowBlock> = (b, ctx, p) => {
    const where = `flow in "${ctx.frame.id}"`;
    const seen = new Set<string>();
    const groupIds = new Set((b.groups ?? []).map((g) => g.id));
    const sized = b.nodes.flatMap((node, index) => {
        if (seen.has(node.id)) {
            ctx.warn(`${where}: node id "${node.id}" repeats`);
            return [];
        }
        seen.add(node.id);
        if (node.group && !groupIds.has(node.group)) ctx.warn(`${where}: group "${node.group}" does not exist`);
        return [sizeNode(node, index)];
    });
    const edges = (b.edges ?? [])
        .map((edge, index) => ({ edge, index }))
        .filter(({ edge }) => {
            const known = seen.has(edge.from) && seen.has(edge.to);
            if (!known) ctx.warn(`${where}: edge ${edge.from} -> ${edge.to} names a node that does not exist`);
            return known;
        });
    const sizedById = new Map(sized.map((one) => [one.node.id, one]));
    const usedGroups = (b.groups ?? []).filter((g) => sized.some((s) => s.node.group === g.id));
    const laid = layoutGraph(
        sized.map((s) => ({
            id: s.node.id,
            width: s.width,
            height: s.height,
            group: s.node.group && groupIds.has(s.node.group) ? s.node.group : undefined,
        })),
        edges.map(({ edge }) => ({
            from: edge.from,
            to: edge.to,
            labelWidth: edge.label ? textWidth(edge.label, FLOW.edge, 0.62) + 16 : undefined,
            labelHeight: 22,
        })),
        usedGroups.map((g) => g.id),
        { direction: b.direction ?? 'LR' },
    );

    const bounds: Bounds = { minX: 0, minY: 0, maxX: laid.width, maxY: laid.height };
    const marker = `fm${++ctx.counter}`;
    const groupsSvg = usedGroups
        .map((g) => {
            const box = laid.groups.get(g.id);
            if (!box) return '';
            const left = box.x - box.width / 2;
            const top = box.y - box.height / 2 - 26;
            grow(bounds, left, top, box.width, box.height + 26);
            return `<rect class="grp" x="${left}" y="${top}" width="${box.width}" height="${box.height + 26}" rx="16"/><text class="lane" x="${left + 14}" y="${top + 18}">${esc(g.label.toUpperCase())}</text>`;
        })
        .join('');
    const edgesSvg = edges
        .map(({ edge, index }, k) => {
            const route = laid.edges[k];
            const points = [...route.points];
            const source = sizedById.get(edge.from);
            const target = sizedById.get(edge.to);
            const sourceBox = laid.nodes.get(edge.from);
            const targetBox = laid.nodes.get(edge.to);
            if (points.length >= 2 && source && sourceBox) points[0] = attach(source, sourceBox, points[0]);
            if (points.length >= 2 && target && targetBox) {
                points[points.length - 1] = attach(target, targetBox, points[points.length - 1]);
            }
            points.forEach((pt: Point) => grow(bounds, pt.x, pt.y));
            const tone = edge.tone ?? '';
            const label =
                edge.label && route.label
                    ? (() => {
                          const w = textWidth(edge.label, FLOW.edge, 0.62) + 16;
                          grow(bounds, route.label.x - w / 2, route.label.y - 11, w, 22);
                          return `<rect class="elbg" x="${(route.label.x - w / 2).toFixed(1)}" y="${(route.label.y - 11).toFixed(1)}" width="${w.toFixed(1)}" height="22" rx="6"/><text class="el" x="${route.label.x.toFixed(1)}" y="${(route.label.y + 4).toFixed(1)}" text-anchor="middle">${esc(edge.label)}</text>`;
                      })()
                    : '';
            return `<g class="fe"${at(`${p}/edges/${index}`)}><path class="e ${tone}${edge.dashed ? ' dash' : ''}" d="${curve(points)}" marker-end="url(#${marker}${tone === 'acc' ? 'a' : ''})"/>${label}</g>`;
        })
        .join('');
    const nodesSvg = sized
        .map((s) => {
            const box = laid.nodes.get(s.node.id);
            if (!box) return '';
            grow(bounds, box.x - box.width / 2, box.y - box.height / 2, box.width, box.height);
            return `<g class="fn"${at(`${p}/nodes/${s.index}`)}${own(s.node.owner, ctx)}>${nodeSvg(s, box)}</g>`;
        })
        .join('');
    const defs = `<defs><marker id="${marker}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path class="mk" d="M0,0 L10,5 L0,10 z"/></marker><marker id="${marker}a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path class="mk acc" d="M0,0 L10,5 L0,10 z"/></marker></defs>`;
    const caption = b.caption ? plain(b.caption) : `diagram with ${sized.length} nodes`;
    const svgHtml = diagramSvg(`${defs}${groupsSvg}${edgesSvg}${nodesSvg}`, bounds, caption, ctx, where);
    return `<figure class="dg flow"${root(p, 'flow')}>${svgHtml}${b.caption ? `<figcaption>${md(b.caption)}</figcaption>` : ''}${refsDiv(b.refs, ctx)}</figure>`;
};

const ENT = {
    name: 13,
    col: 12,
    type: 11.5,
    note: 11,
    tag: 9.5,
    head: 36,
    row: 25,
    noteLine: 14,
    padX: 12,
    key: 30,
    min: 210,
    max: 440,
};

interface SizedTable {
    table: EntityTable;
    index: number;
    note: string[];
    columnNotes: string[];
    rowTops: number[];
    width: number;
    height: number;
}

const fit = (text: string, width: number, size: number, em: number) => {
    const room = Math.max(4, Math.floor(width / (size * em)));
    return text.length > room ? `${text.slice(0, room - 1)}…` : text;
};

function sizeTable(table: EntityTable, index: number): SizedTable {
    const tag = table.status ? textWidth(table.status.toUpperCase(), ENT.tag, MONO_EM) + 22 : 0;
    const widest = Math.max(
        textWidth(table.name, ENT.name, MONO_EM) * 1.06 + tag,
        ...table.columns.map((c) =>
            Math.max(
                ENT.key + textWidth(c.name, ENT.col, MONO_EM) + 24 + textWidth(c.type ?? '', ENT.type, MONO_EM),
                ENT.key + textWidth(c.note ?? '', ENT.note) + 4,
            ),
        ),
    );
    const width = Math.min(ENT.max, Math.max(ENT.min, widest + ENT.padX * 2));
    const note = table.note ? wrap(table.note, width - ENT.padX * 2, ENT.note).slice(0, 2) : [];
    const columnNotes = table.columns.map((c) =>
        c.note ? fit(c.note, width - ENT.padX * 2 - ENT.key, ENT.note, 0.56) : '',
    );
    let y = ENT.head + (note.length ? note.length * ENT.noteLine + 8 : 0);
    const rowTops = table.columns.map((_, k) => {
        const top = y;
        y += ENT.row + (columnNotes[k] ? ENT.noteLine : 0);
        return top;
    });
    return { table, index, note, columnNotes, rowTops, width, height: y + 6 };
}

function tableSvg(sized: SizedTable, box: Placed, ctx: RenderContext, pointer: string): string {
    const { table } = sized;
    const left = box.x - box.width / 2;
    const top = box.y - box.height / 2;
    const right = left + box.width;
    const status = table.status ?? '';
    const tag = table.status
        ? (() => {
              const w = textWidth(table.status.toUpperCase(), ENT.tag, MONO_EM) + 12;
              return `<rect class="etag-bg ${status}" x="${right - ENT.padX - w}" y="${top + 10}" width="${w}" height="17" rx="5"/><text class="etag ${status}" x="${right - ENT.padX - w / 2}" y="${top + 22}" text-anchor="middle">${esc(table.status.toUpperCase())}</text>`;
          })()
        : '';
    const note = sized.note
        .map(
            (line, i) =>
                `<text class="enote" x="${left + ENT.padX}" y="${top + ENT.head + 11 + i * ENT.noteLine}">${esc(line)}</text>`,
        )
        .join('');
    const rows = table.columns
        .map((c, k) => {
            const rowTop = top + sized.rowTops[k];
            const height = ENT.row + (sized.columnNotes[k] ? ENT.noteLine : 0);
            const tone = c.status ?? '';
            const band =
                c.status && c.status !== 'legacy'
                    ? `<rect class="eband ${tone}" x="${left + 1}" y="${rowTop}" width="${box.width - 2}" height="${height}"/>`
                    : '';
            const key = c.key
                ? `<text class="ek" x="${left + ENT.padX}" y="${rowTop + 16.5}">${c.key.toUpperCase()}</text>`
                : '';
            const deco = c.status === 'removed' ? ' text-decoration="line-through"' : '';
            const columnNote = sized.columnNotes[k]
                ? `<text class="enote" x="${left + ENT.padX + ENT.key}" y="${rowTop + ENT.row + 8}">${esc(sized.columnNotes[k])}</text>`
                : '';
            return `<g class="er ${tone}"${at(`${pointer}/columns/${k}`)}>${band}<line class="esep" x1="${left}" x2="${right}" y1="${rowTop}" y2="${rowTop}"/>${key}<text class="ec"${deco} x="${left + ENT.padX + ENT.key}" y="${rowTop + 16.5}">${esc(c.name)}</text><text class="et" x="${right - ENT.padX}" y="${rowTop + 16.5}" text-anchor="end">${esc(c.type ?? '')}</text>${columnNote}</g>`;
        })
        .join('');
    const deco = table.status === 'removed' ? ' text-decoration="line-through"' : '';
    return `<g class="etb ${status}"${at(pointer)}${own(table.owner, ctx)}><rect class="ent ${status}" x="${left}" y="${top}" width="${box.width}" height="${box.height}" rx="10"/><path class="ehead ${status}" d="M${left + 10},${top} H${right - 10} A10,10 0 0 1 ${right},${top + 10} V${top + ENT.head} H${left} V${top + 10} A10,10 0 0 1 ${left + 10},${top} Z"/><text class="en"${deco} x="${left + ENT.padX}" y="${top + 23}">${esc(table.name)}</text>${tag}${note}${rows}</g>`;
}

const entities: Renderer<EntitiesBlock> = (b, ctx, p) => {
    const where = `entities in "${ctx.frame.id}"`;
    const byName = new Map<string, SizedTable>();
    b.tables.forEach((table, index) => {
        if (byName.has(table.name)) ctx.warn(`${where}: table "${table.name}" repeats`);
        else byName.set(table.name, sizeTable(table, index));
    });
    const rowOf = (table: string, column: string | undefined) => {
        if (!column) return undefined;
        const sized = byName.get(table);
        const k = sized?.table.columns.findIndex((c) => c.name === column) ?? -1;
        if (k < 0) {
            ctx.warn(`${where}: column "${table}.${column}" does not exist`);
            return undefined;
        }
        return sized ? sized.rowTops[k] + ENT.row / 2 : undefined;
    };
    const relations = (b.relations ?? [])
        .map((relation, index) => ({ relation, index }))
        .filter(({ relation }) => {
            const known = byName.has(relation.from) && byName.has(relation.to);
            if (!known)
                ctx.warn(`${where}: relation ${relation.from} -> ${relation.to} names a table that does not exist`);
            return known;
        });
    const caption = (r: (typeof relations)[number]['relation']) =>
        [r.kind, r.label].filter((x) => Boolean(x)).join(' · ');
    const sizedTables = [...byName.values()];
    const laid = layoutGraph(
        sizedTables.map((t) => ({ id: t.table.name, width: t.width, height: t.height })),
        relations.map(({ relation }) => {
            const label = caption(relation);
            return {
                from: relation.from,
                to: relation.to,
                labelWidth: label ? textWidth(label, FLOW.edge, 0.62) + 16 : undefined,
            };
        }),
        [],
        { direction: b.direction ?? 'LR', nodesep: 50, ranksep: 110 },
    );
    const bounds: Bounds = { minX: 0, minY: 0, maxX: laid.width, maxY: laid.height };

    const relationsSvg = relations
        .map(({ relation, index }, k) => {
            const source = laid.nodes.get(relation.from);
            const target = laid.nodes.get(relation.to);
            if (!source || !target) return '';
            const fromRow = rowOf(relation.from, relation.from_column);
            const toRow = rowOf(relation.to, relation.to_column);
            let d: string;
            let mid: Point | null = laid.edges[k].label;
            if (fromRow === undefined && toRow === undefined) {
                d = curve(laid.edges[k].points);
                laid.edges[k].points.forEach((pt) => grow(bounds, pt.x, pt.y));
            } else {
                const sy = fromRow === undefined ? source.y : source.y - source.height / 2 + fromRow;
                const ty = toRow === undefined ? target.y : target.y - target.height / 2 + toRow;
                const rightward = target.x > source.x + 1;
                const leftward = target.x < source.x - 1;
                const sx = leftward ? source.x - source.width / 2 : source.x + source.width / 2;
                const tx = rightward ? target.x - target.width / 2 : target.x + target.width / 2;
                const bend = Math.max(50, Math.abs(tx - sx) / 2);
                const c1 = sx + (leftward ? -bend : bend);
                const c2 = tx + (rightward ? -bend : bend);
                d = `M${sx},${sy} C${c1},${sy} ${c2},${ty} ${tx},${ty}`;
                mid = { x: (sx + 3 * c1 + 3 * c2 + tx) / 8, y: (sy + 3 * sy + 3 * ty + ty) / 8 };
                grow(
                    bounds,
                    Math.min(sx, tx, c1, c2),
                    Math.min(sy, ty),
                    Math.abs(Math.max(sx, tx, c1, c2) - Math.min(sx, tx, c1, c2)),
                    Math.abs(ty - sy),
                );
            }
            const label = caption(relation);
            const tag =
                label && mid
                    ? (() => {
                          const w = textWidth(label, FLOW.edge, 0.62) + 16;
                          grow(bounds, mid.x - w / 2, mid.y - 11, w, 22);
                          return `<rect class="elbg" x="${(mid.x - w / 2).toFixed(1)}" y="${(mid.y - 11).toFixed(1)}" width="${w.toFixed(1)}" height="22" rx="6"/><text class="el" x="${mid.x.toFixed(1)}" y="${(mid.y + 4).toFixed(1)}" text-anchor="middle">${esc(label)}</text>`;
                      })()
                    : '';
            return `<g class="fe"${at(`${p}/relations/${index}`)}><path class="e rel ${relation.status ?? ''}" d="${d}"/>${tag}</g>`;
        })
        .join('');
    const tablesSvg = sizedTables
        .map((sized) => {
            const box = laid.nodes.get(sized.table.name);
            if (!box) return '';
            grow(bounds, box.x - box.width / 2, box.y - box.height / 2, box.width, box.height);
            return tableSvg(sized, box, ctx, `${p}/tables/${sized.index}`);
        })
        .join('');
    const label = b.caption ? plain(b.caption) : `data model with ${sizedTables.length} tables`;
    const svgHtml = diagramSvg(`${relationsSvg}${tablesSvg}`, bounds, label, ctx, where);
    return `<figure class="dg flow ents"${root(p, 'entities')}>${svgHtml}${b.caption ? `<figcaption>${md(b.caption)}</figcaption>` : ''}${refsDiv(b.refs, ctx)}</figure>`;
};

const GATE_MARK: Record<GateState, string> = { pass: '✓', fail: '✕', wait: '…', unknown: '?', skip: '–' };
const GATE_HOLDS: GateState[] = ['fail', 'wait', 'unknown'];
const GATE_VERDICT: Record<string, { word: string; tone: string }> = {
    fail: { word: 'blocked at', tone: 'bad' },
    wait: { word: 'waiting at', tone: 'warn' },
    unknown: { word: 'unknown at', tone: 'mute' },
};

const gates: Renderer<GatesBlock> = (b, ctx, p) => {
    const head = b.steps
        .map(
            (step, i) =>
                `<th${at(`${p}/steps/${i}`)}><b>${pad2(i + 1)}</b><span>${esc(step.label)}</span>${step.text ? `<small>${md(step.text)}</small>` : ''}</th>`,
        )
        .join('');
    const rows = b.rows
        .map((row, n) => {
            if (row.states.length !== b.steps.length) {
                ctx.warn(
                    `gates in "${ctx.frame.id}": row ${n} has ${row.states.length} states for ${b.steps.length} steps`,
                );
            }
            const held = row.states.findIndex((state) => GATE_HOLDS.includes(state));
            const firstFail = row.states.indexOf('fail');
            const stop = firstFail >= 0 ? firstFail : held;
            const cells = b.steps
                .map((_, i) => {
                    const state = row.states[i] ?? 'unknown';
                    return `<td class="gs ${state}${i === stop ? ' stop' : ''}"><i title="${state}">${GATE_MARK[state]}</i></td>`;
                })
                .join('');
            const verdict =
                stop < 0
                    ? '<span class="st ok">passes</span>'
                    : `<span class="st ${GATE_VERDICT[row.states[stop]].tone}">${GATE_VERDICT[row.states[stop]].word} ${pad2(stop + 1)}</span>`;
            return `<tr${at(`${p}/rows/${n}`)}${own(row.owner, ctx)}><th class="gt">${md(row.title)}${row.note ? `<small>${md(row.note)}</small>` : ''}${refsInline(row.refs, ctx)}</th>${cells}<td class="gv">${verdict}</td></tr>`;
        })
        .join('');
    return `<div class="gates tbl-wrap"${root(p, 'gates')}><table class="gtab"><thead><tr><th></th>${head}<th></th></tr></thead><tbody>${rows}</tbody></table></div>`;
};

const svg: Renderer<SvgBlock> = (b, ctx, p) => {
    if (/<script|<foreignObject|\son\w+=/i.test(b.svg))
        ctx.warn('svg with script, foreignObject, or on* handler: remove it');
    return `<figure class="dg"${root(p, 'svg')}>${b.svg}${b.caption ? `<figcaption>${md(b.caption)}</figcaption>` : ''}</figure>`;
};

const html: Renderer<HtmlBlock> = (b, ctx, p) => {
    ctx.warn(`raw html block in "${ctx.frame.id}": make it a schema block if the pattern repeats`);
    return `<div class="raw"${root(p, 'html')}>${b.html}</div>`;
};

function counterCells(items: Counter[], ctx: RenderContext, base: string): string {
    return items
        .map((i, n) => {
            const value = i.until ? daysBetween(ctx.today, i.until) : i.value;
            return `<div class="counter${i.hot ? ' hot' : ''}"${at(`${base}/${n}`)}><b${i.until ? ` data-until="${esc(i.until)}"` : ''}>${esc(value)}</b><span>${md(i.label)}</span></div>`;
        })
        .join('');
}

const counters: Renderer<CountersBlock> = (b, ctx, p) =>
    `<div class="counters"${root(p, 'counters')} style="--n:${b.items.length}">${counterCells(b.items, ctx, `${p}/items`)}</div>`;

const KBD = /\b(Ctrl|T|F|\d\d:\d\d)\b(?= )/g;

const hero: Renderer<HeroBlock> = (b, ctx, p) => {
    const tips = [
        'Drag the background to pan',
        'Ctrl + wheel or pinch to zoom',
        'T to present',
        'F for overview',
        ctx.transcript ? 'click a timestamp to read that part of the transcript' : '',
        ctx.hasActions ? 'checkboxes are saved in this browser' : '',
    ].filter((t) => Boolean(t));
    const howto =
        b.howto === false
            ? ''
            : `<p class="howto">${md(b.howto ?? `${tips.join(' · ')}.`).replace(KBD, '<kbd>$1</kbd>')}</p>`;
    const chipsHtml = b.chips?.length
        ? `<div class="hero-meta">${b.chips.map((c) => `<span class="chip">${md(c)}</span>`).join('')}</div>`
        : '';
    const points = b.points?.length
        ? `<ul class="tldr clean">${b.points.map((pt, i) => `<li${at(`${p}/points/${i}`)}><b>${pad2(i + 1)}</b><span>${md(pt)}</span></li>`).join('')}</ul>`
        : '';
    const countersHtml = b.counters?.length
        ? `<div class="counters" style="--n:${b.counters.length}">${counterCells(b.counters, ctx, `${p}/counters`)}</div>`
        : '';
    return `<div class="hero"${root(p, 'hero')}>${b.kicker ? `<p class="kicker">${md(b.kicker)}</p>` : ''}<h1 class="hero-title">${md(b.title)}</h1>${chipsHtml}${points}${countersHtml}${howto}</div>`;
};

const people: Renderer<PeopleBlock> = (b, ctx, p) =>
    `<div class="people"${root(p, 'people')} style="--cols:${b.cols ?? 1}">${b.items
        .map((i, n) => {
            const person = i.person ? ctx.people[i.person] : undefined;
            if (i.person && !person) ctx.warn(`person "${i.person}" does not exist in people`);
            const name = i.name ?? person?.full ?? person?.name ?? '';
            const initials = i.initials ?? person?.initials ?? name.slice(0, 2).toUpperCase();
            const bg = i.color ? color(i.color, ctx.people) : (person?.color ?? '#b7afa3');
            return `<div class="person${i.minor ? ' minor' : ''}"${at(`${p}/items/${n}`)}${own(i.person ?? i.owner, ctx)}><div class="av" style="background:${esc(bg)}">${esc(initials)}</div><div><span class="org">${md(i.org ?? person?.role ?? '')}</span><h4>${md(name)}</h4>${i.text ? `<p>${md(i.text)}</p>` : ''}</div></div>`;
        })
        .join('')}</div>`;

const bars: Renderer<BarsBlock> = (b, _ctx, p) => {
    const max = b.max ?? Math.max(...b.items.map((i) => i.value));
    const scale = max > 0 ? max : 1;
    return `<div class="bars"${root(p, 'bars')}>${b.items
        .map(
            (i, n) =>
                `<div class="bar-row"${at(`${p}/items/${n}`)}><div class="name"><strong>${md(i.label)}</strong>${i.sub ? `<small>${md(i.sub)}</small>` : ''}</div><div class="bar"><i style="width:${Math.max(0, Math.min(100, (i.value / scale) * 100)).toFixed(1)}%;background:${esc((i.color ? PALETTE[i.color] : undefined) ?? i.color ?? PALETTE.orange)}"></i></div><div class="val">${esc(i.display ?? i.value)}</div></div>`,
        )
        .join('')}</div>`;
};

const stats: Renderer<StatsBlock> = (b, _ctx, p) =>
    `<div class="story"${root(p, 'stats')}>${b.items.map((i, n) => `<div${i.hot ? ' class="hot"' : ''}${at(`${p}/items/${n}`)}><b>${esc(i.value)}</b><span>${md(i.label)}</span></div>`).join('')}</div>`;

const quotes: Renderer<QuotesBlock> = (b, ctx, p) =>
    `<div class="quotes"${root(p, 'quotes')} style="--cols:${b.cols ?? 4}">${b.items
        .map((q, n) => {
            const c = color(q.color ?? q.owner, ctx.people, PALETTE.ink);
            return `<div class="quote" style="--c:${esc(c)}"${at(`${p}/items/${n}`)}${own(q.owner, ctx)}><p>“${md(q.text)}”</p><span>${md(q.who)}</span>${q.note ? `<small>${md(q.note)}</small>` : ''}${refsDiv(q.refs, ctx)}</div>`;
        })
        .join('')}</div>`;

const message: Renderer<MessageBlock> = (b, ctx, p) => {
    const id = `msg-${++ctx.counter}`;
    return `<div class="message"${root(p, 'message')}${own(b.owner, ctx)}>${b.eyebrow ? `<span class="ey">${md(b.eyebrow)}</span>` : ''}${b.title ? `<h3>${md(b.title)}</h3>` : ''}<pre id="${id}">${esc(b.body)}</pre><button class="cbtn" data-copy="${id}">${esc(b.copy_label ?? 'Copy text')}</button>${b.note ? `<p class="src">${md(b.note)}</p>` : ''}</div>`;
};

const funnel: Renderer<FunnelBlock> = (b, _ctx, p) => {
    const step = b.steps.length > 1 ? 40 / (b.steps.length - 1) : 0;
    return `<div class="funnel"${root(p, 'funnel')}>${b.steps
        .map((s, i) => {
            const bg = (s.color ? PALETTE[s.color] : undefined) ?? s.color ?? FUNNEL_COLORS[i % FUNNEL_COLORS.length];
            return `<div class="fstep"${at(`${p}/steps/${i}`)} style="width:${(100 - step * i).toFixed(1)}%;background:${esc(bg)}"><b>${pad2(i + 1)}</b><div><h4>${md(s.title)}</h4>${s.text ? `<p>${md(s.text)}</p>` : ''}</div>${s.tag ? `<span class="k">${md(s.tag)}</span>` : '<span></span>'}</div>`;
        })
        .join('')}</div>`;
};

const sequence: Renderer<SequenceBlock> = (b, _ctx, p) =>
    `<div class="seq"${root(p, 'sequence')}>${b.items.map((i, n) => `<div${at(`${p}/items/${n}`)}><b>${md(i.label)}</b>${md(i.text)}</div>`).join('')}</div>`;

const risks: Renderer<RisksBlock> = (b, ctx, p) =>
    `<ul class="risks"${root(p, 'risks')} style="--cols:${b.cols ?? 1}">${b.items
        .map(
            (r, n) =>
                `<li class="risk"${at(`${p}/items/${n}`)}${own(r.owner, ctx)}><span class="lvl ${r.level}">${esc(r.label ?? LEVELS[r.level])}</span><div><h4>${md(r.title)}</h4><p>${md(r.text ?? '')}${
                    r.defuse ? ` <em>${esc(b.defuse_label ?? 'Defuse:')}</em> ${md(r.defuse)}` : ''
                }</p>${refsDiv(r.refs, ctx)}</div></li>`,
        )
        .join('')}</ul>`;

const stickies: Renderer<StickiesBlock> = (b, ctx, p) => {
    const exported: ExportList | null = b.export ? { label: b.export, items: [] } : null;
    if (exported) ctx.exports.push(exported);
    const pickLabel = b.pick_label ?? 'My pick:';
    let n = 0;
    const card = (s: Sticky, pointer: string) => {
        const i = n++;
        const bg = (s.color ? STICKY_BG[s.color] : undefined) ?? s.color ?? STICKY_BG[STICKY_CYCLE[i % 4]];
        const number = b.numbered ? `${b.numbered}${i + 1}` : '';
        exported?.items.push(`${number ? `${number}. ` : ''}${s.title}${s.pick ? ` ${pickLabel} ${s.pick}` : ''}`);
        return `<div class="sticky"${at(pointer)} style="background:${esc(bg)};--r:${ROTATIONS[i % ROTATIONS.length]}deg"${own(s.owner ?? b.owner, ctx)}>${number ? `<span class="qn">${esc(number)}</span>` : ''}<div class="q">${md(s.title)}</div>${
            s.pick ? `<p class="pick"><strong>${esc(pickLabel)}</strong> ${md(s.pick)}</p>` : ''
        }${s.text ? `<p>${md(s.text)}</p>` : ''}${s.foot ? `<div class="who">${md(s.foot)}</div>` : ''}${refsDiv(s.refs, ctx)}</div>`;
    };
    const groups = b.groups
        .map(
            (g, gi) =>
                `<div class="stk-g"${at(`${p}/groups/${gi}`)}>${g.label ? `<p class="kicker">${md(g.label)}</p>` : ''}<div class="stickies" style="--cols:${b.cols ?? 4}">${g.items.map((s, k) => card(s, `${p}/groups/${gi}/items/${k}`)).join('')}</div></div>`,
        )
        .join('');
    return `<div class="stk"${root(p, 'stickies')}>${groups}</div>`;
};

const LANES: Record<Lane, number> = { a1: 20, a2: 150, b1: 360, b2: 480 };
const LANE_ORDER: Lane[] = ['a2', 'b1', 'a1', 'b2'];

const timeline: Renderer<TimelineBlock> = (b, ctx, p) => {
    const day = (iso: string) => daysBetween(b.start, iso);
    const days = Math.max(1, day(b.end));
    const inner = (ctx.frame.width ?? 1200) - 50;
    const left = 70;
    const px = (inner - left * 2) / days;
    const x = (d: number) => left + d * px;
    const label = (iso: string, time?: string) => {
        const dt = new Date(`${iso}T12:00:00`);
        return `${WEEKDAYS[dt.getDay()]} ${dayMonth(iso)}${time ? ` ${time}` : ''}`;
    };
    let h = '';
    const tickEvery = Math.max(1, Math.ceil(36 / px));
    for (let d = 0; d <= days; d++) {
        const dt = new Date(Date.parse(b.start) + d * 864e5);
        const iso = dt.toISOString().slice(0, 10);
        h += `<div class="tl-day" style="left:${x(d)}px"></div>`;
        if (d % tickEvery === 0) {
            h += `<div class="tl-tick${dt.getUTCDay() === 1 ? ' wk' : ''}" style="left:${x(d)}px">${dayMonth(iso)}</div>`;
        }
    }
    h += '<div class="tl-axis"></div>';
    (b.ranges ?? []).forEach((r, i) => {
        const bg = `${color(r.color, ctx.people, PALETTE.mint)}40`;
        h += `<div class="tl-range"${at(`${p}/ranges/${i}`)} style="left:${x(day(r.from))}px;width:${(day(r.to) - day(r.from)) * px}px;background:${esc(bg)};top:${295 + i * 18}px">${r.label ? `<span style="top:${i ? 18 : -22}px">${md(r.label)}</span>` : ''}</div>`;
    });
    const occupied: Record<Lane, number> = { a1: -1e9, a2: -1e9, b1: -1e9, b2: -1e9 };
    const events = b.events
        .map((e, index) => ({ e, index }))
        .sort((m, n) => `${m.e.date} ${m.e.time ?? ''}`.localeCompare(`${n.e.date} ${n.e.time ?? ''}`));
    for (const { e, index } of events) {
        const cx = x(day(e.date));
        const width = e.big ? 280 : 250;
        const cardLeft = Math.max(0, Math.min(cx - 24, inner - width));
        let lane = e.lane;
        if (!lane) {
            const free = LANE_ORDER.find((l) => occupied[l] + 16 < cardLeft);
            lane = free ?? LANE_ORDER.reduce((best, l) => (occupied[l] < occupied[best] ? l : best), LANE_ORDER[0]);
            if (!free) ctx.warn(`timeline: event "${e.title}" overlaps another card; make the frame wider or set lane`);
        }
        occupied[lane] = Math.max(occupied[lane], cardLeft + width);
        const c = color(e.color ?? e.owner, ctx.people, PALETTE.gray);
        const top = LANES[lane];
        const above = lane.startsWith('a');
        const cardH = e.big ? 118 : 104;
        const stemTop = above ? top + cardH : 310;
        const stemBottom = above ? 296 : top;
        h += `<div class="tl-stem" style="left:${cx}px;top:${stemTop}px;height:${Math.max(0, stemBottom - stemTop)}px;background:${esc(c)}55"></div>`;
        h += `<div class="tl-pin" style="left:${cx}px;background:${esc(c)}"></div>`;
        h += `<div class="tl-card${e.big ? ' big' : ''}"${at(`${p}/events/${index}`)} style="left:${cardLeft}px;top:${top}px;--c:${esc(c)}"${own(e.owner, ctx)}><div class="d">${esc(e.label ?? label(e.date, e.time))}</div><h4>${md(e.title)}</h4>${e.text ? `<p>${md(e.text)}</p>` : ''}</div>`;
    }
    const items = events
        .map(
            ({ e, index }) =>
                `<li class="${e.big ? 'big' : ''}"${at(`${p}/events/${index}`)} data-date="${esc(e.date)}" style="--c:${esc(color(e.color ?? e.owner, ctx.people, PALETTE.gray))}"><div class="d">${esc(e.label ?? label(e.date, e.time))}</div><h4>${md(e.title)}</h4>${e.text ? `<p>${md(e.text)}</p>` : ''}</li>`,
        )
        .join('');
    return `<div class="tlw"${root(p, 'timeline')}><div class="tl" data-start="${esc(b.start)}" data-days="${days}" data-px="${px}" data-left="${left}" data-today="${b.today === false ? 0 : 1}">${h}</div><ol class="tl-list">${items}</ol></div>`;
};

const actions: Renderer<ActionsBlock> = (b, ctx, p) => {
    const indexed = b.items.map((item, index) => ({ item, index }));
    const owners = b.owners ?? [...new Set(b.items.map((i) => i.owner || 'none'))];
    const declared = new Set(b.owners ?? []);
    const columnsHtml = owners.map((key, k) => {
        const person = key === 'none' ? NONE_OWNER : ctx.people[key];
        if (!person) ctx.warn(`actions: owner "${key}" does not exist in people`);
        const mine = indexed.filter(({ item }) => (item.owner || 'none') === key);
        const lis = mine
            .map(({ item: a, index }) => {
                const id = `${key}:${a.text
                    .toLowerCase()
                    .replace(/[^a-z0-9]+/g, '-')
                    .slice(0, 48)}`;
                ctx.actions.push({ id, owner: key, text: a.text, due: a.due ?? '' });
                const date = dueDate(a.due, ctx);
                const due = a.due
                    ? `<span class="due${a.deadline ? ' dl' : ''}"${date ? ` data-due="${date}"` : ''}>${a.deadline ? 'deadline · ' : ''}${esc(a.due)}</span>`
                    : '';
                return `<li class="item"${at(`${p}/items/${index}`)} data-owner="${esc(key)}" data-id="${esc(id)}"><input type="checkbox" aria-label="${esc(a.text)}"><div><div class="t">${md(a.text)}</div><div class="meta">${due}${refsHtml(a.refs, ctx)}</div></div></li>`;
            })
            .join('');
        ctx.owners.add(key);
        const tint = esc(person?.color ?? PALETTE.gray);
        const colAnchor = declared.has(key) ? at(`${p}/owners/${k}`) : '';
        return `<div class="col"${colAnchor} data-owner="${esc(key)}"><div class="col-h"><span class="av" style="background:${tint}">${esc(person?.initials ?? '?')}</span><div><h3>${md(person?.full ?? person?.name ?? key)}</h3><small>${md(person?.role ?? '')}</small></div><span class="cnt" data-cnt="${esc(key)}">0/${mine.length}</span></div><div class="col-prog"><i data-prog="${esc(key)}" style="background:${tint}"></i></div><ul class="items">${lis}</ul></div>`;
    });
    const note =
        b.note ??
        'Check items off as they get done. The state is saved in this browser, and the filters at the top show one owner at a time.';
    return `<div class="acts"${root(p, 'actions')}><div class="act-head"><div class="ring" data-ring><b data-ring-t>0%</b></div><div><p class="kicker" style="margin:0">${esc(b.progress_label ?? 'Overall progress')}</p><p class="txt muted">${md(note)}</p></div></div><div class="acols" style="--n:${owners.length}">${columnsHtml.join('')}</div></div>`;
};

const chart: Renderer<ChartBlock> = (b, ctx, p) => {
    const expected = b.categories?.length;
    const radial = b.chart === 'pie' || b.chart === 'donut' || b.chart === 'radialBar';
    if (expected && !radial) {
        b.series
            .filter((s) => s.data.length !== expected && s.data.every((d) => typeof d !== 'object' || d === null))
            .forEach((s) =>
                ctx.warn(`chart: series "${s.name}" has ${s.data.length} values and categories has ${expected}`),
            );
    }
    const head =
        b.title || b.subtitle
            ? `<figcaption class="chart-h">${b.title ? `<b>${md(b.title)}</b>` : ''}${b.subtitle ? `<small>${md(b.subtitle)}</small>` : ''}</figcaption>`
            : '';
    return `<figure class="chart"${root(p, 'chart')}${own(b.owner, ctx)}>${head}<div class="chart-plot" style="min-height:${b.height ?? 300}px"></div>${b.note ? `<p class="chart-note">${md(b.note)}</p>` : ''}${refsDiv(b.refs, ctx)}</figure>`;
};

const hostOf = (url: string) => {
    try {
        return new URL(url).hostname.replace(/^www\./, '');
    } catch {
        return url;
    }
};

function imageTarget(item: ImageItem, ctx: RenderContext, where: string): string {
    const to = item.points_to;
    if (!to) return '';
    if (to.url) {
        const label = to.label ?? hostOf(to.url);
        return `<a class="shot-to" href="${esc(to.url)}" target="_blank" rel="noopener">→ ${esc(label)}</a>`;
    }
    let pointer = '';
    if (to.frame) {
        const index = ctx.frames.findIndex((f) => f.id === to.frame);
        if (index < 0) ctx.warn(`${where}: points_to.frame "${to.frame}" does not exist`);
        else pointer = `/frames/${index}`;
    } else if (to.anchor) {
        if (ctx.labelOf(to.anchor) === null) ctx.warn(`${where}: points_to.anchor "${to.anchor}" does not resolve`);
        else pointer = to.anchor;
    }
    if (!pointer) return '';
    const label = to.label ?? ctx.labelOf(pointer) ?? pointer;
    return `<button type="button" class="shot-to" data-to="${esc(pointer)}">→ ${esc(label)}</button>`;
}

const imageboard: Renderer<ImageboardBlock> = (b, ctx, p) => {
    const mode = b.layout ?? 'mural';
    const cols = b.cols ?? Math.min(b.items.length, 3);
    const shots = b.items
        .map((item, n) => {
            const where = `imageboard in "${ctx.frame.id}", item ${n}`;
            const alt = item.alt ?? plain(item.caption);
            const size = item.width && item.height ? ` width="${item.width}" height="${item.height}"` : '';
            const tilt =
                mode === 'mural' ? ` style="--r:${(ROTATIONS[n % ROTATIONS.length] * 0.7).toFixed(2)}deg"` : '';
            return `<figure class="shot"${at(`${p}/items/${n}`)}${own(item.owner ?? b.owner, ctx)}${tilt}><div class="shot-img" role="button" tabindex="0" aria-label="Open full screen: ${esc(alt)}"><img src="${esc(item.src)}"${size} alt="${esc(alt)}" loading="eager" decoding="async" draggable="false"></div><figcaption><span class="cap">${md(item.caption)}</span>${imageTarget(item, ctx, where)}${refsDiv(item.refs, ctx)}</figcaption></figure>`;
        })
        .join('');
    return `<div class="imgb ${mode}"${root(p, 'imageboard')}${own(b.owner, ctx)} style="--cols:${cols}">${shots}</div>`;
};

type Renderers = { [K in Block['type']]: Renderer<Extract<Block, { type: K }>> };

export const BLOCKS: Renderers = {
    kicker,
    text,
    columns,
    callout,
    cards,
    list,
    chips,
    table,
    legend,
    decisions,
    flow,
    entities,
    gates,
    svg,
    html,
    hero,
    counters,
    people,
    bars,
    stats,
    quotes,
    message,
    funnel,
    sequence,
    risks,
    stickies,
    timeline,
    actions,
    chart,
    imageboard,
};

export function renderBlock(block: Block, ctx: RenderContext, pointer: string): string {
    const render = BLOCKS[block.type] as Renderer<Block> | undefined;
    if (!render) throw new Error(`unknown block "${String(block.type)}" in frame "${ctx.frame.id}"`);
    return render(block, ctx, pointer);
}

export function renderBlocks(blocks: Block[] | undefined, ctx: RenderContext, base: string): string {
    return (blocks ?? []).map((block, j) => renderBlock(block, ctx, `${base}/${j}`)).join('\n');
}

export function bandCss(band: string | string[], people: Record<string, ResolvedPerson>): string {
    if (Array.isArray(band)) return `linear-gradient(90deg,${band.map((c) => color(c, people)).join(',')})`;
    return color(band, people);
}

export function renderFrame(frame: Frame, index: number, ctx: RenderContext): string {
    ctx.frame = frame;
    const pointer = `/frames/${index}`;
    const band = frame.band
        ? `<div class="band" style="background:${esc(bandCss(frame.band, ctx.people))}"></div>`
        : '';
    const badge = frame.badge ? `<span class="badge">${md(frame.badge)}</span>` : '';
    return `<section class="frame"${at(pointer)} data-id="${esc(frame.id)}" data-title="${esc(frame.nav ?? plain(frame.title))}" style="width:${frame.width ?? 1200}px"${own(frame.owner, ctx)}>${band}<div class="fh"><span class="num">${pad2(index + 1)}</span><h2>${md(frame.title)}</h2>${badge}<span class="hint">drag to move</span></div><div class="fb">${renderBlocks(frame.body, ctx, `${pointer}/body`)}</div></section>`;
}
