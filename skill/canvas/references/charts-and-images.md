# Charts (`chart`) and images (`imageboard`)

---

## 1. `chart` or a lighter block

A chart earns its place when the **shape** is the point: the trend, the peak, the proportion. If a sentence states the number, do not draw it.

| What you want to show | Block |
| --- | --- |
| 2 to 8 loose numbers, one per item (lines per PR, cost per option) | `bars` |
| a band of short numbers that tell a story (0 CI, 46 commits behind) | `stats` |
| a big number without an axis (days until the deadline) | `counters` |
| a series over time, before and after an event | `chart` `line` or `area` |
| many items or several series per category | `chart` `bar` (`stacked`, `horizontal`) |
| part of the whole | `chart` `donut` |
| goal reached in % | `chart` `radialBar` |
| profile in several dimensions | `chart` `radar` |
| density (day × hour, service × week) | `chart` `heatmap` |
| correlation between two measures | `chart` `scatter` |

More than 4 series in the same chart becomes noise: split it into two charts side by side (`columns`) or show only the ones that tell the story.

## 2. Write the series

- `categories` is the x axis, in order. Each `series[].data` has the same length and the same order as `categories`.
- A gap in the data is `null`, not `0`. Zero lies.
- The series `name` is short: it shows in the legend and the tooltip. The unit goes in `y_format`, not in the name.
- `y_format` uses `{v}`: `"{v} ms"`, `"R$ {v}"`, `"{v}%"`.
- `color` from the palette: `red` for what hurts, `mint` for what is good, `gray` or `ink` for the reference. Without a color, the engine chooses.
- `stacked` only when the sum makes sense (tickets per type, per week). `horizontal` when the labels are long.
- Bar with line in the same chart: `type` per series (`bar` for volume, `line` for rate). The two share the y axis. If the scales conflict, make two charts.
- Irregular dates: `x_type: "datetime"` and `data` in pairs `{ x: "2026-11-24", y: 820 }`. Consecutive days fit in `categories` (`"24/11"`).
- `scatter`: numeric pairs `{ x, y }` and `x_type: "numeric"`.
- `heatmap`: each series is a row (`name` is the row label) and `categories` are the columns.
- `y_min: 0` on bars. A line can cut the axis, but say so in the `note`.

### Pie, donut, and radialBar

- `categories` are the slice labels and the **first** series has the values.
- Up to 6 slices. The rest becomes an "outros" slice.
- Prefer `donut` to `pie`: the center gives the label room.
- `radialBar` expects values from 0 to 100 (percent). Convert them first.

### Annotations

- `{ y, label }` is a horizontal line: goal, SLA, limit. `{ x, label }` is a vertical line: deploy, incident, team change. The `x` is a value from `categories`.
- A label of up to ~12 characters ("meta", "deploy do cache"). `color: "mint"` for a goal, `red` for a limit or an incident.
- Up to 3 per chart. Tell about the event in the `note` too, with `refs`.

### Title, note, and source

- `title` is the thesis of the chart ("p95 voltou pra baixo da meta depois do cache"), not the name of the metric ("Latência").
- `note` reads the chart in one sentence. `refs` says where each number came from: dashboard, query, file, transcript passage. A number without a source follows the rule in `method.md`: mark it as not verified or remove it.
- `height` and `apex`: see `layout.md`. `apex` is an escape for what the schema does not cover. Say in the delivery what you changed with it.

## 3. Images

### Before you upload

A WaifuVault URL is **public** to anyone with the link. Open each image with Read before you upload it and check:

- no password, token, key, `.env`, cookie, authentication header, or login QR code;
- no personal data of third parties (email, phone, ID document);
- client content only when Daniel asked for that image in the canvas.

Did you find something? Crop or cover it first (e.g. ImageMagick `-region` with `-fill black -colorize 100`) and open it again to check. If in doubt, ask Daniel and do not upload.

Formats: PNG, JPEG, GIF, and WebP, up to 20 MB. Screenshots in PNG.

### Upload

`canvas_upload_image { path }` returns `{ url, width, height, sha256, reused }`. `reused: true` means the same file was already there: nothing was uploaded again. The tool does not change any canvas.

### The item

```json
{
  "src": "https://waifuvault.moe/f/…/login.png",
  "width": 1440,
  "height": 900,
  "caption": "Login aceita **senha vazia** em produção (28/11)",
  "points_to": { "anchor": "/frames/4/body/1/items/2" },
  "refs": "ACME-88"
}
```

- `width` and `height`: copy them from the upload response. Without them the layout jumps and validate warns.
- `caption` says what the image **proves**, not what it is: "Login aceita senha vazia", not "Tela de login". Up to two lines. The detail stays in the frame text.
- `alt`: write it when the caption is the conclusion and does not describe what is visible ("formulário de login com o campo senha vazio e a mensagem Bem-vindo").

### `points_to`: one of three, or none

| Use | When |
| --- | --- |
| `frame` | the image supports the thesis of the whole frame |
| `anchor` | the image proves a single item (a risk, an action). The value is the JSON Pointer of the item (`/frames/<i>/body/<j>/items/<k>`), counted in the document from `canvas_get`. The "Edit" rules in `SKILL.md` apply here: changing the order shifts the anchor |
| `url` | the origin or the fix lives outside: PR, issue, Figma, dashboard. A short `label`: `"#42"`, `"ACME-88"`, `"Figma"` |
| none | the image speaks for itself |

The chip shows the frame title, the item label, or the URL domain. Add a `label` when this default says nothing.

### The image board

- `layout: "mural"` (polaroids) for loose evidence. `layout: "grid"` for a sequence (step by step) and before × after.
- `cols: 2` for wide desktop screenshots, 3 or 4 for phone screens.
- One to three images on one subject: the `imageboard` goes in the frame they support. More than that: a frame of its own ("Evidências", with a thesis title), next to the frame it proves.

### Images that Daniel pasted

Daniel pastes or drags screenshots into the viewer. Each one becomes a new version with author `me`: in the image board under the pointer, or in the first `imageboard`, or in a new frame `images` at the end. When you edit:

- always start from the last version (`canvas_get`) and keep these images;
- if the frame `images` was born, you can give it a thesis title and change its place in `layout.rows`, but its `id` and its position in `frames` stay;
- to see an image, download the `src` with `curl -fsS -o /tmp/canvas/<slug>/sources/<name>` and open it with Read. It is material: it goes into the research like any other source.
