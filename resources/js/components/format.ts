const relative = new Intl.RelativeTimeFormat('pt-BR', { numeric: 'auto' });

const absolute = new Intl.DateTimeFormat('pt-BR', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
});

const steps: [Intl.RelativeTimeFormatUnit, number][] = [
    ['second', 60],
    ['minute', 60],
    ['hour', 24],
    ['day', 7],
    ['week', 4.35],
    ['month', 12],
    ['year', Infinity],
];

export function formatDay(date: string): string {
    const [year, month, day] = date.slice(0, 10).split('-');

    return day && month && year ? `${day}/${month}/${year}` : date;
}

export function parseTimestamp(value: string): Date {
    const iso = value.includes('T') ? value : value.replace(' ', 'T');
    const hasZone = /(Z|[+-]\d{2}:?\d{2})$/.test(iso);

    return new Date(hasZone ? iso : `${iso}Z`);
}

export function formatTimestamp(value: string): string {
    const date = parseTimestamp(value);

    return Number.isNaN(date.getTime()) ? value : absolute.format(date);
}

export function timeAgo(value: string, now: number = Date.now()): string {
    const date = parseTimestamp(value);

    if (Number.isNaN(date.getTime())) {
        return value;
    }

    let amount = (date.getTime() - now) / 1000;

    if (Math.abs(amount) < 45) {
        return 'agora';
    }

    for (const [unit, size] of steps) {
        if (Math.abs(amount) < size) {
            return relative.format(Math.round(amount), unit);
        }

        amount /= size;
    }

    return absolute.format(date);
}

export function plural(count: number, one: string, many: string): string {
    return `${count} ${count === 1 ? one : many}`;
}

export function searchable(...parts: (string | null | undefined)[]): string {
    return parts
        .filter(Boolean)
        .join(' ')
        .normalize('NFD')
        .replace(/\p{Diacritic}/gu, '')
        .toLowerCase();
}
