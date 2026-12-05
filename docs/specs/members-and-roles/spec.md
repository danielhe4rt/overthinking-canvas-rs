---
id: ACC-06
title: Change member roles, remove members and leave a team
module: accounts
roles: [Member, Owner]
depends_on: [ACC-04]
---

## Why
A team changes over time: people join, take more duties, and leave. Without clear roles, anyone could take over a team or lock everyone out of it. A team without an owner has nobody who can delete it or hand it over.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | See the member list, leave the team | Change a role or remove another person. A member with the admin role can, except for owners |
| Owner | Give or take the owner role, change or remove another owner | Leave or step down as the last owner |

## Rules
- **RN-01** A team role is `member`, `admin` or `owner`, in that order of power. Admins and owners manage members, invites, projects and storage.
- **RN-02** Only an owner gives the owner role, takes it away, or removes an owner.
- **RN-03** A team always keeps one owner. The last owner cannot step down, be removed, or leave.
- **RN-04** A person with the `member` role cannot change a role or remove another person.
- **RN-05** Any person leaves a team by removing themselves, and then goes to the home page.
- **RN-06** When a person leaves or is removed, their agent tokens for that team stop working and are deleted, and the team pages answer `404` to them.
- **RN-07** The member list shows owners first, then admins, then members, each group sorted by name.

## Flow
### Flow
```mermaid
flowchart TD
  A["Change role or remove"] --> B{"Actor is admin or owner, or removes self?"}
  B -- no --> F1["403"]
  B -- yes --> C{"Touches the owner role?"}
  C -->|"yes, actor not owner"| F2["Only owners can change an owner or make someone an owner."]
  C -->|"no, or actor is owner"| D{"Last owner loses the role?"}
  D -- yes --> F3["A team needs an owner. Make someone else an owner first."]
  D -- no --> OK["Save. On removal, delete the person's team tokens"]
```

### State
```mermaid
stateDiagram-v2
  [*] --> member: invite_accepted
  member --> admin: promote
  admin --> member: demote
  admin --> owner: owner_promotes
  member --> owner: owner_promotes
  owner --> admin: owner_demotes
  member --> [*]: leave_or_removed
  admin --> [*]: leave_or_removed
  owner --> [*]: leave_if_not_last
```

## Out of scope
- Transferring the `owner_id` of a personal team.
- Custom roles or per-canvas permissions.
