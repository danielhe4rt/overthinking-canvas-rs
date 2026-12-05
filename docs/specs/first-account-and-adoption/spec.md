---
id: ACC-03
title: Keep a first account and adopt the data from before teams
module: accounts
roles: [System]
depends_on: [ACC-01, ACC-04]
---

## Why
The daemon starts with no account, but its MCP and its pages need a team to work in. Canvases and images saved before teams existed have no team, so nobody can see them. The first account brings the instance to life on every start, and adoption moves the old data into a team.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| System | Create the account from `INITIAL_USER_*` on start, adopt data without a team | Change the password of an account that exists |

## Rules
- **RN-01** On every start, `accounts:ensure` creates the account from `INITIAL_USER_NAME`, `INITIAL_USER_EMAIL` and `INITIAL_USER_PASSWORD` when no account uses that email.
- **RN-02** When the email or the password is empty, `accounts:ensure` creates nothing and ends with success.
- **RN-03** An account that exists keeps its password and its teams. Running the command again creates no account and no team.
- **RN-04** The account gets a personal team when it has no team.
- **RN-05** Adoption moves every canvas and image without a team into one team, files each canvas under the project its `meta.project` names, and moves its thumbnail to the team folder.
- **RN-06** `teams:adopt <email>` adopts into the personal team of that account, or into `--team=<slug>`. It fails when no account uses the email, the team does not exist, or the account is not a member of it.
- **RN-07** Adoption reports how many canvases and images it moved. A second run moves 0 of each.

## Flow
### Flow
```mermaid
flowchart TD
  A["Daemon starts: accounts:ensure"] --> B{"INITIAL_USER_EMAIL and PASSWORD set?"}
  B -- no --> Z["Nothing to do, exit 0"]
  B -- yes --> C{"Account with that email?"}
  C -- no --> D["Create the account"] --> E
  C -- yes --> E{"Has a team?"}
  E -- no --> F["Create a personal team"] --> G
  E -- yes --> G["Adopt canvases and images without a team"]
  G --> H["Print counts, exit 0"]
```

### Entities
```mermaid
erDiagram
  USER ||--o{ TEAM_MEMBER : holds
  TEAM ||--o{ TEAM_MEMBER : has
  TEAM ||--o{ CANVAS : owns
  TEAM ||--o{ IMAGE : owns
  TEAM ||--o{ PROJECT : groups
  PROJECT |o--o{ CANVAS : files
```

## Out of scope
- Moving data from one team to another.
- Adopting only some canvases.
