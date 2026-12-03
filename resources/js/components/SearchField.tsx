import { useEffect, useRef } from 'react';

import { CloseIcon, SearchIcon } from '@/components/icons';

type Props = {
    value: string;
    onChange: (value: string) => void;
    placeholder: string;
    label: string;
};

function isTyping(target: EventTarget | null) {
    return (
        target instanceof HTMLElement && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName))
    );
}

export default function SearchField({ value, onChange, placeholder, label }: Props) {
    const input = useRef<HTMLInputElement>(null);

    useEffect(() => {
        function focusOnSlash(event: KeyboardEvent) {
            const wantsSearch = event.key === '/' && !event.metaKey && !event.ctrlKey && !isTyping(event.target);

            if (wantsSearch) {
                event.preventDefault();
                input.current?.focus();
            }
        }

        window.addEventListener('keydown', focusOnSlash);

        return () => window.removeEventListener('keydown', focusOnSlash);
    }, []);

    return (
        <label className="pill h-11 min-w-0 flex-1 gap-2 px-3 py-1.5 focus-within:outline-2 focus-within:outline-blue max-sm:order-last max-sm:basis-full sm:max-w-md">
            <SearchIcon className="shrink-0 text-ink-3" />
            <span className="sr-only">{label}</span>
            <input
                ref={input}
                type="search"
                value={value}
                onChange={(event) => onChange(event.target.value)}
                onKeyDown={(event) => event.key === 'Escape' && onChange('')}
                placeholder={placeholder}
                className="min-w-0 flex-1 bg-transparent py-1 text-sm outline-none placeholder:text-ink-3 [&::-webkit-search-cancel-button]:hidden"
            />
            {value ? (
                <button type="button" className="btn p-1" onClick={() => onChange('')} aria-label="Clear search">
                    <CloseIcon width={14} height={14} />
                </button>
            ) : (
                <kbd className="rounded-md border border-line-2 bg-raised px-1.5 font-mono text-[10px] font-semibold text-ink-3 max-sm:hidden">
                    /
                </kbd>
            )}
        </label>
    );
}
