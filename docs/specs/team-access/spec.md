---
id: ACC-05
title: Keep each team behind its members
module: accounts
roles: [Visitor, Member, System]
depends_on: [ACC-01, ACC-04]
---

## Why
Canvases hold client material, and two teams share one server. A person outside a team must not read its canvases, and must not learn that the team exists. The headless browser of the server still needs to open a canvas view without a session.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Visitor | Open a canvas view with a valid signed link | Open any other page of a team |
| Member | Open every page of the teams they belong to | Open a page of another team, or see that it exists |
| System | Open a canvas view or export through a signed link | Use a signed link after it expires or changes |

## Rules
- **RN-01** Every page under `/t/{team}` needs a session. A visitor goes to `/login`.
- **RN-02** A logged-in person who is not a member of the team gets a `404` on every page and action of that team, the same as for a slug that does not exist.
- **RN-03** A canvas is found only inside its own team. The same canvas slug in another team is a different canvas.
- **RN-04** A canvas view or export opens without a session when the URL has a valid signature. A changed or expired signature falls back to the session rules.

## Flow
### Flow
```mermaid
flowchart TD
  A["Request to /t/studio/..."] --> B{"View or export with a valid signature?"}
  B -- yes --> OK["Serve the page"]
  B -- no --> C{"Session?"}
  C -- no --> L["Redirect to /login"]
  C -- yes --> D{"Member of studio?"}
  D -- yes --> OK
  D -- no --> N["404, as if the team did not exist"]
```

## Out of scope
- Public share links for people without an account.
- Read-only guests.
