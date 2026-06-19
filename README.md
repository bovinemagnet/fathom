# Fathom

Fathom is a local-first, cross-platform desktop app for visually exploring disk usage.

It scans folders and drives, builds a usage tree, and helps you understand where your storage has gone through visual views such as treemaps, sunbursts, and ranked lists.

Fathom is currently an early prototype. The MVP focuses on safe inspection only: scanning, visualising, opening, and revealing files. It does not delete files.

## Current status

This repository contains the first milestone scaffold:

- `fathom-core`: a reusable Rust scanner library.
- `fathom-cli`: a CLI for validating scanner output.
- `apps/desktop`: a Tauri v2 + Svelte desktop prototype with progressive scan events.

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
