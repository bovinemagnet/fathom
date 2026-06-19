# Fathom

Fathom is a local-first, cross-platform desktop app for visually exploring disk usage.

It scans folders and drives, builds a usage tree, and helps you understand where your storage has gone through visual views such as treemaps, sunbursts, and ranked lists.

Fathom focuses on safe inspection only: scanning, visualising, opening, and revealing files. It does not delete files.

## Current status

The MVP and the first round of power features are complete:

- `fathom-core`: a reusable Rust scanner library (recursive scan, apparent-size aggregation, error collection, cancellation).
- `fathom-cli`: a CLI for validating scanner output.
- `apps/desktop`: a Tauri v2 + Svelte desktop app with progressive scan events.

Delivered features:

- Treemap, sunburst, and list visualisations with breadcrumb drill-down.
- Detail panel with largest children and file-type breakdown.
- Tree-wide search, and developer-cache badges (`node_modules`, `.gradle`, `target`, …).
- Native reveal/open, persisted settings, and dark/light/system theming.
- Export to JSON/CSV and local scan history (saved snapshots) — see [ADR 0004](docs/decisions/0004-json-scan-history.md).
- macOS bundle via `tauri build`; cross-platform release CI in `.github/workflows/release.yml` (push a `v*` tag to build all platforms).

## Prerequisites

- Rust toolchain (`cargo`, `rustc`)
- Node.js 22+
- `pnpm`
- Platform-specific Tauri prerequisites: <https://tauri.app/start/prerequisites/>

## Setup

```bash
pnpm install
cargo test
```

## Run the CLI

```bash
cargo run -p fathom-cli -- scan .
cargo run -p fathom-cli -- scan . --json
```

The summary output includes the scan root, aggregate size, counts, errors, and the largest immediate children.

## Run the desktop prototype

```bash
cd apps/desktop
pnpm tauri dev
```

The desktop prototype starts scans in the Rust backend, streams scan events to the Svelte UI, and supports cancellation plus safe open/reveal actions.

## Tests

```bash
cargo test
cd apps/desktop
pnpm test -- --run
pnpm build
```

## Safety note

Fathom does not delete files in the MVP. It only scans, visualises, opens, reveals, and copies paths locally.
