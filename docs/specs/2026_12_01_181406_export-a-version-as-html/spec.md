---
id: AST-03
title: Export a version as one HTML file
module: assets
roles: [Member, Visitor]
depends_on: []
---

## Why
A canvas must reach people who do not use the daemon: a page on claude.ai, a file in a chat, an attachment in an email. The export is the static HTML that the product keeps on purpose. Without it, a canvas lives only on the machine that runs the daemon.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Download any version of a canvas of the team as one HTML file | Export a canvas of another team |
| Visitor | Open an export with a signed link that has not expired | Open an export without a signed link |

## Rules
- **RN-01** An export is one HTML file with the built engine JavaScript and CSS inline. It loads no file from the daemon.
- **RN-02** An export shows one version: `version` and `latest` are that number, `embed` is false and there are no question badges.
- **RN-03** An export carries the history of an agent lab only when that lab has `export_history: true`.
- **RN-04** With `lang`, the export opens in that language, and the reader can still switch. A value that is not a language code is ignored.
- **RN-05** Without a frontend build, the export answers 503 with "Run `npm run build`."
- **RN-06** A member of the team or a valid signed link opens the export. A visitor without either goes to the login page. A person outside the team and a version that does not exist get 404.

## Flow
### Flow
```mermaid
flowchart TD
  A["GET /t/{team}/c/{canvas}/export?v=N"] --> B{"Valid signature?"}
  B -- yes --> E
  B -- no --> C{"Session?"}
  C -- no --> L["Redirect to /login"]
  C -- yes --> D{"Member of the team?"}
  D -- no --> N["404"]
  D -- yes --> E{"Version N exists?"}
  E -- no --> N
  E -- yes --> F{"Engine built?"}
  F -- no --> G["503 Run npm run build"]
  F -- yes --> H["Payload: one version, no badges, lab history only with export_history"]
  H --> I["HTML with engine JS and CSS inline"]
```

## Out of scope
- Uploading the export to WaifuVault. See AST-05.
- How the engine draws the export. The engine owns it.
- What a lab history holds. The labs module owns it.
