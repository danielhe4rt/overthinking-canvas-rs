import { Form } from '@inertiajs/react';
import type { KeyboardEvent } from 'react';

import { CloseIcon, TargetIcon } from '@/components/icons';
import { useTeamPath } from '@/lib/team';

export type Draft = { anchor: string; label: string; frame_id: string };

type Props = {
    slug: string;
    version: number;
    draft: Draft;
    onDone: () => void;
};

export function submitOnModEnter(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
        event.preventDefault();
        event.currentTarget.form?.requestSubmit();
    }
}

export default function NewQuestionForm({ slug, version, draft, onDone }: Props) {
    const teamPath = useTeamPath();

    return (
        <Form
            action={teamPath(`/c/${slug}/questions`)}
            method="post"
            options={{ preserveScroll: true }}
            transform={(data) => ({ ...data, version: Number(data.version) })}
            onSuccess={onDone}
            className="enter grid grid-cols-1 gap-2.5 rounded-2xl border border-[#e8c40066] bg-highlight p-3.5"
            aria-label="New question"
        >
            {({ errors, processing }) => {
                const anchorError = errors.anchor ?? errors.version ?? errors.label;

                return (
                    <>
                        <div className="flex items-center gap-2">
                            <h3 className="text-sm font-semibold">New question</h3>
                            <button
                                type="button"
                                className="btn ml-auto p-1.5"
                                onClick={onDone}
                                aria-label="Cancel question"
                            >
                                <CloseIcon width={14} height={14} />
                            </button>
                        </div>

                        <span className="anchor-tag justify-self-start" title={draft.anchor}>
                            <TargetIcon width={12} height={12} className="shrink-0" />
                            <span className="truncate">{draft.label || draft.frame_id}</span>
                        </span>

                        <input type="hidden" name="version" value={version} />
                        <input type="hidden" name="anchor" value={draft.anchor} />
                        <input type="hidden" name="label" value={draft.label} />

                        <label htmlFor="new-question-body" className="sr-only">
                            Your question
                        </label>
                        <textarea
                            id="new-question-body"
                            name="body"
                            rows={4}
                            required
                            maxLength={4000}
                            autoFocus
                            onKeyDown={submitOnModEnter}
                            aria-invalid={errors.body ? true : undefined}
                            aria-describedby={errors.body ? 'new-question-error' : undefined}
                            placeholder="What do you want to know about this item?"
                            className="field"
                        />

                        {errors.body && (
                            <p id="new-question-error" className="text-xs text-red">
                                {errors.body}
                            </p>
                        )}
                        {anchorError && (
                            <p className="text-xs text-red">{anchorError} Click the item again to reload the anchor.</p>
                        )}

                        <div className="flex items-center gap-2">
                            <span className="font-mono text-[11px] text-ink-3 max-sm:hidden">Ctrl+Enter sends</span>
                            <button type="button" className="btn ml-auto" onClick={onDone}>
                                Cancel
                            </button>
                            <button type="submit" className="btn btn-solid" disabled={processing}>
                                {processing ? 'Sending…' : 'Ask'}
                            </button>
                        </div>
                    </>
                );
            }}
        </Form>
    );
}
