import { useEffect, useRef } from 'react';

import { CodeLines } from '@/components/specs/Code';
import { type EvidenceTarget, evidenceLabel, useSpecs } from '@/components/specs/context';

export default function EvidenceDrawer({
    target,
    open,
    onClose,
}: {
    target: EvidenceTarget | null;
    open: boolean;
    onClose: () => void;
}) {
    const { repo, check } = useSpecs();
    const close = useRef<HTMLButtonElement>(null);
    const snippet = target?.evidence.snippet ?? null;
    const hitLine = target?.evidence.line ?? null;

    useEffect(() => {
        if (open) close.current?.focus({ preventScroll: true });
    }, [open, target]);

    return (
        <aside
            className={`sp-drawer ${open ? 'is-open' : ''}`}
            role="dialog"
            aria-modal="true"
            aria-label="Evidence in code"
            aria-hidden={!open}
            inert={!open}
        >
            {target && (
                <>
                    <div className="sp-drawer-h">
                        <div className="min-w-0 flex-1">
                            <div className="sp-path">{evidenceLabel(target.evidence)}</div>
                            <small>
                                {repo} @ {check.commit} · evidence for {target.anchor}
                            </small>
                        </div>
                        <button ref={close} type="button" className="sp-btn" onClick={onClose}>
                            Close <kbd>Esc</kbd>
                        </button>
                    </div>
                    <div className="sp-drawer-b scroll-thin">
                        {snippet ? (
                            <CodeLines
                                lines={snippet.lines.map((line) => [{ text: line }])}
                                start={snippet.start}
                                isHit={(line) => line === hitLine}
                            />
                        ) : (
                            <div className="sp-placeholder">The check sent no snippet for this evidence.</div>
                        )}
                        <div>
                            <div className="sp-lbl">Agent check</div>
                            <div className="sp-note">{target.note || 'No note.'}</div>
                        </div>
                        <div>
                            <div className="sp-lbl">Spec</div>
                            <div className="sp-hint">{target.subject}</div>
                        </div>
                    </div>
                </>
            )}
        </aside>
    );
}
