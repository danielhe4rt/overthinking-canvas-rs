import { Link } from '@inertiajs/react';

import { useTeamPath } from '@/lib/team';

export default function Brand({ note }: { note?: string }) {
    const teamPath = useTeamPath();

    return (
        <Link href={teamPath()} className="btn gap-2.5 py-1 pr-2.5 pl-2 text-sm font-semibold">
            <span aria-hidden="true" className="size-[22px] rounded-[7px] bg-linear-135 from-[#e57a1f] to-[#7c5cff]" />
            <span className="max-sm:sr-only">overthinking-canvas</span>
            {note && <small className="font-mono text-xs font-medium text-ink-3 max-sm:hidden">{note}</small>}
        </Link>
    );
}
