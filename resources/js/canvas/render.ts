import { NONE_OWNER, color, dayMonth, esc, md, refsHtml, renderFrame } from './blocks';
import type { RenderContext } from './blocks';
import type { CanvasData, CanvasDocument, Detail, DetailView, ResolvedPerson, TranscriptBlock } from './types';
import { anchorLabel, pointerGet } from './anchors';
import { uiHtml } from './ui';

export interface RenderOptions {
    transcript?: TranscriptBlock[] | null;
    today?: string;
}

export interface RenderResult {
    html: string;
    data: CanvasData;
    warnings: string[];
}

const LINK_LAYER =
    '<svg id="links" width="1" height="1"><defs><marker id="ah" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="9" markerHeight="9" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" style="fill:var(--ink-3)" stroke="none"/></marker></defs><g id="linkg"></g></svg>';

const localToday = () => {
    const now = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
};

function resolvePeople(document: CanvasDocument): Record<string, ResolvedPerson> {
    return Object.fromEntries(
        Object.entries(document.people ?? {}).map(([id, person]) => [
            id,
            {
                ...person,
                color: color(person.color, {}),
                initials: person.initials ?? person.name.slice(0, 2).toUpperCase(),
            },
        ]),
    );
}

function compilePatterns(document: CanvasDocument, warn: (message: string) => void): RenderContext['refPatterns'] {
    return (document.refs?.patterns ?? []).flatMap((pattern) => {
        try {
            return [{ ...pattern, regex: new RegExp(`^(?:${pattern.match})$`) }];
        } catch {
            warn(`refs.patterns: invalid regex "${pattern.match}"`);
            return [];
        }
    });
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
    typeof value === 'object' && value !== null && !Array.isArray(value);

const isDetail = (value: unknown): value is Detail => isRecord(value) && typeof value.body === 'string';

const pointerKey = (key: string) => key.replace(/~/g, '~0').replace(/\//g, '~1');

const paragraphs = (body: string) =>
    body
        .split(/\n\s*\n/)
        .map((paragraph) => paragraph.trim())
        .filter((paragraph) => paragraph.length > 0)
        .map((paragraph) => `<p>${paragraph.split('\n').map(md).join('<br>')}</p>`)
        .join('');

function renderDetails(document: CanvasDocument, ctx: RenderContext): Record<string, DetailView> {
    const details: Record<string, DetailView> = {};
    const walk = (node: unknown, pointer: string) => {
        if (Array.isArray(node)) {
            node.forEach((child, i) => walk(child, `${pointer}/${i}`));
            return;
        }
        if (!isRecord(node)) return;
        if (isDetail(node.detail)) {
            const { title, body, refs } = node.detail;
            details[pointer] = {
                title: title ? md(title) : esc(anchorLabel(document, pointer)),
                body: paragraphs(body),
                refs: refsHtml(refs, ctx),
            };
        }
        Object.entries(node)
            .filter(([key]) => key !== 'detail')
            .forEach(([key, child]) => walk(child, `${pointer}/${pointerKey(key)}`));
    };
    document.frames.forEach((frame, i) => walk(frame, `/frames/${i}`));
    return details;
}

export function renderCanvas(document: CanvasDocument, options: RenderOptions = {}): RenderResult {
    const transcript = options.transcript?.length ? options.transcript : null;
    const warnings: string[] = [];
    const warn = (message: string) => {
        warnings.push(message);
    };
    const people = resolvePeople(document);
    const framesJson = JSON.stringify(document.frames);
    const ctx: RenderContext = {
        people,
        refPatterns: compilePatterns(document, warn),
        statuses: document.statuses ?? {},
        transcript,
        transcriptTimes: new Set((transcript ?? []).map((b) => b.t)),
        warn,
        owners: new Set(),
        exports: [],
        actions: [],
        counter: 0,
        year: document.meta.date.slice(0, 4),
        today: options.today ?? localToday(),
        hasActions: framesJson.includes('"type":"actions"'),
        frame: document.frames[0],
        frames: document.frames,
        labelOf: (pointer) =>
            /^\/frames\/\d+/.test(pointer) && pointerGet(document, pointer) !== undefined
                ? anchorLabel(document, pointer)
                : null,
    };

    const framesHtml = document.frames.map((frame, i) => renderFrame(frame, i, ctx)).join('\n');
    [...ctx.owners]
        .filter((owner) => owner !== 'none' && !people[owner])
        .forEach((owner) => warn(`owner "${owner}" does not exist in people`));
    const dashes = (JSON.stringify(document).match(/\u2014/g) ?? []).length;
    if (dashes) warn(`${dashes} em dash(es) "\u2014" in the text: rewrite without them`);
    if ((framesJson.match(/"type":"actions"/g) ?? []).length > 1) {
        warn('more than one actions block: the progress bar and Copy (.md) expect only one');
    }

    const meta = document.meta;
    const displayDate = `${dayMonth(meta.date)}/${meta.date.slice(0, 4)}`;
    const ui = uiHtml({
        brand: meta.brand ?? meta.title,
        brandSmall: meta.brand_small ?? displayDate,
        brandColors: (meta.brand_colors ?? []).map((c) => color(c, people)),
        hasTranscript: Boolean(transcript),
        transcriptNote: document.sources?.transcript?.note ?? 'Automatic transcript, not corrected.',
    });

    const data: CanvasData = {
        slug: `${meta.date}-${meta.slug}`,
        title: meta.title,
        people,
        noneOwner: NONE_OWNER,
        links: document.links ?? [],
        rows: document.layout?.rows ?? null,
        gap: document.layout?.gap ?? 150,
        tour: document.tour ?? [],
        actions: ctx.actions,
        exports: ctx.exports,
        hasTranscript: Boolean(transcript),
        details: renderDetails(document, ctx),
        document,
    };

    const html = `<div id="viewport"><div id="lamp"></div><div id="world">${LINK_LAYER}\n${framesHtml}\n</div></div>\n${ui}`;
    return { html, data, warnings: [...new Set(warnings)] };
}
