---
id: ENG-04
title: Read a canvas in another language
module: engine
roles: [Agent, Member]
depends_on: [ENG-01]
---

## Why
A canvas is written in one language, but the reader or the person it is sent to may read another. The agent adds translations as an overlay on the texts, so the frames, ids and anchors stay the same in every language. Without the overlay, each language would be a different document, and a question asked in English would not find its item in Portuguese.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Publish `translations.<lang>` that map text pointers to their translation | Translate ids, enum values or links |
| Member | Switch the language of a canvas and share a link in one language | Edit a translation in the viewer |

## Rules
- **RN-01** A document is written in `meta.lang`, `pt` by default. Its languages are `meta.lang` first, then each key of `translations`.
- **RN-02** Before the render, the engine replaces the text at each pointer of the chosen language. A pointer that does not land on a text is ignored, and a text without a translation shows in `meta.lang`.
- **RN-03** The overlay changes only texts, so anchors, badges and questions are the same in every language.
- **RN-04** The engine opens in the first available of: `?lang=` in the address, the last choice saved as `oc.lang`, the default of an export, and `meta.lang`. The viewer passes its own `?lang=` to the iframe.
- **RN-05** The language bar shows only when there is more than one language. A switch saves `oc.lang`, renders again in place, keeps the camera and sets `lang` on `<html>`.
- **RN-06** Validation refuses a language code that is not two lowercase letters, a language equal to `meta.lang`, a pointer that does not land on a text, and a pointer to an id, a name kept as is or an enum value.
- **RN-07** Validation warns with the coverage of each language, for example `translations.en: 41 of 42 texts translated; they show in pt: /frames/4/body/0/nodes/0/label`. People names may be translated and do not count toward the coverage.

## Flow
### Flow
```mermaid
flowchart LR
  D["document in meta.lang pt"] --> L{"Chosen language"}
  Q["?lang=en"] --> L
  S["oc.lang in localStorage"] --> L
  X["export default"] --> L
  L -- "pt" --> R["render"]
  L -- "en" --> O["apply translations.en to a copy"]
  O --> R
  R --> V["same anchors, translated text"]
```

### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Engine
  Member->>Engine: Click EN in the language bar
  Engine->>Engine: Save oc.lang as en
  Engine->>Engine: Keep the camera, unmount, apply the overlay, render
  Engine->>Engine: Set html lang to en
  Engine-->>Member: Same view, English texts, same badges
```

## Out of scope
- Machine translation. The agent writes every translation.
- Translating the viewer UI. The UI is in English.

## History

- **2026-12-02 10:22** Created (786fbc9).
- **2026-12-02 10:25** The bar switches the language without losing the view, and ?lang= opens a viewer link or an export in that language (2614ae1). S1, S4, RN-04, RN-05.
- **2026-12-02 10:26** canvas_validate warns with the texts still to translate (1877d14). S8, RN-07.
- **2026-12-02 10:31** Status labels, roles and link labels outside the frames are translated too (4d9b815). RN-02.
