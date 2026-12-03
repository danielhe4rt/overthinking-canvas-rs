export type Author = 'me' | 'agent';

export type QuestionStatus = 'open' | 'answered' | 'resolved';

export type Person = { id: string; name: string; color: string };

export type CanvasSummary = {
    slug: string;
    title: string;
    summary: string;
    date: string;
    kind: string | null;
    project: string | null;
    tags: string[];
    people: Person[];
    frame_count: number;
    action_count: number;
    has_transcript: boolean;
    current_version: number;
    open_questions: number;
    thumb_url: string | null;
    thumb_dark_url: string | null;
    updated_at: string;
};

export type Reply = {
    id: number;
    author: Author;
    body: string;
    version_number: number | null;
    created_at: string;
};

export type Question = {
    id: number;
    version_number: number;
    anchor: string;
    frame_id: string;
    label: string;
    body: string;
    status: QuestionStatus;
    created_at: string;
    located: boolean;
    replies: Reply[];
};

export type VersionChanges = { added: string[]; removed: string[]; changed: string[] };

export type Version = {
    number: number;
    note: string | null;
    author: Author;
    created_at: string;
    warnings: string[];
    changes: VersionChanges;
};

export type ExportLink = { version_number: number; url: string; created_at: string };

export type QuestionWithCanvas = Question & { canvas: { slug: string; title: string; people: Person[] } };

export type CanvasIndexProps = { canvases: CanvasSummary[] };

export type CanvasShowProps = {
    canvas: CanvasSummary;
    version: Version;
    versions: Version[];
    questions: Question[];
    view_url: string;
    export_url: string;
    exports: ExportLink[];
    focus_question: number | null;
};

export type QuestionIndexProps = { questions: QuestionWithCanvas[] };
