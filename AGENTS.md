# Repository Guidelines

## Project Structure & Module Organization

Fathom is a Rust workspace with a Tauri v2 + Svelte desktop app. Core scanning logic lives in `crates/fathom-core/src`, with integration tests in `crates/fathom-core/tests`. The CLI wrapper is in `crates/fathom-cli/src`. The desktop frontend lives in `apps/desktop/src`, with Svelte components in `src/lib/components`, stores in `src/lib/stores`, API bindings in `src/lib/api`, and visualisation code in `src/lib/visualisations`. The Tauri backend is under `apps/desktop/src-tauri/src`. Product and architecture notes are in `docs/`.

## Build, Test, and Development Commands

- `pnpm install`: install Node workspace dependencies.
- `cargo test`: run all Rust workspace tests.
- `cargo run -p fathom-cli -- scan .`: run a local scanner smoke test.
- `pnpm desktop:dev`: start the Tauri desktop app from the repo root.
- `pnpm desktop:build`: build the desktop frontend through `apps/desktop`.
- `pnpm desktop:test`: run Vitest once for the Svelte/TypeScript code.
- `pnpm --dir apps/desktop check`: run `svelte-check` and TypeScript validation.

## Coding Style & Naming Conventions

Use Rust 2024 conventions and run `cargo fmt` before submitting Rust changes. Rust modules and functions use `snake_case`; public types use `PascalCase`. Keep platform-specific code inside `crates/fathom-core/src/platform` or the Tauri backend where appropriate. TypeScript uses existing patterns: component files are `PascalCase.svelte`, store files are `camelCase.ts`, and tests sit beside source as `*.test.ts`. Prefer small, typed helpers in `src/lib` over embedding business logic in Svelte markup.

## Testing Guidelines

Add Rust tests for scanner behavior in `crates/fathom-core/tests` or focused unit tests beside implementation modules. Frontend tests use Vitest with jsdom and match `apps/desktop/src/**/*.test.ts`. Run `cargo test` plus `pnpm desktop:test` for behavior changes, and add `pnpm --dir apps/desktop check` when touching Svelte or TypeScript types.

## Commit & Pull Request Guidelines

Recent history uses concise Conventional Commit style, for example `feat(core): scaffold scanner and cli foundation` and `feat(desktop): finalize validation and repo scaffold`. Keep commits scoped by area when possible. Pull requests should describe the user-visible change, list validation commands run, link related issues or docs, and include screenshots for desktop UI changes.

## Safety & Configuration Tips

The MVP is inspection-only: do not add deletion or destructive filesystem actions without updating architecture docs and safeguards. Keep local paths, scan results, and platform behavior local-first. Follow existing Tauri capability files in `apps/desktop/src-tauri/capabilities` when adding backend commands.
