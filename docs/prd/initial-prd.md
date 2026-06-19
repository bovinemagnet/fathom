# Fathom Product Requirements Document

## 1. Product Summary

**Product name:** Fathom
**Product type:** Cross-platform desktop disk usage visualisation app
**Platforms:** macOS, Windows, Linux
**Primary audience:** Developers, power users, creators, and everyday users who want a beautiful way to understand where their disk space has gone.

Fathom is a local-first desktop application that helps users visually explore disk usage through rich, interactive visualisations such as sunburst charts, treemaps, and ranked folder/file lists. It scans selected folders, drives, or volumes, builds an understandable model of storage consumption, and presents that model in a clear, attractive, drillable interface.

The app should feel less like a sysadmin utility and more like a polished visual explorer: calm, fast, trustworthy, and delightful.

## 2. Product Vision

People should be able to open Fathom, scan a drive or folder, and immediately understand:

* What is using the most space
* Where that space is located
* Which folders are unexpectedly large
* Which file types dominate their storage
* What may be safe to inspect or remove
* How to open or reveal files using the native operating system

Fathom should not initially try to be a “cleaner”. It should be a visual understanding tool first. Cleanup assistance may come later, but only with careful safety controls.

## 3. Tagline Options

Primary tagline:

> Fathom your storage.

Alternative taglines:

> See where your space goes.
> Understand your disk at a glance.
> Explore your storage visually.
> A clearer view beneath your files.

## 4. Problem Statement

Modern computers accumulate large amounts of hidden or semi-hidden storage usage from application caches, developer dependencies, package managers, media libraries, cloud sync folders, build outputs, virtual machines, containers, and system data.

Operating system storage views are often too broad, too vague, or too slow. Existing disk usage tools are useful, but many are either dated, platform-specific, highly utilitarian, or visually unappealing.

Users need a friendly, attractive, cross-platform tool that helps them understand storage visually and safely.

## 5. Goals

### 5.1 Product Goals

Fathom should:

1. Provide a beautiful visual map of disk usage.
2. Work on macOS, Windows, and Linux.
3. Let users scan a folder, drive, or volume.
4. Stream scan progress so users see results before the full scan completes.
5. Allow users to drill into large folders interactively.
6. Provide multiple complementary views of the same data.
7. Make it easy to reveal files or folders in the native file manager.
8. Clearly distinguish what the app knows, what it could not scan, and what is estimated.
9. Avoid dangerous deletion workflows in the first release.
10. Be useful for developers by identifying common large development folders and caches.

### 5.2 Experience Goals

Fathom should feel:

* Visual
* Fast
* Trustworthy
* Calm
* Modern
* Native enough
* Cross-platform consistent
* Useful even before every advanced feature exists

### 5.3 Technical Goals

The product should:

* Use a reusable scanner core.
* Keep filesystem scanning separate from UI rendering.
* Support cancellation.
* Handle permission errors gracefully.
* Avoid following symlink loops by default.
* Support future physical disk usage calculation.
* Support future scan history and comparisons.
* Support future duplicate detection.

## 6. Non-Goals

The first release should not attempt to:

1. Replace native file managers.
2. Replace full backup tools.
3. Provide automatic cleanup recommendations with one-click destructive actions.
4. Permanently delete files.
5. Optimise every filesystem-specific storage edge case.
6. Provide enterprise fleet management.
7. Sync user scan data to a cloud service.
8. Require user accounts.
9. Track user file names remotely.
10. Support mobile platforms.

## 7. Target Users

### 7.1 Developer / Power User

This user has build artifacts, dependency caches, Docker images, package manager caches, IDE indexes, test outputs, and multiple repositories.

They want to quickly answer:

* Why is my drive full?
* Which project has the huge `node_modules` folder?
* How much space are Gradle, Maven, Rust, npm, Docker, or Xcode using?
* What can I inspect before deleting manually?

### 7.2 General Desktop User

This user has photos, downloads, videos, documents, app data, and sync folders.

They want to answer:

* What is taking up my storage?
* Why is my Downloads folder so large?
* Which folder contains the most videos?
* Can I open this location safely in Finder, Explorer, or my Linux file manager?

### 7.3 Creator / Media User

This user works with large images, video projects, audio files, design exports, archives, and libraries.

They want:

* A quick visual breakdown of large media files.
* Easy sorting by file size and type.
* Fast navigation into large folders.
* A way to find old exports, renders, or project assets.

## 8. Core User Stories

### 8.1 Scan a Folder

As a user, I want to select a folder and scan it so that I can understand how space is used within that folder.

Acceptance criteria:

* User can choose a folder from the native OS picker.
* Fathom starts scanning immediately.
* User can see scan progress.
* User can cancel the scan.
* Partial results appear while scanning.
* Errors do not crash the scan.
* Final results are clearly marked as complete or partial.

### 8.2 Scan a Drive or Volume

As a user, I want to select a drive or volume so that I can understand storage usage at a high level.

Acceptance criteria:

* Available volumes are shown on the home screen or sidebar.
* User can start a scan from a listed volume.
* The app handles restricted system paths gracefully.
* The app displays permission-denied areas separately.

### 8.3 View Disk Usage Visually

As a user, I want a visual map of storage usage so that I can quickly identify the largest areas.

Acceptance criteria:

* User can see a primary visualisation after scanning begins.
* Larger folders appear visually larger.
* Hovering or selecting an area shows name, size, and path.
* Clicking a folder drills into that folder.
* Breadcrumb navigation allows returning to parent folders.

### 8.4 Switch Views

As a user, I want to switch between different visual layouts so that I can understand my storage from different perspectives.

Required views for v1:

* Sunburst view
* Treemap view
* List view

Acceptance criteria:

* All views represent the same scan model.
* Changing views does not require rescanning.
* Selected folder context is preserved where possible.
* The app remembers the last selected view.

### 8.5 Inspect Large Folders and Files

As a user, I want a ranked list of large folders and files so that I can quickly find the biggest space consumers.

Acceptance criteria:

* The right panel or list view shows largest children of the current folder.
* Items show size, name, type, and file/folder indicator.
* Items can be sorted by size, name, type, file count, and modified date where available.
* Clicking an item selects it in the visualisation.
* Double-clicking a folder drills into it.

### 8.6 Reveal in Native File Manager

As a user, I want to open or reveal an item in Finder, Explorer, or my Linux file manager so that I can inspect it outside Fathom.

Acceptance criteria:

* File/folder context menu includes “Reveal in Finder” on macOS.
* File/folder context menu includes “Show in Explorer” on Windows.
* File/folder context menu includes “Show in File Manager” on Linux.
* If the item no longer exists, the app shows a clear error.

### 8.7 Understand File Type Breakdown

As a user, I want to see what types of files dominate a folder so that I understand whether the space is code, media, archives, documents, caches, or other data.

Acceptance criteria:

* Selected folder shows file type summary.
* File types are grouped into understandable categories.
* File type summary includes total size and percentage.
* Unknown file types are grouped under “Other”.

### 8.8 Handle Permission Errors

As a user, I want the app to continue scanning even when some folders cannot be read.

Acceptance criteria:

* Permission errors are collected.
* Scan continues after permission errors.
* Result is marked as partial when necessary.
* User can view a list of skipped paths.
* App explains that elevated permissions or full disk access may be needed on some platforms.

### 8.9 Safe Delete Preparation

As a user, I may want to remove files eventually, but I need the app to protect me from accidental destructive actions.

v1 requirement:

* No permanent delete.
* No automatic cleanup.
* No silent deletion.

Optional v1.1 or v2 requirement:

* Move to Trash / Recycle Bin only.
* Confirmation dialog.
* Clear item path, size, and number of selected items.
* Undo if supported by platform or trash library.
* Never delete protected system paths without explicit safeguards.

## 9. MVP Scope

> Status (2026-06-19): ✅ complete · 🟡 partial · ⬜ not started. All 18 items implemented; verified via `cargo test` (18), `vitest` (20), type-check, and a live run on macOS.

The first useful version should include:

1. ✅ Cross-platform desktop shell.
2. ✅ Folder picker.
3. ✅ Volume list.
4. ✅ Recursive scan.
5. ✅ Progressive scan updates.
6. ✅ Cancel scan.
7. ✅ Sunburst visualisation.
8. ✅ Treemap visualisation.
9. ✅ List view.
10. ✅ Breadcrumb navigation.
11. ✅ Right-side detail panel.
12. ✅ Largest children list.
13. ✅ File type breakdown.
14. ✅ Permission error reporting.
15. ✅ Open/reveal in native file manager.
16. ✅ Basic app settings.
17. ✅ Dark mode first, light mode later or automatic theme support.
18. ✅ Local-only operation.

## 10. Post-MVP Scope

> Status (2026-06-19): several v1.1 items delivered alongside Milestone 6 — ✅ done · 🟡 partial · ⬜ not started.

Potential v1.1 features:

1. ✅ Scan history. — local JSON snapshots (see [ADR 0004](../decisions/0004-json-scan-history.md)).
2. ✅ Rescan previous location. — "Rescan" reuses the current scan request.
3. ✅ Save scan snapshots locally.
4. ⬜ Compare two scans.
5. ✅ Search within scan results. — tree-wide, size-ranked.
6. 🟡 Extension/type filtering. — file-type breakdown + list filter exist; no dedicated extension filter yet.
7. ⬜ Minimum size threshold.
8. ✅ Developer cache detection. — recognised-cache badges.
9. ⬜ Move to Trash / Recycle Bin.
10. ✅ Export scan to JSON or CSV.
11. ⬜ Keyboard shortcuts.
12. ⬜ Better platform-specific size calculations.

Potential v2 features:

1. Duplicate file detection.
2. Physical disk usage estimation.
3. APFS clone/snapshot awareness.
4. Windows NTFS-specific optimisations.
5. Linux filesystem-specific support.
6. Docker usage explorer.
7. Project cache recommendations.
8. Timeline of storage growth.
9. Rules engine for safe candidates.
10. Plugin system for specialised storage analyzers.

## 11. UX Principles

### 11.1 Visual First, List Second

The main experience should start visually. Lists are essential, but they should support the visual exploration rather than replace it.

### 11.2 Local and Trustworthy

Fathom should not upload scan data. File names, paths, and sizes can be sensitive. The product should make local-only operation clear.

### 11.3 Explain Uncertainty

When Fathom shows apparent size rather than actual physical disk usage, it should say so.

Example:

> Showing apparent file size. Physical disk usage may differ because of compression, sparse files, hard links, clones, or filesystem snapshots.

### 11.4 Progressive Feedback

Large scans can take time. The user should see meaningful progress immediately.

The UI should show:

* Current path being scanned
* Files scanned
* Folders scanned
* Total apparent size discovered so far
* Permission errors encountered
* Cancel button

### 11.5 Safety Over Convenience

Fathom should make it easy to understand and inspect storage. It should not make it too easy to delete important files.

### 11.6 Native Escape Hatches

Users should always be able to jump out to Finder, Explorer, or their Linux file manager.

## 12. Main Screens

### 12.1 Home Screen

Purpose:

* Show available locations.
* Start a scan.
* Open previous scan if history exists.
* Explain local-first behaviour.

Elements:

* App title and logo.
* “Choose folder” button.
* List of available drives/volumes.
* Recent scans if enabled.
* Settings button.

### 12.2 Scan View

Purpose:

* Present the visual model of disk usage.

Elements:

* Top breadcrumb.
* View switcher: Sunburst, Treemap, List.
* Size mode switcher: Apparent size, Disk usage.
* Scan progress area.
* Central visualisation.
* Left location sidebar.
* Right detail panel.
* Bottom status bar.

### 12.3 Detail Panel

Purpose:

* Explain the selected item.

Elements:

* Icon.
* Name.
* Path.
* Apparent size.
* Physical size if available.
* File count.
* Folder count.
* Percentage of parent.
* Percentage of scan root.
* File type breakdown.
* Largest children.
* Actions.

Actions:

* Open
* Reveal in native file manager
* Copy path
* Rescan this folder
* Move to Trash, post-MVP only

### 12.4 Error / Partial Results Panel

Purpose:

* Explain skipped folders and scan limitations.

Elements:

* Count of skipped folders.
* List of paths with reasons.
* Platform-specific help text.
* Option to copy report.
* Option to rescan.

## 13. Visualisation Requirements

### 13.1 Sunburst View

The sunburst view shows hierarchy as concentric rings.

Requirements:

* Root folder appears at the centre.
* Child folders appear as arcs.
* Arc angle represents size.
* Ring depth represents folder depth.
* Hover shows name, path, and size.
* Click drills into folder.
* Selected item is highlighted.
* Very small segments may be grouped as “Other” or shown only on zoom.

### 13.2 Treemap View

The treemap view shows nested rectangles.

Requirements:

* Rectangle area represents size.
* Larger items are easier to click.
* Labels appear when there is enough space.
* Hover shows details.
* Click selects.
* Double-click drills down.
* Breadcrumb supports going back up.

### 13.3 List View

The list view shows tabular data.

Columns:

* Name
* Type
* Size
* Percentage
* Files
* Folders
* Modified date if available
* Path if in expanded mode

Requirements:

* Sortable columns.
* Search/filter.
* Context menu.
* Reveal in native file manager.

## 14. Data Display Requirements

### 14.1 Size Formatting

Sizes should use human-readable units.

Default formatting:

* B
* KB
* MB
* GB
* TB

Use one decimal place where helpful.

Examples:

* 932 MB
* 12.4 GB
* 1.2 TB

### 14.2 Apparent Size vs Disk Usage

MVP should support apparent size.

Post-MVP should support disk usage where available.

Definitions:

* Apparent size: file length reported by the filesystem.
* Disk usage: estimated allocated storage consumed on disk.

The UI must not imply physical disk usage if only apparent size is known.

### 14.3 Percentages

The app should show:

* Percentage of parent folder.
* Percentage of scan root.
* Optional percentage of volume capacity when scanning an entire volume.

## 15. Developer Cache Intelligence

Fathom should eventually identify common developer storage patterns.

Initial candidates:

* `node_modules`
* `.gradle`
* `.m2`
* `target`
* `build`
* `dist`
* `.next`
* `.turbo`
* `.pnpm-store`
* `venv`
* `.venv`
* `__pycache__`
* `target` for Rust
* Go module cache
* Docker data
* Xcode DerivedData
* Android emulator images
* IDE cache folders

MVP may only show these as normal folders.

Post-MVP should label recognised developer cache folders with explanatory badges.

Example:

> This looks like a dependency cache. Review before deleting.

## 16. Privacy Requirements

Fathom should be local-first.

Requirements:

* No account required.
* No cloud sync in MVP.
* No scan data leaves the machine.
* No telemetry in MVP unless explicitly added later with opt-in.
* If telemetry is ever added, it must not include file names, folder names, paths, or content.

## 17. Accessibility Requirements

Fathom should support:

* Keyboard navigation.
* Screen-reader labels for major controls.
* High contrast mode compatibility.
* Non-colour-only indicators.
* Tooltips with textual details.
* Resizable text where practical.
* Reduced motion setting for animations.

Visualisations must have list equivalents so the app is usable without relying only on graphics.

## 18. Performance Requirements

MVP performance targets:

* Start rendering partial results within 1 second of scan start for ordinary folders.
* UI remains responsive during scanning.
* Scan can be cancelled within 1 second of cancellation request.
* App can handle at least 1 million filesystem entries without crashing.
* App should not hold unnecessary duplicate path strings in memory.
* Large visualisations should group or virtualise tiny items to remain interactive.

Performance stretch targets:

* Scan 1 million entries in under 60 seconds on a typical SSD, excluding protected/system areas.
* Support 5 million entries with degraded but stable behaviour.
* Render treemap interactions at interactive frame rates for visible nodes.

## 19. Reliability Requirements

Fathom should:

* Never crash because of permission errors.
* Never crash because files disappear during scanning.
* Never follow symlink loops by default.
* Never require admin privileges for ordinary scans.
* Mark partial scans clearly.
* Recover gracefully if the scan root disappears.
* Handle unusual filenames.
* Handle long paths on Windows where possible.

## 20. Platform Requirements

### 20.1 macOS

Requirements:

* Native folder picker.
* Reveal in Finder.
* Handle Full Disk Access limitations.
* Avoid assuming `/System` or protected folders are readable.
* Support Apple Silicon and Intel builds if practical.
* Respect macOS dark/light appearance.

### 20.2 Windows

Requirements:

* Native folder picker.
* Show in Explorer.
* Handle drive letters and UNC paths where possible.
* Handle access denied paths.
* Avoid following junctions/reparse points by default unless explicitly supported.
* Support Recycle Bin for future delete workflow.

### 20.3 Linux

Requirements:

* Native or acceptable cross-platform folder picker.
* Show in default file manager where possible.
* Handle mount points.
* Handle permission denied paths.
* Avoid crossing filesystem boundaries if user enables “stay on same filesystem”.
* Respect XDG conventions where practical.

## 21. Settings

MVP settings:

* Theme: system, dark, light.
* Default view: sunburst, treemap, list.
* Follow symlinks: off by default.
* Include hidden files: on by default, with explanation.
* Stay on same filesystem: off by default, optional.
* Size mode: apparent size initially.
* Animation: full, reduced.

Post-MVP settings:

* Save scan history.
* Default scan locations.
* Developer cache detection.
* Trash confirmation strictness.
* Export format preferences.

## 22. Information Architecture

Primary hierarchy:

```text
Application
  Home
  Scan
    Visualisation
    Details
    Errors
    Settings
  Scan History
  Preferences
```

Scan data hierarchy:

```text
Scan
  Root node
    Directory nodes
      File nodes
      Symlink nodes
      Error placeholders
```

## 23. Key Metrics

Since this is likely a fun/indie app, metrics may initially be personal rather than telemetry-driven.

Useful success signals:

* Time to first visible result.
* Time to complete scan.
* Maximum entries scanned without instability.
* User can identify largest folder within 10 seconds after scan.
* User can reveal a large folder in native file manager within 2 clicks.
* User can understand whether a scan is complete or partial.
* User does not accidentally delete files.

If telemetry is later introduced, it should be opt-in and privacy-preserving.

## 24. MVP Release Criteria

> Status (2026-06-19): 12/13 met. Packaging (item 13) is partial — macOS bundle built + verified; Windows/Linux pending via the new release CI workflow.

Fathom v0.1 is releasable when:

1. 🟡 App launches on macOS, Windows, and Linux. — verified on macOS; cross-platform code present, Windows/Linux launch unverified.
2. ✅ User can select a folder.
3. ✅ User can scan that folder.
4. ✅ Scan emits progressive updates.
5. ✅ User can cancel a scan.
6. ✅ User can view results in at least one polished visualisation.
7. ✅ User can drill down into folders.
8. ✅ User can inspect largest children.
9. ✅ User can reveal files/folders in native file manager.
10. ✅ Permission errors are captured and displayed.
11. ✅ App remains responsive during large scans.
12. ✅ No destructive delete behaviour exists.
13. 🟡 Basic packaging works for all supported platforms. — macOS `.app`/`.dmg` built + verified locally; cross-platform GitHub Actions release workflow added (`.github/workflows/release.yml`); Windows/Linux bundles not yet produced.

## 25. Suggested Roadmap

### Milestone 0: Prototype ✅

* Rust scanner prototype.
* CLI output.
* Basic folder scan.
* Apparent size calculation.
* Basic JSON output.

### Milestone 1: Desktop Shell ✅

* Tauri app shell.
* Folder picker.
* Start/cancel scan.
* Backend-to-frontend event stream.
* Basic list view.

### Milestone 2: Visual MVP ✅

* Treemap visualisation.
* Breadcrumb navigation.
* Detail panel.
* Largest children list.
* Permission error list.

### Milestone 3: Fathom Identity ✅

* App icon.
* Dark theme.
* Motion design.
* Home screen.
* Empty states.
* Scan completed state.

### Milestone 4: Sunburst View ✅

* Sunburst layout.
* Hover/select/drilldown.
* Segment grouping.
* Smooth transitions.

### Milestone 5: Cross-Platform Polish 🟡

* Native reveal/open actions.
* Platform-specific path handling.
* Packaging.
* Installer/distribution experiments.

### Milestone 6: Power Features ✅

* Search.
* File type breakdown.
* Scan history.
* Developer cache recognition.
* Export.

## 26. Open Questions

1. Should Fathom use “Fathom” alone or “Fathom Disk” for searchability?
2. Should the first visualisation be treemap or sunburst?
3. Should scan history be part of MVP?
4. Should move-to-trash be part of v1 or delayed?
5. Should Fathom show files by default or mostly aggregate folders?
6. Should file contents ever be inspected? Initial answer should be no.
7. Should physical disk usage be attempted in v1?
8. How much should the app optimise for developer cache discovery versus general user friendliness?
9. Should Linux packaging target AppImage, Flatpak, deb/rpm, or all of them eventually?
10. Should the app have a command-line companion?

## 27. Product Positioning

Fathom is not a cleaner. Fathom is not a backup tool. Fathom is not a file manager.

Fathom is a visual storage explorer.

It helps users understand their disk before they decide what to do.
