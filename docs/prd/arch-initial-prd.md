# Fathom Architectural Product Requirements Document

## 1. Architecture Summary

Fathom is a cross-platform desktop application made of three major layers:

```text
Presentation Layer
  Tauri desktop shell
  Web-based UI
  Visualisation components

Application Layer
  Tauri commands
  Scan orchestration
  Event streaming
  State management
  Platform actions

Core Layer
  Rust scanner library
  Filesystem traversal
  Data model
  Size aggregation
  Platform adapters
```

The recommended implementation stack is:

```text
Rust scanner core
Tauri desktop app
Svelte + TypeScript frontend
Canvas or SVG visualisations
SQLite or local JSON for future scan history
```

The core scanner should be independent of Tauri so it can be tested, reused, benchmarked, and optionally exposed as a CLI.

## 2. Architectural Goals

The architecture should support:

1. Fast recursive filesystem scanning.
2. Progressive scan result streaming.
3. Responsive UI during large scans.
4. Cross-platform path handling.
5. Graceful permission error handling.
6. Safe cancellation.
7. Multiple visualisations over the same scan model.
8. Future scan history.
9. Future physical disk usage support.
10. Future duplicate detection.
11. Future developer-cache detection.
12. Clear separation between scanning, state, rendering, and platform actions.

## 3. Architectural Non-Goals

The first architecture should not require:

1. Cloud services.
2. User accounts.
3. Remote storage.
4. A server backend.
5. Kernel-level filesystem drivers.
6. Admin/root privileges.
7. Native UI rewrites per platform.
8. Deep filesystem-specific optimisation in v1.
9. A plugin system in v1.
10. Real-time filesystem watching in v1.

## 4. Recommended Technology Choices

### 4.1 Desktop Runtime

Use **Tauri**.

Rationale:

* Cross-platform desktop packaging.
* Rust backend.
* Web frontend flexibility.
* Lower runtime overhead than Electron-style architecture.
* Good fit for a local-first filesystem tool.

### 4.2 Scanner Core

Use **Rust**.

Rationale:

* Excellent filesystem APIs.
* Good concurrency model.
* Strong memory safety.
* Good cross-platform support.
* Suitable for high-volume scanning.
* Easy to package as a library or CLI.

### 4.3 Frontend Framework

Recommended: **Svelte + TypeScript**.

Rationale:

* Small mental model.
* Pleasant reactive state management.
* Good animation ergonomics.
* Less boilerplate than React for a small desktop app.
* Works well inside Tauri.

Alternatives:

* React if ecosystem familiarity matters more.
* Solid if fine-grained reactivity is desired.
* Vue if preferred.
* Flutter if choosing a non-web UI architecture.
* egui if prioritising quick Rust-native prototyping over polished UI.

### 4.4 Visualisation Renderer

Recommended v1:

* Canvas for treemap and high-volume rendering.
* SVG may be acceptable for initial sunburst.
* Consider WebGL only if Canvas becomes limiting.

Rationale:

* Large filesystem trees can contain thousands or millions of nodes.
* Rendering every node as a DOM element will not scale.
* Canvas provides good control and performance.

### 4.5 Persistence

MVP:

* No persistence required beyond settings.

Post-MVP:

* SQLite for scan history.
* JSON export for portable scan snapshots.

Recommended approach:

```text
Settings:
  app config file

Scan history:
  SQLite

Export:
  JSON
  CSV for list-style summaries
```

## 5. High-Level System Diagram

```text
┌──────────────────────────────────────────────────────────────┐
│                         Fathom UI                            │
│                                                              │
│  Svelte components                                            │
│  - Home screen                                                │
│  - Scan view                                                  │
│  - Sunburst view                                              │
│  - Treemap view                                               │
│  - List view                                                  │
│  - Detail panel                                               │
│  - Error panel                                                │
│                                                              │
└───────────────────────────────┬──────────────────────────────┘
                                │
                                │ Tauri commands/events
                                │
┌───────────────────────────────▼──────────────────────────────┐
│                      Tauri Application Layer                  │
│                                                              │
│  Commands                                                     │
│  - list_volumes                                               │
│  - choose_folder                                              │
│  - start_scan                                                 │
│  - cancel_scan                                                │
│  - reveal_in_file_manager                                     │
│  - open_path                                                  │
│                                                              │
│  Services                                                     │
│  - scan session manager                                       │
│  - platform actions                                           │
│  - settings service                                           │
│                                                              │
└───────────────────────────────┬──────────────────────────────┘
                                │
                                │ Rust API
                                │
┌───────────────────────────────▼──────────────────────────────┐
│                         Scanner Core                         │
│                                                              │
│  - traversal engine                                           │
│  - size aggregation                                           │
│  - node store                                                 │
│  - error collection                                           │
│  - cancellation                                               │
│  - platform metadata adapters                                 │
│                                                              │
└───────────────────────────────┬──────────────────────────────┘
                                │
                                │ OS filesystem APIs
                                │
┌───────────────────────────────▼──────────────────────────────┐
│                   macOS / Windows / Linux                    │
└──────────────────────────────────────────────────────────────┘
```

## 6. Repository Structure

Recommended monorepo:

```text
fathom/
  README.md
  docs/
    prd.md
    architecture.md
    decisions/
      0001-use-rust-tauri-svelte.md
      0002-local-first-no-cloud.md

  crates/
    fathom-core/
      Cargo.toml
      src/
        lib.rs
        model.rs
        scanner.rs
        traversal.rs
        aggregation.rs
        events.rs
        errors.rs
        cancellation.rs
        platform/
          mod.rs
          macos.rs
          windows.rs
          linux.rs

    fathom-cli/
      Cargo.toml
      src/
        main.rs

  apps/
    desktop/
      src-tauri/
        Cargo.toml
        tauri.conf.json
        src/
          main.rs
          commands.rs
          scan_sessions.rs
          platform_actions.rs
          settings.rs

      ui/
        package.json
        src/
          main.ts
          App.svelte
          routes/
          components/
          stores/
          visualisations/
            treemap/
            sunburst/
            list/
          api/
          types/
```

## 7. Core Domain Model

### 7.1 Scan

A scan represents a single traversal of a root path.

```rust
pub struct Scan {
    pub id: ScanId,
    pub root: NodeId,
    pub root_path: PathBuf,
    pub started_at: SystemTime,
    pub completed_at: Option<SystemTime>,
    pub status: ScanStatus,
    pub options: ScanOptions,
    pub stats: ScanStats,
}
```

### 7.2 Scan Status

```rust
pub enum ScanStatus {
    Pending,
    Running,
    Cancelling,
    Cancelled,
    Completed,
    CompletedWithErrors,
    Failed,
}
```

### 7.3 Scan Options

```rust
pub struct ScanOptions {
    pub root_path: PathBuf,
    pub follow_symlinks: bool,
    pub include_hidden: bool,
    pub stay_on_same_filesystem: bool,
    pub max_depth: Option<usize>,
    pub calculate_physical_size: bool,
}
```

MVP defaults:

```text
follow_symlinks = false
include_hidden = true
stay_on_same_filesystem = false
max_depth = none
calculate_physical_size = false
```

### 7.4 Node

A node represents a file, directory, symlink, or special filesystem entry.

```rust
pub struct Node {
    pub id: NodeId,
    pub parent_id: Option<NodeId>,
    pub name: String,
    pub path: PathBuf,
    pub kind: NodeKind,
    pub apparent_bytes: u64,
    pub physical_bytes: Option<u64>,
    pub file_count: u64,
    pub directory_count: u64,
    pub child_count: u64,
    pub children: Vec<NodeId>,
    pub extension: Option<String>,
    pub modified_at: Option<SystemTime>,
    pub scan_state: NodeScanState,
    pub errors: Vec<ScanError>,
}
```

### 7.5 Node Kind

```rust
pub enum NodeKind {
    File,
    Directory,
    Symlink,
    Junction,
    MountPoint,
    Special,
    Unknown,
}
```

### 7.6 Scan Error

```rust
pub struct ScanError {
    pub path: PathBuf,
    pub kind: ScanErrorKind,
    pub message: String,
}
```

```rust
pub enum ScanErrorKind {
    PermissionDenied,
    NotFound,
    InvalidPath,
    TooManyOpenFiles,
    LoopDetected,
    MetadataUnavailable,
    Io,
    Unknown,
}
```

## 8. Event Model

The scanner should stream events to the application layer. The frontend should not wait for a complete tree before rendering.

### 8.1 Event Types

```rust
pub enum ScanEvent {
    ScanStarted {
        scan_id: ScanId,
        root_path: PathBuf,
    },

    NodeDiscovered {
        scan_id: ScanId,
        node: NodeSummary,
    },

    NodeUpdated {
        scan_id: ScanId,
        node_id: NodeId,
        apparent_bytes: u64,
        physical_bytes: Option<u64>,
        file_count: u64,
        directory_count: u64,
        child_count: u64,
    },

    DirectoryCompleted {
        scan_id: ScanId,
        node_id: NodeId,
        apparent_bytes: u64,
        file_count: u64,
        directory_count: u64,
    },

    ScanProgress {
        scan_id: ScanId,
        files_scanned: u64,
        directories_scanned: u64,
        apparent_bytes: u64,
        errors: u64,
        current_path: Option<PathBuf>,
    },

    ScanError {
        scan_id: ScanId,
        error: ScanError,
    },

    ScanCompleted {
        scan_id: ScanId,
        stats: ScanStats,
    },

    ScanCancelled {
        scan_id: ScanId,
        stats: ScanStats,
    },

    ScanFailed {
        scan_id: ScanId,
        error: ScanError,
    },
}
```

### 8.2 Event Batching

The scanner should not emit one frontend event per file if this overloads the UI.

Recommended approach:

* Scanner emits internal events frequently.
* Application layer batches events every 50 to 200 milliseconds.
* Frontend receives batches.
* Frontend updates derived visual models on animation frames.

Example frontend event:

```json
{
  "type": "scan_batch",
  "scanId": "01HX...",
  "events": [
    {
      "type": "node_updated",
      "nodeId": 42,
      "apparentBytes": 123456789
    }
  ]
}
```

## 9. Scanning Strategy

### 9.1 MVP Traversal

Use depth-first or hybrid traversal.

Requirements:

* Read metadata for each entry.
* Do not follow symlinks by default.
* Aggregate directory size from children.
* Continue after errors.
* Emit progress updates.
* Support cancellation token.

Pseudo-flow:

```text
start scan
  create root node
  emit scan started
  scan directory root
    read entries
    for each entry:
      check cancellation
      read metadata
      create node
      if file:
        record size
      if directory:
        recurse or enqueue
      if symlink:
        record as symlink without following
      if error:
        record error
    aggregate child sizes into parent
    emit directory completed
finish scan
  emit completed or completed with errors
```

### 9.2 Parallel Traversal

Parallel traversal is desirable but should be introduced carefully.

MVP option:

* Single-threaded traversal with event batching.
* Easier correctness and debugging.

v1.1 option:

* Worker pool for directory traversal.
* Shared concurrent node store or message-passing aggregation.
* Cancellation token shared across workers.
* Bounded queues to avoid memory spikes.

Recommended strategy:

1. Build correct single-threaded scanner first.
2. Add benchmarks.
3. Introduce parallel traversal behind a feature flag.
4. Compare correctness against single-threaded scanner.

### 9.3 Memory Management

Large scans can include millions of entries.

Requirements:

* Avoid excessive string duplication.
* Prefer node IDs over copying paths throughout the model.
* Consider storing parent relationships and names rather than full paths for every node.
* Generate full path lazily when needed.
* Limit frontend-rendered nodes.
* Group tiny visual nodes.

Possible node storage:

```rust
pub struct NodeStore {
    pub nodes: Vec<Node>,
}
```

Node IDs can be simple indexes initially:

```rust
pub struct NodeId(pub u32);
```

For very large scans, `u64` may be used, but `u32` is probably enough for MVP and reduces memory overhead.

## 10. Size Calculation

### 10.1 Apparent Size

MVP should use apparent file size.

Definition:

```text
apparent size = logical file length reported by metadata
```

Requirements:

* Supported on all platforms.
* Fast.
* Clear UI label.

### 10.2 Physical Size

Post-MVP should support physical allocated size where available.

Challenges:

* Compression.
* Sparse files.
* Hard links.
* Filesystem clones.
* APFS snapshots.
* NTFS compression.
* Cloud placeholder files.
* Filesystem-specific APIs.

Architecture requirement:

* The model must already have `physical_bytes: Option<u64>`.
* UI must handle physical size being unavailable.
* Scanner options must allow enabling/disabling physical size calculation.

### 10.3 Hard Link Deduplication

Post-MVP requirement.

Approach:

* Track file identity.
* On Unix-like systems: device + inode.
* On Windows: file index and volume serial number or equivalent.
* Avoid double-counting if deduplication is enabled.

MVP should not attempt this unless simple platform metadata is already available.

## 11. Symlink, Junction, and Mount Handling

### 11.1 Default Behaviour

Do not follow symlinks.

Rationale:

* Avoid loops.
* Avoid surprising cross-volume traversal.
* Avoid double-counting.
* Keep MVP predictable.

### 11.2 Windows Junctions and Reparse Points

Treat junctions/reparse points carefully.

MVP:

* Identify if possible.
* Do not follow by default.
* Show as special entries or symlink-like entries.

### 11.3 Mount Points

Post-MVP setting:

```text
Stay on same filesystem
```

Useful for Linux and Unix-like systems where scanning `/` may cross into mounted volumes.

## 12. Tauri Command API

### 12.1 list_volumes

Returns known drives/volumes.

```typescript
type VolumeSummary = {
  id: string;
  name: string;
  path: string;
  totalBytes?: number;
  availableBytes?: number;
  removable?: boolean;
  kind?: "local" | "network" | "removable" | "unknown";
};
```

### 12.2 start_scan

Starts a new scan.

```typescript
type StartScanRequest = {
  rootPath: string;
  followSymlinks: boolean;
  includeHidden: boolean;
  stayOnSameFilesystem: boolean;
  calculatePhysicalSize: boolean;
};

type StartScanResponse = {
  scanId: string;
};
```

### 12.3 cancel_scan

Cancels a running scan.

```typescript
type CancelScanRequest = {
  scanId: string;
};
```

### 12.4 get_scan_snapshot

Returns current scan tree summary.

Useful if the frontend reloads or misses events.

```typescript
type GetScanSnapshotRequest = {
  scanId: string;
};
```

### 12.5 reveal_in_file_manager

Reveals an item in native file manager.

```typescript
type RevealRequest = {
  path: string;
};
```

### 12.6 open_path

Opens a file/folder using OS default behaviour.

```typescript
type OpenPathRequest = {
  path: string;
};
```

## 13. Frontend State Architecture

### 13.1 Stores

Recommended stores:

```text
scanStore
  active scan
  node map
  root node id
  selected node id
  progress
  errors

viewStore
  selected visualisation
  zoom/root context
  sort settings
  filters

settingsStore
  theme
  default view
  scan options

volumeStore
  available volumes
```

### 13.2 Derived Models

Do not render directly from raw scan data.

Create derived models:

```text
TreemapModel
  visible rectangles
  labels
  hover regions

SunburstModel
  visible arcs
  labels
  hover regions

ListModel
  sorted rows
  filtered rows
  virtualised viewport
```

### 13.3 Rendering Strategy

The scan tree may be huge. The visualisation should render only what is useful.

Rules:

* Show top N children directly.
* Group tiny children into “Other”.
* Render visible depth only.
* Use zoom/drilldown to reveal detail.
* Use list view for exhaustive inspection.
* Use virtualisation for large lists.

## 14. Visualisation Architecture

### 14.1 Shared Visual Node

Both sunburst and treemap should use a common simplified visual model.

```typescript
type VisualNode = {
  id: string;
  parentId?: string;
  name: string;
  apparentBytes: number;
  physicalBytes?: number;
  kind: "file" | "directory" | "symlink" | "special" | "unknown";
  depth: number;
  percentageOfParent: number;
  percentageOfRoot: number;
  childCount: number;
};
```

### 14.2 Treemap Layout

Treemap layout should:

* Accept a selected root node.
* Use apparent or physical size depending on current size mode.
* Group tiny children.
* Generate rectangles.
* Support hit-testing.
* Support hover/selection.
* Support animated transitions.

### 14.3 Sunburst Layout

Sunburst layout should:

* Accept a selected root node.
* Calculate angle by size.
* Calculate ring depth by hierarchy.
* Group tiny arcs.
* Support hover/selection.
* Support click-to-drill.
* Support centre-click to move up.

### 14.4 List View

List view should:

* Use virtualised rows.
* Support sorting.
* Support keyboard navigation.
* Support context menu actions.
* Show complete data that visualisations may group.

## 15. Platform Integration

### 15.1 macOS

Required actions:

* Choose folder.
* Reveal in Finder.
* Open path.
* Detect known volumes.
* Display Full Disk Access guidance when relevant.

Implementation considerations:

* Some directories may require Full Disk Access.
* Protected system paths may fail even for ordinary users.
* App should continue scanning despite errors.

### 15.2 Windows

Required actions:

* Choose folder.
* Show in Explorer.
* Open path.
* List drives.
* Handle access denied.
* Treat reparse points carefully.

Implementation considerations:

* Long paths may require care.
* Junctions can cause confusing traversal.
* Some files may disappear during scan due to system activity.

### 15.3 Linux

Required actions:

* Choose folder.
* Open in default file manager.
* List mount points.
* Handle permission denied.
* Respect XDG conventions where practical.

Implementation considerations:

* Multiple desktop environments.
* File manager reveal behaviour may vary.
* Mount points may lead to unexpected cross-filesystem traversal.

## 16. Error Handling Requirements

The scanner must treat filesystem errors as normal, expected events.

Error handling principles:

* Continue scanning after recoverable errors.
* Record path and reason.
* Emit error events.
* Mark scan as completed with errors.
* Do not panic on unusual filesystem conditions.

Common cases:

* Permission denied.
* File deleted during scan.
* Directory deleted during scan.
* Broken symlink.
* Metadata unavailable.
* Too many open files.
* Invalid unicode or unusual path encoding.
* Long path failure.
* Network drive interruption.

## 17. Cancellation Requirements

Cancellation must be cooperative.

Architecture:

```text
UI cancel button
  -> Tauri cancel_scan command
  -> scan session manager sets cancellation token
  -> scanner checks token frequently
  -> scanner stops traversal
  -> scanner emits ScanCancelled
  -> frontend marks scan as cancelled
```

Requirements:

* Cancellation should not corrupt internal state.
* Partial results may remain visible.
* User can start a new scan after cancellation.
* Cancel request should return quickly.
* Scanner should check cancellation before expensive operations and between directory entries.

## 18. Concurrency Model

### 18.1 MVP

Recommended MVP concurrency:

```text
Main UI thread:
  frontend rendering

Tauri backend:
  scan session manager

Scanner task:
  one background thread or async blocking task

Event channel:
  scanner -> session manager -> frontend
```

### 18.2 Future Parallel Scanner

Possible future model:

```text
Traversal coordinator
  work queue of directories

Worker threads
  read directory entries
  emit file sizes and child relationships

Aggregator
  computes directory totals
  finalises completed directories

Event batcher
  sends progressive summaries to UI
```

Risks:

* Directory aggregation becomes more complex.
* Event ordering becomes less predictable.
* Memory can grow quickly if queue is unbounded.
* Debugging becomes harder.

Recommendation:

* Build single-threaded correctness first.
* Add parallel scanning only after the event model, node store, and UI are stable.

## 19. Security and Safety Requirements

Fathom handles sensitive local file paths.

Requirements:

* No remote upload.
* No cloud dependency.
* No logging full paths outside local logs.
* Avoid verbose debug logs in production.
* No permanent deletion in MVP.
* Do not execute files.
* Do not inspect file contents.
* Do not require elevated privileges.
* Do not follow symlinks by default.
* Confirm destructive actions when added.

If move-to-trash is added:

* Show exact items.
* Show total size.
* Require confirmation.
* Use platform trash/recycle APIs where available.
* Never permanently delete.
* Provide clear failure messages.

## 20. Testing Strategy

### 20.1 Unit Tests

Core scanner tests:

* Empty directory.
* Single file.
* Nested directories.
* Multiple files.
* Permission-denied simulation where possible.
* Symlink not followed.
* Symlink followed when explicitly enabled.
* Broken symlink.
* File deleted during scan.
* Directory deleted during scan.
* Large tree aggregation.
* Hidden files included/excluded.
* Max depth handling.
* Cancellation.

### 20.2 Integration Tests

Use generated test fixtures.

Fixture examples:

```text
fixtures/
  simple/
  nested/
  many-small-files/
  large-files/
  symlinks/
  permission-denied/
  disappearing-files/
```

### 20.3 Snapshot Tests

For scanner output:

* Ensure stable tree structure.
* Ensure sizes aggregate correctly.
* Ensure errors are represented correctly.

### 20.4 Frontend Tests

Test:

* Scan progress updates.
* View switching.
* Node selection.
* Breadcrumb navigation.
* Error panel.
* List sorting.
* Store updates from scan batches.

### 20.5 Performance Tests

Benchmark:

* Files per second.
* Directories per second.
* Memory usage per million nodes.
* Event throughput.
* Frontend rendering with 10k, 100k, and 1M nodes.
* Cancellation latency.

## 21. Performance Architecture

### 21.1 Scanner Performance

Guidelines:

* Avoid canonicalising every path unless required.
* Avoid reading file contents.
* Avoid unnecessary allocations.
* Batch events.
* Use metadata calls carefully.
* Limit open directory handles.
* Avoid following symlinks by default.

### 21.2 Frontend Performance

Guidelines:

* Do not send full tree repeatedly.
* Use incremental updates.
* Use requestAnimationFrame for visual updates.
* Use virtual lists.
* Render grouped visual nodes.
* Avoid DOM nodes for every filesystem node.
* Use Canvas for dense visuals.

### 21.3 Memory Budget

Initial target:

```text
Small scan:
  < 100k nodes
  memory usage should be unremarkable

Large scan:
  1M nodes
  app should remain stable

Very large scan:
  5M nodes
  app may degrade but should avoid crashing where practical
```

Memory optimisations for later:

* Intern path segments.
* Store names separately from full paths.
* Lazy path reconstruction.
* Compact node structs.
* Store child ranges instead of vectors where possible.
* Persist large scan data to SQLite.

## 22. Data Persistence

### 22.1 MVP Settings

Store locally:

```json
{
  "theme": "system",
  "defaultView": "sunburst",
  "followSymlinks": false,
  "includeHidden": true,
  "stayOnSameFilesystem": false
}
```

### 22.2 Future Scan History

SQLite tables:

```sql
scan
  id
  root_path
  started_at
  completed_at
  status
  apparent_bytes
  physical_bytes
  file_count
  directory_count
  error_count

node
  id
  scan_id
  parent_id
  name
  kind
  apparent_bytes
  physical_bytes
  file_count
  directory_count
  modified_at

scan_error
  id
  scan_id
  path
  kind
  message
```

Important:

* Scan history contains sensitive local paths.
* It must be stored locally.
* User must be able to delete scan history.

## 23. Packaging and Distribution

### 23.1 macOS

Targets:

* Apple Silicon
* Intel if practical
* Universal binary if practical

Packaging options:

* `.dmg`
* `.app`
* Homebrew cask later

Future requirements:

* Code signing.
* Notarisation.

### 23.2 Windows

Targets:

* Windows installer.
* Portable build optional.

Packaging options:

* `.msi`
* `.exe` installer

Future requirements:

* Code signing.

### 23.3 Linux

Targets:

* AppImage initially.
* `.deb` and `.rpm` later.
* Flatpak later if desired.

## 24. Observability and Logging

MVP:

* Local logs only.
* Debug logging disabled by default.
* Error logs should avoid excessive full-path exposure unless user enables diagnostic mode.

Useful local diagnostics:

* Scan duration.
* Number of files scanned.
* Number of directories scanned.
* Number of errors.
* Cancellation reason.
* Platform and app version.

Diagnostic export should be user-initiated.

## 25. Configuration

Configuration file should include:

* Theme.
* Default view.
* Scan options.
* Recent scan roots if history enabled.
* Window size.
* Last selected view.

Configuration should not include:

* File contents.
* Remote identifiers.
* User account data.

## 26. API Boundary Between Frontend and Backend

The frontend should not directly access the filesystem. All filesystem operations should go through Tauri commands.

Reasons:

* Keeps platform behaviour centralised.
* Makes security review easier.
* Keeps UI deterministic.
* Allows scanner core to be tested separately.

Boundary rules:

```text
Frontend may:
  request scan
  cancel scan
  display scan events
  request reveal/open path
  read settings
  update settings

Frontend may not:
  traverse filesystem directly
  delete files directly
  infer platform-specific filesystem behaviour
```

## 27. Major Risks

### 27.1 UI Overload

Risk:

* Sending too many events or rendering too many nodes can freeze the UI.

Mitigation:

* Batch events.
* Group tiny visual nodes.
* Virtualise lists.
* Use Canvas.
* Use derived visual models.

### 27.2 Incorrect Size Expectations

Risk:

* Users may assume apparent size equals disk usage.

Mitigation:

* Label size mode clearly.
* Add physical size later.
* Explain limitations.

### 27.3 Platform Edge Cases

Risk:

* Windows junctions, macOS protected folders, Linux mounts, symlinks, and network drives can cause confusing results.

Mitigation:

* Conservative defaults.
* Clear skipped/error reporting.
* Platform abstraction layer.
* Avoid following links by default.

### 27.4 Dangerous Cleanup

Risk:

* Users may delete important files if deletion is too easy.

Mitigation:

* No delete in MVP.
* Trash only later.
* Strong confirmation.
* Native reveal/open first.
* “Understand before deleting” product stance.

### 27.5 Large Memory Usage

Risk:

* Large scans may consume too much memory.

Mitigation:

* Compact node model.
* Avoid full path duplication.
* Use IDs.
* Benchmark.
* Consider persistence-backed node store later.

## 28. Architecture Decision Records

Create ADRs for important decisions.

Initial ADRs:

```text
0001 Use Rust for scanner core
0002 Use Tauri for desktop shell
0003 Use Svelte and TypeScript for frontend
0004 Use apparent size for MVP
0005 Do not follow symlinks by default
0006 Do not include destructive delete in MVP
0007 Keep scan data local-only
0008 Use event batching between scanner and UI
```

## 29. MVP Engineering Milestones

### Milestone A: Scanner Core ✅

Deliverables:

* Rust library.
* Recursive scan.
* Apparent size aggregation.
* Error collection.
* Cancellation.
* Unit tests.
* CLI prototype.

### Milestone B: Tauri Shell ✅

Deliverables:

* Desktop app launches.
* Folder picker works.
* Start scan command.
* Cancel scan command.
* Event stream from backend to frontend.

### Milestone C: Basic Results UI ✅

Deliverables:

* Progress bar/status.
* Basic tree/list.
* Detail panel.
* Error panel.
* Reveal in file manager.

### Milestone D: Treemap View ✅

Deliverables:

* Treemap layout.
* Canvas rendering.
* Hover.
* Select.
* Drilldown.
* Breadcrumb.

### Milestone E: Sunburst View ✅

Deliverables:

* Sunburst layout.
* Rendering.
* Hover.
* Select.
* Drilldown.
* Centre/back navigation.

### Milestone F: Polish and Packaging 🟡

Deliverables:

* App icon.
* Dark theme.
* Settings.
* Cross-platform packaging.
* Basic documentation.
* Manual testing checklist.

## 30. Recommended First Implementation Sequence

> Status (2026-06-19): steps 1–13 ✅ complete; Windows/Linux packaging (14–15) 🟡 wired via `.github/workflows/release.yml` but not yet produced.

1. ✅ Create Rust workspace.
2. ✅ Build scanner core with tests.
3. ✅ Add CLI to validate scanner output.
4. ✅ Create Tauri app.
5. ✅ Wire start/cancel scan.
6. ✅ Stream progress to frontend.
7. ✅ Build list view first.
8. ✅ Build treemap second.
9. ✅ Build sunburst third.
10. ✅ Add native reveal/open.
11. ✅ Add permission error panel.
12. ✅ Add settings.
13. ✅ Package for macOS. — `.app` + `.dmg` built and verified locally.
14. 🟡 Package for Windows. — release CI workflow added; bundle not yet produced.
15. 🟡 Package for Linux. — release CI workflow added; bundle not yet produced.

This order reduces risk because the scanner can be validated before visual polish begins.

## 31. Definition of Done for Architecture MVP

> Status (2026-06-19): 9/10 met. Platform packaging (item 10) is partial — macOS bundle built; Windows/Linux wired via release CI but not yet produced.

The architecture MVP is complete when:

1. ✅ Scanner core works independently from UI.
2. ✅ Scanner has automated tests.
3. ✅ Desktop app can start and cancel scans.
4. ✅ Events stream from scanner to frontend.
5. ✅ UI remains responsive during scanning.
6. ✅ At least one visualisation consumes the shared scan model.
7. ✅ Permission errors are captured and displayed.
8. 🟡 Platform reveal/open actions work on all target platforms. — implemented for macOS/Windows/Linux; exercised on macOS only.
9. ✅ No destructive file operations are available.
10. 🟡 The app can be packaged for macOS, Windows, and Linux. — macOS bundle built + verified; Windows/Linux via `.github/workflows/release.yml`, not yet produced.
