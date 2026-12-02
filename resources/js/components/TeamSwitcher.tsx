import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { CheckIcon, ChevronDownIcon, PlusIcon, SettingsIcon } from '@/components/icons';
import { usePopover } from '@/lib/popover';
import { useShared } from '@/lib/team';
import type { Role, SharedTeam } from '@/types/shared';

export const roleLabel: Record<Role, string> = { owner: 'Owner', admin: 'Admin', member: 'Member' };

/** "Personal" for my own personal team, else my role in the team. */
export function teamBadge(team: SharedTeam) {
    return team.personal && team.role === 'owner' ? 'Personal' : roleLabel[team.role];
}

export function TeamMark({ name, size = 22 }: { name: string; size?: number }) {
    let hue = 0;
    for (let index = 0; index < name.length; index++) {
        hue = (hue + name.charCodeAt(index)) % 360;
    }

    return (
        <span
            aria-hidden="true"
            style={{ width: size, height: size, background: `oklch(0.62 0.13 ${hue})` }}
            className="grid shrink-0 place-items-center rounded-[7px] font-mono text-[11px] font-bold text-white uppercase"
        >
            {name.trim().charAt(0)}
        </span>
    );
}

export default function TeamSwitcher() {
    const { teams, team } = useShared();
    const { root, trigger, open, setOpen, onKeyDown } = usePopover();
    const [creating, setCreating] = useState(false);

    if (!team) {
        return null;
    }

    return (
        <div ref={root} className="relative" onKeyDown={onKeyDown}>
            <button
                ref={trigger}
                type="button"
                className="btn h-11 gap-2 rounded-pill border border-line-2 bg-card/90 pr-2.5 pl-2 shadow-pill backdrop-blur"
                aria-expanded={open}
                aria-haspopup="menu"
                onClick={() => setOpen(!open)}
            >
                <TeamMark name={team.name} />
                <span className="max-w-[14ch] truncate text-sm font-semibold">{team.name}</span>
                <ChevronDownIcon width={14} height={14} className="text-ink-3" />
            </button>

            <div
                data-open={open}
                className="popover absolute top-[calc(100%+8px)] left-0 z-30 w-72 origin-top-left rounded-2xl border border-line-2 bg-card p-1.5 shadow-lift"
                role="menu"
            >
                <p className="kicker px-2.5 pt-1.5 pb-1">Teams</p>
                <ul className="grid gap-0.5">
                    {teams.map((item) => (
                        <li key={item.slug}>
                            <Link
                                href={`/t/${item.slug}`}
                                role="menuitem"
                                className="btn w-full justify-start gap-2.5 px-2.5 py-2"
                                onClick={() => setOpen(false)}
                            >
                                <TeamMark name={item.name} />
                                <span className="grid min-w-0 text-left">
                                    <span className="truncate font-semibold">{item.name}</span>
                                    <span className="font-mono text-[11px] text-ink-3">{teamBadge(item)}</span>
                                </span>
                                {item.slug === team.slug && <CheckIcon className="ml-auto text-mint" />}
                            </Link>
                        </li>
                    ))}
                </ul>

                <div className="my-1.5 h-px bg-line" />

                <Link
                    href={`/t/${team.slug}/settings`}
                    role="menuitem"
                    className="btn w-full justify-start gap-2.5 px-2.5 py-2"
                    onClick={() => setOpen(false)}
                >
                    <SettingsIcon />
                    Team settings
                </Link>

                {creating ? (
                    <Form
                        action="/teams"
                        method="post"
                        className="enter grid gap-2 p-2"
                        onSuccess={() => setOpen(false)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <label htmlFor="new-team-name" className="text-xs font-semibold text-ink-2">
                                    Team name
                                </label>
                                <input
                                    id="new-team-name"
                                    name="name"
                                    required
                                    maxLength={80}
                                    autoFocus
                                    placeholder="Acme Research"
                                    className="field py-2"
                                    aria-invalid={errors.name ? true : undefined}
                                />
                                {errors.name && <p className="text-xs text-red">{errors.name}</p>}
                                <div className="flex justify-end gap-1.5">
                                    <button type="button" className="btn" onClick={() => setCreating(false)}>
                                        Cancel
                                    </button>
                                    <button type="submit" className="btn btn-solid" disabled={processing}>
                                        Create
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                ) : (
                    <button
                        type="button"
                        role="menuitem"
                        className="btn w-full justify-start gap-2.5 px-2.5 py-2"
                        onClick={() => setCreating(true)}
                    >
                        <PlusIcon />
                        New team
                    </button>
                )}
            </div>
        </div>
    );
}
