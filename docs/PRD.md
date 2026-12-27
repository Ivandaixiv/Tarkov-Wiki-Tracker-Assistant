# Product requirements

## Goal
A lightweight Windows companion for tracking Escape from Tarkov missions and Hideout construction while the game is running. Remember each user's progress locally and support an easy move to another PC.

## First increment
Native Rust application. Separate PvE/PvP profiles on the current Windows account. Manual entries with mission/construction type, status, location, notes, and item requirements. Local validated JSON saves, single-instance protection, portable backups, and general guide text. Event-driven UI with no timers or background workers.

## Acceptance criteria
- Restart preserves profile selection, status, notes, and quantities.
- Changing one profile does not change the other.
- Invalid or unsupported backups are rejected before replacing data.
- Export/restore on another Windows account preserves all profiles.
- Closing after a failed save warns and blocks the close request until corrected.
- Packaged executable runs on a clean supported Windows PC without development tools.

These criteria require Windows runtime verification; they are not yet signed off.

## Future scope and open decisions
Choose an authoritative/licensed game-data source and patch/version policy before implementing a mission/Hideout catalog. User preference for online cached versus fully offline catalog remains pending. Later work: prerequisite graphs, aggregated shopping lists, profile creation/renaming, entry editing/deletion with undo, wipe archive/reset, guide links, installer and code signing.

## Performance targets to validate
No idle polling; no browser engine. Measure working set, startup time, idle CPU, and UI responsiveness alongside the game before claiming low resource use. Set numeric budgets after the first measured Windows build.

## Non-goals for this increment
Game memory access, automated gameplay, stash scanning, account authentication, cloud accounts, or cloud sync.

## Prepopulated checklist requirement
The manual-journal-only scope is superseded: missions, objectives, and Hideout construction levels are now bundled from an attributed wiki snapshot. See data/README.md for exact coverage and exclusions. Individual objectives must be checkable and persist per profile. Catalog installation must preserve existing progress and tolerate old backups.

## Embedded map acceptance
The application must open bundled reference maps inside the native UI without requiring a browser or network access. Loading is lazy, image dimensions and decoder allocations are bounded, and textures are released on close. Mission navigation must provide trader cards and mission cards, preserving an All missions list. Exact objective markers are not yet verified data and must not be invented.

## Reference charts and counted subtasks
Provide local ammunition statistics from EFT Ammo with a native armor-class comparison and damage/penetration chart. Provide a source-labeled headset comparison for approximate range and ambience rating. Keep different test datasets separate and do not invent missing measurements. The reference tab must work offline and avoid idle animation/network overhead.

Explicit numeric mission objectives use saved bounded counters with plus/minus buttons and a leading current/target label. Non-numeric tasks retain checkboxes. Found-in-raid requirements receive subtle emphasis. Completed legacy progress and profile separation must survive migration, import, and catalog refresh.

## Manual GitHub updater
The explicit Update button authorizes a latest-stable GitHub check, verified download, install, and restart. Persist progress before closing; if a save fails, keep the app open. Require a prepared installer handshake before restart, keep an executable backup, and roll back on replacement/startup failure. Never access game processes or modify profile data from the installer. Publish versioned packages using the package script and matching stable release tags. No polling or downloads occur during ordinary idle use.

## Update confirmation and local trader imagery
Supersedes the manual-check-only policy: run exactly one asynchronous metadata-only update check at launch, prompt if a newer stable release is installable, and require explicit confirmation before downloading/installing. Keep manual checks in Settings. Later must not start any download, installer, or restart. Failures must not block ordinary app use.

Embed and cache local trader portraits with small bounded dimensions. Complete and Active cards require green/red semantic treatment with text labels. Hideout checkbox icons and wrapping text must remain horizontally inside their bounded scroller at maximum supported text size.

## Map workspace and saved routes
Provide a persistent in-app bottom-right map control on all tabs. The map defaults near full-window size, supports resizing within the app, minimizes on outside click/app blur, and retains its chosen size only for the current session. Preserve transient drafts through minimizing, with no permanent map texture or duplicate decoder work while hidden.

Support named, editable route plans per map and profile, saved with portable JSON/backups. Coordinates must remain aligned through pan/zoom/resize, and invalid imported routes must be rejected before replacing data. Preserve old saves with defaults. Remove note/extra-requirement editors without deleting legacy project values. Prevent clipped checkbox icons and use available width for main content.

## Mission workspace and performance requirements
Mission definitions remain read-only. Trader selection opens a persistent left mission list and objective focus, with Active acting as pinning, completed missions separated, and a default state when neither is chosen. Tier ordering must create tier sections; alphabetical ordering must remove them. Retain the all-missions list and existing progress/backups.

Hide search until Ctrl+F, the top-right control, or unclaimed mission-browsing typing. Move Settings/save/backup controls out of normal navigation/footer and into Settings reached from a bottom-right toolbar. The bar must be hideable/restorable with persisted preference.

Avoid repeated immutable normalization/sorting, rendering off-screen controls, per-frame style replacement and per-input full-file writes. Coalesce edits and flush before close/restart. Failed saves must not become a busy I/O loop or permit progress loss. Do not add dependencies for this cleanup.

## Profile and contact navigation increment
Make tier groups collapsible without breaking pinned/completed grouping or virtualized navigation. Keep alphabetical mode independent from tier folding. Use neutral mission surfaces with restrained depth and retain readable status meaning.

PvP is the startup default, configurable in Settings; the navbar Profile menu switches the active session separately. Preserve independent PvE/PvP data. Home must return to the grouped contact menu with search cleared. Separate regular Traders from other NPC contacts rather than dropping their missions.
