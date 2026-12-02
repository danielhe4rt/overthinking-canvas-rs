import { useForm } from '@inertiajs/react';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import { CloseIcon, TargetIcon } from '@/components/icons';
import { type Draft, submitOnModEnter } from '@/components/viewer/NewQuestionForm';
import { useTeamPath } from '@/lib/team';

export const acceptedImages = ['image/png', 'image/jpeg', 'image/gif', 'image/webp'];

const maxBytes = 20 * 1024 * 1024;

export type ImageDraft = { id: number; file: File; target: string | null };

export type PickState = { picking: boolean; picked: Draft | null };

type PointsTo = 'none' | 'url' | 'item';

type ImageFields = {
    file: File;
    caption: string;
    version: number;
    target: string;
    points_to_url: string;
    points_to_anchor: string;
    points_to_label: string;
};

type Props = {
    slug: string;
    version: number;
    draft: ImageDraft;
    pick: PickState;
    onPick: () => void;
    onCancelPick: () => void;
    onBusyChange: (busy: boolean) => void;
    onDone: () => void;
};

const pointsToOptions: { value: PointsTo; label: string }[] = [
    { value: 'none', label: 'Nothing' },
    { value: 'url', label: 'A URL' },
    { value: 'item', label: 'A canvas item' },
];

function fileProblem(file: File): string | null {
    if (!acceptedImages.includes(file.type)) {
        return 'This file is not PNG, JPEG, GIF, or WebP.';
    }

    if (file.size > maxBytes) {
        return 'The image is larger than 20 MB.';
    }

    return null;
}

function formatSize(bytes: number): string {
    if (bytes < 1024 * 1024) {
        return `${Math.max(1, Math.round(bytes / 1024))} KB`;
    }

    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function payload(data: ImageFields, pointsTo: PointsTo, picked: Draft | null): Record<string, File | string | number> {
    const body: Record<string, File | string | number> = {
        file: data.file,
        caption: data.caption.trim(),
        version: data.version,
    };

    if (data.target) {
        body.target = data.target;
    }

    if (pointsTo === 'url') {
        body.points_to_url = data.points_to_url.trim();
    }

    if (pointsTo === 'item' && picked) {
        body.points_to_anchor = picked.anchor;
    }

    const label = pointsTo === 'item' && picked ? picked.label || picked.frame_id : data.points_to_label.trim();

    if (pointsTo !== 'none' && label) {
        body.points_to_label = label;
    }

    return body;
}

export default function NewImageForm({
    slug,
    version,
    draft,
    pick,
    onPick,
    onCancelPick,
    onBusyChange,
    onDone,
}: Props) {
    const teamPath = useTeamPath();
    const preview = useRef<HTMLImageElement>(null);
    const [size, setSize] = useState<{ width: number; height: number } | null>(null);
    const [pointsTo, setPointsTo] = useState<PointsTo>('none');
    const form = useForm<ImageFields>({
        file: draft.file,
        caption: '',
        version,
        target: draft.target ?? '',
        points_to_url: '',
        points_to_anchor: '',
        points_to_label: '',
    });

    const problem = fileProblem(draft.file);
    const percent = form.progress?.percentage;
    const pointerError = form.errors.points_to_anchor ?? form.errors.points_to_url ?? form.errors.points_to_label;
    const otherError = form.errors.version ?? form.errors.target;

    useEffect(() => {
        const url = URL.createObjectURL(draft.file);

        if (preview.current) {
            preview.current.src = url;
        }

        return () => URL.revokeObjectURL(url);
    }, [draft.file]);

    function choosePointsTo(next: PointsTo) {
        if (pick.picking && next !== 'item') {
            onCancelPick();
        }

        form.clearErrors('points_to_anchor', 'points_to_url', 'points_to_label');
        setPointsTo(next);
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        const itemMissing = pointsTo === 'item' && !pick.picked;

        if (problem || form.processing) {
            return;
        }

        if (itemMissing) {
            form.setError('points_to_anchor', 'Pick an item on the canvas or change the option.');

            return;
        }

        if (pick.picking) {
            onCancelPick();
        }

        form.transform((data) => payload(data, pointsTo, pick.picked));
        onBusyChange(true);
        form.post(teamPath(`/c/${slug}/images`), {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: onDone,
            onFinish: () => onBusyChange(false),
        });
    }

    return (
        <form
            onSubmit={submit}
            className="enter grid grid-cols-1 gap-3 rounded-2xl border border-[#2fae7c55] bg-mint-bg/60 p-3.5"
            aria-label="New image"
            aria-busy={form.processing}
        >
            <div className="flex items-center gap-2">
                <h3 className="text-sm font-semibold">New image</h3>
                <button
                    type="button"
                    className="btn ml-auto p-1.5"
                    onClick={onDone}
                    disabled={form.processing}
                    aria-label="Discard image"
                >
                    <CloseIcon width={14} height={14} />
                </button>
            </div>

            <figure className="grid grid-cols-1 gap-1.5">
                <div className="grid max-h-56 place-items-center overflow-hidden rounded-xl border border-line-2 bg-white">
                    <img
                        ref={preview}
                        alt="Image preview"
                        className="max-h-56 w-full object-contain"
                        onLoad={(event) =>
                            setSize({
                                width: event.currentTarget.naturalWidth,
                                height: event.currentTarget.naturalHeight,
                            })
                        }
                    />
                </div>
                <figcaption className="flex min-w-0 gap-2 font-mono text-[11px] text-ink-3">
                    <span className="truncate">{draft.file.name}</span>
                    <span className="shrink-0">
                        {formatSize(draft.file.size)}
                        {size && ` · ${size.width}×${size.height}`}
                    </span>
                </figcaption>
            </figure>

            {draft.target && (
                <p className="text-xs text-ink-2">Goes into the image board where you pasted or dropped it.</p>
            )}

            {(problem ?? form.errors.file) && (
                <p className="text-xs text-red" role="alert">
                    {problem ?? form.errors.file}
                </p>
            )}

            <div className="grid grid-cols-1 gap-1.5">
                <label htmlFor="new-image-caption" className="text-xs font-semibold text-ink-2">
                    Caption
                </label>
                <textarea
                    id="new-image-caption"
                    rows={3}
                    required
                    maxLength={500}
                    autoFocus
                    value={form.data.caption}
                    onChange={(event) => form.setData('caption', event.target.value)}
                    onKeyDown={submitOnModEnter}
                    aria-invalid={form.errors.caption ? true : undefined}
                    aria-describedby={form.errors.caption ? 'new-image-caption-error' : undefined}
                    placeholder="What does this image show?"
                    className="field"
                />
                {form.errors.caption && (
                    <p id="new-image-caption-error" className="text-xs text-red">
                        {form.errors.caption}
                    </p>
                )}
            </div>

            <fieldset className="grid grid-cols-1 gap-2">
                <legend className="mb-1.5 text-xs font-semibold text-ink-2">Points to</legend>
                <div className="flex flex-wrap gap-1">
                    {pointsToOptions.map((option) => (
                        <label
                            key={option.value}
                            className={`fchip cursor-pointer has-focus-visible:outline-2 has-focus-visible:outline-blue ${
                                pointsTo === option.value ? 'border-current bg-white text-ink' : ''
                            }`}
                        >
                            <input
                                type="radio"
                                name="points-to"
                                value={option.value}
                                checked={pointsTo === option.value}
                                onChange={() => choosePointsTo(option.value)}
                                className="sr-only"
                            />
                            {option.label}
                        </label>
                    ))}
                </div>

                {pointsTo === 'url' && (
                    <div className="grid grid-cols-1 gap-2">
                        <label htmlFor="new-image-url" className="sr-only">
                            URL
                        </label>
                        <input
                            id="new-image-url"
                            type="url"
                            required
                            pattern="https?://.+"
                            value={form.data.points_to_url}
                            onChange={(event) => form.setData('points_to_url', event.target.value)}
                            aria-invalid={form.errors.points_to_url ? true : undefined}
                            placeholder="https://github.com/acme/app/pull/42"
                            className="field"
                        />
                        <label htmlFor="new-image-label" className="sr-only">
                            Link label
                        </label>
                        <input
                            id="new-image-label"
                            type="text"
                            maxLength={200}
                            value={form.data.points_to_label}
                            onChange={(event) => form.setData('points_to_label', event.target.value)}
                            placeholder="Label (optional), e.g. #42"
                            className="field"
                        />
                    </div>
                )}

                {pointsTo === 'item' && (
                    <div className="grid grid-cols-1 gap-2">
                        {pick.picking ? (
                            <div
                                role="status"
                                className="flex items-center gap-2 rounded-xl border border-dashed border-mint bg-white px-3 py-2 text-sm"
                            >
                                <span className="min-w-0 flex-1">
                                    Click an item on the canvas. <kbd className="font-mono text-xs">Esc</kbd> cancels.
                                </span>
                                <button type="button" className="btn px-2.5" onClick={onCancelPick}>
                                    Cancel
                                </button>
                            </div>
                        ) : (
                            <div className="flex min-w-0 items-center gap-2">
                                {pick.picked && (
                                    <span className="anchor-tag min-w-0" title={pick.picked.anchor}>
                                        <TargetIcon width={12} height={12} className="shrink-0" />
                                        <span className="truncate">{pick.picked.label || pick.picked.frame_id}</span>
                                    </span>
                                )}
                                <button type="button" className="btn shrink-0 px-2.5" onClick={onPick}>
                                    <TargetIcon width={14} height={14} />
                                    {pick.picked ? 'Change' : 'Pick item on canvas'}
                                </button>
                            </div>
                        )}
                    </div>
                )}

                {pointerError && <p className="text-xs text-red">{pointerError}</p>}
            </fieldset>

            {otherError && <p className="text-xs text-red">{otherError} Reload the page and try again.</p>}

            {form.processing && (
                <div role="status" className="grid grid-cols-1 gap-1.5">
                    <p className="text-sm text-mint-ink">
                        Uploading to WaifuVault…{percent !== undefined && ` ${Math.round(percent)}%`}
                    </p>
                    <progress
                        max={100}
                        value={percent}
                        aria-label="Upload progress"
                        className="h-1.5 w-full overflow-hidden rounded-full accent-mint"
                    />
                </div>
            )}

            <div className="flex items-center gap-2">
                <span className="font-mono text-[11px] text-ink-3 max-sm:hidden">Ctrl+Enter sends</span>
                <button type="button" className="btn ml-auto" onClick={onDone} disabled={form.processing}>
                    Cancel
                </button>
                <button type="submit" className="btn btn-solid" disabled={form.processing || problem !== null}>
                    {form.processing ? 'Sending…' : 'Add to image board'}
                </button>
            </div>
        </form>
    );
}
