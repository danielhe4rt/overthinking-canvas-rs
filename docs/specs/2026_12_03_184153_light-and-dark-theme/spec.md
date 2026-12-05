---
id: ENG-05
title: Light and dark theme
module: engine
roles: [Member, System]
depends_on: [ENG-01]
---

## Why
A reader opens canvases by day and by night. The canvas must follow the theme of the system or the reader's choice, and every color an agent writes must stay readable on the dark paper. The screenshots need a fixed theme. Without one rule for the theme, the viewer and the iframe disagree, the page flashes white on load, and a dark navy text disappears on the dark paper.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Choose light, dark or system, in the app or in a standalone engine page | Choose a theme per canvas |
| System | Ask for a light check, or a dark one with `#thumb&dark` | Change the reader's choice |

## Rules
- **RN-01** The theme is `data-theme` on `<html>`, `light` or `dark`, set by `theme.html` before the first paint, together with the `theme-color` meta.
- **RN-02** The theme comes from, in order: `?check=1` (light, or dark when the hash has `dark`), the choice saved as `oc.theme`, then the system preference.
- **RN-03** A choice of light or dark is saved in `oc.theme`, and "system" removes it. When storage is blocked, the choice still applies for this visit.
- **RN-04** A choice made in another document of the same origin applies here at once, so the viewer and its iframe always match.
- **RN-05** Each change fires `oc:theme`. The engine restyles through CSS variables and redraws only the charts and the minimap; the camera does not move.
- **RN-06** A document color goes through `themed()`: a palette name takes the dark shade of that name, a `#hex` with lightness below 0.68 is lifted to 0.68 with the same hue, and any other CSS color passes through.
- **RN-07** `lib/tint.ts` gives the pages the same dark shade as the engine for every color, and `npm test` fails when they differ.
- **RN-08** The engine shows its own theme button only outside the viewer; in the viewer, the page owns the choice.

## Flow
### Flow
```mermaid
flowchart TD
  S["Page loads"] --> C{"?check=1"}
  C -- yes --> H{"hash has dark"}
  H -- yes --> DK["dark"]
  H -- no --> LT["light"]
  C -- no --> O{"oc.theme saved"}
  O -- "light or dark" --> SV["saved choice"]
  O -- none --> SY{"system prefers dark"}
  SY -- yes --> DK
  SY -- no --> LT
  DK --> E["set data-theme, fire oc:theme"]
  LT --> E
  SV --> E
```

### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Page as "Viewer page"
  participant Frame as "Engine iframe"
  Member->>Page: Choose dark
  Page->>Page: Save oc.theme dark, set data-theme
  Page-->>Frame: storage event for oc.theme
  Frame->>Frame: Set data-theme dark, fire oc:theme
  Frame->>Frame: Redraw charts and minimap
```

## Out of scope
- Themes other than light and dark.
- The look of the app pages outside the engine (accounts and canvases modules).

## History

- **2026-12-03 18:41** Created (eb7903c).
- **2026-12-03 19:04** The reader can go back to the system theme, a switch keeps the canvas state, and the pages match the dark color of a person (a2ae3e7). S2, S7, RN-03, RN-05, RN-07.
