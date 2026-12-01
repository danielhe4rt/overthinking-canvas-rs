import { formatTimestamp, parseTimestamp, timeAgo } from '@/components/format';

export default function TimeAgo({ value, className }: { value: string; className?: string }) {
    const date = parseTimestamp(value);
    const iso = Number.isNaN(date.getTime()) ? value : date.toISOString();

    return (
        <time dateTime={iso} title={formatTimestamp(value)} className={className}>
            {timeAgo(value)}
        </time>
    );
}
