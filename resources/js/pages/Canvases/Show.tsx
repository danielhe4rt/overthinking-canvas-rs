import { Link, usePage, usePoll } from '@inertiajs/react';
import { type ChangeEvent, type KeyboardEvent, type ReactNode, useEffect, useMemo, useRef, useState } from 'react';

import { formatDay } from '@/components/format';
import { BackIcon, CloseIcon, ImageIcon, PanelIcon } from '@/components/icons';
import ThemeToggle from '@/components/ThemeToggle';
import DetailsPanel, { type DetailView } from '@/components/viewer/DetailsPanel';
import ExportMenu from '@/components/viewer/ExportMenu';
import NewImageForm, { acceptedImages, type ImageDraft, type PickState } from '@/components/viewer/NewImageForm';
import type { Draft } from '@/components/viewer/NewQuestionForm';
import QuestionsPanel from '@/components/viewer/QuestionsPanel';
import { useCanvasBridge } from '@/components/viewer/useCanvasBridge';
import VersionsPanel from '@/components/viewer/VersionsPanel';
import type { Badges, CanvasMessage } from '@/types/bridge';
import type { CanvasShowProps, Question } from '@/types/canvas';
import { useTeamPath } from '@/lib/team';

type Tab = 'details' | 'questions' | 'versions';

const tabs: Tab[] = ['details', 'questions', 'versions'];

const panelKey = 'oc.panel';

function readPanelPreference(): boolean {
    try {
        const stored = window.localStorage.getItem(panelKey);

        if (stored !== null) {
            return stored === '1';
        }
    } catch {
        // Private mode or blocked storage: fall back to the screen size.
    }

    return window.matchMedia('(min-width: 1024px)').matches;
}

function savePanelPreference(open: boolean) {
    try {
        window.localStorage.setItem(panelKey, open ? '1' : '0');
    } catch {
        // Nothing to do: the panel still works for this visit.
    }
}

const idlePick: PickState = { picking: false, picked: null };

function asFile(blob: Blob): File {
    if (blob instanceof File) {
        return blob;
    }

    const extension = blob.type.split('/')[1] ?? 'png';

    return new File([blob], `pasted.${extension === 'jpeg' ? 'jpg' : extension}`, { type: blob.type });
}

function flashText(flash: unknown): string | null {
    if (typeof flash !== 'object' || flash === null) {
        return null;
    }

    const text = Object.values(flash).find((value) => typeof value === 'string' && value.length > 0);

    return typeof text === 'string' ? text : null;
}

function countBadges(questions: Question[]): Badges {
    const badges: Badges = {};

    for (const question of questions) {
        if (question.located && question.status !== 'resolved') {
            badges[question.anchor] = (badges[question.anchor] ?? 0) + 1;
        }
    }

    return badges;
}

export default function Show({
    canvas,
    version,
    versions,
    questions,
    view_url,
    export_url,
    exports,
    focus_question,
}: CanvasShowProps) {
    const teamPath = useTeamPath();
    usePoll(10000, { only: ['canvas', 'versions', 'questions', 'exports'] });

    const frame = useRef<HTMLIFrameElement>(null);
    const bootFocusDone = useRef(false);
    const [boots, setBoots] = useState(0);
    const [panelOpen, setPanelOpen] = useState(() => focus_question !== null || readPanelPreference());
    const [tab, setTab] = useState<Tab>('questions');
    const [draft, setDraft] = useState<Draft | null>(null);
    const [detail, setDetail] = useState<DetailView | null>(null);
    const [imageDraft, setImageDraft] = useState<ImageDraft | null>(null);
    const [pick, setPick] = useState<PickState>(idlePick);
    const [notice, setNotice] = useState<string | null>(null);
    const uploading = useRef(false);
    const imageInput = useRef<HTMLInputElement>(null);
    const flash = flashText(usePage().flash);
    const [anchorFilter, setAnchorFilter] = useState<string | null>(null);
    const [expanded, setExpanded] = useState<number | null>(focus_question);
    const [openedOnLatest] = useState(version.number === canvas.current_version);

    const badgesKey = useMemo(() => JSON.stringify(countBadges(questions)), [questions]);
    const openCount = questions.filter((question) => question.status === 'open').length;
    const latest = canvas.current_version;
    const newerArrived = openedOnLatest && latest > version.number;
    const onOldVersion = !newerArrived && version.number < latest;

    const post = useCanvasBridge(frame, receive);

    function showQuestions() {
        setTab('questions');
        setPanelOpen(true);
    }

    function focusOnCanvas(question: Question) {
        if (question.located) {
            post({ source: 'oc-host', type: 'focus', anchor: question.anchor });
        }
    }

    function showPanel() {
        setPanelOpen(true);
    }

    function openImage(file: File, target: string | null) {
        if (uploading.current) {
            setNotice('Wait for the image upload to finish before you add another.');
            showPanel();

            return;
        }

        if (draft) {
            setNotice('The question you were writing was discarded.');
        } else if (imageDraft) {
            setNotice('The previous image was discarded.');
        } else {
            setNotice(null);
        }

        if (pick.picking) {
            post({ source: 'oc-host', type: 'pick-cancel' });
        }

        setDraft(null);
        setPick(idlePick);
        setImageDraft({ id: (imageDraft?.id ?? 0) + 1, file, target });
        showPanel();
    }

    function closeImage() {
        if (pick.picking) {
            post({ source: 'oc-host', type: 'pick-cancel' });
        }

        setImageDraft(null);
        setPick(idlePick);
        setNotice(null);
    }

    function startPick() {
        setPick((current) => ({ ...current, picking: true }));
        post({ source: 'oc-host', type: 'pick' });
    }

    function cancelPick() {
        setPick((current) => ({ ...current, picking: false }));
        post({ source: 'oc-host', type: 'pick-cancel' });
    }

    function chooseImage(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];

        event.target.value = '';

        if (file) {
            openImage(file, null);
        }
    }

    function receive(message: CanvasMessage) {
        if (message.type === 'ready') {
            setBoots((count) => count + 1);

            const requested = questions.find((question) => question.id === focus_question);

            if (requested && !bootFocusDone.current) {
                bootFocusDone.current = true;
                focusOnCanvas(requested);
            }

            return;
        }

        if (message.type === 'image') {
            openImage(asFile(message.file), typeof message.target === 'string' ? message.target : null);

            return;
        }

        if (message.type === 'picked') {
            if (imageDraft && pick.picking) {
                setPick({
                    picking: false,
                    picked: { anchor: message.anchor, label: message.label, frame_id: message.frame_id },
                });
                showPanel();
            }

            return;
        }

        if (message.type === 'pick-cancel') {
            setPick((current) => ({ ...current, picking: false }));

            return;
        }

        if (message.type === 'detail') {
            setDetail({
                anchor: message.anchor,
                label: message.label,
                frame_id: message.frame_id,
                title: message.title,
                body: message.body,
                refs: message.refs,
            });
            setTab('details');
            showPanel();

            return;
        }

        if (message.type === 'ask') {
            if (uploading.current) {
                setNotice('Wait for the image upload to finish before you ask.');
                showPanel();

                return;
            }

            setNotice(imageDraft ? 'The image you were preparing was discarded.' : null);
            setImageDraft(null);
            setPick(idlePick);
            setDraft({ anchor: message.anchor, label: message.label, frame_id: message.frame_id });
            setAnchorFilter(null);
            showQuestions();

            return;
        }

        const forAnchor = questions.filter((question) => question.located && question.anchor === message.anchor);

        setAnchorFilter(message.anchor);
        setExpanded(forAnchor.length === 1 ? forAnchor[0].id : null);
        showQuestions();
    }

    useEffect(() => {
        if (boots > 0) {
            post({ source: 'oc-host', type: 'badges', badges: JSON.parse(badgesKey) as Badges });
        }
    }, [boots, badgesKey, post]);

    const openImageRef = useRef(openImage);

    useEffect(() => {
        openImageRef.current = openImage;
    });

    useEffect(() => {
        function pasteImage(event: ClipboardEvent) {
            const isTyping =
                event.target instanceof HTMLElement &&
                event.target.closest('input, textarea, [contenteditable="true"]') !== null;
            const image = Array.from(event.clipboardData?.files ?? []).find((file) => file.type.startsWith('image/'));

            if (isTyping || !image) {
                return;
            }

            event.preventDefault();
            openImageRef.current(image, null);
        }

        window.addEventListener('paste', pasteImage);

        return () => window.removeEventListener('paste', pasteImage);
    }, []);

    function toggleQuestion(question: Question) {
        const opening = expanded !== question.id;

        setExpanded(opening ? question.id : null);

        if (opening) {
            focusOnCanvas(question);
        }
    }

    function togglePanel() {
        savePanelPreference(!panelOpen);
        setPanelOpen(!panelOpen);
    }

    function switchTabWithArrows(event: KeyboardEvent<HTMLDivElement>) {
        if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
            const step = event.key === 'ArrowRight' ? 1 : tabs.length - 1;
            const next = tabs[(tabs.indexOf(tab) + step) % tabs.length];

            setTab(next);
            document.getElementById(`tab-${next}`)?.focus();
        }
    }

    return (
        <div className="flex h-dvh flex-col bg-paper">
            <header className="flex shrink-0 items-center gap-1.5 border-b border-line-2 bg-card px-2 py-1.5">
                <Link href={teamPath()} className="btn px-2.5">
                    <BackIcon />
                    <span className="max-sm:sr-only">Canvases</span>
                </Link>
                <span aria-hidden="true" className="h-5 w-px bg-line-2" />
                <div className="flex min-w-0 items-baseline gap-2.5 px-1.5">
                    <h1 className="truncate text-sm font-semibold">{canvas.title}</h1>
                    <span className="shrink-0 font-mono text-xs text-ink-3 max-md:hidden">
                        {formatDay(canvas.date)}
                    </span>
                </div>
                <span className="shrink-0 rounded-lg bg-line px-2 py-1 font-mono text-[11px] font-semibold text-ink-2">
                    {version.number === latest ? `v${latest}` : `v${version.number} of ${latest}`}
                </span>
                {version.number !== latest && (
                    <Link href={teamPath(`/c/${canvas.slug}`)} className="btn shrink-0 px-2.5 text-blue">
                        see latest
                    </Link>
                )}

                <span className="flex-1" />

                <input
                    ref={imageInput}
                    type="file"
                    accept={acceptedImages.join(',')}
                    onChange={chooseImage}
                    className="sr-only"
                    tabIndex={-1}
                    aria-hidden="true"
                />
                <button
                    type="button"
                    className="btn px-2.5"
                    onClick={() => imageInput.current?.click()}
                    title="Add an image to the image board. You can also paste with Ctrl+V or drag it onto the canvas."
                >
                    <ImageIcon />
                    <span className="max-md:sr-only">Add image</span>
                </button>
                <ThemeToggle className="px-2.5" />
                <ExportMenu slug={canvas.slug} version={version.number} exportUrl={export_url} exports={exports} />
                <button
                    type="button"
                    className="btn px-2.5"
                    aria-pressed={panelOpen}
                    aria-controls="canvas-panel"
                    onClick={togglePanel}
                >
                    <PanelIcon />
                    <span className="max-sm:sr-only">Panel</span>
                    {openCount > 0 && <span className="st st-open">{openCount}</span>}
                </button>
            </header>

            {newerArrived && (
                <p className="enter flex shrink-0 items-center justify-center gap-3 border-b border-mint/33 bg-mint-bg px-3 py-1.5 text-sm text-mint-ink">
                    <span>
                        <b>v{latest}</b> is here.
                    </span>
                    <Link
                        href={teamPath(`/c/${canvas.slug}?v=${latest}`)}
                        className="btn bg-veil px-2.5 py-1 text-mint-ink"
                    >
                        Load v{latest}
                    </Link>
                </p>
            )}

            {flash && (
                <p
                    role="status"
                    className="enter shrink-0 border-b border-mint/33 bg-mint-bg px-3 py-1.5 text-center text-sm text-mint-ink"
                >
                    {flash}
                </p>
            )}

            {onOldVersion && (
                <p className="enter flex shrink-0 items-center justify-center gap-3 border-b border-yellow/40 bg-yellow-bg px-3 py-1.5 text-sm text-yellow-ink">
                    <span>
                        You are viewing v{version.number} of {latest}.
                    </span>
                    <Link href={teamPath(`/c/${canvas.slug}`)} className="btn bg-veil px-2.5 py-1 text-yellow-ink">
                        See latest
                    </Link>
                </p>
            )}

            <div className="relative flex min-h-0 flex-1">
                <main className="relative min-w-0 flex-1">
                    <iframe
                        key={view_url}
                        ref={frame}
                        src={view_url}
                        allow="clipboard-write"
                        title={`Canvas ${canvas.title}, version ${version.number}`}
                        className="absolute inset-0 size-full border-0 bg-paper"
                    />
                </main>

                <aside
                    id="canvas-panel"
                    aria-label="Canvas panel"
                    data-open={panelOpen}
                    inert={!panelOpen}
                    className="side-panel flex w-[400px] shrink-0 lg:data-[open=false]:hidden flex-col border-l border-line-2 bg-card max-lg:absolute max-lg:inset-y-0 max-lg:right-0 max-lg:z-10 max-lg:w-full max-lg:max-w-[420px] max-lg:shadow-lift"
                >
                    <div
                        role="tablist"
                        aria-label="Panel sections"
                        onKeyDown={switchTabWithArrows}
                        className="flex shrink-0 items-center gap-1 border-b border-line p-2"
                    >
                        <PanelTab id="details" current={tab} onSelect={setTab}>
                            Details
                        </PanelTab>
                        <PanelTab id="questions" current={tab} onSelect={setTab}>
                            Questions
                            <span className={openCount > 0 ? 'st st-open' : 'st st-none'}>
                                {openCount > 0 ? openCount : questions.length}
                            </span>
                        </PanelTab>
                        <PanelTab id="versions" current={tab} onSelect={setTab}>
                            Versions
                            <span className="st st-none">{versions.length}</span>
                        </PanelTab>
                        <button
                            type="button"
                            className="btn ml-auto p-2"
                            onClick={togglePanel}
                            aria-label="Close panel"
                        >
                            <CloseIcon width={14} height={14} />
                        </button>
                    </div>

                    <div className="scroll-thin min-h-0 flex-1 overflow-x-hidden overflow-y-auto">
                        {(notice ?? imageDraft) && (
                            <div className="grid grid-cols-1 gap-2.5 px-3.5 pt-3.5">
                                {notice && (
                                    <p
                                        role="status"
                                        className="enter flex items-center gap-2 rounded-xl bg-yellow-bg px-3 py-1.5 text-xs text-yellow-ink"
                                    >
                                        <span className="min-w-0 flex-1">{notice}</span>
                                        <button
                                            type="button"
                                            className="btn p-1"
                                            onClick={() => setNotice(null)}
                                            aria-label="Close notice"
                                        >
                                            <CloseIcon width={12} height={12} />
                                        </button>
                                    </p>
                                )}
                                {imageDraft && (
                                    <NewImageForm
                                        key={imageDraft.id}
                                        slug={canvas.slug}
                                        version={version.number}
                                        draft={imageDraft}
                                        pick={pick}
                                        onPick={startPick}
                                        onCancelPick={cancelPick}
                                        onBusyChange={(busy) => {
                                            uploading.current = busy;
                                        }}
                                        onDone={closeImage}
                                    />
                                )}
                            </div>
                        )}
                        <div role="tabpanel" id="canvas-panel-body" aria-labelledby={`tab-${tab}`}>
                            {tab === 'details' && (
                                <DetailsPanel
                                    detail={detail}
                                    onFocus={(anchor) => post({ source: 'oc-host', type: 'focus', anchor })}
                                    onAsk={(item) => {
                                        setDraft({ anchor: item.anchor, label: item.label, frame_id: item.frame_id });
                                        setAnchorFilter(null);
                                        setTab('questions');
                                    }}
                                    onTranscript={(ts) => post({ source: 'oc-host', type: 'transcript', ts })}
                                />
                            )}
                            {tab === 'questions' && (
                                <QuestionsPanel
                                    slug={canvas.slug}
                                    version={version.number}
                                    questions={questions}
                                    draft={draft}
                                    anchorFilter={anchorFilter}
                                    expanded={expanded}
                                    onAsk={setDraft}
                                    onCloseDraft={() => {
                                        setDraft(null);
                                        setNotice(null);
                                    }}
                                    onClearFilter={() => setAnchorFilter(null)}
                                    onToggle={toggleQuestion}
                                    onFocus={focusOnCanvas}
                                />
                            )}
                            {tab === 'versions' && (
                                <VersionsPanel
                                    slug={canvas.slug}
                                    versions={versions}
                                    opened={version.number}
                                    latest={latest}
                                />
                            )}
                        </div>
                    </div>
                </aside>
            </div>
        </div>
    );
}

function PanelTab({
    id,
    current,
    onSelect,
    children,
}: {
    id: Tab;
    current: Tab;
    onSelect: (tab: Tab) => void;
    children: ReactNode;
}) {
    const selected = id === current;

    return (
        <button
            type="button"
            role="tab"
            id={`tab-${id}`}
            aria-selected={selected}
            aria-controls="canvas-panel-body"
            tabIndex={selected ? 0 : -1}
            onClick={() => onSelect(id)}
            className={`btn ${selected ? 'is-on' : ''}`}
        >
            {children}
        </button>
    );
}
