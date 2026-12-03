export type Theme = 'light' | 'dark';

const PALETTES: Record<Theme, Record<string, string>> = {
    light: {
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
    },
    dark: {
        ink: '#f2ecfb',
        red: '#ff7a90',
        mint: '#3df0ae',
        navy: '#8e9bff',
        blue: '#7db8ff',
        yellow: '#f6ec4b',
        purple: '#b795ff',
        orange: '#ffa05c',
        teal: '#3fe0d8',
        gray: '#a99cbf',
        pink: '#ff86cf',
        brown: '#d9ab7c',
    },
};

const STICKIES: Record<Theme, Record<string, string>> = {
    light: { yellow: '#fff1a8', pink: '#ffd6e0', blue: '#d5e6ff', green: '#d6f5e3' },
    dark: { yellow: '#f7f06a', pink: '#ff9ed2', blue: '#8fd0ff', green: '#86f7b8' },
};

const FUNNELS: Record<Theme, string[]> = {
    light: ['#2a3f78', '#3567d6', '#1f8f9a', '#2fae7c', '#127150', '#0d5a40'],
    dark: ['#b795ff', '#8e9bff', '#7db8ff', '#3fe0d8', '#3df0ae', '#a6f58a'],
};

const DARK_MIN_LIGHTNESS = 0.68;

export const currentTheme = (): Theme => (document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light');
export const palette = () => PALETTES[currentTheme()];
export const stickyColors = () => STICKIES[currentTheme()];
export const funnelColors = () => FUNNELS[currentTheme()];
export const token = (name: string): string =>
    getComputedStyle(document.documentElement).getPropertyValue(`--${name}`).trim();

/** A `#hex` from the document, light enough to read on the dark paper. */
export function readable(value: string): string {
    const hex = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(value)?.[1];
    if (!hex || currentTheme() === 'light') return value;
    const full = hex.length === 3 ? hex.replace(/./g, '$&$&') : hex;
    const channels = [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16) / 255);
    const lightness = (Math.max(...channels) + Math.min(...channels)) / 2;
    if (lightness >= DARK_MIN_LIGHTNESS) return value;
    const lift = (1 - DARK_MIN_LIGHTNESS) / (1 - lightness);
    const lifted = channels.map((c) => Math.round((1 - (1 - c) * lift) * 255));
    return `#${lifted.map((c) => c.toString(16).padStart(2, '0')).join('')}`;
}

export function onThemeChange(handler: () => void) {
    window.addEventListener('oc:theme', handler);
}

export function toggleTheme() {
    window.ocTheme?.set(currentTheme() === 'dark' ? 'light' : 'dark');
}
