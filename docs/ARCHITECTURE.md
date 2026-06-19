# Fathom Architecture

Fathom is split into three layers.

## Presentation layer

The desktop frontend lives in `apps/desktop` and uses Svelte + TypeScript. It owns view state, layout, and visual components including the list view plus placeholder treemap and sunburst views.

## Application layer

The Tauri backend in `apps/desktop/src-tauri` manages scan sessions, turns frontend requests into scanner invocations, and bridges progressive events from Rust to the UI.

## Core layer

The reusable scanner library in `crates/fathom-core` performs filesystem traversal, aggregation, error collection, and cancellation handling without any Tauri dependency.

## Event flow

1. The UI invokes `start_scan`.
2. The Tauri backend creates a scan session and background task.
3. `fathom-core` emits structured scan events.
4. The session manager forwards started, batch, completed, cancelled, and failed events to the frontend.
5. Svelte stores reduce those events into the current scan state.
