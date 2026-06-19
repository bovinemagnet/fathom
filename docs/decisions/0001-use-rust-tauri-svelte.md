# 0001: Use Rust, Tauri, and Svelte

## Decision

Use Rust for the scanner core, Tauri for desktop packaging, and Svelte + TypeScript for the UI.

## Rationale

- Rust is strong for filesystem traversal.
- Tauri gives a Rust backend and cross-platform desktop app.
- Svelte is lightweight and pleasant for reactive UI.
