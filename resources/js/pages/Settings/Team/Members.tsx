import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import CopyField from '@/components/CopyField';
import TimeAgo from '@/components/TimeAgo';
import { roleLabel } from '@/components/TeamSwitcher';
import { Field } from '@/layouts/AuthLayout';
import SettingsLayout, { Panel } from '@/layouts/SettingsLayout';
import { canManage, useTeamPath, useTeam } from '@/lib/team';
import type { Flash, Role } from '@/types/shared';

type Member = { id: number; name: string; email: string; role: Role; is_me: boolean; joined_at: string };
type Invitation = { id: number; email: string; role: Role; expires_at: string };

type Props = { members: Member[]; invitations: Invitation[]; sends_email: boolean };

export default function Members({ members, invitations, sends_email }: Props) {
    const team = useTeam();
    const teamPath = useTeamPath();
    const flash = usePage().flash as Flash;
    const manages = canManage(team);
    const isOwner = team?.role === 'owner';
    const ownerCount = members.filter((member) => member.role === 'owner').length;

    return (
        <SettingsLayout title="Members">
            {manages && (
                <Panel
                    title="Invite someone"
                    description={
                        sends_email
                            ? 'They get an email with a link. You also get the link to send it yourself.'
                            : 'Email is not set up on this server, so send the link yourself. It works for 7 days.'
                    }
                >
                    <Form
                        action={teamPath('/settings/invitations')}
                        method="post"
                        options={{ preserveScroll: true }}
                        resetOnSuccess={['email']}
                        className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_150px_auto] sm:items-end"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Field label="Email" error={errors.email}>
                                    <input
                                        name="email"
                                        type="email"
                                        required
                                        placeholder="ana@company.com"
                                        className="field"
                                    />
                                </Field>
                                <Field label="Role" error={errors.role}>
                                    <select name="role" defaultValue="member" className="field">
                                        <option value="member">Member</option>
                                        <option value="admin">Admin</option>
                                    </select>
                                </Field>
                                <button
                                    type="submit"
                                    className="btn btn-solid h-[42px] justify-center"
                                    disabled={processing}
                                >
                                    {processing ? 'Inviting…' : 'Invite'}
                                </button>
                            </>
                        )}
                    </Form>

                    {flash.invite && (
                        <div className="enter grid min-w-0 gap-2 rounded-2xl border border-[#2fae7c55] bg-mint-bg/60 p-3.5">
                            <p className="text-sm">
                                <span className="font-semibold">{flash.invite.email}</span>{' '}
                                {flash.invite.emailed
                                    ? 'got an email. The same link is below.'
                                    : 'did not get an email. Send them this link:'}
                            </p>
                            <CopyField value={flash.invite.link} label="Invite link" />
                        </div>
                    )}
                </Panel>
            )}

            <Panel
                title={`${members.length} ${members.length === 1 ? 'member' : 'members'}`}
                description={<RoleLegend />}
            >
                <ul className="-mx-2 grid divide-y divide-line">
                    {members.map((member) => (
                        <MemberRow
                            key={member.id}
                            member={member}
                            manages={manages}
                            isOwner={isOwner}
                            isOnlyOwner={member.role === 'owner' && ownerCount === 1}
                        />
                    ))}
                </ul>
            </Panel>

            {invitations.length > 0 && (
                <Panel title="Pending invites" description="Each link works once, for its email, until it expires.">
                    <ul className="-mx-2 grid divide-y divide-line">
                        {invitations.map((invitation) => (
                            <li key={invitation.id} className="flex flex-wrap items-center gap-3 px-2 py-3">
                                <span className="grid size-9 place-items-center rounded-full border border-dashed border-line-2 font-mono text-xs text-ink-3">
                                    @
                                </span>
                                <span className="grid min-w-0 flex-1">
                                    <span className="truncate font-mono text-sm">{invitation.email}</span>
                                    <span className="text-xs text-ink-3">
                                        {roleLabel[invitation.role]} · expires <TimeAgo value={invitation.expires_at} />
                                    </span>
                                </span>
                                {manages && (
                                    <Link
                                        href={teamPath(`/settings/invitations/${invitation.id}`)}
                                        method="delete"
                                        as="button"
                                        preserveScroll
                                        className="btn px-2.5 text-red"
                                    >
                                        Cancel
                                    </Link>
                                )}
                            </li>
                        ))}
                    </ul>
                </Panel>
            )}
        </SettingsLayout>
    );
}

function RoleLegend() {
    return (
        <>
            <b>Members</b> read, ask and publish. <b>Admins</b> also invite, manage projects and storage. <b>Owners</b>{' '}
            also delete the team.
        </>
    );
}

function MemberRow({
    member,
    manages,
    isOwner,
    isOnlyOwner,
}: {
    member: Member;
    manages: boolean;
    isOwner: boolean;
    isOnlyOwner: boolean;
}) {
    const teamPath = useTeamPath();
    const [confirming, setConfirming] = useState(false);
    const touchesOwner = member.role === 'owner';
    const mayChangeRole = manages && !member.is_me && (isOwner || !touchesOwner);
    const mayRemove = !isOnlyOwner && (member.is_me || (manages && (isOwner || !touchesOwner)));
    const roles: Role[] = isOwner ? ['member', 'admin', 'owner'] : ['member', 'admin'];

    function changeRole(role: string) {
        router.put(teamPath(`/settings/members/${member.id}`), { role }, { preserveScroll: true });
    }

    return (
        <li className="flex flex-wrap items-center gap-3 px-2 py-3">
            <span className="grid size-9 shrink-0 place-items-center rounded-full bg-navy font-mono text-xs font-bold text-white">
                {member.name.trim().charAt(0).toUpperCase()}
            </span>
            <span className="grid min-w-0 flex-1">
                <span className="truncate text-sm font-semibold">
                    {member.name}
                    {member.is_me && <span className="ml-1.5 font-mono text-[11px] font-medium text-ink-3">you</span>}
                </span>
                <span className="truncate font-mono text-xs text-ink-3">{member.email}</span>
            </span>

            {mayChangeRole ? (
                <select
                    aria-label={`Role of ${member.name}`}
                    value={member.role}
                    onChange={(event) => changeRole(event.target.value)}
                    className="field w-auto py-1.5 text-sm"
                >
                    {roles.map((role) => (
                        <option key={role} value={role}>
                            {roleLabel[role]}
                        </option>
                    ))}
                </select>
            ) : (
                <span className="chip">{roleLabel[member.role]}</span>
            )}

            {mayRemove &&
                (confirming ? (
                    <span className="enter flex items-center gap-1">
                        <button type="button" className="btn px-2.5" onClick={() => setConfirming(false)}>
                            Keep
                        </button>
                        <Link
                            href={teamPath(`/settings/members/${member.id}`)}
                            method="delete"
                            as="button"
                            preserveScroll
                            className="btn bg-red px-2.5 text-white"
                        >
                            {member.is_me ? 'Leave team' : 'Remove'}
                        </Link>
                    </span>
                ) : (
                    <button type="button" className="btn px-2.5 text-red" onClick={() => setConfirming(true)}>
                        {member.is_me ? 'Leave' : 'Remove'}
                    </button>
                ))}
        </li>
    );
}
