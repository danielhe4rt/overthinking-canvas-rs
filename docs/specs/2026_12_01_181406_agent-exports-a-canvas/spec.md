---
id: AST-04
title: Agent exports a canvas
module: assets
roles: [Agent]
depends_on: [AST-03]
---

## Why
The agent often must hand the canvas over as a file: attach it to a message, publish it on claude.ai, or keep it next to a project. Without the `canvas_export` tool, the agent must ask a person to open the page and download it. A remote agent has no disk on the daemon machine, so it needs a link instead.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Export any version of a canvas of its team, in any language the version has | Export a canvas of another team |
| Agent | Write the file to disk when it runs on the daemon machine | Write to disk as a remote agent |

## Rules
- **RN-01** The destinations are `local`, `link` and `waifuvault`. `local` is only for a local agent and is its default. `link` is the default for a remote agent. Any other value is refused with the allowed names.
- **RN-02** `local` writes the HTML and returns `path` and `bytes`. The file is `<slug>-v<N>.html`, or `<slug>-v<N>-<lang>.html` with a language, in `storage/app/exports/` or in `write_to`. A `write_to` that ends in `.html` is the file itself; any other `write_to` is a folder.
- **RN-03** `link` returns a signed URL to the export, and `expires_in: "1 hour"`. The URL opens without a session.
- **RN-04** Without `version`, the export is the latest version.
- **RN-05** `lang` must be the document language or a key of `translations`. Any other value is refused with the languages the version has.
- **RN-06** Without a frontend build, the tool answers "Run `npm run build`." and writes nothing.

## Flow
### Flow
```mermaid
flowchart TD
  A["canvas_export slug, version, destination, lang"] --> B{"lang in this version?"}
  B -- no --> X["Error: lang is not in this version"]
  B -- yes --> C{"destination"}
  C -- "local, local agent only" --> D["Render HTML"]
  D -- no build --> Y["Error: Run npm run build"]
  D -- ok --> E["Write slug-vN.html to write_to or storage/app/exports"]
  E --> F["path and bytes"]
  C -- link --> G["Signed URL, 1 hour"]
  C -- waifuvault --> H["Upload, see AST-05"]
  C -- other --> Z["Error: destination does not exist here"]
```

## Out of scope
- What the HTML holds. See AST-03.
- The WaifuVault destination. See AST-05.
