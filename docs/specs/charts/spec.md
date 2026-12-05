---
id: ENG-07
title: Charts
module: engine
roles: [Agent, Member]
depends_on: [ENG-01]
---

## Why
Reports need real charts: a latency line with its goal, a share of tickets per team. Bars made of boxes cannot show a trend or a goal line. The `chart` block draws real charts in SVG, so they stay sharp at any zoom. Without it, the agent fakes charts with `bars` or `stats`, and the reader cannot see the trend.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Publish a `chart` with type, categories, series, `y_format`, annotations and `apex` overrides | Animate a chart or add a toolbar that the engine turns off, except through `apex` |
| Member | Read the chart in canvas and reading mode, and ask on it | Edit the data in the viewer |

## Rules
- **RN-01** A `chart` block draws an SVG chart of type line, area, bar, scatter, pie, donut, radar, heatmap or radialBar, with no toolbar, no zoom and no animation.
- **RN-02** `y_format` replaces `{v}` with the value, formatted with at most 2 decimals; a radialBar without `y_format` uses `{v}%`.
- **RN-03** A series without `color` takes the next palette color in the fixed order blue, orange, teal, purple, pink, mint, brown, red, navy.
- **RN-04** pie, donut and radialBar use `categories` as labels and the first series as values, and draw no annotations; other types draw `annotations` as lines with a label.
- **RN-05** `apex` merges deeply on top of the options the engine builds.
- **RN-06** Every chart finishes its render before `data-booted`. A chart that fails shows "The chart did not render." and adds the warning `chart "<title>" did not render: <reason>`.
- **RN-07** On an axis chart, a series of plain values whose length differs from `categories` gives a warning, for example `chart: series "p95" has 6 values and categories has 7`.
- **RN-08** A theme change draws every chart again in the colors of the new theme.

## Flow
### Flow
```mermaid
flowchart LR
  B["chart block"] --> O["options: palette, fonts, no toolbar, no animation"]
  O --> F["y_format and annotations"]
  F --> A["deep merge of apex"]
  A --> R["ApexCharts render to SVG"]
  R -- ok --> BT["counts toward data-booted"]
  R -- error --> E["placeholder and warning"]
  T["oc:theme"] --> O
```

## Out of scope
- Interactive editing of chart data.
- Loading data from outside the document.
