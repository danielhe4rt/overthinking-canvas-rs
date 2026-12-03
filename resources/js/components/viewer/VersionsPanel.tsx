import { Link } from '@inertiajs/react';

import { plural } from '@/components/format';
import TimeAgo from '@/components/TimeAgo';
import type { Version } from '@/types/canvas';
import { useTeamPath } from '@/lib/team';

type Props = {
    slug: string;
    versions: Version[];
    opened: number;
    latest: number;
};

export default function VersionsPanel({ slug, versions, opened, latest }: Props) {
    const teamPath = useTeamPath();
    return (
        <ol className="grid grid-cols-1 gap-2 p-3.5" aria-label="Versions">
            {versions.map((version) => {
                const isOpened = version.number === opened;

                return (
                    <li key={version.number}>
                        <Link
                            href={teamPath(`/c/${slug}?v=${version.number}`)}
                            aria-current={isOpened ? 'page' : undefined}
                            className={`grid grid-cols-[3rem_1fr] gap-3 rounded-2xl border p-3 text-left transition-colors ${
                                isOpened ? 'border-ink bg-raised shadow-pill' : 'border-line-2 hover:bg-raised'
                            }`}
                        >
                            <span className="font-mono text-lg leading-tight font-semibold">v{version.number}</span>
                            <span className="grid grid-cols-1 min-w-0 gap-1.5">
                                <span className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-ink-3">
                                    <span
                                        className={`font-mono text-[11px] font-semibold ${
                                            version.author === 'agent' ? 'text-mint-ink' : 'text-ink-2'
                                        }`}
                                    >
                                        {version.author === 'agent' ? 'agent' : 'me'}
                                    </span>
                                    <TimeAgo value={version.created_at} />
                                    {version.number === latest && <span className="st st-resolved">latest</span>}
                                    {isOpened && <span className="st bg-ink text-on-ink">opened</span>}
                                </span>
                                <span className={`text-sm ${version.note ? '' : 'text-ink-3'}`}>
                                    {version.note ?? 'No note.'}
                                </span>
                                <Changes version={version} />
                            </span>
                        </Link>
                    </li>
                );
            })}
        </ol>
    );
}

function Changes({ version }: { version: Version }) {
    const { added, removed, changed } = version.changes;
    const nothing = added.length + removed.length + changed.length === 0;

    return (
        <span className="flex flex-wrap gap-1.5">
            {added.length > 0 && (
                <span className="st bg-mint-bg text-mint-ink" title={`Added: ${added.join(', ')}`}>
                    +{plural(added.length, 'frame', 'frames')}
                </span>
            )}
            {removed.length > 0 && (
                <span className="st bg-red-bg text-red" title={`Removed: ${removed.join(', ')}`}>
                    -{plural(removed.length, 'frame', 'frames')}
                </span>
            )}
            {changed.length > 0 && (
                <span className="st bg-blue-bg text-blue" title={`Changed: ${changed.join(', ')}`}>
                    {plural(changed.length, 'changed', 'changed')}
                </span>
            )}
            {nothing && <span className="st bg-line text-ink-2">no frame changes</span>}
            {version.warnings.length > 0 && (
                <span className="st bg-yellow-bg text-yellow-ink" title={version.warnings.join('\n')}>
                    {plural(version.warnings.length, 'warning', 'warnings')}
                </span>
            )}
        </span>
    );
}
