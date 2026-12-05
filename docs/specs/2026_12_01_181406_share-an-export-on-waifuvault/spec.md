---
id: AST-05
title: Share an export on WaifuVault
module: assets
roles: [Member, Agent]
depends_on: [AST-03, AST-06]
---

## Why
A downloaded file still has to travel. A public link to the export is faster to share in a chat or a ticket. The link must not change each time someone asks for it, and the same file must not fill the bucket many times.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Upload the export of the version on screen and copy its link | Upload to another team's bucket |
| Agent | Upload the export of any version with destination `waifuvault` | Choose another bucket than the team's |

## Rules
- **RN-01** The export of one version goes to the team's WaifuVault as `<slug>-v<N>.html` (or `<slug>-v<N>-<lang>.html`), with the type `text/html`.
- **RN-02** The same HTML of the same version comes back as it is, with the same URL and `reused: true`, without a new upload.
- **RN-03** Each version gets its own upload. A different HTML of the same version, such as after a new engine build, is a new upload.
- **RN-04** A member uploads from the Export menu. The page then shows the link of that version with Copy and Open, and the links of other versions, newest first.
- **RN-05** The agent gets `url`, `reused` and `bytes`.
- **RN-06** A version that does not exist, a missing build or a WaifuVault failure gives a readable error, and nothing is stored.
- **RN-07** Anyone with the link can open the export. The tool and the storage page say so.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant M as Member or Agent
  participant S as Daemon
  participant D as Database
  participant W as WaifuVault
  M->>S: upload export of version N
  S->>S: render the self-contained HTML
  S->>S: sha256 of the HTML
  S->>D: find canvas, version N and sha256
  alt already uploaded
    D-->>S: stored export
    S-->>M: same url, reused true
  else new HTML
    S->>W: PUT slug-vN.html as text/html
    W-->>S: url and token
    S->>D: store the export
    S-->>M: url, reused false
  end
```

## Out of scope
- Deleting an export from WaifuVault.
- A link that expires. WaifuVault keeps the file for its own retention period.
