# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Fathom is a local-first, cross-platform desktop app for visually exploring disk usage. It scans folders/drives, builds a usage tree, and renders it as lists, treemaps, and sunbursts. The MVP is **inspection-only**: it scans, visualises, opens, reveals, and copies paths — it must never delete or mutate files. Do not add destructive filesystem actions without updating `docs/ARCHITECTURE.md` and adding safeguards.

`AGENTS.md` holds the canonical contributor guidelines (commit style, naming, safety). This file focuses on architecture and the cross-layer contracts.

## Commands

This is a hybrid Rust (Cargo workspace) + Node (pnpm workspace) repo. Run pnpm scripts from the repo root, Cargo commands from anywhere in the workspace.

- `pnpm install` — install Node deps (required before any frontend work).
- `cargo test` — run all Rust tests. Single test: `cargo test -p fathom-core scanner_basic` (or a test-name substring).
- `cargo run -p fathom-cli -- scan .` — scanner smoke test (`--json` for raw output).
- `cargo fmt` — format Rust; run before submitting Rust changes (edition 2024).
- `pnpm desktop:dev` — run the Tauri desktop app (Rust backend + Svelte frontend).
- `pnpm desktop:test` — Vitest once (frontend). Single file: `pnpm --dir apps/desktop test -- --run formatBytes`.
- `pnpm desktop:build` — production frontend build.
- `pnpm --dir apps/desktop check` — `svelte-check` + `tsc` type validation; run when touching Svelte/TS types.

After behaviour changes run both `cargo test` and `pnpm desktop:test`.

`pnpm` is pinned to 11.5.2 (see `packageManager`) and may be absent from non-login shells — `npm i -g pnpm@11.5.2`, or run the local binary directly (`apps/desktop/node_modules/.bin/vitest run`) since frontend deps install under `apps/desktop/node_modules`.

## Architecture

Three layers, with the scanner deliberately decoupled from Tauri so it stays reusable and testable:

1. **Core** (`crates/fathom-core`) — pure Rust scanner library, no Tauri dependency. Does filesystem traversal, size aggregation, error collection, and cancellation. Public surface is re-exported from `src/lib.rs`; entry point is `scan_path(scan_id, options, cancellation, sink)`. Platform-specific size/volume logic is isolated under `src/platform/{macos,linux,windows}.rs` behind `src/platform/mod.rs`.
2. **Application** (`apps/desktop/src-tauri`) — Tauri v2 backend. `scan_sessions.rs` (`ScanSessionManager`, registered via `.manage()`) owns scan lifecycle: spawns a background task running `fathom-core`, holds the `CancellationToken`, and forwards core `ScanEvent`s to the frontend. `commands.rs` exposes the `#[tauri::command]` surface (registered in `main.rs`): `start_scan`, `cancel_scan`, `get_scan_snapshot`, `choose_folder`, `reveal_in_file_manager`, `open_path`, `list_volumes`, `export_scan`, and the scan-history commands `save_snapshot`/`list_snapshots`/`load_snapshot`/`delete_snapshot`. `platform_actions.rs` does OS open/reveal/volume-listing and the native save dialog (allowlist filenames before scripting dialogs). `snapshots.rs` persists scan history as JSON in the app data dir (validate ids are UUIDs before building paths — see [ADR 0004](docs/decisions/0004-json-scan-history.md)).
3. **Presentation** (`apps/desktop/src`) — Svelte 5 + TypeScript (Vite). Stores in `src/lib/stores` reduce streamed scan events into state (`scanStore`, `viewStore`, `settingsStore`, `historyStore`); components in `src/lib/components` render it; `src/lib/api/tauri.ts` wraps `invoke`/event subscriptions. Pure helpers live in `src/lib`: `nodeAnalysis.ts` (breadcrumbs, sort/filter, file-type breakdown, `searchNodes`, `classifyDeveloperCache`) and `export.ts` (JSON/CSV serialisers). Keep logic in these typed helpers (unit-tested) rather than in markup.

### Event flow (the key contract)

The frontend invokes `start_scan` → the session manager creates a session + background task → `fathom-core` emits structured `ScanEvent`s → the session manager forwards them → Svelte stores reduce them into scan state. Scans are progressive: the UI updates live as `NodeDiscovered`/`NodeUpdated`/`ScanProgress` events stream in, ending in `ScanCompleted`/`ScanCancelled`/`ScanFailed`.

`ScanEvent` (`crates/fathom-core/src/events.rs`) is the serialized boundary between Rust and TypeScript. It serializes with `#[serde(tag = "type", rename_all = "camelCase")]`, so the discriminator field is `type` and all fields are camelCase on the JS side. **When you change an event or model variant in Rust, update the matching TypeScript types in `apps/desktop/src/lib/api/types.ts` and the reducers in the stores.** The core data model (`Node`, `NodeId`, `ScanOptions`, `ScanStats`, `ScanStatus`, etc.) lives in `crates/fathom-core/src/model.rs`.

The final `ScanResult` is authoritative — `scanStore.replaceFromResult` rebuilds the node map/tree on `ScanCompleted`/`ScanCancelled`; live `NodeDiscovered` events don't build the tree (node `children` stay empty mid-scan). `NodeId`s restart at 0 per scan, so starting a new scan must reset `viewStore.selectedRootNodeId` (done in `scanStore.startScan`/`rescanCurrent`) or a stale drilled-in root renders a blank view.

### Visualisations

Each visualisation under `src/lib/visualisations/{list,treemap,sunburst}` follows a `layout.ts` (pure geometry computation) + `render.ts` (canvas/DOM drawing) + `*View.svelte` (component) split. Keep layout math pure and unit-tested; keep rendering separate. Treemap and sunburst are still being built out.

## Conventions

- Rust: `snake_case` fns/modules, `PascalCase` types, edition 2024, MIT, workspace version `0.1.0`. Keep platform code in the `platform` module.
- TypeScript/Svelte: components `PascalCase.svelte`, stores `camelCase.ts`, tests `*.test.ts` beside source. Prefer small typed helpers in `src/lib` over logic in markup.
- Use British spelling (e.g. "visualisation", "behaviour").
- Conventional Commits scoped by area, e.g. `feat(core): ...`, `feat(desktop): ...`.
- Follow existing Tauri capability files in `apps/desktop/src-tauri/capabilities` when adding backend commands.
