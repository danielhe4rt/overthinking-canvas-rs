export type Coverage = 'implemented' | 'partial' | 'missing';

export type Verdict = 'in' | 'out' | 'doubt';

export type OutReason = 'backlog' | 'discard';

export type Evidence = { path: string; line: number | null; snippet: { start: number; lines: string[] } | null };

export type CoverageItem = { status: Coverage; evidence: Evidence[]; note: string | null };

export type Decision = {
    verdict: Verdict;
    reason: OutReason | null;
    note: string | null;
    answer: string | null;
    answered_at: string | null;
};

export type Decisions = Record<string, Decision>;

export type SpecStep = { keyword: string; text: string };

export type SpecScenario = { id: string; title: string; rules: string[]; tags: string[]; steps: SpecStep[] };

export type SpecRole = { name: string; can: string[]; cannot: string[] };

/** `at` is a day (`2026-12-01`) or a minute (`2026-12-01T22:17`); `refs` are the S and RN ids it cites. */
export type SpecHistoryEntry = { at: string; text: string; refs: string[] };

export type Spec = {
    id: string;
    title: string;
    module: string;
    folder: string;
    created_at: string | null;
    roles: string[];
    depends_on: string[];
    why: string;
    role_table: SpecRole[];
    rules: { id: string; text: string }[];
    diagrams: { kind: string; source: string }[];
    out_of_scope: string[];
    history: SpecHistoryEntry[];
    story: { in_order_to: string; as_a: string; i_want: string } | null;
    background: SpecStep[];
    scenarios: SpecScenario[];
    files: { spec_md: string; feature: string };
};

export type ProductRole = { name: string; who: string; identified_by: string };

export type RepoCheck = { repo: string; commit: string; stack: string | null; checked_at: string };

export type Freeze = { release: string; created_at: string; tags: Record<string, string> };

export type SpecShowProps = {
    product: { slug: string; name: string };
    repos: RepoCheck[];
    repo: string;
    check: RepoCheck & {
        warnings: string[];
        roles: ProductRole[];
        roles_md: string | null;
        specs: Spec[];
    };
    coverage: Record<string, CoverageItem>;
    decisions: Decisions;
    freeze: Freeze | null;
    /** Sent only on a partial reload that asks for it (the Timeline tab). */
    timeline?: Timeline;
};

export type TimelineKind = 'created' | 'changed' | 'checked' | 'decided' | 'cleared' | 'answered';

/**
 * `at` is a repo time without offset for `created` and `changed` (`2026-12-01T18:14:06`,
 * `2026-12-01T22:17` or a day), and an instant with offset for the rest.
 */
export type TimelineEvent = {
    at: string;
    kind: TimelineKind;
    spec: string | null;
    anchor: string | null;
    text: string | null;
    refs: string[];
    verdict: Verdict | null;
    reason: OutReason | null;
    by: string | null;
    check: { id: number; commit: string; implemented: number; partial: number; missing: number } | null;
};

export type Timeline = { events: TimelineEvent[]; undated: string[] };

export type SpecProductSummary = {
    slug: string;
    name: string;
    repos: { repo: string; commit: string; checked_at: string }[];
    specs: number;
    scenarios: number;
    decided: number;
    doubts: number;
};

export type SpecIndexProps = { products: SpecProductSummary[] };
