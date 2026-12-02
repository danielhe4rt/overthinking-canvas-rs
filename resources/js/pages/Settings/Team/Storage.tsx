import { Form, Link } from '@inertiajs/react';

import CopyField from '@/components/CopyField';
import { Field } from '@/layouts/AuthLayout';
import SettingsLayout, { Panel, ReadOnlyNote } from '@/layouts/SettingsLayout';
import { canManage, useTeam, useTeamPath } from '@/lib/team';

export default function Storage({ connected, hint }: { connected: boolean; hint: string | null }) {
    const team = useTeam();
    const teamPath = useTeamPath();
    const manages = canManage(team);

    return (
        <SettingsLayout title="Storage">
            <Panel
                title="WaifuVault bucket"
                description="Images and exported HTML of this team go to this bucket. Anyone with a file link can open the file."
                footer={
                    connected &&
                    manages && (
                        <Link
                            href={teamPath('/settings/storage')}
                            method="delete"
                            as="button"
                            preserveScroll
                            className="btn ml-auto px-2.5 text-red"
                        >
                            Disconnect
                        </Link>
                    )
                }
            >
                <div className="flex items-center gap-3 rounded-2xl border border-line-2 bg-paper/70 px-4 py-3">
                    <span
                        aria-hidden="true"
                        className={`size-2.5 rounded-full ${connected ? 'bg-mint' : 'bg-ink-3/50'}`}
                    />
                    <span className="grid">
                        <span className="text-sm font-semibold">{connected ? 'Connected' : 'No bucket'}</span>
                        <span className="font-mono text-xs text-ink-3">
                            {connected ? `token ending in ${hint}` : 'Uploads go to WaifuVault without a bucket.'}
                        </span>
                    </span>
                </div>

                {manages ? (
                    <Form
                        action={teamPath('/settings/storage')}
                        method="put"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Field
                                    label={connected ? 'Replace the bucket token' : 'Bucket token'}
                                    error={errors.bucket}
                                >
                                    <input
                                        name="bucket"
                                        required
                                        maxLength={200}
                                        autoComplete="off"
                                        spellCheck={false}
                                        placeholder="Paste the token"
                                        className="field font-mono"
                                    />
                                </Field>
                                <button
                                    type="submit"
                                    className="btn btn-solid h-[42px] justify-center"
                                    disabled={processing}
                                >
                                    {processing ? 'Checking…' : connected ? 'Replace' : 'Connect'}
                                </button>
                            </>
                        )}
                    </Form>
                ) : (
                    <ReadOnlyNote />
                )}
                {manages && (
                    <p className="text-xs text-ink-3">
                        The server checks the token with WaifuVault before it saves it, and stores it encrypted.
                    </p>
                )}
            </Panel>

            <Panel
                title="Get a bucket"
                description="WaifuVault ties a bucket to the IP that creates it, so create it from your own machine and paste the token above."
            >
                <CopyField
                    value="curl -s https://waifuvault.moe/rest/bucket/create"
                    label="Command that creates a bucket"
                />
                <p className="text-xs text-ink-3">
                    The answer has a token field. Keep it: it is the only way to manage the files.
                </p>
            </Panel>
        </SettingsLayout>
    );
}
