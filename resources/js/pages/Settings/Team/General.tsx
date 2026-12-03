import { Form } from '@inertiajs/react';
import { useState } from 'react';

import { Field } from '@/layouts/AuthLayout';
import SettingsLayout, { Panel, ReadOnlyNote } from '@/layouts/SettingsLayout';
import { canManage, useTeam } from '@/lib/team';

type Props = {
    details: { slug: string; name: string; personal: boolean; members: number; canvases: number; projects: number };
};

export default function General({ details }: Props) {
    const team = useTeam();
    const [confirmation, setConfirmation] = useState('');
    const isOwner = team?.role === 'owner';
    const canDelete = isOwner && !details.personal;
    const isMyPersonalTeam = isOwner && details.personal;

    return (
        <SettingsLayout title="General">
            <dl className="grid grid-cols-3 gap-3">
                {[
                    ['Members', details.members],
                    ['Canvases', details.canvases],
                    ['Projects', details.projects],
                ].map(([label, value]) => (
                    <div key={label} className="rounded-2xl border border-line-2 bg-card px-4 py-3 shadow-frame">
                        <dt className="kicker">{label}</dt>
                        <dd className="mt-1 font-mono text-2xl font-bold tabular-nums">{value}</dd>
                    </div>
                ))}
            </dl>

            <Panel
                title="Team name"
                description="Members see this name in the team switcher. The address stays the same."
            >
                {canManage(team) ? (
                    <Form
                        action={`/t/${details.slug}/settings`}
                        method="put"
                        options={{ preserveScroll: true }}
                        className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Field label="Name" error={errors.name}>
                                    <input
                                        name="name"
                                        defaultValue={details.name}
                                        required
                                        maxLength={80}
                                        className="field"
                                    />
                                </Field>
                                <button
                                    type="submit"
                                    className="btn btn-solid h-[42px] justify-center"
                                    disabled={processing}
                                >
                                    Save
                                </button>
                            </>
                        )}
                    </Form>
                ) : (
                    <ReadOnlyNote />
                )}
                <p className="font-mono text-xs text-ink-3">Address: /t/{details.slug}</p>
            </Panel>

            {isOwner && (
                <Panel
                    tone="danger"
                    title="Delete team"
                    description={
                        isMyPersonalTeam
                            ? 'This is your personal team. It stays as long as your account does.'
                            : 'Deletes every canvas, version, question, project and token of this team. This cannot be undone.'
                    }
                >
                    {canDelete && (
                        <Form
                            action={`/t/${details.slug}/settings`}
                            method="delete"
                            className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end"
                        >
                            {({ processing }) => (
                                <>
                                    <Field label={`Type ${details.slug} to confirm`}>
                                        <input
                                            value={confirmation}
                                            onChange={(event) => setConfirmation(event.target.value)}
                                            autoComplete="off"
                                            className="field font-mono"
                                        />
                                    </Field>
                                    <button
                                        type="submit"
                                        className="btn h-[42px] justify-center bg-red text-on-fill"
                                        disabled={processing || confirmation !== details.slug}
                                    >
                                        Delete team
                                    </button>
                                </>
                            )}
                        </Form>
                    )}
                </Panel>
            )}
        </SettingsLayout>
    );
}
