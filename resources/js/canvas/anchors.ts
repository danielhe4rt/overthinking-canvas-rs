import { plain } from './blocks';
import type { CanvasDocument } from './types';

const LABEL_KEYS = ['title', 'text', 'label', 'name', 'quote', 'what'];
const MAX_LABEL = 120;

const isRecord = (value: unknown): value is Record<string, unknown> =>
    typeof value === 'object' && value !== null && !Array.isArray(value);

export function pointerGet(document: unknown, pointer: string): unknown {
    if (pointer === '') return document;
    if (!pointer.startsWith('/')) return undefined;
    return pointer
        .slice(1)
        .split('/')
        .map((key) => key.replace(/~1/g, '/').replace(/~0/g, '~'))
        .reduce<unknown>((node, key) => {
            if (Array.isArray(node)) return /^\d+$/.test(key) ? (node as unknown[])[Number(key)] : undefined;
            if (isRecord(node)) return Object.hasOwn(node, key) ? node[key] : undefined;
            return undefined;
        }, document);
}

export function frameIndexOf(pointer: string): number {
    const match = pointer.match(/^\/frames\/(\d+)/);
    return match ? Number(match[1]) : -1;
}

export function frameIdOf(document: CanvasDocument, pointer: string): string {
    return document.frames[frameIndexOf(pointer)]?.id ?? '';
}

function textOf(value: unknown, document: CanvasDocument): string {
    if (typeof value === 'string' || typeof value === 'number') return String(value);
    if (Array.isArray(value)) {
        for (const cell of value) {
            const found = isRecord(cell)
                ? textOf(cell.text ?? cell.small ?? cell.refs, document)
                : textOf(cell, document);
            if (plain(found)) return found;
        }
        return '';
    }
    if (!isRecord(value)) return '';
    for (const key of LABEL_KEYS) {
        const candidate = value[key];
        if (typeof candidate === 'string' && plain(candidate)) return candidate;
    }
    const person = typeof value.person === 'string' ? document.people?.[value.person] : undefined;
    return person ? (person.full ?? person.name) : '';
}

export function anchorLabel(document: CanvasDocument, pointer: string): string {
    const frame = document.frames[frameIndexOf(pointer)];
    const own = plain(textOf(pointerGet(document, pointer), document));
    const label = own || plain(frame?.title ?? '');
    return label.length > MAX_LABEL ? `${label.slice(0, MAX_LABEL - 1)}…` : label;
}
