import type { Person } from '@/types/canvas';

export const palette = ['#2fae7c', '#3567d6', '#d6453d', '#e8c400', '#142447', '#7c5cff', '#e57a1f'];

const calm = palette.filter((color) => color !== '#d6453d');

/** The color, light enough to read on the dark paper. `--tint-floor` is 0 in the light theme. */
export const tint = (color: string) => `oklch(from ${color} max(l, var(--tint-floor)) c h)`;

export function colorFor(text: string): string {
    let hash = 0;

    for (const char of text) {
        hash = (hash * 31 + char.charCodeAt(0)) >>> 0;
    }

    return calm[hash % calm.length];
}

export function bandFor(people: Person[], fallback: string): string {
    const colors = people.map((person) => tint(person.color));

    if (colors.length === 0) {
        return tint(colorFor(fallback));
    }

    return colors.length === 1 ? colors[0] : `linear-gradient(90deg, ${colors.join(', ')})`;
}
