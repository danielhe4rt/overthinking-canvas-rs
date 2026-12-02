import { Form, Link } from '@inertiajs/react';

import { TeamMark, teamBadge } from '@/components/TeamSwitcher';
import { Field } from '@/layouts/AuthLayout';
import SettingsLayout, { Panel } from '@/layouts/SettingsLayout';
import { useShared } from '@/lib/team';

export default function Teams() {
    const { teams } = useShared();

    return (
        <SettingsLayout title="Teams">
            <Panel
                title="Your teams"
                description="Each team has its own canvases, questions, projects, storage and agent tokens."
            >
                <ul className="-mx-2 grid divide-y divide-line">
                    {teams.map((team) => (
                        <li key={team.slug} className="flex flex-wrap items-center gap-3 px-2 py-3">
                            <TeamMark name={team.name} size={32} />
                            <span className="grid min-w-0 flex-1">
                                <span className="truncate text-sm font-semibold">{team.name}</span>
                                <span className="font-mono text-xs text-ink-3">
                                    /t/{team.slug} · {teamBadge(team).toLowerCase()}
                                </span>
                            </span>
                            <Link href={`/t/${team.slug}/settings`} className="btn px-2.5">
                                Settings
                            </Link>
                            <Link href={`/t/${team.slug}`} className="btn btn-solid px-2.5">
                                Open
                            </Link>
                        </li>
                    ))}
                </ul>
            </Panel>

            <Panel title="Create a team" description="You become its owner. Invite people from its Members page.">
                <Form
                    action="/teams"
                    method="post"
                    className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Team name" error={errors.name}>
                                <input
                                    name="name"
                                    required
                                    maxLength={80}
                                    placeholder="Acme Research"
                                    className="field"
                                />
                            </Field>
                            <button
                                type="submit"
                                className="btn btn-solid h-[42px] justify-center"
                                disabled={processing}
                            >
                                Create team
                            </button>
                        </>
                    )}
                </Form>
            </Panel>
        </SettingsLayout>
    );
}
