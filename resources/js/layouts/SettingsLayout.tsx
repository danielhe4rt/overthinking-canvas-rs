import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AccountMenu from '@/components/AccountMenu';
import Brand from '@/components/Brand';
import TeamSwitcher, { TeamMark, teamBadge } from '@/components/TeamSwitcher';
import PaperLayout from '@/layouts/PaperLayout';
import { canManage, useShared } from '@/lib/team';

type Item = { href: string; label: string; hint: string };

export default function SettingsLayout({ title, children }: { title: string; children: ReactNode }) {
    const { team, teams } = useShared();
    const url = usePage().url.split('?')[0];
    const home = team ?? teams[0] ?? null;

    const teamItems: Item[] = home
        ? [
              { href: `/t/${home.slug}/settings`, label: 'General', hint: 'Name and danger zone' },
              { href: `/t/${home.slug}/settings/members`, label: 'Members', hint: 'People and invites' },
              { href: `/t/${home.slug}/settings/projects`, label: 'Projects', hint: 'Groups of canvases' },
              { href: `/t/${home.slug}/settings/storage`, label: 'Storage', hint: 'WaifuVault bucket' },
              { href: `/t/${home.slug}/settings/agent`, label: 'Agent', hint: 'MCP tokens' },
          ]
        : [];
    const accountItems: Item[] = [
        { href: '/settings/profile', label: 'Profile', hint: 'Name, email, password' },
        { href: '/settings/teams', label: 'Teams', hint: 'All your teams' },
    ];

    const bar = (
        <>
            <div className="pill h-11">
                <Brand note="settings" />
            </div>
            <TeamSwitcher />
            <span className="flex-1" />
            {home && (
                <div className="pill h-11">
                    <Link href={`/t/${home.slug}`} className="btn">
                        Back to canvases
                    </Link>
                </div>
            )}
            <AccountMenu />
        </>
    );

    return (
        <PaperLayout bar={bar}>
            <Head title={title} />
            <div className="grid gap-6 lg:grid-cols-[248px_minmax(0,1fr)] lg:gap-10">
                <nav aria-label="Settings" className="grid content-start gap-5 lg:sticky lg:top-24">
                    {home && (
                        <section className="grid gap-1.5">
                            <div className="flex items-center gap-2.5 px-2.5 pb-1">
                                <TeamMark name={home.name} size={28} />
                                <div className="grid min-w-0">
                                    <span className="truncate text-sm font-semibold">{home.name}</span>
                                    <span className="font-mono text-[11px] text-ink-3">
                                        {teamBadge(home)}
                                        {!canManage(home) && ' · read only'}
                                    </span>
                                </div>
                            </div>
                            <NavList items={teamItems} current={url} />
                        </section>
                    )}
                    <section className="grid gap-1.5">
                        <p className="kicker px-2.5">Account</p>
                        <NavList items={accountItems} current={url} />
                    </section>
                </nav>
                <div className="grid min-w-0 content-start gap-5">
                    <h1 className="text-[28px] leading-tight font-bold tracking-tight">{title}</h1>
                    {children}
                </div>
            </div>
        </PaperLayout>
    );
}

function NavList({ items, current }: { items: Item[]; current: string }) {
    return (
        <ul className="flex gap-1 overflow-x-auto pb-1 lg:grid lg:overflow-visible lg:pb-0">
            {items.map((item) => (
                <li key={item.href}>
                    <Link
                        href={item.href}
                        aria-current={current === item.href ? 'page' : undefined}
                        className="group grid rounded-xl px-2.5 py-2 transition-colors duration-150 hover:bg-hover aria-[current=page]:bg-ink aria-[current=page]:text-on-ink"
                    >
                        <span className="text-sm font-semibold whitespace-nowrap">{item.label}</span>
                        <span className="text-xs whitespace-nowrap text-ink-3 group-aria-[current=page]:text-on-ink/60 max-lg:hidden">
                            {item.hint}
                        </span>
                    </Link>
                </li>
            ))}
        </ul>
    );
}

/** One block of settings: a title, a line on what it does, the content, and an optional footer row. */
export function Panel({
    title,
    description,
    children,
    footer,
    tone = 'plain',
}: {
    title: string;
    description?: ReactNode;
    children?: ReactNode;
    footer?: ReactNode;
    tone?: 'plain' | 'danger';
}) {
    return (
        <section
            className={`overflow-hidden rounded-frame border bg-card shadow-frame ${
                tone === 'danger' ? 'border-red/35' : 'border-line-2'
            }`}
        >
            <div className="grid gap-4 p-5 sm:p-6 [&>*]:min-w-0">
                <header className="grid gap-1">
                    <h2 className={`text-base font-bold ${tone === 'danger' ? 'text-red' : ''}`}>{title}</h2>
                    {description && <p className="text-sm text-ink-2 text-pretty">{description}</p>}
                </header>
                {children}
            </div>
            {footer && (
                <div className="flex flex-wrap items-center gap-3 border-t border-line bg-paper/60 px-5 py-3 sm:px-6">
                    {footer}
                </div>
            )}
        </section>
    );
}

export function ReadOnlyNote() {
    return (
        <p className="rounded-xl border border-line-2 bg-paper px-3.5 py-2.5 text-sm text-ink-2">
            Only admins and owners can change this.
        </p>
    );
}
