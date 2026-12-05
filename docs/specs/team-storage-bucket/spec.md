---
id: AST-06
title: Connect the team WaifuVault bucket
module: assets
roles: [Owner, Member]
depends_on: []
---

## Why
Images and shared exports live on WaifuVault. A bucket keeps a team's files together and lets the team manage them later with its token. Without a team bucket, every team writes to the bucket of the server, or to no bucket at all.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Owner | Connect, replace and disconnect the team bucket | Read the full token after it is saved |
| Member | See whether a bucket is connected and the last characters of its token | Connect, replace or disconnect the bucket |

## Rules
- **RN-01** Every image and export upload of a team goes to the team bucket. Without one, it goes to the server bucket from the configuration. Without both, it goes to WaifuVault without a bucket.
- **RN-02** Only an Owner changes the bucket. A Member sees the page read-only, and a change from a Member is refused with 403.
- **RN-03** The daemon checks the token with WaifuVault before it saves it. A token that WaifuVault does not know is refused on the bucket field, and nothing changes.
- **RN-04** The token is trimmed and stored encrypted. The page shows only its last 4 characters.
- **RN-05** After a connect, the notice says how many files the bucket holds.
- **RN-06** A disconnect removes the token, and the next uploads no longer use it.
- **RN-07** Each team keeps its own images. The same file in another team is uploaded again for that team.

## Flow
### State
```mermaid
stateDiagram-v2
  [*] --> no_bucket
  no_bucket --> checking: Owner pastes a token
  connected --> checking: Owner replaces the token
  checking --> connected: WaifuVault knows the token
  checking --> no_bucket: unknown token and no bucket before
  checking --> connected: unknown token and a bucket before
  connected --> no_bucket: Owner disconnects
```

### Flow
```mermaid
flowchart LR
  U["Image or export upload"] --> T{"Team bucket?"}
  T -- yes --> A["PUT to the WaifuVault URL plus the team bucket"]
  T -- no --> S{"Server bucket in configuration?"}
  S -- yes --> B["PUT to the WaifuVault URL plus the server bucket"]
  S -- no --> C["PUT to the WaifuVault URL"]
```

## Out of scope
- Creating a bucket. WaifuVault ties a bucket to the IP that creates it, so the Owner creates it with the command on the page.
- Moving old files from one bucket to another.
