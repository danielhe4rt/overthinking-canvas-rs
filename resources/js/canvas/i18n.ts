import { pointerGet } from './anchors';
import type { CanvasDocument } from './types';

const DEFAULT_LANG = 'pt';
const LANG_KEY = 'oc.lang';

export const documentLang = (document: CanvasDocument): string => document.meta.lang ?? DEFAULT_LANG;

/** The document language first, then each language it has a translation for. */
export function languages(document: CanvasDocument): string[] {
    const own = documentLang(document);
    return [own, ...Object.keys(document.translations ?? {}).filter((lang) => lang !== own)];
}

/** The document with the translated texts in place. A text without a translation keeps the original. */
export function localize(document: CanvasDocument, lang: string): CanvasDocument {
    const texts = document.translations?.[lang];
    if (!texts || lang === documentLang(document)) return document;
    const copy = structuredClone(document);
    Object.entries(texts).forEach(([pointer, text]) => {
        const slash = pointer.lastIndexOf('/');
        const parent = pointerGet(copy, pointer.slice(0, slash));
        const key = pointer
            .slice(slash + 1)
            .replace(/~1/g, '/')
            .replace(/~0/g, '~');
        const landsOnText =
            typeof parent === 'object' &&
            parent !== null &&
            typeof (parent as Record<string, unknown>)[key] === 'string';
        if (landsOnText) (parent as Record<string, unknown>)[key] = text;
    });
    return copy;
}

function storedLang(): string | null {
    try {
        return localStorage.getItem(LANG_KEY);
    } catch {
        return null;
    }
}

export function saveLang(lang: string) {
    try {
        localStorage.setItem(LANG_KEY, lang);
    } catch {
        // The language still changes for this visit.
    }
}

/** `?lang=` in the address wins, then the reader's last choice, then the export's default, then the document's own. */
export function pickLang(document: CanvasDocument, exportDefault?: string): string {
    const available = languages(document);
    const asked = new URLSearchParams(location.search).get('lang');
    return (
        [asked, storedLang(), exportDefault].find((lang): lang is string => !!lang && available.includes(lang)) ??
        documentLang(document)
    );
}
