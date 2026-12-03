import { useEffect, useState } from 'react';

import { CheckIcon, CopyIcon } from '@/components/icons';

/** A read-only value with a copy button, for links and secrets shown once. */
export default function CopyField({
    value,
    label,
    secret = false,
}: {
    value: string;
    label: string;
    secret?: boolean;
}) {
    const [copied, setCopied] = useState(false);

    useEffect(() => {
        if (!copied) {
            return;
        }

        const timer = window.setTimeout(() => setCopied(false), 1800);

        return () => window.clearTimeout(timer);
    }, [copied]);

    async function copy() {
        await navigator.clipboard.writeText(value);
        setCopied(true);
    }

    return (
        <div className="flex min-w-0 items-stretch gap-1.5 rounded-xl border border-line-2 bg-raised p-1.5">
            <code
                aria-label={label}
                className={`min-w-0 flex-1 self-center overflow-x-auto px-2 font-mono text-xs whitespace-nowrap select-all ${secret ? 'text-mint-ink' : 'text-ink-2'}`}
            >
                {value}
            </code>
            <button type="button" className="btn shrink-0 border border-line-2 px-2.5" onClick={copy}>
                {copied ? (
                    <CheckIcon width={14} height={14} className="text-mint" />
                ) : (
                    <CopyIcon width={14} height={14} />
                )}
                <span className="swap" key={String(copied)}>
                    {copied ? 'Copied' : 'Copy'}
                </span>
            </button>
        </div>
    );
}
