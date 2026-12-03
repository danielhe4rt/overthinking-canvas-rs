export type Md = string;
export type RefLink = { label: string; url: string };
export type Refs = string | (string | RefLink)[];
export type Tone = string;

export interface Detail {
    title?: Md;
    body: Md;
    refs?: Refs;
}

/** A detail rendered to HTML, keyed by the anchor of its item. */
export interface DetailView {
    title: string;
    body: string;
    refs: string;
}

export interface Person {
    name: string;
    full?: string;
    color: string;
    initials?: string;
    role?: string;
    aliases?: string[];
}

export interface ResolvedPerson extends Person {
    initials: string;
}

export interface RefPattern {
    match: string;
    url: string;
    kind?: 'issue' | 'pr' | 'link';
}

export interface Meta {
    slug: string;
    title: string;
    date: string;
    brand?: string;
    brand_small?: string;
    brand_colors?: string[];
    kind?: string;
    summary?: string;
    lang?: string;
    tags?: string[];
    project?: string;
}

export interface Link {
    from: string;
    to: string;
    label: string;
}

export type TourStop = string | { frame: string; from?: number; to?: number; label?: string };

export interface TranscriptSource {
    file: string;
    format?: 'meet' | 'json';
    redact?: { from: string; to: string; note?: string }[];
    note?: string;
}

export interface Frame {
    id: string;
    title: Md;
    nav?: string;
    badge?: Md;
    band?: string | string[];
    width?: number;
    owner?: string;
    body: Block[];
}

export interface CanvasDocument {
    meta: Meta;
    people?: Record<string, Person>;
    refs?: { patterns?: RefPattern[] };
    statuses?: Record<string, StatusDef>;
    sources?: { transcript?: TranscriptSource };
    frames: Frame[];
    links?: Link[];
    layout?: { rows?: string[][]; gap?: number };
    tour?: TourStop[];
    translations?: Record<string, Record<string, string>>;
}

export type TranscriptLine = [string, string];
export interface TranscriptBlock {
    t: string;
    lines: TranscriptLine[];
}

interface Owned {
    owner?: string;
}
interface WithRefs {
    refs?: Refs;
}

export interface KickerBlock {
    type: 'kicker';
    text: Md;
}
export interface TextBlock extends Owned, WithRefs {
    type: 'text';
    text: Md;
    tone?: Tone;
}
export interface ColumnsBlock {
    type: 'columns';
    template?: string;
    columns: Block[][];
}
export interface CalloutBlock extends Owned, WithRefs {
    type: 'callout';
    tone?: Tone;
    title?: Md;
    text: Md;
}
export interface Card extends Owned, WithRefs {
    kind?: Md;
    title?: Md;
    text?: Md;
    tone?: Tone;
}
export interface CardsBlock {
    type: 'cards';
    cols?: number;
    items: Card[];
}
export interface ListItem extends Owned, WithRefs {
    title?: Md;
    text?: Md;
    tone?: Tone;
}
export interface ListBlock {
    type: 'list';
    style?: 'checks' | 'numbered' | 'squares' | 'open' | 'steps' | 'bullets';
    export?: string;
    items: ListItem[];
}
export type Chip = string | { text: string; from?: string };
export interface ChipsBlock {
    type: 'chips';
    items: Chip[];
}
export interface StatusDef {
    label: string;
    tone?: Tone;
    text?: Md;
}
export type Status = string | { label: string; tone?: Tone };
export interface Cell extends Owned, WithRefs {
    text?: Md;
    small?: Md;
    status?: Status;
}
export type CellValue = string | number | null | Cell;
export interface TableBlock {
    type: 'table';
    columns: (string | { label: string; width?: string })[];
    rows: CellValue[][];
}
export interface SvgBlock {
    type: 'svg';
    svg: string;
    caption?: Md;
}
export interface HtmlBlock {
    type: 'html';
    html: string;
}
export interface Counter {
    value?: string | number;
    until?: string;
    label: Md;
    hot?: boolean;
}
export interface HeroBlock {
    type: 'hero';
    kicker?: Md;
    title: Md;
    chips?: string[];
    points?: Md[];
    counters?: Counter[];
    howto?: string | false;
}
export interface CountersBlock {
    type: 'counters';
    items: Counter[];
}
export interface PeopleItem extends Owned {
    person?: string;
    name?: string;
    initials?: string;
    color?: string;
    org?: Md;
    text?: Md;
    minor?: boolean;
}
export interface PeopleBlock {
    type: 'people';
    cols?: number;
    items: PeopleItem[];
}
export interface Bar {
    label: Md;
    sub?: Md;
    value: number;
    display?: string;
    color?: string;
}
export interface BarsBlock {
    type: 'bars';
    max?: number;
    items: Bar[];
}
export interface Stat {
    value: string | number;
    label: Md;
    hot?: boolean;
}
export interface StatsBlock {
    type: 'stats';
    items: Stat[];
}
export interface Quote extends Owned, WithRefs {
    text: string;
    who: Md;
    note?: Md;
    color?: string;
}
export interface QuotesBlock {
    type: 'quotes';
    cols?: number;
    items: Quote[];
}
export interface MessageBlock extends Owned {
    type: 'message';
    eyebrow?: string;
    title?: Md;
    body: string;
    copy_label?: string;
    note?: Md;
}
export interface FunnelStep {
    title: Md;
    text?: Md;
    tag?: string;
    color?: string;
}
export interface FunnelBlock {
    type: 'funnel';
    steps: FunnelStep[];
}
export interface SequenceBlock {
    type: 'sequence';
    items: { label: string; text: Md }[];
}
export interface Risk extends Owned, WithRefs {
    level: 'high' | 'medium' | 'low' | 'ok' | 'info';
    label?: string;
    title: Md;
    text?: Md;
    defuse?: Md;
}
export interface RisksBlock {
    type: 'risks';
    cols?: number;
    defuse_label?: string;
    items: Risk[];
}
export interface Sticky extends Owned, WithRefs {
    title: string;
    pick?: Md;
    text?: Md;
    foot?: Md;
    color?: string;
}
export interface StickiesBlock extends Owned {
    type: 'stickies';
    cols?: number;
    numbered?: string;
    pick_label?: string;
    export?: string;
    groups: { label?: Md; items: Sticky[] }[];
}
export type Lane = 'a1' | 'a2' | 'b1' | 'b2';
export interface TimelineEvent extends Owned {
    date: string;
    time?: string;
    label?: string;
    title: Md;
    text?: Md;
    color?: string;
    big?: boolean;
    lane?: Lane;
}
export interface TimelineRange {
    from: string;
    to: string;
    label?: string;
    color?: string;
}
export interface TimelineBlock {
    type: 'timeline';
    start: string;
    end: string;
    today?: boolean;
    ranges?: TimelineRange[];
    events: TimelineEvent[];
}
export interface ActionItem {
    owner: string;
    text: Md;
    due?: string;
    deadline?: boolean;
    refs?: Refs;
}
export interface ActionsBlock {
    type: 'actions';
    owners?: string[];
    note?: Md;
    progress_label?: string;
    items: ActionItem[];
}

export type ChartKind = 'line' | 'area' | 'bar' | 'pie' | 'donut' | 'radar' | 'heatmap' | 'scatter' | 'radialBar';
export type ChartPoint = number | null | { x: string | number; y: number | null | number[] };
export interface ChartSeries {
    name: string;
    data: ChartPoint[];
    color?: string;
    type?: 'line' | 'area' | 'bar';
}
export interface ChartAnnotation {
    x?: string | number;
    y?: number;
    label: string;
    color?: string;
}
export interface ChartBlock extends Owned, WithRefs {
    type: 'chart';
    chart: ChartKind;
    title?: Md;
    subtitle?: Md;
    height?: number;
    categories?: (string | number)[];
    x_type?: 'category' | 'datetime' | 'numeric';
    series: ChartSeries[];
    stacked?: boolean;
    horizontal?: boolean;
    y_format?: string;
    y_min?: number;
    y_max?: number;
    annotations?: ChartAnnotation[];
    note?: Md;
    apex?: Record<string, unknown>;
}
export interface ImageTarget {
    frame?: string;
    anchor?: string;
    url?: string;
    label?: string;
}
export interface ImageItem extends Owned, WithRefs {
    src: string;
    caption: Md;
    alt?: string;
    width?: number;
    height?: number;
    points_to?: ImageTarget;
}
export interface ImageboardBlock extends Owned {
    type: 'imageboard';
    layout?: 'mural' | 'grid';
    cols?: number;
    items: ImageItem[];
}

export interface LegendBlock {
    type: 'legend';
    title?: Md;
    keys?: string[];
}

export interface DecisionItem extends Owned, WithRefs {
    id?: string;
    when?: string;
    title: Md;
    text?: Md;
    status?: Status;
    superseded_by?: string;
    pick?: Md;
}
export interface DecisionsBlock {
    type: 'decisions';
    export?: string;
    items: DecisionItem[];
}

export interface FlowNode extends Owned {
    id: string;
    label: string;
    text?: string;
    tone?: 'done' | 'crit' | 'info' | 'dash' | 'mute';
    shape?: 'box' | 'round' | 'diamond' | 'dot';
    group?: string;
}
export interface FlowEdge {
    from: string;
    to: string;
    label?: string;
    tone?: 'acc' | 'mute';
    dashed?: boolean;
}
export interface FlowBlock extends WithRefs {
    type: 'flow';
    direction?: 'LR' | 'TB';
    nodes: FlowNode[];
    edges?: FlowEdge[];
    groups?: { id: string; label: string }[];
    caption?: Md;
}

export type ChangeStatus = 'new' | 'changed' | 'proposed' | 'legacy' | 'removed';
export interface EntityColumn {
    name: string;
    type?: string;
    key?: 'pk' | 'fk' | 'uk';
    note?: string;
    status?: ChangeStatus;
}
export interface EntityTable extends Owned {
    name: string;
    status?: ChangeStatus;
    note?: string;
    columns: EntityColumn[];
}
export interface EntityRelation {
    from: string;
    to: string;
    from_column?: string;
    to_column?: string;
    kind?: string;
    label?: string;
    status?: ChangeStatus;
}
export interface EntitiesBlock extends WithRefs {
    type: 'entities';
    direction?: 'LR' | 'TB';
    tables: EntityTable[];
    relations?: EntityRelation[];
    caption?: Md;
}

export type GateState = 'pass' | 'fail' | 'wait' | 'unknown' | 'skip';
export interface GateRow extends Owned, WithRefs {
    title: Md;
    states: GateState[];
    note?: Md;
}
export interface GatesBlock {
    type: 'gates';
    steps: { label: string; text?: Md }[];
    rows: GateRow[];
}

export type LabCell = string | number | boolean | null;
export type LabValues = Record<string, LabCell>;
export interface LabOption {
    label: string;
    values?: LabValues;
    note?: Md;
}
export interface LabAsk {
    text: string;
    options?: LabOption[];
}
export interface LabColumn {
    key: string;
    label: string;
    align?: 'left' | 'right';
    suffix?: string;
}
export interface LabCutoff {
    id: string;
    label: string;
    value: number;
}
export interface LabVariant {
    id: string;
    label: string;
    text?: Md;
    prompt?: string;
    cutoffs?: string[];
}
export interface LabCase extends WithRefs {
    id: string;
    title: Md;
    messages: { text: string; time?: string }[];
    context?: { label: string; text: Md }[];
    expected?: { rows: LabValues[]; ask?: boolean };
    note?: Md;
    detail?: Detail;
}
export interface LabStep {
    title: string;
    kind?: 'llm' | 'decisions' | 'code';
    model?: string;
    text?: Md;
    input?: string;
    output?: unknown;
    ms?: number;
    tokens_in?: number;
    tokens_out?: number;
    signals?: { label: string; value: number }[];
}
export interface LabRun {
    case: string;
    variant: string;
    steps?: LabStep[];
    rows?: { values: LabValues; signals?: Record<string, number>; note?: Md; ask?: LabAsk }[];
    asks?: LabAsk[];
    reply?: string;
}
export interface AgentLabBlock extends Owned, WithRefs {
    type: 'agentlab';
    id: string;
    title: Md;
    note?: Md;
    height?: number;
    agent?: { name: string; place?: string; initials?: string };
    columns: LabColumn[];
    cutoffs?: LabCutoff[];
    variants: LabVariant[];
    cases: LabCase[];
    runs?: LabRun[];
    export_history?: boolean;
}

export interface LabHistoryEntry {
    version: number;
    author: string;
    note: string | null;
    at: string;
    settings: number;
    variants: number[];
    cases: number[];
    runs: number[];
}
/** The versions in which a lab changed, oldest first. The entries point into `parts`. */
export interface LabHistory {
    parts: unknown[];
    entries: LabHistoryEntry[];
}

export type Block =
    | AgentLabBlock
    | GatesBlock
    | EntitiesBlock
    | FlowBlock
    | DecisionsBlock
    | LegendBlock
    | KickerBlock
    | TextBlock
    | ColumnsBlock
    | CalloutBlock
    | CardsBlock
    | ListBlock
    | ChipsBlock
    | TableBlock
    | SvgBlock
    | HtmlBlock
    | HeroBlock
    | CountersBlock
    | PeopleBlock
    | BarsBlock
    | StatsBlock
    | QuotesBlock
    | MessageBlock
    | FunnelBlock
    | SequenceBlock
    | RisksBlock
    | StickiesBlock
    | TimelineBlock
    | ActionsBlock
    | ChartBlock
    | ImageboardBlock;

export type BlockType = Block['type'];

export interface ActionRecord {
    id: string;
    owner: string;
    text: string;
    due: string;
}

export interface ExportList {
    label: string;
    items: string[];
}

export interface CanvasData {
    slug: string;
    title: string;
    people: Record<string, ResolvedPerson>;
    noneOwner: ResolvedPerson;
    links: Link[];
    rows: string[][] | null;
    gap: number;
    tour: TourStop[];
    actions: ActionRecord[];
    exports: ExportList[];
    hasTranscript: boolean;
    details: Record<string, DetailView>;
    document: CanvasDocument;
}

export interface CanvasPayload {
    slug: string;
    version: number;
    latest?: number;
    embed?: boolean;
    check?: boolean;
    document: CanvasDocument;
    transcript?: TranscriptBlock[] | null;
    badges?: Record<string, number>;
    lang?: string;
    labs?: Record<string, LabHistory>;
}

export interface AskInfo {
    anchor: string;
    label: string;
    frame_id: string;
}

export type DetailInfo = AskInfo & DetailView;

export interface CheckReport {
    booted: boolean;
    viewport: { w: number; h: number };
    frames: number;
    overview_zoom: number;
    aspect: number;
    overlaps: [string, string][];
    overflow: { frame: string; anchor: string; scroll: number; client: number }[];
    cut_labels: { label: string; from: string; to: string; frame: string }[];
    warnings: string[];
}

export type PickedInfo = AskInfo;

export type CanvasMessage =
    | { source: 'oc-canvas'; type: 'ready'; slug: string; version: number }
    | { source: 'oc-canvas'; type: 'ask'; anchor: string; label: string; frame_id: string }
    | { source: 'oc-canvas'; type: 'open'; anchor: string }
    | { source: 'oc-canvas'; type: 'image'; file: File; target: string | null }
    | { source: 'oc-canvas'; type: 'picked'; anchor: string; label: string; frame_id: string }
    | { source: 'oc-canvas'; type: 'pick-cancel' };

export type HostMessage =
    | { source: 'oc-host'; type: 'badges'; badges: Record<string, number> }
    | { source: 'oc-host'; type: 'focus'; anchor: string }
    | { source: 'oc-host'; type: 'transcript'; ts: string }
    | { source: 'oc-host'; type: 'pick' }
    | { source: 'oc-host'; type: 'pick-cancel' };
