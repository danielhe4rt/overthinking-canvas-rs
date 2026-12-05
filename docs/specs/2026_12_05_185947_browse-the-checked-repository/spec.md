---
id: SPC-05
title: Browse the checked repository and switch repos
module: specs
roles: [Member, Visitor]
depends_on: [SPC-01, ACC-05]
---

## Why
One product can live in several repos, such as a Laravel app and its Rust port. The scope is decided once per product, but the coverage differs per repo. A member must see which repos were checked, open the specs as each repo has them, and switch repos without losing the verdicts.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | List the spec products of their team, open the review of any repo of a product, read the raw files | See the products of another team |
| Visitor | Nothing | See a review; the page sends them to the login |

## Rules
- **RN-01** `/t/{team}/specs` lists the products of the team with, per repo, the commit and the date of its latest check, and the counts of specs, scenarios, decided scenarios and doubts.
- **RN-02** `/t/{team}/specs/{product}` shows the latest check of one repo: specs, roles, `roles.md`, warnings and coverage; without `?repo=` it is the repo of the most recent check.
- **RN-03** `?repo=` picks another repo of the product, and a repo without a check gets a 404.
- **RN-04** The decisions and the latest freeze belong to the product, so every repo shows the same ones.
- **RN-05** The coverage comes from the latest check of the chosen repo only.
- **RN-06** Each spec keeps the raw text of its `spec.md` and `scenarios.feature`, and the check keeps the raw `roles.md`, for the Repository tab.
- **RN-07** A person of another team gets a 404, and a visitor goes to the login.

## Flow
### Flow
```mermaid
flowchart TD
  I["GET /t/studio/specs"] --> L["Products with repos, counts, decided and doubts"]
  L --> S["GET /t/studio/specs/overthinking-canvas"]
  S --> R{"?repo= sent?"}
  R -- no --> D["Repo of the most recent check"]
  R -- yes --> K{"Repo has a check?"}
  K -- no --> N["404"]
  K -- yes --> C["Latest check of that repo"]
  D --> P["Specs/Show: check, coverage of that repo, decisions and freeze of the product"]
  C --> P
```

## Out of scope
- Comparing two repos side by side.
- Browsing an older check of a repo.
