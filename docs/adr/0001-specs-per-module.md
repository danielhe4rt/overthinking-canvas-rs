---
status: accepted
---

# Keep specs in the repository, one folder per feature, inside the module

## Context

Product scope is decided per module. A POC holds more behavior than the first release needs, and nobody can tell which rules the code really follows. We want one place to review a spec scenario by scenario, and to compare it with the code.

The modular repositories already keep `CONTEXT.md`, `docs/architecture.md` and `docs/adr/` in each module. Laravel modules live in `app-modules/<module>/`; Rust ports mirror them in `crates/<crate>/`.

## Decision

- A spec is one feature, in `<module-root>/docs/specs/<feature>/`, with two files: `spec.md` and `scenarios.feature`. The rules are in `docs/specs/README.md`.
- A spec is written before the check. The agent reads it, searches the code, and reports coverage per scenario and per rule.
- The verdict is per scenario (In, Out, Doubt). When the scope is frozen, the verdict goes back into the repository as a tag (`@v1`, `@backlog`, `@discard`), so the scope has git history and a test runner can filter by it.
- A doubt that changes a rule becomes an ADR in the same module.
- A Rust port that mirrors a Laravel module keeps its own copy of the specs and its own check.

## Consequences

- One glob finds every spec in any repository: `**/docs/specs/*/spec.md`.
- Tasks are not files. They come from the review: In plus missing code is work to build, Out plus existing code is work to remove.
- Behat (PHP) or `cucumber` (Rust) can run the same `scenarios.feature` later.
