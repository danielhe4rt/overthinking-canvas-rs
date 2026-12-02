import { Form } from '@inertiajs/react';

import { Field } from '@/layouts/AuthLayout';
import SettingsLayout, { Panel } from '@/layouts/SettingsLayout';
import { useShared } from '@/lib/team';

export default function Profile() {
    const { auth } = useShared();

    return (
        <SettingsLayout title="Profile">
            <Panel title="Your details" description="Other members see your name and email in the member list.">
                <Form
                    action="/settings/profile"
                    method="put"
                    options={{ preserveScroll: true }}
                    className="grid gap-3 sm:grid-cols-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Name" error={errors.name}>
                                <input
                                    name="name"
                                    defaultValue={auth.user?.name}
                                    required
                                    maxLength={120}
                                    className="field"
                                />
                            </Field>
                            <Field label="Email" error={errors.email}>
                                <input
                                    name="email"
                                    type="email"
                                    defaultValue={auth.user?.email}
                                    required
                                    className="field"
                                />
                            </Field>
                            <button type="submit" className="btn btn-solid justify-self-start" disabled={processing}>
                                Save
                            </button>
                        </>
                    )}
                </Form>
            </Panel>

            <Panel title="Password" description="Changing it logs out your other devices.">
                <Form
                    action="/settings/password"
                    method="put"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    resetOnError
                    className="grid gap-3 sm:grid-cols-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Current password" error={errors.current_password}>
                                <input
                                    name="current_password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                    className="field"
                                />
                            </Field>
                            <Field label="New password" error={errors.password}>
                                <input
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                    className="field"
                                />
                            </Field>
                            <Field label="Confirm" error={errors.password_confirmation}>
                                <input
                                    name="password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                    className="field"
                                />
                            </Field>
                            <button type="submit" className="btn btn-solid justify-self-start" disabled={processing}>
                                Change password
                            </button>
                        </>
                    )}
                </Form>
            </Panel>
        </SettingsLayout>
    );
}
