import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import SettingsLayout, { Panel, ReadOnlyNote } from '@/layouts/SettingsLayout';
import { canManage, useTeam, useTeamPath } from '@/lib/team';

type Project = { id: number; name: string; slug: string; canvases: number };

export default function Projects({ projects, unfiled }: { projects: Project[]; unfiled: number }) {
    const team = useTeam();
    const manages = canManage(team);

    return (
        <SettingsLayout title="Projects">
            <Panel
                title="How projects appear"
                description={
                    <>
                        When the agent publishes a canvas with <code className="font-mono text-ink">meta.project</code>,
                        the canvas joins the project of that name, created on first use. The canvas list filters by
                        project.
                    </>
                }
            >
                {!manages && <ReadOnlyNote />}
            </Panel>

            <Panel
                title={projects.length === 0 ? 'No projects yet' : `${projects.length} projects`}
                description={`${unfiled} canvases have no project.`}
            >
                {projects.length > 0 && (
                    <ul className="-mx-2 grid divide-y divide-line">
                        {projects.map((project) => (
                            <ProjectRow key={project.id} project={project} manages={manages} />
                        ))}
                    </ul>
                )}
            </Panel>
        </SettingsLayout>
    );
}

function ProjectRow({ project, manages }: { project: Project; manages: boolean }) {
    const teamPath = useTeamPath();
    const [editing, setEditing] = useState(false);
    const [confirming, setConfirming] = useState(false);

    if (editing) {
        return (
            <li className="px-2 py-3">
                <Form
                    action={teamPath(`/settings/projects/${project.id}`)}
                    method="put"
                    options={{ preserveScroll: true }}
                    onSuccess={() => setEditing(false)}
                    className="enter flex flex-wrap items-center gap-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="name"
                                defaultValue={project.name}
                                required
                                maxLength={80}
                                autoFocus
                                aria-label="Project name"
                                className="field min-w-0 flex-1 py-2"
                            />
                            <button type="button" className="btn" onClick={() => setEditing(false)}>
                                Cancel
                            </button>
                            <button type="submit" className="btn btn-solid" disabled={processing}>
                                Save
                            </button>
                            {errors.name && <p className="basis-full text-xs text-red">{errors.name}</p>}
                        </>
                    )}
                </Form>
            </li>
        );
    }

    return (
        <li className="flex flex-wrap items-center gap-3 px-2 py-3">
            <span className="grid min-w-0 flex-1">
                <span className="truncate text-sm font-semibold">{project.name}</span>
                <span className="font-mono text-xs text-ink-3">
                    {project.slug} · {project.canvases} {project.canvases === 1 ? 'canvas' : 'canvases'}
                </span>
            </span>
            {manages &&
                (confirming ? (
                    <span className="enter flex items-center gap-1">
                        <button type="button" className="btn px-2.5" onClick={() => setConfirming(false)}>
                            Keep
                        </button>
                        <Link
                            href={teamPath(`/settings/projects/${project.id}`)}
                            method="delete"
                            as="button"
                            preserveScroll
                            className="btn bg-red px-2.5 text-on-fill"
                        >
                            Delete project
                        </Link>
                    </span>
                ) : (
                    <>
                        <button type="button" className="btn px-2.5" onClick={() => setEditing(true)}>
                            Rename
                        </button>
                        <button type="button" className="btn px-2.5 text-red" onClick={() => setConfirming(true)}>
                            Delete
                        </button>
                    </>
                ))}
        </li>
    );
}
