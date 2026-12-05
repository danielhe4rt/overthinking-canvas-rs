# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Test frontend: `npm test`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.

## Domain

- A **canvas** is identified by `slug = "{meta.date}-{meta.slug}"`. Publishing the same date and slug again creates a new **version**; versions are never overwritten.
- A **question** is pinned to an **anchor**, a JSON Pointer into one version's document (`/frames/5/body/0/items/2`). It stores the item snapshot and the `frame_id`, and is located in other versions only when the pointer resolves and the frame id matches.
- The canvas engine (`resources/js/canvas/`) runs inside an iframe (`/c/{slug}/view`) and talks to `Canvases/Show` through `postMessage` (`oc-canvas` / `oc-host`). Keep `/view` and `/export` on the same engine.
- Embedded, the engine has two click modes (`oc.interact` in localStorage): **Explore** (default) sends an item's rendered `detail` to the Details tab, and **Ask** opens a question. Alt+click asks in both. Details are rendered once in `render.ts` (`data.details`, by anchor).
- A document is written in `meta.lang` (default `pt`); `translations.<lang>` maps text pointers to their translation. `i18n.ts` applies the overlay before rendering, so anchors and questions are the same in every language. Which strings count as text lives in `src/support/canvas/translations.rs` (validate coverage and `missing_translations`).
- The theme (`light` or `dark`) is `data-theme` on `<html>`, set by `resources/views/theme.html` before the first paint: `?check=1` is light (`#thumb&dark` is dark), then `oc.theme` in localStorage, then the system. A change fires `oc:theme`; the engine restyles through CSS variables and redraws only the charts and the minimap. Colors of a document go through `color()` (`themed()` in `canvas/theme.ts`), never straight into the HTML. `lib/tint.ts` mirrors those shades for the pages, and `npm test` compares the two.
- New block types: schema entry in `resources/canvas/schema.json`, renderer in `resources/js/canvas/blocks.ts` with `data-anchor` on items, CSS in `resources/js/canvas/canvas.css`, and an instance in `resources/canvas/examples/minimal.json`.
- An **agent lab** (`agentlab` block) replays recordings of an agent and never calls a model. `canvas_lab_append` adds to it and publishes the next version. Its history is not stored: `lab_histories` rebuilds it from the canvas versions by the lab `id`, up to the version on screen, and the engine payload carries it in `labs`. An export carries it only with `export_history`. The score and the diff live only in `resources/js/canvas/lab.ts`.
- A **spec** is one feature in `docs/specs/<YYYY_MM_DD_HHMMSS>_<feature>/` (`spec.md` and `scenarios.feature`), in the format of `docs/specs/README.md`. The folder date is when the spec was created, as in a migration; a later change adds a line to its `## History`, never a new folder. The daemon never reads a repository: the agent sends the files and the coverage with `spec_check`, and each call stores a new **check** of one repo of a **spec product**. A **decision** (In, Out, Doubt) is per scenario anchor (`CNV-01/S2`) and belongs to the product, so every repo of the product shares it; coverage belongs to each check. A **freeze** stores the scope tags (`@v1`, `@backlog`, `@discard`); `spec_scope` gives them to the agent, which writes them into the repo. `spec_decisions` holds only the current verdict, so every change also goes to `spec_decision_events`, which is never updated. The Timeline tab builds its events from the folder dates, the History lines, the checks of the repo and that log.
