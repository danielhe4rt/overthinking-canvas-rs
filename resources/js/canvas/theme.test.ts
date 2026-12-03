import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import { describe, expect, test } from 'vite-plus/test';

import { darkShade } from '../lib/tint';
import { PALETTES, darkSheet, funnelColor, readable, stickyColor, themed } from './theme';

describe('colors of a document', () => {
    test('a name keeps its light color as the fallback and gets a dark value', () => {
        expect(themed('red')).toBe('var(--c-red,#d6453d)');
        expect(darkSheet()).toContain(`--c-red:${PALETTES.dark.red}`);
    });

    test('a hex gets a dark value that the sheet declares', () => {
        expect(themed('#14335A')).toBe('var(--x-14335a,#14335a)');
        expect(darkSheet()).toContain(`--x-14335a:${readable('#14335a')}`);
    });

    test('any other CSS color passes through', () => {
        expect(themed('tomato')).toBe('tomato');
        expect(readable('tomato')).toBe('tomato');
    });

    test('a dark hex is lifted and a light one is kept', () => {
        expect(readable('#000000')).toBe('#adadad');
        expect(readable('#000')).toBe('#adadad');
        expect(readable('#ffe0b3')).toBe('#ffe0b3');
        expect(readable('#800000')).toBe('#ff5c5c');
    });

    test('sticky notes and funnel steps follow the theme', () => {
        expect(stickyColor('yellow')).toBe('var(--note-yellow,#fff1a8)');
        expect(stickyColor('#123456')).toBeUndefined();
        expect(funnelColor(6)).toBe(funnelColor(0));
    });

    test('the app and the engine agree on the shade of every color', () => {
        const colors = [...Object.values(PALETTES.light), '#000', '#14335a', '#ffe0b3', '#7C5CFF'];

        expect(colors.map(darkShade)).toEqual(colors.map(readable));
    });
});

describe('the theme of a page', () => {
    const script = /<script>([\s\S]*)<\/script>/.exec(readFileSync('resources/views/theme.html', 'utf8'))?.[1] ?? '';

    function open({ saved = null as string | null, systemDark = false, search = '', hash = '', blocked = false } = {}) {
        const storage = new Map<string, string>(saved === null ? [] : [['oc.theme', saved]]);
        const listeners = new Map<string, (event: unknown) => void>();
        const page = {
            theme: () => root.dataset.theme,
            meta: { content: '' },
            storage,
            listeners,
            window: { dispatchEvent: () => true } as {
                dispatchEvent: () => boolean;
                ocTheme?: { choice: () => string; set: (choice: string) => void };
            },
        };
        const root: { dataset: { theme?: string } } = { dataset: {} };
        const guard = () => {
            if (blocked) throw new Error('blocked');
        };
        runInNewContext(script, {
            window: page.window,
            document: { documentElement: root, querySelector: () => page.meta },
            location: { search, hash },
            URLSearchParams,
            CustomEvent: class {},
            matchMedia: () => ({ matches: systemDark, addEventListener: () => undefined }),
            addEventListener: (type: string, fn: (event: unknown) => void) => listeners.set(type, fn),
            localStorage: {
                getItem: (key: string) => (guard(), storage.get(key) ?? null),
                setItem: (key: string, value: string) => (guard(), storage.set(key, value)),
                removeItem: (key: string) => (guard(), storage.delete(key)),
            },
        });

        return page;
    }

    test('follows the system until the reader chooses', () => {
        expect(open().theme()).toBe('light');
        expect(open({ systemDark: true }).theme()).toBe('dark');
        expect(open({ systemDark: true, saved: 'light' }).theme()).toBe('light');
        expect(open({ systemDark: true, saved: 'nonsense' }).theme()).toBe('dark');
    });

    test('a choice is saved and "system" forgets it', () => {
        const page = open({ systemDark: true });

        page.window.ocTheme?.set('light');
        expect([page.theme(), page.storage.get('oc.theme'), page.meta.content]).toEqual(['light', 'light', '#f3efe6']);

        page.window.ocTheme?.set('system');
        expect([page.theme(), page.storage.has('oc.theme'), page.window.ocTheme?.choice()]).toEqual([
            'dark',
            false,
            'system',
        ]);
    });

    test('a choice made in another document arrives here', () => {
        const page = open();

        page.storage.set('oc.theme', 'dark');
        page.listeners.get('storage')?.({ key: 'oc.theme' });

        expect(page.theme()).toBe('dark');
    });

    test('a check is light unless it asks for dark', () => {
        const reader = { systemDark: true, saved: 'dark', search: '?check=1' };

        expect(open({ ...reader, hash: '#thumb' }).theme()).toBe('light');
        expect(open({ ...reader, hash: '#thumb&dark' }).theme()).toBe('dark');
    });

    test('blocked storage still changes the theme for this visit', () => {
        const page = open({ blocked: true });

        page.window.ocTheme?.set('dark');

        expect([page.theme(), page.window.ocTheme?.choice()]).toEqual(['dark', 'dark']);
    });
});
