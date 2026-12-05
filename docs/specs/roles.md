# Roles

Every spec names its roles from this list.

| Role | Who | How it is identified |
| --- | --- | --- |
| Visitor | A person without a session | No session cookie |
| Member | A person in a team | Session, and a `team_members` row with role `member` |
| Admin | A member who manages the team: members, invitations, projects and storage | Session, and a `team_members` row with role `admin` |
| Owner | A person who runs a team | Session, and a `team_members` row with role `owner` |
| Agent | Claude Code, through the `canvas` skill | MCP call with a team token (`Authorization: Bearer`) |
| System | The daemon itself: screenshots, thumbnails, background work | No caller; runs inside the binary |

Each role can do everything the role above it in the table can (Member, then Admin, then Owner). A spec lists Admin or Owner only for what the role below cannot do.
