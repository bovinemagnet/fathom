# Fathom PRD

Fathom is a local-first desktop disk usage explorer for macOS, Windows, and Linux.

## MVP goals

- Scan folders without blocking the UI.
- Build a reusable Rust usage tree.
- Stream progressive scan events to the desktop shell.
- Visualise results with ranked lists and canvas-based placeholders.
- Support safe inspection actions only.

## MVP constraints

- No cloud sync.
- No account system.
- No delete or cleanup automation.
- Apparent size first.
- Scanner must remain independent from Tauri.
