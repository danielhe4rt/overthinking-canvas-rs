import { router } from '@inertiajs/react';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import { plural } from '@/components/format';
import { useSpecs } from '@/components/specs/context';
import { nextRelease, planFreeze, tally } from '@/lib/specs';

export default function FreezeModal({ open, url, onClose }: { open: boolean; url: string; onClose: () => void }) {
    const { specs, decisions, freeze, repos, openSpec } = useSpecs();
    const [release, setRelease] = useState(() => nextRelease(freeze));
    const [error, setError] = useState<string | null>(null);
    const [processing, setProcessing] = useState(false);
    const input = useRef<HTMLInputElement>(null);

    useEffect(() => {
        if (open) {
            setRelease(nextRelease(freeze));
            setError(null);
            input.current?.focus({ preventScroll: true });
        }
    }, [open, freeze]);

    const name = release.trim();
    const plan = planFreeze(specs, decisions, freeze, name || 'v1');
    const openCount = tally(specs, decisions).open;
    const blocked = plan.doubts.length > 0;
    const canFreeze = !blocked && plan.changes > 0 && name !== '' && !processing;

    function submit(event: FormEvent) {
        event.preventDefault();
        if (!canFreeze) return;

        setProcessing(true);
        setError(null);
        router.post(
            url,
            { release: name },
            {
                preserveScroll: true,
                preserveState: true,
                onSuccess: onClose,
                onError: (errors) =>
                    setError(errors.release ?? Object.values(errors)[0] ?? 'The scope was not frozen.'),
                onFinish: () => setProcessing(false),
            },
        );
    }

    return (
        <form
            className={`sp-modal ${open ? 'is-open' : ''}`}
            role="dialog"
            aria-modal="true"
            aria-labelledby="sp-freeze-title"
            aria-hidden={!open}
            inert={!open}
            onSubmit={submit}
        >
            <div className="sp-modal-h">
                <h3 id="sp-freeze-title">Freeze scope {name}</h3>
                <p>
                    Stores one tag per decided scenario in {plural(plan.files.length, 'file', 'files')}. The agent
                    writes them and commits in {repos.map((repo) => repo.repo).join(' and ') || 'each repo'}.{' '}
                    {plural(openCount, 'open scenario stays', 'open scenarios stay')} untagged.
                </p>
            </div>
            <div className="sp-modal-b scroll-thin">
                <label className="sp-release">
                    <span>Release</span>
                    <input
                        ref={input}
                        className="sp-input"
                        value={release}
                        onChange={(event) => setRelease(event.target.value)}
                        aria-invalid={error ? true : undefined}
                        aria-describedby={error ? 'sp-release-error' : undefined}
                        autoComplete="off"
                    />
                    <span className="sp-hint">
                        In becomes <span className="sp-mono">@{name || 'v1'}</span>
                    </span>
                </label>
                {error && (
                    <p id="sp-release-error" role="alert" className="sp-error">
                        {error}
                    </p>
                )}
                {blocked && (
                    <div className="sp-blocker">
                        {plural(plan.doubts.length, 'doubt blocks', 'doubts block')} the freeze:{' '}
                        {plan.doubts.map((anchor, index) => {
                            const [spec, scenario] = anchor.split('/');

                            return (
                                <span key={anchor}>
                                    {index > 0 && ', '}
                                    <button
                                        type="button"
                                        onClick={() => {
                                            onClose();
                                            openSpec(spec, `sc-${scenario}`);
                                        }}
                                    >
                                        {anchor}
                                    </button>
                                </span>
                            );
                        })}
                        . Resolve them first.
                    </div>
                )}
                {plan.files.length === 0 && <p className="sp-hint">No changes since the last freeze.</p>}
                {plan.files.map((file) => (
                    <div key={file.path} className="sp-diff">
                        <div className="sp-file">{file.path}</div>
                        <pre>
                            {file.lines.map((line) => (
                                <span key={line.anchor}>
                                    <span className="sp-del">-{line.before}</span>
                                    <span className="sp-add">+{line.after}</span>
                                </span>
                            ))}
                        </pre>
                    </div>
                ))}
            </div>
            <div className="sp-modal-f">
                <span className="sp-hint">commit: docs: freeze scope {name}</span>
                <button type="button" className="sp-btn" onClick={onClose}>
                    Cancel
                </button>
                <button type="submit" className="sp-btn is-solid" disabled={!canFreeze}>
                    {processing ? 'Freezing' : 'Freeze'}
                </button>
            </div>
        </form>
    );
}
