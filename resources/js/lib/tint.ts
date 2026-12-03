// The engine builds as one chunk with no imports, so it keeps its own copy of these colors in
// `canvas/theme.ts`. `theme.test.ts` fails when the two differ.
const DARK_SHADES: Record<string, string> = {
    '#1d1b17': '#f2ecfb',
    '#d6453d': '#ff7a90',
    '#2fae7c': '#3df0ae',
    '#142447': '#8e9bff',
    '#3567d6': '#7db8ff',
    '#e8c400': '#f6ec4b',
    '#7c5cff': '#b795ff',
    '#e57a1f': '#ffa05c',
    '#109a8a': '#3fe0d8',
    '#8b847a': '#a99cbf',
    '#e0569b': '#ff86cf',
    '#8a5a2b': '#d9ab7c',
};

const MIN_LIGHTNESS = 0.68;

export function darkShade(color: string): string {
    const hex = color.toLowerCase();
    if (DARK_SHADES[hex]) {
        return DARK_SHADES[hex];
    }

    const digits = /^#([0-9a-f]{3}|[0-9a-f]{6})$/.exec(hex)?.[1];
    if (!digits) {
        return color;
    }

    const full = digits.length === 3 ? digits.replace(/./g, '$&$&') : digits;
    const channels = [0, 2, 4].map((start) => parseInt(full.slice(start, start + 2), 16) / 255);
    const lightness = (Math.max(...channels) + Math.min(...channels)) / 2;
    if (lightness >= MIN_LIGHTNESS) {
        return color;
    }

    const room = (value: number) => 1 - Math.abs(2 * value - 1);
    const stretch = room(lightness) > 0 ? room(MIN_LIGHTNESS) / room(lightness) : 0;
    const lifted = channels.map((channel) => Math.round((MIN_LIGHTNESS + (channel - lightness) * stretch) * 255));

    return `#${lifted.map((channel) => channel.toString(16).padStart(2, '0')).join('')}`;
}

/** A color of the document in the current theme. */
export const tint = (color: string) => `light-dark(${color}, ${darkShade(color)})`;
