# 0004: Local JSON for scan history

## Decision

Persist scan history as local JSON snapshots in the app data directory, rather
than the SQLite store suggested in the architecture PRD (§4.5).

Each saved scan is written as `snapshots/<uuid>.json` (the full `ScanResult`),
with a lightweight `snapshots/index.json` holding per-scan metadata for fast
listing. Backend commands: `save_snapshot`, `list_snapshots`, `load_snapshot`,
`delete_snapshot` (`apps/desktop/src-tauri/src/snapshots.rs`).

## Rationale

- The same JSON shape doubles as the user-facing export format, avoiding a
  second serialisation path.
- No extra dependency, schema, or migrations — keeps the local-first app light.
- Snapshot volumes are small and read on demand; an index file keeps listing
  cheap without loading full results.

## Consequences

- Cross-snapshot querying (e.g. "compare two scans") is not free as it would be
  with SQL; if that lands, revisit SQLite for history.
- Snapshot ids are validated as UUIDs before path construction to prevent path
  traversal over the IPC boundary.
