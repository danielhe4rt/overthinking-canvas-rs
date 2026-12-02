import { Form, Link } from '@inertiajs/react';

import AuthLayout, { Field } from '@/layouts/AuthLayout';

export default function Register() {
    return (
        <AuthLayout
            title="Create your account"
            lead="You get a personal team right away. Invite people or create more teams later."
            footer={
                <>
                    Have an account?{' '}
                    <Link href="/login" className="font-semibold text-ink underline underline-offset-4">
                        Log in
                    </Link>
                </>
            }
        >
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="grid gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" error={errors.name}>
                            <input
                                name="name"
                                autoComplete="name"
                                required
                                maxLength={120}
                                autoFocus
                                className="field"
                                aria-invalid={errors.name ? true : undefined}
                            />
                        </Field>
                        <Field label="Email" error={errors.email}>
                            <input
                                name="email"
                                type="email"
                                autoComplete="email"
                                required
                                className="field"
                                aria-invalid={errors.email ? true : undefined}
                            />
                        </Field>
                        <Field label="Password" error={errors.password} hint="At least 8 characters.">
                            <input
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                required
                                className="field"
                                aria-invalid={errors.password ? true : undefined}
                            />
                        </Field>
                        <Field label="Confirm password" error={errors.password_confirmation}>
                            <input
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                                className="field"
                            />
                        </Field>
                        <button
                            type="submit"
                            className="btn btn-solid justify-center py-2.5 text-sm"
                            disabled={processing}
                        >
                            {processing ? 'Creating…' : 'Create account'}
                        </button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
