---
id: CNV-04
title: File canvases under projects
module: canvases
roles: [Agent, Member, Owner]
depends_on: [CNV-01, CNV-03]
---

## Why
A team works on several clients and initiatives at once. The agent names the project in `meta.project`, and the canvas lands in that project without a manual step. The owner keeps the project names tidy without breaking what the agent publishes.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Create a project by naming it in `meta.project` | Rename or delete a project |
| Member | See the projects and filter the list by project | Rename or delete a project |
| Owner | Rename and delete a project of the team | Touch a project of another team |

## Rules
- **RN-01** `meta.project` files the canvas under the team project with the same slug, and the project is created on first use.
- **RN-02** A project belongs to one team, and the same name in two teams makes two projects.
- **RN-03** A rename changes only the name: the slug stays, so the agent keeps publishing to the same project.
- **RN-04** Deleting a project keeps its canvases in the team, and they show without a project.
- **RN-05** Only an Owner renames or deletes a project; a Member is refused.
- **RN-06** The projects page lists each project with its canvas count, and the count of canvases without a project.
- **RN-07** The card and the project filter show the current project name.

## Flow
### Entities
```mermaid
erDiagram
  TEAM ||--o{ PROJECT : has
  TEAM ||--o{ CANVAS : has
  PROJECT ||--o{ CANVAS : files
  PROJECT {
    string name
    string slug
  }
  CANVAS {
    string slug
    string project
    int project_id
  }
```

### Flow
```mermaid
flowchart TD
  publish["publish with meta.project Onboarding Rework"] --> slug["slugify: onboarding-rework"]
  slug --> found{"team has project with this slug?"}
  found -->|yes| file["canvas.project_id = project"]
  found -->|no| create["create project in this team"]
  create --> file
  rename["Owner renames to Onboarding 2027"] --> keep["slug stays onboarding-rework"]
  remove["Owner deletes project"] --> unfiled["canvases stay, project_id empty"]
```

## Out of scope
- Moving a canvas to another project from the UI.
- Grouping the list into sections per project.
