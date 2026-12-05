---
id: ACC-02
title: Edit the profile and the password
module: accounts
roles: [Member]
depends_on: [ACC-01]
---

## Why
Other members see a person's name and email in the member list, and invites match the email. A person needs to fix both. A person also needs to change a password and cut off the devices that still hold an old session.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Change their own name, email and password | Change the profile of another account |

## Rules
- **RN-01** The name is required, up to 120 characters, and is saved without leading or trailing spaces.
- **RN-02** The email is required, stored in lowercase, and cannot be the email of another account.
- **RN-03** A new password needs the current password and a confirmation of at least 8 characters.
- **RN-04** A password change logs out every other device of the account and keeps the current one.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor M as Member
  participant S as Server
  participant DB as SQLite
  M->>S: PUT /settings/profile with name and email
  S->>DB: is the email used by another account
  alt email taken
    S-->>M: error on email
  else free
    S->>DB: save name and lowercase email
    S-->>M: toast Profile saved
  end
  M->>S: PUT /settings/password
  S->>S: check the current password
  S->>DB: save the new hash, end other sessions
  S-->>M: toast Password changed
```

## Out of scope
- Deleting an account.
- Email verification after an email change.
