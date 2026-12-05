---
id: ACC-04
title: Create, rename and delete teams
module: accounts
roles: [Member, Owner]
depends_on: [ACC-01]
---

## Why
A team is the tenant: every canvas, project, question, token and storage setting belongs to one. People need more than their personal team to share canvases with a group, and they need to see which team they are in. Without a clear slug and a guarded delete, a link breaks or a team loses its canvases by accident.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Create a team, list and switch their teams | Rename or delete a team. A member with the admin role can rename it |
| Owner | Rename and delete a shared team | Delete a personal team |

## Rules
- **RN-01** Any logged-in person creates a team with a name of up to 80 characters, and becomes its owner and first member.
- **RN-02** The slug comes from the name: lowercase ASCII, accents folded, other characters as one dash, at most 48 characters, and `team` when nothing is left.
- **RN-03** A slug in use, or reserved (`new`, `settings`, `admin`, `api`), gets the first free suffix: `-2`, `-3` and so on.
- **RN-04** An owner or an admin renames the team. The slug does not change, so links keep working.
- **RN-05** Only an owner deletes a team, and a personal team cannot be deleted.
- **RN-06** Deleting a team deletes its canvases, versions, questions, projects, invites, tokens and memberships.
- **RN-07** Every page shares the list of the person's teams with their role, sorted by name, and the team in the URL as the current team.

## Flow
### State
```mermaid
stateDiagram-v2
  [*] --> personal: sign_up
  [*] --> shared: create_team
  personal --> personal: rename
  shared --> shared: rename
  shared --> deleted: owner_deletes
  deleted --> [*]
```

### Sequence
```mermaid
sequenceDiagram
  actor O as Owner
  participant S as Server
  participant DB as SQLite
  O->>S: DELETE /t/acme/settings
  S->>DB: role of the person in acme
  alt not owner or personal team
    S-->>O: 403 with the reason
  else owner of a shared team
    S->>DB: delete team, cascade to canvases, projects, tokens
    S-->>O: redirect to /
  end
```

## Out of scope
- Moving a canvas between teams.
- Changing the slug of a team.
- Handing over a personal team.
