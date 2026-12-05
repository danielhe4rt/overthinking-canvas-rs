---
id: ACC-07
title: Invite people to a team by email
module: accounts
roles: [Visitor, Member, Owner]
depends_on: [ACC-01, ACC-06]
---

## Why
A team grows by inviting people it trusts. The invite must reach only the person it names, work for a limited time, and still work when the server sends no email. Without these limits, a leaked link opens a team to anyone.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Visitor | Open an invite link, sign up or log in, and come back to it | Accept before logging in |
| Member | Accept an invite sent to their email | Invite or cancel invites. A member with the admin role can |
| Owner | Invite as member or admin, cancel an invite | Invite someone as owner |

## Rules
- **RN-01** An admin or owner invites an email as `member` or `admin`. Nobody is invited as `owner`.
- **RN-02** An email that is already in the team is refused with "is already in this team".
- **RN-03** A new invite for the same email in the same team replaces the pending one. Only the newest link works.
- **RN-04** The link carries a random token. The database keeps only its SHA-256, so it never holds a working link.
- **RN-05** The invite is emailed when the server has a mailer. The members page always shows the link, and says when no email went out.
- **RN-06** An invite works once, for 7 days. An expired or used link shows "This invite no longer works" and adds nobody.
- **RN-07** Only an account with the invited email accepts. Another account sees "This invite is for <email>. Log in with that email to accept it."
- **RN-08** A visitor who opens the link returns to it after login or sign-up. Accepting adds the role of the invite and opens the team.
- **RN-09** An admin or owner cancels a pending invite, and its link stops working.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor A as Admin
  participant S as Server
  participant M as Mailer
  actor B as Invited person
  A->>S: POST /t/studio/settings/invitations bia@example.com as member
  S->>S: delete pending invite for the same email
  S->>S: store sha256 of inv_ token, expires in 7 days
  S->>M: send the link
  S-->>A: members page shows the link and whether it was emailed
  B->>S: GET /invites/inv_token
  S-->>B: Join Studio page, remember the link for after login
  B->>S: POST /invites/inv_token as bia@example.com
  S->>S: add member, mark invite accepted
  S-->>B: redirect to /t/studio
```

### State
```mermaid
stateDiagram-v2
  [*] --> pending: invite
  pending --> accepted: invited_email_accepts
  pending --> replaced: new_invite_same_email
  pending --> canceled: admin_cancels
  pending --> expired: after_7_days
  accepted --> [*]
  replaced --> [*]
  canceled --> [*]
  expired --> [*]
```

## Out of scope
- Invites without an email, such as open join links.
- Resending the same link.
