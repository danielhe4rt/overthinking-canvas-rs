# Roles

Every spec names its roles from this list.

| Role | Who | How it is identified |
| --- | --- | --- |
| Visitor | A person without a session | No session cookie |
| Member | A person in a team | Session, and a `team_members` row with role `member` |
| Owner | A person who runs a team | Session, and a `team_members` row with role `owner` |
| Agent | Claude Code, through the `canvas` skill | MCP call with a team token (`Authorization: Bearer`) |
| System | The daemon itself: screenshots, thumbnails, background work | No caller; runs inside the binary |

An Owner can do everything a Member can. A spec lists Owner only for what a Member cannot do.
