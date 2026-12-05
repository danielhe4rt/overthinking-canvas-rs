import { Link, router, useRemember } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';

import { BackIcon } from '@/components/icons';
import { type EvidenceTarget, type SpecsPage, SpecsContext, type View } from '@/components/specs/context';
import EvidenceDrawer from '@/components/specs/EvidenceDrawer';
import FreezeModal from '@/components/specs/FreezeModal';
import Rail from '@/components/specs/Rail';
import Repository from '@/components/specs/Repository';
import Review from '@/components/specs/Review';
import Scope from '@/components/specs/Scope';
import Timeline from '@/components/specs/Timeline';
import Sidebar from '@/components/specs/Sidebar';
import { useDecisions } from '@/components/specs/useDecisions';
import ViewTabs from '@/components/specs/ViewTabs';
import ThemeToggle from '@/components/ThemeToggle';
import Toast from '@/components/Toast';
import { anchorOf, type Filter, modulesOf, nextOpenSpec } from '@/lib/specs';
import { useTeamPath } from '@/lib/team';
import type { SpecShowProps, Verdict } from '@/types/specs';

const pageTop = '__top';

const verdictKeys: Record<string, Verdict> = { i: 'in', o: 'out', d: 'doubt' };

function isTyping(target: EventTarget | null) {
    return (
        target instanceof HTMLElement && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName))
    );
}

export default function Show(props: SpecShowProps) {
    const { product, repos, repo, check } = props;
    const teamPath = useTeamPath();
    const base = teamPath(`/specs/${product.slug}`);

    const [notice, setNotice] = useState<{ id: number; text: string } | null>(null);
    const say = (text: string) => setNotice({ id: Date.now(), text });
    const verdicts = useDecisions(props.decisions, `${base}/decisions`, say);
    const { decisions } = verdicts;

    const modules = useMemo(() => modulesOf(check.specs), [check.specs]);
    const specs = useMemo(() => modules.flatMap((module) => module.specs), [modules]);

    const [view, setView] = useRemember<View>('review', `specs.${product.slug}.view`);
    const [specId, setSpecId] = useRemember<string | null>(null, `specs.${product.slug}.spec`);
    const spec = specs.find((candidate) => candidate.id === specId) ?? specs[0] ?? null;
    const [focus, setFocus] = useState(0);
    const focusIndex = spec ? Math.min(focus, Math.max(spec.scenarios.length - 1, 0)) : 0;
    const [query, setQuery] = useState('');
    const [filter, setFilter] = useState<Filter>('all');
    const [file, setFile] = useState<string | null>(null);
    const [evidence, setEvidence] = useState<EvidenceTarget | null>(null);
    const [drawerOpen, setDrawerOpen] = useState(false);
    const [freezeOpen, setFreezeOpen] = useState(false);
    const scrollTarget = useRef<string | null>(null);

    useEffect(() => {
        if (!notice) return;

        const timer = window.setTimeout(() => setNotice(null), 2600);

        return () => window.clearTimeout(timer);
    }, [notice]);

    useEffect(() => {
        const target = scrollTarget.current;

        if (!target) return;

        scrollTarget.current = null;

        if (target === pageTop) {
            window.scrollTo(0, 0);
        } else {
            document.getElementById(target)?.scrollIntoView({ block: target.startsWith('sc-') ? 'center' : 'start' });
        }
    });

    const needsTimeline = view === 'timeline' && props.timeline === undefined;

    useEffect(() => {
        if (needsTimeline) router.reload({ only: ['timeline'] });
    }, [needsTimeline]);

    useEffect(() => {
        const pointerInput = () => delete document.documentElement.dataset.input;

        document.addEventListener('pointerdown', pointerInput);

        return () => document.removeEventListener('pointerdown', pointerInput);
    }, []);

    function closePanels() {
        setDrawerOpen(false);
        setFreezeOpen(false);
    }

    function changeView(next: View) {
        setView(next);
        scrollTarget.current = pageTop;
    }

    function openSpec(id: string, target?: string) {
        const next = specs.find((candidate) => candidate.id === id);

        if (!next) return;

        const scenarioIndex = target?.startsWith('sc-')
            ? next.scenarios.findIndex((scenario) => `sc-${scenario.id}` === target)
            : -1;

        closePanels();
        setView('review');
        setSpecId(id);
        setFile(null);
        setFocus(Math.max(scenarioIndex, 0));
        scrollTarget.current = target && target !== 'top' ? target : pageTop;
    }

    function openFile(path: string) {
        const owner = specs.find((candidate) => path.startsWith(`${candidate.folder.replace(/\/$/, '')}/`));

        if (owner) setSpecId(owner.id);
        setFile(path);
        if (view !== 'repo') {
            setView('repo');
            scrollTarget.current = pageTop;
        }
    }

    function copyAnchor(anchor: string) {
        navigator.clipboard.writeText(anchor).then(
            () => say(`Copied ${anchor}`),
            () => say(anchor),
        );
    }

    function switchRepo(next: string) {
        if (next === repo) return;

        router.get(base, { repo: next }, { preserveState: true, preserveScroll: true, replace: true });
    }

    useEffect(() => {
        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') {
                if (drawerOpen || freezeOpen) closePanels();
                else if (event.target instanceof HTMLElement && isTyping(event.target)) event.target.blur();

                return;
            }

            const ignored =
                view !== 'review' ||
                !spec ||
                drawerOpen ||
                freezeOpen ||
                isTyping(event.target) ||
                event.metaKey ||
                event.ctrlKey ||
                event.altKey;
            const key = event.key.toLowerCase();

            if (ignored || key.length !== 1 || !'jkiodcn'.includes(key)) return;

            const scenario = spec.scenarios[focusIndex];

            document.documentElement.dataset.input = 'keyboard';

            if (key === 'j' || key === 'k') {
                const next = Math.max(0, Math.min(spec.scenarios.length - 1, focusIndex + (key === 'j' ? 1 : -1)));

                setFocus(next);
                document.getElementById(`sc-${spec.scenarios[next]?.id}`)?.scrollIntoView({ block: 'nearest' });
            } else if (key === 'n') {
                const next = nextOpenSpec(specs, spec.id, decisions);

                if (next) openSpec(next.id);
                else say('Every spec is decided');
            } else if (scenario) {
                const anchor = anchorOf(spec, scenario);

                if (key === 'c') {
                    copyAnchor(anchor);
                } else {
                    const verdict = verdictKeys[key];
                    const becomesDoubt = verdict === 'doubt' && decisions[anchor]?.verdict !== 'doubt';

                    event.preventDefault();
                    verdicts.toggleVerdict(anchor, verdict);

                    if (becomesDoubt) {
                        requestAnimationFrame(() =>
                            document.querySelector<HTMLElement>(`[data-note="${CSS.escape(anchor)}"]`)?.focus(),
                        );
                    }
                }
            }
        }

        window.addEventListener('keydown', onKeyDown);

        return () => window.removeEventListener('keydown', onKeyDown);
    });

    const page: SpecsPage = {
        ...props,
        decisions,
        specs,
        modules,
        toggleVerdict: verdicts.toggleVerdict,
        setReason: verdicts.setReason,
        setNote: verdicts.setNote,
        accept: (anchor) => {
            verdicts.accept(anchor);
            say(`${anchor} marked In`);
        },
        openSpec,
        openFile,
        openEvidence: (target) => {
            setEvidence(target);
            setDrawerOpen(true);
        },
        copyAnchor,
    };

    return (
        <SpecsContext.Provider value={page}>
            <div className="specs">
                <header className="sp-top">
                    <Link href={teamPath('/specs')} className="btn px-2.5">
                        <BackIcon />
                        <span className="max-sm:sr-only">Specs</span>
                    </Link>
                    <span aria-hidden="true" className="h-5 w-px shrink-0 bg-line-2" />
                    <div className="sp-crumbs">
                        <h1>{product.name}</h1>
                    </div>
                    <ViewTabs view={view} onChange={changeView} />
                    <span className="flex-1" />
                    <div className="sp-repo">
                        <span className="sp-repo-dot" aria-hidden="true" />
                        {repos.length > 1 ? (
                            <div className="sp-seg" role="group" aria-label="Repository">
                                {repos.map((candidate) => (
                                    <button
                                        key={candidate.repo}
                                        type="button"
                                        aria-pressed={candidate.repo === repo}
                                        title={candidate.stack ?? undefined}
                                        onClick={() => switchRepo(candidate.repo)}
                                    >
                                        {candidate.repo}
                                    </button>
                                ))}
                            </div>
                        ) : (
                            <span>{repo}</span>
                        )}
                        <span className="sp-mono max-xl:hidden" title={check.commit}>
                            @ {check.commit.slice(0, 7)}
                        </span>
                    </div>
                    <ThemeToggle />
                </header>

                <div className="sp-shell" data-view={view}>
                    {view !== 'timeline' && (
                        <Sidebar
                            query={query}
                            onQuery={setQuery}
                            filter={filter}
                            onFilter={setFilter}
                            current={view === 'review' ? (spec?.id ?? null) : null}
                        />
                    )}
                    <main className="sp-main">
                        {specs.length === 0 && <p className="sp-placeholder">The last check of {repo} has no specs.</p>}
                        {view === 'review' && spec && (
                            <Review key={spec.id} spec={spec} focus={focusIndex} onFocus={setFocus} />
                        )}
                        {view === 'scope' && specs.length > 0 && <Scope onFreeze={() => setFreezeOpen(true)} />}
                        {view === 'repo' && specs.length > 0 && <Repository file={file} current={spec} />}
                        {view === 'timeline' && specs.length > 0 && <Timeline timeline={props.timeline} />}
                    </main>
                    {view === 'review' && spec && <Rail spec={spec} />}
                </div>

                <div
                    className={`sp-scrim ${drawerOpen || freezeOpen ? 'is-open' : ''}`}
                    aria-hidden="true"
                    onClick={closePanels}
                />
                <EvidenceDrawer target={evidence} open={drawerOpen} onClose={() => setDrawerOpen(false)} />
                <FreezeModal open={freezeOpen} url={`${base}/freezes`} onClose={() => setFreezeOpen(false)} />

                {notice && (
                    <p
                        key={notice.id}
                        role="status"
                        className="enter pill fixed bottom-5 left-1/2 z-[60] max-w-[calc(100vw-2rem)] -translate-x-1/2 px-4 py-2.5 text-sm font-medium"
                    >
                        {notice.text}
                    </p>
                )}
                <Toast />
            </div>
        </SpecsContext.Provider>
    );
}
