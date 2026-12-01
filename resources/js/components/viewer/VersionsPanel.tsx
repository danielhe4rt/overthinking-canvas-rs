import { Link } from '@inertiajs/react';

import { plural } from '@/components/format';
import TimeAgo from '@/components/TimeAgo';
import type { Version } from '@/types/canvas';

type Props = {
    slug: string;
    versions: Version[];
    opened: number;
    latest: number;
};

export default function VersionsPanel({ slug, versions, opened, latest }: Props) {
    return (
        <ol className="grid grid-cols-1 gap-2 p-3.5" aria-label="Versões">
            {versions.map((version) => {
                const isOpened = version.number === opened;

                return (
                    <li key={version.number}>
                        <Link
                            href={`/c/${slug}?v=${version.number}`}
                            aria-current={isOpened ? 'page' : undefined}
                            className={`grid grid-cols-[3rem_1fr] gap-3 rounded-2xl border p-3 text-left transition-colors ${
                                isOpened ? 'border-ink bg-white shadow-pill' : 'border-line-2 hover:bg-white'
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
                                        {version.author === 'agent' ? 'agente' : 'eu'}
                                    </span>
                                    <TimeAgo value={version.created_at} />
                                    {version.number === latest && <span className="st st-resolved">última</span>}
                                    {isOpened && <span className="st bg-ink text-white">aberta</span>}
                                </span>
                                <span className={`text-sm ${version.note ? '' : 'text-ink-3'}`}>
                                    {version.note ?? 'Sem nota.'}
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
                <span className="st bg-mint-bg text-mint-ink" title={`Novos: ${added.join(', ')}`}>
                    +{plural(added.length, 'quadro', 'quadros')}
                </span>
            )}
            {removed.length > 0 && (
                <span className="st bg-red-bg text-red" title={`Removidos: ${removed.join(', ')}`}>
                    -{plural(removed.length, 'quadro', 'quadros')}
                </span>
            )}
            {changed.length > 0 && (
                <span className="st bg-blue-bg text-blue" title={`Alterados: ${changed.join(', ')}`}>
                    {plural(changed.length, 'alterado', 'alterados')}
                </span>
            )}
            {nothing && <span className="st bg-line text-ink-2">sem mudança nos quadros</span>}
            {version.warnings.length > 0 && (
                <span className="st bg-yellow-bg text-yellow-ink" title={version.warnings.join('\n')}>
                    {plural(version.warnings.length, 'aviso', 'avisos')}
                </span>
            )}
        </span>
    );
}
