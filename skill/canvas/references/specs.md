# Specs: check a repository and keep its scope

A spec says what the product does, one feature at a time. The format is in `docs/specs/README.md` of the canvas repository; read it once before the first check. In short:

- Specs live in `<module-root>/docs/specs/<YYYY_MM_DD_HHMMSS>_<feature>/`, with `spec.md` and `scenarios.feature`. The prefix is the time the spec was created (`date +%Y_%m_%d_%H%M%S`); a spec for a feature that already exists takes the date of the commit that shipped it. A change to a spec adds a line to its `## History`, never a new folder. The module root has the `composer.json` (Laravel `app-modules/<module>`) or the `Cargo.toml` (Rust `crates/<crate>`). A single-crate repo uses `docs/specs/` at the root.
- `docs/specs/roles.md` at the repo root lists the roles.
- An anchor is `<spec id>/<scenario tag>` (`CHK-01/S2`) or `<spec id>/<rule id>` (`CHK-01/RN-03`).

The daemon never reads the repository. You read it, you check the code, and you send both with `spec_check`.

## Check a repository

1. **Collect.** Glob `**/docs/specs/*/spec.md` from the repo root, without `vendor/`, `target/` and `node_modules/`. Read each `spec.md`, its `scenarios.feature`, and `docs/specs/roles.md`.
   **Done when:** you have the list of spec folders and you read every file.

2. **Validate first.** Call `spec_check` with `dry_run: true`, the files, and an empty `coverage`. Fix nothing in the specs yourself: report each error to Daniel with the file, and stop if he does not want you to fix them.
   **Done when:** `spec_check` with `dry_run` is not refused.

3. **Check the code.** For each scenario and each rule, search the code and the tests. Decide the status:
   - `implemented`: the code does what the scenario says, all of it.
   - `partial`: the code does part of it, or does it with a different rule (name the difference in `note`).
   - `missing`: nothing in the code does it.
   Give `evidence` as `path` and `line` relative to the repo root. Add a `snippet` (`start` and 6 to 12 `lines`) when the line alone does not prove it. A test is the best evidence: when only the code covers it, say "no test" in `note`. The `note` is one sentence, in the language of the specs.
   Split the work by module when there are more than about 15 specs: one subagent per module, each returning the coverage items of its anchors.
   **Done when:** every scenario and every rule has one coverage item.

4. **Send.** `spec_check` with `product` (a slug Daniel recognizes, the same for a Laravel app and its Rust port), `repo` (the folder name), `commit` (`git rev-parse --short HEAD`), `stack` (`laravel`, `rust`, ...), the files and the coverage.
   **Done when:** the answer has `url`, and its `warnings` are explained to Daniel or fixed.

5. **Deliver.** Reply with the `url`, the counts (specs, scenarios, implemented, partial, missing), the gaps that matter (a rule the code breaks, behavior the code has and no spec mentions), and the open `doubts` the answer listed.

## Answer doubts

1. `spec_doubts { product }`. For each doubt, read the scenario, its rules, the code and the product docs.
2. `spec_answer { product, anchor, answer }`. The answer starts with the recommendation, then the facts with refs (`src/actions/x.rs:40`, `PRODUCT.md §6`). If the answer would change a rule, say so: the rule change becomes an ADR in `docs/adr/` of the module, and Daniel decides.

## Write the frozen scope

1. `spec_scope { product }`. With a freeze, it returns the `tags` per anchor and, per repo, the path of each `scenarios.feature`.
2. In the repo, for each scenario, set the scope tag on its tag line: remove any old `@v<n>`, `@backlog` or `@discard`, then add the new one at the end. Change nothing else in the file.
3. Commit only those files, with the message `docs: freeze scope <release>`, after Daniel asks for the commit.
