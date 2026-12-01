import { router } from '@inertiajs/react';
import { type KeyboardEvent, useEffect, useRef, useState } from 'react';

import { ChevronDownIcon, CopyIcon, DownloadIcon, ExternalIcon, UploadIcon } from '@/components/icons';
import type { ExportLink } from '@/types/canvas';

type Props = {
    slug: string;
    version: number;
    exportUrl: string;
    exports: ExportLink[];
};

const otherVersionsShown = 4;

function newestPerVersion(exports: ExportLink[]): Map<number, ExportLink> {
    const links = new Map<number, ExportLink>();

    for (const link of exports) {
        if (!links.has(link.version_number)) {
            links.set(link.version_number, link);
        }
    }

    return links;
}

export default function ExportMenu({ slug, version, exportUrl, exports }: Props) {
    const root = useRef<HTMLDivElement>(null);
    const toggle = useRef<HTMLButtonElement>(null);
    const [open, setOpen] = useState(false);
    const [uploading, setUploading] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [copied, setCopied] = useState<string | null>(null);

    const links = newestPerVersion(exports);
    const current = links.get(version);
    const others = [...links.values()].filter((link) => link.version_number !== version).slice(0, otherVersionsShown);

    useEffect(() => {
        if (!open) {
            return;
        }

        function closeOnOutsidePointer(event: PointerEvent) {
            if (!root.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        }

        function closeWhenFocusLeavesThePage() {
            setOpen(false);
        }

        document.addEventListener('pointerdown', closeOnOutsidePointer);
        window.addEventListener('blur', closeWhenFocusLeavesThePage);

        return () => {
            document.removeEventListener('pointerdown', closeOnOutsidePointer);
            window.removeEventListener('blur', closeWhenFocusLeavesThePage);
        };
    }, [open]);

    useEffect(() => {
        if (!copied) {
            return;
        }

        const timer = window.setTimeout(() => setCopied(null), 2000);

        return () => window.clearTimeout(timer);
    }, [copied]);

    function closeOnEscape(event: KeyboardEvent<HTMLDivElement>) {
        if (event.key === 'Escape' && open) {
            event.stopPropagation();
            setOpen(false);
            toggle.current?.focus();
        }
    }

    function upload() {
        router.post(
            `/c/${slug}/export-uploads`,
            { version },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => {
                    setError(null);
                    setUploading(true);
                },
                onError: (errors) => setError(errors.export ?? errors.version ?? 'Could not upload the HTML.'),
                onFinish: () => setUploading(false),
            },
        );
    }

    function copy(url: string) {
        if (!navigator.clipboard) {
            setError('The browser blocked the copy. Open the link and copy it from the address bar.');

            return;
        }

        navigator.clipboard.writeText(url).then(
            () => setCopied(url),
            () => setError('The browser blocked the copy. Open the link and copy it from the address bar.'),
        );
    }

    return (
        <div ref={root} className="relative" onKeyDown={closeOnEscape}>
            <button
                ref={toggle}
                type="button"
                className="btn px-2.5"
                aria-expanded={open}
                aria-controls="export-menu"
                onClick={() => setOpen(!open)}
                title="Download this version as HTML or upload it to WaifuVault"
            >
                <DownloadIcon />
                <span className="max-md:sr-only">Export</span>
                <ChevronDownIcon width={14} height={14} />
            </button>

            {open && (
                <div
                    id="export-menu"
                    className="absolute top-full right-0 z-30 mt-1.5 grid w-[min(22rem,calc(100vw-1rem))] grid-cols-1 gap-2.5 rounded-2xl border border-line-2 bg-card p-2.5 shadow-lift"
                >
                    <div className="grid grid-cols-1 gap-1">
                        <a
                            href={exportUrl}
                            download={`${slug}-v${version}.html`}
                            className="btn justify-start"
                            onClick={() => setOpen(false)}
                        >
                            <DownloadIcon />
                            Download HTML (v{version})
                        </a>
                        <button type="button" className="btn justify-start" onClick={upload} disabled={uploading}>
                            <UploadIcon />
                            {uploading ? 'Uploading…' : `Upload to WaifuVault (v${version})`}
                        </button>
                    </div>

                    {uploading && (
                        <p role="status" className="px-1 text-xs text-mint-ink">
                            Uploading the v{version} HTML to WaifuVault…
                        </p>
                    )}

                    {error && (
                        <p role="alert" className="px-1 text-xs text-red">
                            {error}
                        </p>
                    )}

                    {current && (
                        <div className="grid grid-cols-1 gap-2 rounded-xl border border-[#2fae7c55] bg-mint-bg/60 p-2.5">
                            <span className="kicker">v{version} link</span>
                            <a
                                href={current.url}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="truncate font-mono text-xs text-mint-ink underline-offset-2 hover:underline"
                            >
                                {current.url}
                            </a>
                            <div className="flex flex-wrap gap-1.5">
                                <button
                                    type="button"
                                    className="btn bg-white/70 px-2.5 py-1"
                                    onClick={() => copy(current.url)}
                                >
                                    <CopyIcon width={14} height={14} />
                                    {copied === current.url ? 'Copied' : 'Copy'}
                                </button>
                                <a
                                    href={current.url}
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    className="btn bg-white/70 px-2.5 py-1"
                                    aria-label={`Open the v${version} link in a new tab`}
                                >
                                    Open ↗
                                </a>
                            </div>
                        </div>
                    )}

                    {others.length > 0 && (
                        <div className="grid grid-cols-1 gap-1">
                            <span className="kicker px-1">Other versions</span>
                            <ul className="grid grid-cols-1 gap-0.5">
                                {others.map((link) => (
                                    <li
                                        key={link.version_number}
                                        className="grid grid-cols-[2.25rem_minmax(0,1fr)_auto_auto] items-center gap-1 px-1"
                                    >
                                        <span className="font-mono text-xs font-semibold">v{link.version_number}</span>
                                        <span className="truncate font-mono text-[11px] text-ink-3">{link.url}</span>
                                        <button
                                            type="button"
                                            className="btn p-1.5"
                                            onClick={() => copy(link.url)}
                                            aria-label={`Copy the v${link.version_number} link`}
                                            title={copied === link.url ? 'Copied' : 'Copy'}
                                        >
                                            <CopyIcon width={14} height={14} />
                                        </button>
                                        <a
                                            href={link.url}
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            className="btn p-1.5"
                                            aria-label={`Open the v${link.version_number} link in a new tab`}
                                        >
                                            <ExternalIcon width={14} height={14} />
                                        </a>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}

                    <p className="px-1 text-[11px] text-ink-3">Anyone with the URL can open the link.</p>

                    <span aria-live="polite" className="sr-only">
                        {copied ? 'Link copied.' : ''}
                    </span>
                </div>
            )}
        </div>
    );
}
