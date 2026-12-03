import { tint } from '@/components/bands';
import type { Person } from '@/types/canvas';

export default function PersonDots({ people, max = 6 }: { people: Person[]; max?: number }) {
    if (people.length === 0) {
        return null;
    }

    const shown = people.slice(0, max);
    const hidden = people.length - shown.length;
    const names = people.map((person) => person.name).join(', ');

    return (
        <span className="flex items-center" role="img" aria-label={`People: ${names}`}>
            {shown.map((person) => (
                <span
                    key={person.id}
                    title={person.name}
                    className="-ml-1 grid size-[22px] place-items-center rounded-full text-[10px] font-bold text-on-fill ring-2 ring-card first:ml-0"
                    style={{ backgroundColor: tint(person.color) }}
                >
                    {person.name.slice(0, 1).toUpperCase()}
                </span>
            ))}
            {hidden > 0 && (
                <span title={names} className="ml-1.5 font-mono text-[11px] font-semibold text-ink-3">
                    +{hidden}
                </span>
            )}
        </span>
    );
}
