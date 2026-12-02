import { Link } from '@inertiajs/react';

import { roleLabel } from '@/components/TeamSwitcher';
import AuthLayout from '@/layouts/AuthLayout';
import type { Role } from '@/types/shared';

type Props = {
    invitation: { team: string; email: string; role: Role; inviter: string | null; is_open: boolean } | null;
    token: string;
    signed_in_as: string | null;
};

export default function Show({ invitation, token, signed_in_as }: Props) {
    if (!invitation || !invitation.is_open) {
        return (
            <AuthLayout
                kicker="Invite"
                title="This invite no longer works"
                band="bg-yellow"
                lead="It expired, was used, or was replaced by a newer one. Ask the person who invited you for a new link."
            >
                <Link href="/" className="btn btn-solid justify-self-start">
                    Go to my canvases
                </Link>
            </AuthLayout>
        );
    }

    const isInvitedAccount = signed_in_as?.toLowerCase() === invitation.email.toLowerCase();
    const inviter = invitation.inviter ?? 'Someone';

    return (
        <AuthLayout
            kicker="Invite"
            title={`Join ${invitation.team}`}
            lead={
                <>
                    {inviter} invited <span className="font-mono text-ink">{invitation.email}</span> as{' '}
                    <span className="font-semibold text-ink">{roleLabel[invitation.role].toLowerCase()}</span>.
                </>
            }
        >
            {signed_in_as === null && (
                <div className="grid gap-2">
                    <Link href="/register" className="btn btn-solid justify-center py-2.5 text-sm">
                        Create an account with {invitation.email}
                    </Link>
                    <Link href="/login" className="btn justify-center border border-line-2 py-2.5 text-sm">
                        I have an account
                    </Link>
                    <p className="text-xs text-ink-3">You come back here after logging in.</p>
                </div>
            )}

            {signed_in_as !== null && !isInvitedAccount && (
                <div className="grid gap-3">
                    <p className="rounded-xl border border-[#e8c40066] bg-highlight px-3.5 py-3 text-sm text-pretty">
                        You are logged in as <span className="font-mono">{signed_in_as}</span>. This invite is for{' '}
                        <span className="font-mono">{invitation.email}</span>.
                    </p>
                    <Link href="/logout" method="post" as="button" className="btn btn-solid justify-self-start">
                        Log out and switch account
                    </Link>
                </div>
            )}

            {isInvitedAccount && (
                <Link
                    href={`/invites/${token}`}
                    method="post"
                    as="button"
                    className="btn btn-solid justify-center py-2.5 text-sm"
                >
                    Accept and open {invitation.team}
                </Link>
            )}
        </AuthLayout>
    );
}
