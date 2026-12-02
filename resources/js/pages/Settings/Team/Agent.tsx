import { Form, Link, usePage } from '@inertiajs/react';

import CopyField from '@/components/CopyField';
import TimeAgo from '@/components/TimeAgo';
import { Field } from '@/layouts/AuthLayout';
import SettingsLayout, { Panel } from '@/layouts/SettingsLayout';
import { useTeam, useTeamPath } from '@/lib/team';
import type { Flash } from '@/types/shared';

type Token = { id: number; name: string; last_four: string; last_used_at: string | null; created_at: string };

export default function Agent({ tokens, mcp_url }: { tokens: Token[]; mcp_url: string }) {
    const team = useTeam();
    const teamPath = useTeamPath();
    const flash = usePage().flash as Flash;
    const created = flash.token;
    const command = (token: string) =>
        `claude mcp add --transport http overthinking-canvas ${mcp_url} --header "Authorization: Bearer ${token}"`;

    return (
        <SettingsLayout title="Agent">
            <Panel
                title="Connect Claude Code"
                description={
                    <>
                        A token lets an agent read and publish the canvases of <b>{team?.name}</b> as you. Each token
                        works for this team only.
                    </>
                }
            >
                <Form
                    action={teamPath('/settings/agent')}
                    method="post"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Token name" error={errors.name}>
                                <input
                                    name="name"
                                    required
                                    maxLength={60}
                                    placeholder="Where it runs, such as laptop or ci"
                                    className="field"
                                />
                            </Field>
                            <button
                                type="submit"
                                className="btn btn-solid h-[42px] justify-center"
                                disabled={processing}
                            >
                                Create token
                            </button>
                        </>
                    )}
                </Form>

                {created && (
                    <div className="enter grid min-w-0 gap-3 rounded-2xl border border-[#2fae7c55] bg-mint-bg/60 p-4">
                        <p className="text-sm">
                            <span className="font-semibold">{created.name}</span> is ready. Copy it now: it is not shown
                            again.
                        </p>
                        <CopyField value={created.plain} label="Token" secret />
                        <p className="kicker mt-1">Run in your terminal</p>
                        <CopyField value={command(created.plain)} label="Command that adds the MCP server" />
                    </div>
                )}

                <div className="grid gap-1.5">
                    <p className="kicker">MCP address</p>
                    <CopyField value={mcp_url} label="MCP address" />
                </div>
            </Panel>

            <Panel
                title="Your tokens"
                description="Only you see your tokens. A token stops working when you leave the team."
            >
                {tokens.length === 0 ? (
                    <p className="text-sm text-ink-3">No tokens yet.</p>
                ) : (
                    <ul className="-mx-2 grid divide-y divide-line">
                        {tokens.map((token) => (
                            <li key={token.id} className="flex flex-wrap items-center gap-3 px-2 py-3">
                                <span className="grid min-w-0 flex-1">
                                    <span className="truncate text-sm font-semibold">{token.name}</span>
                                    <span className="font-mono text-xs text-ink-3">
                                        oc_…{token.last_four} · created <TimeAgo value={token.created_at} /> ·{' '}
                                        {token.last_used_at ? (
                                            <>
                                                used <TimeAgo value={token.last_used_at} />
                                            </>
                                        ) : (
                                            'never used'
                                        )}
                                    </span>
                                </span>
                                <Link
                                    href={teamPath(`/settings/agent/${token.id}`)}
                                    method="delete"
                                    as="button"
                                    preserveScroll
                                    className="btn px-2.5 text-red"
                                >
                                    Revoke
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </Panel>
        </SettingsLayout>
    );
}
