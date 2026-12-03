import ApexCharts from 'apexcharts/core';
import 'apexcharts/line';
import 'apexcharts/area';
import 'apexcharts/bar';
import 'apexcharts/scatter';
import 'apexcharts/pie';
import 'apexcharts/donut';
import 'apexcharts/radar';
import 'apexcharts/heatmap';
import 'apexcharts/radialBar';
import 'apexcharts/features/legend';
import 'apexcharts/features/annotations';
import type { ApexOptions } from 'apexcharts';
import { color, plain } from './blocks';
import { currentTheme, deepened, paintedColor, palette, token } from './theme';
import type { ChartBlock, ChartPoint, ResolvedPerson } from './types';

const SERIES_ORDER = ['blue', 'orange', 'teal', 'purple', 'pink', 'mint', 'brown', 'red', 'navy'];
const seriesColor = (index: number) => palette()[SERIES_ORDER[index % SERIES_ORDER.length]];
const SANS = 'Geist, ui-sans-serif, system-ui, sans-serif';
const MONO = "'JetBrains Mono', ui-monospace, monospace";
const RADIAL = new Set(['pie', 'donut', 'radialBar']);

const EN = {
    name: 'en',
    options: {
        months: [
            'January',
            'February',
            'March',
            'April',
            'May',
            'June',
            'July',
            'August',
            'September',
            'October',
            'November',
            'December',
        ],
        shortMonths: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
        days: ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'],
        shortDays: ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
    },
};

type Plain = Record<string, unknown>;
const isPlain = (value: unknown): value is Plain =>
    typeof value === 'object' && value !== null && !Array.isArray(value);

export function deepMerge(base: Plain, extra: Plain): Plain {
    const out: Plain = { ...base };
    Object.entries(extra).forEach(([key, value]) => {
        const current = out[key];
        out[key] = isPlain(current) && isPlain(value) ? deepMerge(current, value) : value;
    });
    return out;
}

const number = new Intl.NumberFormat('en-US', { maximumFractionDigits: 2 });

export function formatter(pattern: string | undefined): (value: unknown) => string {
    return (value) => {
        if (value == null || value === '') return '';
        const n = typeof value === 'number' ? value : Number(value);
        const shown = Number.isFinite(n) ? number.format(n) : typeof value === 'string' ? value : '';
        return pattern ? pattern.replace(/\{v\}/g, shown) : shown;
    };
}

const yOf = (point: ChartPoint): number | null => {
    if (point == null || typeof point === 'number') return point;
    return Array.isArray(point.y) ? (point.y[0] ?? null) : point.y;
};

function seriesColors(block: ChartBlock, people: Record<string, ResolvedPerson>): string[] {
    let next = 0;
    const free = () => seriesColor(next++);
    return block.series.map((s) => (s.color ? paintedColor(color(s.color, people)) : free()));
}

function annotations(block: ChartBlock, people: Record<string, ResolvedPerson>): ApexOptions['annotations'] {
    const label = (text: string, tint: string) => ({
        text,
        borderColor: tint,
        borderWidth: 1,
        borderRadius: 6,
        style: {
            background: token('card'),
            color: tint === token('ink-3') ? token('ink-2') : tint,
            fontFamily: MONO,
            fontSize: '11px',
            fontWeight: 600,
            padding: { left: 6, right: 6, top: 2, bottom: 3 },
        },
    });
    const values: NonNullable<ApexOptions['annotations']>['yaxis'] = [];
    const marks: NonNullable<ApexOptions['annotations']>['xaxis'] = [];
    (block.annotations ?? []).forEach((a) => {
        if (a.y != null) {
            const tint = paintedColor(color(a.color, people, palette().red));
            const line = { borderColor: tint, strokeDashArray: 6, borderWidth: 2, label: label(a.label, tint) };
            if (block.horizontal) marks.push({ x: a.y, ...line, label: { ...line.label, orientation: 'horizontal' } });
            else
                values.push({
                    y: a.y,
                    ...line,
                    label: { ...line.label, position: 'left', textAnchor: 'start', offsetX: 8 },
                });
        }
        if (a.x != null) {
            const tint = paintedColor(color(a.color, people, token('ink-3')));
            const line = { borderColor: tint, strokeDashArray: 4, borderWidth: 1.5, label: label(a.label, tint) };
            if (block.horizontal) values.push({ y: a.x, ...line });
            else marks.push({ x: a.x, ...line, label: { ...line.label, orientation: 'horizontal', offsetY: -6 } });
        }
    });
    return { yaxis: values, xaxis: marks };
}

function radialOptions(block: ChartBlock, colors: string[], format: (v: unknown) => string): ApexOptions {
    const first = block.series[0];
    const values = first.data.map((p) => yOf(p) ?? 0);
    const labels = (block.categories ?? first.data.map((_, i) => `${i + 1}`)).map(String);
    const sliceColors = labels.length === 1 ? [colors[0]] : labels.map((_, i) => seriesColor(i));
    if (block.chart === 'radialBar') {
        return {
            series: values,
            labels,
            colors: sliceColors,
            plotOptions: {
                radialBar: {
                    hollow: { size: '52%' },
                    track: { background: token('line'), strokeWidth: '100%' },
                    dataLabels: {
                        name: { fontFamily: SANS, fontSize: '13px', color: token('ink-2'), offsetY: -4 },
                        value: {
                            fontFamily: MONO,
                            fontSize: '22px',
                            fontWeight: 600,
                            color: token('ink'),
                            offsetY: 6,
                            formatter: format,
                        },
                    },
                },
            },
            legend: { show: values.length > 1 },
        };
    }
    const total = values.reduce((s, v) => s + v, 0);
    return {
        series: values,
        labels,
        colors: sliceColors,
        stroke: { colors: [token('card')], width: 2 },
        dataLabels: {
            enabled: true,
            style: { fontFamily: MONO, fontSize: '12px', fontWeight: 600, colors: [token('on-fill')] },
            dropShadow: { enabled: false },
        },
        plotOptions: {
            pie: {
                expandOnClick: false,
                donut: {
                    size: '62%',
                    labels: {
                        show: block.chart === 'donut',
                        name: { fontFamily: SANS, fontSize: '13px', color: token('ink-2') },
                        value: {
                            fontFamily: MONO,
                            fontSize: '22px',
                            fontWeight: 600,
                            color: token('ink'),
                            formatter: format,
                        },
                        total: {
                            show: true,
                            label: 'Total',
                            fontFamily: SANS,
                            fontSize: '13px',
                            color: token('ink-3'),
                            formatter: () => format(total),
                        },
                    },
                },
            },
        },
        tooltip: { y: { formatter: format } },
        legend: { position: 'bottom' },
    };
}

function axisOptions(block: ChartBlock, colors: string[], format: (v: unknown) => string): ApexOptions {
    const categories = block.categories;
    const mixed = block.series.some((s) => s.type);
    const series = block.series.map((s) => {
        const data =
            block.chart === 'heatmap' && categories
                ? s.data.map((p, i) => (isPlain(p) ? p : { x: categories[i] ?? i, y: p }))
                : s.data;
        return {
            name: s.name,
            data,
            ...(mixed
                ? { type: s.type ?? (block.chart === 'area' ? 'area' : block.chart === 'bar' ? 'bar' : 'line') }
                : {}),
        };
    });
    const isBar = block.chart === 'bar' || block.series.some((s) => s.type === 'bar');
    const axisLabel = { style: { colors: token('ink-3'), fontFamily: MONO, fontSize: '11px' } };
    const valueAxis = { ...axisLabel, formatter: format };
    const xType = block.x_type ?? (block.chart === 'scatter' ? 'numeric' : undefined);
    const lineWidth = (type: string | undefined) => (type === 'bar' ? 0 : 2.5);
    const options: ApexOptions = {
        series: series as ApexOptions['series'],
        colors,
        xaxis: {
            ...(categories && block.chart !== 'heatmap' ? { categories } : {}),
            ...(xType ? { type: xType } : {}),
            labels: block.horizontal ? valueAxis : { ...axisLabel, datetimeUTC: false, hideOverlappingLabels: true },
            axisBorder: { color: token('line') },
            axisTicks: { color: token('line') },
            tooltip: { enabled: false },
        },
        yaxis: {
            labels: block.horizontal ? axisLabel : valueAxis,
            ...(block.y_min != null ? { min: block.y_min } : {}),
            ...(block.y_max != null ? { max: block.y_max } : {}),
            forceNiceScale: true,
        },
        grid: { borderColor: token('line'), strokeDashArray: 0, padding: { left: 8, right: 12 } },
        stroke: {
            curve: 'straight',
            width: mixed
                ? block.series.map((s) => lineWidth(s.type ?? block.chart))
                : block.chart === 'bar' || block.chart === 'heatmap'
                  ? block.chart === 'heatmap'
                      ? 2
                      : 0
                  : 2.5,
            ...(block.chart === 'heatmap' ? { colors: [token('card')] } : {}),
        },
        markers: {
            size: block.chart === 'line' || block.chart === 'radar' ? 4 : block.chart === 'scatter' ? 7 : 0,
            strokeColors: token('card'),
            strokeWidth: 2,
            hover: { sizeOffset: 2 },
        },
        fill: block.chart === 'area' ? { type: 'solid', opacity: 0.16 } : { opacity: 1 },
        dataLabels: {
            enabled: block.chart === 'heatmap',
            formatter: format,
            style: { fontFamily: MONO, fontSize: '11px', fontWeight: 600 },
        },
        legend: { show: block.series.length > 1 },
        tooltip: {
            shared: !isBar && block.chart !== 'scatter' && block.chart !== 'heatmap',
            intersect: isBar || block.chart === 'scatter' || block.chart === 'heatmap',
            y: { formatter: format },
        },
    };
    if (isBar) {
        options.plotOptions = {
            bar: {
                horizontal: Boolean(block.horizontal),
                borderRadius: 4,
                borderRadiusApplication: 'end',
                columnWidth: '58%',
                barHeight: '62%',
            },
        };
    }
    if (block.chart === 'heatmap') {
        options.plotOptions = { heatmap: { radius: 4, shadeIntensity: 0.55, enableShades: true } };
        options.colors = [currentTheme() === 'dark' ? deepened(colors[0]) : colors[0]];
        options.legend = { show: false };
    }
    if (block.chart === 'radar') {
        options.plotOptions = {
            radar: {
                polygons: {
                    strokeColors: token('line'),
                    connectorColors: token('line'),
                    fill: { colors: ['transparent'] },
                },
            },
        };
        options.fill = { opacity: 0.12 };
        options.yaxis = { show: false };
        options.xaxis = {
            categories,
            labels: {
                style: {
                    colors: Array(categories?.length ?? 0).fill(token('ink-2')),
                    fontFamily: SANS,
                    fontSize: '12px',
                },
            },
        };
    }
    return options;
}

export function chartOptions(
    block: ChartBlock,
    people: Record<string, ResolvedPerson>,
    interactive: boolean,
): ApexOptions {
    const fallbackFormat = block.chart === 'radialBar' ? '{v}%' : undefined;
    const format = formatter(block.y_format ?? fallbackFormat);
    const colors = seriesColors(block, people);
    const shape = RADIAL.has(block.chart) ? radialOptions(block, colors, format) : axisOptions(block, colors, format);
    const base: ApexOptions = {
        chart: {
            type: block.chart,
            height: block.height ?? 300,
            fontFamily: SANS,
            foreColor: token('ink-2'),
            background: 'transparent',
            stacked: Boolean(block.stacked),
            toolbar: { show: false },
            zoom: { enabled: false },
            selection: { enabled: false },
            animations: { enabled: false },
            locales: [EN],
            defaultLocale: 'en',
            parentHeightOffset: 0,
        },
        states: { active: { filter: { type: 'none' } } },
        legend: {
            fontFamily: SANS,
            fontSize: '13px',
            labels: { colors: token('ink-2') },
            markers: { size: 6, strokeWidth: 0 },
            itemMargin: { horizontal: 10, vertical: 2 },
        },
        tooltip: { enabled: interactive, theme: 'light', style: { fontFamily: SANS, fontSize: '12px' } },
        title: { text: undefined },
        theme: { mode: currentTheme() },
    };
    let merged = deepMerge(base as Plain, shape as Plain);
    if (!RADIAL.has(block.chart)) merged = deepMerge(merged, { annotations: annotations(block, people) });
    if (block.apex) merged = deepMerge(merged, block.apex);
    return merged as ApexOptions;
}

export interface MountedCharts {
    charts: ApexCharts[];
    setInteractive: (on: boolean) => void;
    destroy: () => void;
}

export async function mountCharts(
    figures: HTMLElement[],
    blockAt: (anchor: string) => ChartBlock | undefined,
    people: Record<string, ResolvedPerson>,
    warn: (message: string) => void,
    interactive: boolean,
): Promise<MountedCharts> {
    const charts: ApexCharts[] = [];
    await Promise.all(
        figures.map(async (figure) => {
            const anchor = figure.dataset.anchor ?? '';
            const block = blockAt(anchor);
            const plot = figure.querySelector<HTMLElement>('.chart-plot');
            if (!block || !plot) return;
            try {
                const chart = new ApexCharts(plot, chartOptions(block, people, interactive));
                charts.push(chart);
                await chart.render();
            } catch (error) {
                const reason = error instanceof Error ? error.message : String(error);
                warn(`chart "${plain(block.title ?? anchor)}" did not render: ${reason}`);
                plot.innerHTML = '<p class="chart-fail">The chart did not render.</p>';
            }
        }),
    );
    return {
        charts,
        setInteractive(on) {
            charts.forEach((chart) => {
                void chart.updateOptions({ tooltip: { enabled: on } }, false, false);
            });
        },
        destroy() {
            charts.forEach((chart) => chart.destroy());
            charts.length = 0;
        },
    };
}
