import dagre from '@dagrejs/dagre';

export interface Point {
    x: number;
    y: number;
}

/** A box laid out by its center, as dagre returns it. */
export interface Placed extends Point {
    width: number;
    height: number;
}

export interface GraphNode {
    id: string;
    width: number;
    height: number;
    group?: string;
}

export interface GraphEdge {
    from: string;
    to: string;
    labelWidth?: number;
    labelHeight?: number;
}

export interface GraphOptions {
    direction: 'LR' | 'TB';
    nodesep?: number;
    ranksep?: number;
    margin?: number;
}

export interface Layout {
    nodes: Map<string, Placed>;
    groups: Map<string, Placed>;
    edges: { points: Point[]; label: Point | null }[];
    width: number;
    height: number;
}

/** Average glyph width, in em, of the sans and mono faces the canvas uses. */
export const SANS_EM = 0.56;
export const MONO_EM = 0.6;

export const textWidth = (text: string, size: number, em = SANS_EM): number => text.length * size * em;

/** Breaks the text into lines that fit the width, word by word; a word longer than a line stays whole. */
export function wrap(text: string, width: number, size: number, em = SANS_EM): string[] {
    const perLine = Math.max(4, Math.floor(width / (size * em)));
    const lines: string[] = [];
    let line = '';
    for (const word of text.split(/\s+/).filter((w) => Boolean(w))) {
        const next = line ? `${line} ${word}` : word;
        if (next.length > perLine && line) {
            lines.push(line);
            line = word;
        } else {
            line = next;
        }
    }
    if (line) lines.push(line);
    return lines;
}

/** Lays the graph out with dagre. Groups become clusters around their nodes. */
export function layoutGraph(nodes: GraphNode[], edges: GraphEdge[], groups: string[], options: GraphOptions): Layout {
    const margin = options.margin ?? 16;
    const graph = new dagre.graphlib.Graph({ multigraph: true, compound: groups.length > 0 });
    graph.setGraph({
        rankdir: options.direction,
        nodesep: options.nodesep ?? 40,
        ranksep: options.ranksep ?? 70,
        edgesep: 18,
        marginx: margin,
        marginy: margin,
    });
    graph.setDefaultEdgeLabel(() => ({}));
    groups.forEach((group) => graph.setNode(`group:${group}`, { width: 0, height: 0 }));
    nodes.forEach((node) => {
        graph.setNode(node.id, { width: node.width, height: node.height });
        if (node.group) graph.setParent(node.id, `group:${node.group}`);
    });
    edges.forEach((edge, index) => {
        const label = edge.labelWidth ? { width: edge.labelWidth, height: edge.labelHeight ?? 22, labelpos: 'c' } : {};
        graph.setEdge(edge.from, edge.to, { ...label, minlen: 1 }, String(index));
    });

    dagre.layout(graph);

    const placed = (id: string): Placed => {
        const n = graph.node(id) as Placed;
        return { x: n.x, y: n.y, width: n.width, height: n.height };
    };
    const laidEdges = edges.map((edge, index) => {
        const e = graph.edge({ v: edge.from, w: edge.to, name: String(index) }) as {
            points?: Point[];
            x?: number;
            y?: number;
        };
        const label = edge.labelWidth && e.x !== undefined && e.y !== undefined ? { x: e.x, y: e.y } : null;
        return { points: e.points ?? [], label };
    });
    const size = graph.graph() as { width?: number; height?: number };

    return {
        nodes: new Map(nodes.map((node) => [node.id, placed(node.id)])),
        groups: new Map(groups.map((group) => [group, placed(`group:${group}`)])),
        edges: laidEdges,
        width: Math.ceil(size.width ?? 0),
        height: Math.ceil(size.height ?? 0),
    };
}

const num = (n: number) => Number(n.toFixed(1));

/** A smooth path through the points (uniform B-spline, as d3's curveBasis draws it). */
export function curve(points: Point[]): string {
    if (points.length === 0) return '';
    if (points.length < 3) return `M${points.map((p) => `${num(p.x)},${num(p.y)}`).join(' L')}`;
    const [first] = points;
    let d = `M${num(first.x)},${num(first.y)}`;
    let x0 = first.x;
    let y0 = first.y;
    let x1 = first.x;
    let y1 = first.y;
    const bezier = (x: number, y: number) => {
        d += ` C${num((2 * x0 + x1) / 3)},${num((2 * y0 + y1) / 3)} ${num((x0 + 2 * x1) / 3)},${num((y0 + 2 * y1) / 3)} ${num((x0 + 4 * x1 + x) / 6)},${num((y0 + 4 * y1 + y) / 6)}`;
    };
    points.slice(1).forEach((p, i) => {
        if (i === 1) d += ` L${num((5 * x0 + x1) / 6)},${num((5 * y0 + y1) / 6)}`;
        if (i >= 1) bezier(p.x, p.y);
        x0 = x1;
        y0 = y1;
        x1 = p.x;
        y1 = p.y;
    });
    bezier(x1, y1);
    return `${d} L${num(x1)},${num(y1)}`;
}
