import { Form, Link } from '@inertiajs/react';

import AuthLayout, { Field } from '@/layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout
            title="Log in"
            lead="Your canvases, your team's questions, and the agent that answers them."
            footer={
                <>
                    New here?{' '}
                    <Link href="/register" className="font-semibold text-ink underline underline-offset-4">
                        Create an account
                    </Link>
                </>
            }
        >
            <Form action="/login" method="post" resetOnError={['password']} className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field label="Email" error={errors.email}>
                            <input
                                name="email"
                                type="email"
                                autoComplete="email"
                                required
                                autoFocus
                                className="field"
                                aria-invalid={errors.email ? true : undefined}
                            />
                        </Field>
                        <Field label="Password" error={errors.password}>
                            <input
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                className="field"
                                aria-invalid={errors.password ? true : undefined}
                            />
                        </Field>
                        <label className="flex items-center gap-2 text-sm text-ink-2">
                            <input type="checkbox" name="remember" value="1" className="size-4 accent-ink" />
                            Keep me logged in on this device
                        </label>
                        <button
                            type="submit"
                            className="btn btn-solid justify-center py-2.5 text-sm"
                            disabled={processing}
                        >
                            {processing ? 'Logging in…' : 'Log in'}
                        </button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
