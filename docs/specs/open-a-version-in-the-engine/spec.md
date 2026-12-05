---
id: ENG-01
title: Open a canvas version in the engine
module: engine
roles: [Member, System]
depends_on: []
---

## Why
A canvas is a JSON document. The engine turns one version of it into the page a person reads: dotted paper, frames, links and the controls around them. The same engine serves the viewer, the export and the screenshots, so a canvas looks the same everywhere. Without one engine, each place drifts and the layout breaks in one of them.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Open any version of a canvas of their team at `/c/{slug}/view` | Open a canvas of another team |
| System | Open a version with `?check=1` or `#thumb` to read the check report and take screenshots | Save reader state in the browser |

## Rules
- **RN-01** `GET /c/{slug}/view?v=N` returns one HTML page with the payload of version N in `<script type="application/json" id="canvas-payload">`; without `v` it is the latest version, and an unknown version is a 404.
- **RN-02** The payload JSON escapes every `<` as `<`, so a `</script>` inside a text stays inside the payload.
- **RN-03** `embed` is `true` only with `embed=1` or `embed=true`; the viewer always asks for it.
- **RN-04** The engine sets `data-booted="1"` on `<html>` after fonts (at most 1.5 s), images (at most 4 s) and charts are ready, and boots at 8 s in any case.
- **RN-05** The hash sets how the page opens: `#<frame id>` focuses that frame, `#lista` opens in reading mode, and `#thumb` hides the controls.
- **RN-06** With `?check=1`, after boot the engine writes the check report (frames, overview zoom, aspect, overlaps, overflow, cut labels, warnings) as JSON to `data-report` on `<html>`.
- **RN-07** The engine keeps the done actions, moved frames and mode of each canvas in `localStorage` under `canvas:{slug}`, but never in check or thumb mode.
- **RN-08** When the payload is missing or the render fails, the page shows "The canvas did not open." with the reason and sets `data-error` on `<html>`.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Daemon
  participant Engine as "Engine (standalone.ts)"
  Member->>Daemon: GET /c/2026-12-01-standup/view?v=2
  Daemon->>Daemon: Check team access and find version 2
  alt version exists
    Daemon-->>Engine: HTML with theme script and canvas-payload
    Engine->>Engine: Render frames and controls
    Engine->>Engine: Wait for fonts, images and charts
    Engine->>Engine: Set data-booted to 1
  else unknown version
    Daemon-->>Member: 404
  end
```

### State
```mermaid
stateDiagram-v2
  [*] --> loading
  loading --> failed: payload missing or render error
  loading --> waiting: rendered
  waiting --> booted: fonts, images and charts ready
  waiting --> booted: 8 s passed
  booted --> reported: check mode
  failed --> [*]
  booted --> [*]
  reported --> [*]
```

## Out of scope
- The self-contained export file and its upload (canvases module).
- Running headless Chromium and judging the check report (mcp module).
