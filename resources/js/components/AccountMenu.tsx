import { Link } from '@inertiajs/react';

import { LogoutIcon, SettingsIcon } from '@/components/icons';
import ThemeToggle from '@/components/ThemeToggle';
import { usePopover } from '@/lib/popover';
import { useShared } from '@/lib/team';

function initials(name: string) {
    const parts = name.trim().split(/\s+/);

    return `${parts[0]?.charAt(0) ?? ''}${parts.length > 1 ? parts[parts.length - 1].charAt(0) : ''}`.toUpperCase();
}

export default function AccountMenu() {
    const { auth } = useShared();
    const { root, trigger, open, setOpen, onKeyDown } = usePopover();

    if (!auth.user) {
        return null;
    }

    return (
        <div ref={root} className="relative" onKeyDown={onKeyDown}>
            <button
                ref={trigger}
                type="button"
                className="grid size-11 place-items-center rounded-full border border-line-2 bg-navy font-mono text-xs font-bold text-white shadow-pill transition-transform duration-150 ease-out active:scale-[0.97]"
                aria-expanded={open}
                aria-haspopup="menu"
                aria-label={`Account of ${auth.user.name}`}
                onClick={() => setOpen(!open)}
            >
                {initials(auth.user.name)}
            </button>

            <div
                data-open={open}
                className="popover absolute top-[calc(100%+8px)] right-0 z-30 w-64 rounded-2xl border border-line-2 bg-card p-1.5 shadow-lift"
                role="menu"
            >
                <div className="px-2.5 pt-2 pb-2.5">
                    <p className="truncate text-sm font-semibold">{auth.user.name}</p>
                    <p className="truncate font-mono text-xs text-ink-3">{auth.user.email}</p>
                </div>
                <div className="h-px bg-line" />
                <Link
                    href="/settings/profile"
                    role="menuitem"
                    className="btn mt-1 w-full justify-start gap-2.5 px-2.5 py-2"
                    onClick={() => setOpen(false)}
                >
                    <SettingsIcon />
                    Account settings
                </Link>
                <ThemeToggle role="menuitem" className="w-full justify-start gap-2.5 px-2.5 py-2" />
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    role="menuitem"
                    className="btn w-full justify-start gap-2.5 px-2.5 py-2 text-red"
                >
                    <LogoutIcon />
                    Log out
                </Link>
            </div>
        </div>
    );
}
