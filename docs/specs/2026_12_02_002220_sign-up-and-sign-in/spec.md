---
id: ACC-01
title: Sign up and sign in
module: accounts
roles: [Visitor, Member]
depends_on: []
---

## Why
A server deploy holds the canvases of several people, so each page needs to know who asks. Without an account, anyone with the address reads every canvas. Sign-up also gives each person a place to work at once: a personal team.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Visitor | Create an account, log in | Open any page behind the session |
| Member | Log out, land on the home team | Open the login or sign-up page while logged in |

## Rules
- **RN-01** Sign-up needs a name (up to 120 characters), an email that no account uses, and a confirmed password of at least 8 characters.
- **RN-02** The email is stored in lowercase, and login compares it in lowercase.
- **RN-03** Sign-up creates a personal team named after the person, with the person as its owner, and logs the person in.
- **RN-04** A login with a wrong password keeps the person a visitor. After 5 failed tries in one minute for the same email and address, login is refused until the minute ends.
- **RN-05** After login or sign-up, the person goes to the page they asked for first, or else to the home team.
- **RN-06** The home team is the personal team, or else the first team the person joined. An account with no team gets a new personal team.
- **RN-07** A visitor who opens a page behind the session goes to `/login`. A logged-in person who opens `/login` or `/register` goes to the home page.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor V as Visitor
  participant S as Server
  participant DB as SQLite
  V->>S: POST /register with name, email, password
  S->>DB: create user with lowercase email
  S->>DB: create personal team and owner membership
  S-->>V: session cookie, redirect to /
  V->>S: GET /
  S->>DB: find home team
  S-->>V: redirect to /t/ana-lima
```

### Flow
```mermaid
flowchart TD
  A["GET / with a session"] --> B{"Has a personal team?"}
  B -- yes --> C["Open the personal team"]
  B -- no --> D{"Joined any team?"}
  D -- yes --> E["Open the first team joined"]
  D -- no --> F["Create a personal team"] --> C
```

## Out of scope
- Email verification.
- Password reset by email.
- Login with a third-party provider.
