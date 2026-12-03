export type Theme = 'light' | 'dark';

export const PALETTES: Record<Theme, Record<string, string>> = {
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
const DARK_SHEET = 'oc-dark-colors';
const HEX = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i;
const customColors = new Set<string>();

export const currentTheme = (): Theme => (document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light');
export const palette = () => PALETTES[currentTheme()];
export const token = (name: string): string =>
    getComputedStyle(document.documentElement).getPropertyValue(`--${name}`).trim();

/** A `#hex` light enough to read on the dark paper: the same HSL hue and saturation, with more lightness. */
export function readable(value: string): string {
    const name = Object.keys(PALETTES.light).find((key) => PALETTES.light[key] === value.toLowerCase());
    if (name) return PALETTES.dark[name];
    const hex = HEX.exec(value)?.[1];
    if (!hex) return value;
    const full = hex.length === 3 ? hex.replace(/./g, '$&$&') : hex;
    const channels = [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16) / 255);
    const lightness = (Math.max(...channels) + Math.min(...channels)) / 2;
    if (lightness >= DARK_MIN_LIGHTNESS) return value;
    const room = (l: number) => 1 - Math.abs(2 * l - 1);
    const stretch = room(lightness) > 0 ? room(DARK_MIN_LIGHTNESS) / room(lightness) : 0;
    const lifted = channels.map((c) => Math.round((DARK_MIN_LIGHTNESS + (c - lightness) * stretch) * 255));
    return `#${lifted.map((c) => c.toString(16).padStart(2, '0')).join('')}`;
}

/** A color name or `#hex` as CSS that follows the theme. The light color is the fallback of the variable. */
export function themed(value: string): string {
    const light = PALETTES.light[value];
    if (light) return `var(--c-${value},${light})`;
    if (!HEX.test(value)) return value;
    const hex = value.toLowerCase();
    customColors.add(hex);
    return `var(--x-${hex.slice(1)},${hex})`;
}

export function stickyColor(name: string): string | undefined {
    const light = STICKIES.light[name];
    return light && `var(--note-${name},${light})`;
}

export function funnelColor(index: number): string {
    const i = index % FUNNELS.light.length;
    return `var(--funnel-${i},${FUNNELS.light[i]})`;
}

export function darkSheet(): string {
    const variables = [
        ...Object.entries(PALETTES.dark).map(([name, hex]) => `--c-${name}:${hex}`),
        ...Object.entries(STICKIES.dark).map(([name, hex]) => `--note-${name}:${hex}`),
        ...FUNNELS.dark.map((hex, i) => `--funnel-${i}:${hex}`),
        ...[...customColors].map((hex) => `--x-${hex.slice(1)}:${readable(hex)}`),
    ];
    return `:root[data-theme='dark']{${variables.join(';')}}`;
}

export function installDarkColors() {
    const sheet = document.getElementById(DARK_SHEET) ?? document.createElement('style');
    sheet.id = DARK_SHEET;
    sheet.textContent = darkSheet();
    document.head.append(sheet);
}

/** The hex the browser paints for a CSS color, for a library that cannot read variables. */
export function paintedColor(css: string): string {
    if (HEX.test(css)) return css;
    const probe = document.createElement('span');
    probe.style.color = css;
    document.body.append(probe);
    const channels = getComputedStyle(probe).color.match(/[\d.]+/g) ?? [];
    probe.remove();
    return `#${channels
        .slice(0, 3)
        .map((c) => Number(c).toString(16).padStart(2, '0'))
        .join('')}`;
}

/** A fill deep enough for a light label on top. */
export const deepened = (hex: string): string =>
    `#${[1, 3, 5]
        .map((i) =>
            Math.round(parseInt(hex.slice(i, i + 2), 16) * 0.62)
                .toString(16)
                .padStart(2, '0'),
        )
        .join('')}`;

export function toggleTheme() {
    window.ocTheme?.set(currentTheme() === 'dark' ? 'light' : 'dark');
}
