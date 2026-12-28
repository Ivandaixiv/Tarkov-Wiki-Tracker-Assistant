# Latest continuation: v0.1.13

## Live map checklist and saved craft layout (v0.1.13)

Quest maps have an expandable left objective tab with a drawn horizontal chevron, sharing the exact mission checkbox/item-count renderer and the normal save queue. The panel edits the original profile entry by ID, not a copied checklist; context is bound to profile name so identical IDs in another mode cannot receive edits. The general map library has no quest tab. Sidebar visibility is session-only; progress remains persistent, and recovery/read-only states disable editing.

The tools bar slides vertically over 220 ms through egui animation, with unconstrained offscreen positioning rather than clipping/resizing. An up-chevron restore control remains available when hidden; outgoing controls are noninteractive. Repaints stop once the transition settles; there is no animation timer/polling at idle. Toolbar hidden preference stays persisted as before.

Crafts displays only one best recipe per station: per hour by default, with a toggle next to Update best crafts for per batch. Ranking, collapsed station names and station order are validated additive global Settings fields (craft_per_batch, craft_collapsed, craft_order), included in profile saves and backups. Older saves default to per-hour/all-expanded/alphabetical. Reorder using Drag to reorder or Up/Down buttons, within Standard/Event sections. Saved unavailable station names retain their ordering for later snapshots. These are presentation preferences only: no extra network requests, price calculations or refresh schedules were introduced.

Verification covers live map counter edits and cross-profile isolation, intermediate toolbar slide positions, craft ranking/card collapse UI, settings defaults/round-trip validation and station reordering. Native Windows visual/drag testing and manual backup/restore remain manual checks.

This supersedes prior craft ranking/card layout and map objective/sidebar notes below.

---

# Latest continuation: v0.1.12

## Quest maps and trader navigation (v0.1.12)

Quest Map, Status and Wiki guide are on one coordinated action row (wrapping only when necessary). Wiki guide is a theme-styled button opening the original source URL. Contact mission views include a horizontally scrollable portrait strip for quick switching without returning Home; all contacts remain selectable independently of mission search. Switching updates the mission focus and transient tier scope, retaining progress and cached small portraits. All-missions remains paginated without the strip.

Quest-opened maps use the right mission-detail pane position/size, overriding a previous full-window map placement. Inline all-missions quests use a bounded detail-width fallback. The map is resizable after the initial placement and remembers that size within the session; the general map library retains its near-window default on a new session. The map toolbar is one horizontally scrollable row: map selection, Fit, Pan, Edit route, Routes and View. Routes contains saved-route/draft operations; View contains zoom/sensitivity, objectives, interaction help and creator attribution. Record actual popup layer IDs as map-owned, not only derived ComboBox IDs, so menu interactions do not dismiss the map. Inside-app outside clicks still minimize; external app focus loss still leaves it open. Offline asset limits, lazy decoding and saved-route validation are unchanged.

This supersedes older quest-map sizing and map-toolbar descriptions below.

---

# Latest continuation: v0.1.11

## Mission details and source refresh (v0.1.11)

Missions navigation is a neutral clickable button: return to Traders from another mission view/page, with no action when already on Traders. Mission details use a single Status dropdown: Available is the default, Active keeps priority grouping, Complete keeps completed grouping. Selecting Active/Complete again clears it back to Available; explicitly choosing Available also clears status. Closing without choosing does not modify it. Objectives have a completion summary and spacing/separators; source links remain compact.

On source refresh, read-only catalog mission objectives reconcile by exact text. Exact matches keep progress; changed/new objectives start incomplete; removed objective definitions and their counters move into an archived_objectives field (additive schema-1 field, validated and included in backups). Existing IDs, mission status, custom entries, construction edits, notes and both profiles remain intact. Previous progress is available under a collapsed mission details section; review updated objectives even if a mission was marked complete. Never infer equivalence from similar wording. Older app versions will not retain the new archive field when they save, so prefer the new version and keep backups.

Source check at 2026-12-28T00:42:55.691Z: wiki revisions Quests 373385 / Hideout 373381, 536 missions, 69 construction levels, unlock metadata rechecked. Verified objective change: Gunsmith Master - Part 1 now specifies a black HK 416A5. EFT Ammo: 190 ammo rows re-fetched, numeric values unchanged; 13 headset comparisons rechecked against the unchanged graphic SHA-256 (original transcription date retained). Eleven map assets and eleven trader portraits re-downloaded/reconverted from the same reviewed source file selections; PNG hashes unchanged, attribution retained. Craft refresh helper smoke-tested against both modes in scratch output only; runtime will refresh on next launch. See [refresh report](../data/refresh-report.json) for provenance and limitations. Community sources may lag patches; this is not certification that every recent game change is documented.

This supersedes older status/definition migration notes below.

---

# Latest continuation: v0.1.10

## Craft guide and mission controls (v0.1.10)

Crafts separates Standard stations from Event stations (Christmas/holiday/event names), with full-width station panels, labeled per-hour and per-batch rankings, prominent margins and collapsed price/unlock details. Snapshot age is human-readable; pricing assumptions/source remain available in a collapsed panel. Classification is local display logic, not a claim that an event is currently active; sections only show priced recipes supplied by the snapshot. Refresh and estimate semantics are unchanged.

Profile and Search are removed from global navigation. The Traders/Home mission controls offer a PvP/PvE mode menu beside Traders and All missions; this menu is absent in all-missions and individual-contact views. Search is available across mission views beside those same controls. Existing hidden search, Ctrl+F, unfocused typing-to-search and tab reset behavior are preserved. Startup uses the saved startup preference (PvP default); switching mode does not change that preference or either profile progress. Tier rows retain virtualization and transient collapse state, with full-width framed olive/brass headers, drawn chevrons, pointer cursor and expand/collapse tooltips.

This supersedes prior craft layout and profile/search placement notes below.

---

# Latest continuation: v0.1.9

## Simplified navigation (v0.1.9)

The bottom-right toolbar is one text-only row: Home, Profile, Missions, Guide, Search, Map, Settings, followed by a drawn downward hide arrow. Guide is a dropdown containing Hideout, Ammo & headsets and Crafts; there is no standalone Field Guide page/message. A drawn upward arrow restores the hidden toolbar. Arrows use painter geometry instead of font glyphs, with no square button frame. At narrow widths or large text the row scrolls horizontally instead of wrapping; the hide arrow remains outside that scroll area. Existing profile separation, saved toolbar visibility and map-focus behavior are unchanged.

This supersedes older navigation descriptions below.

---

# Latest continuation: v0.1.8

This section supersedes older navigation and networking statements below.
## Craft intelligence and navigation (v0.1.8)

All navigation (Profile, Missions, Hideout, Ammo & headsets, Guide, Crafts, Search, Home, Map and Settings) now lives in the hideable bottom-right tools bar. The unframed downward triangle hides it; Show tools restores it. Toolbar visibility is still saved. The top header only holds branding and the on-demand search field. Both light and dark palettes use olive, charcoal and brass highlights; mission surfaces remain neutral and status red/green semantics are preserved.

Crafts automatically performs one asynchronous refresh batch per launch, fetching recipes, items/prices and stations for both regular (PvP) and PvE from https://json.tarkov.dev. Manual Update best crafts is disabled while a request is pending. No periodic polling, redraw retry or profile-switch refetch. Each station displays its highest estimated margin per hour and per batch, station level, output quantity and task-unlock ID if supplied. This ranks all available catalog levels, not only player-unlocked recipes.

Estimates use latest low flea prices: output quantity times price minus consumed input quantities times prices; hourly margin divides by base duration. Reusable tools are not consumed. Flea listing fees, fuel, skill bonuses, trader discounts, edition/quest availability and initial tool purchases are excluded. Missing-price, zero-duration and special quest-item recipes are omitted; negative best results are labeled. These are gross-margin estimates, not guaranteed net profit.

The reduced validated craft-prices.json cache is beside profiles.json, separate from player progress and exported backups. Failed refreshes retain the old snapshot, with a visible error and snapshot timestamp. Each helper request has a 25-second timeout (up to six sequential requests per batch). scripts/fetch-crafts.ps1 is embedded at compile time; Windows PowerShell runs hidden on one temporary worker. No new dependencies. GraphQL is retired; use the JSON API.

Verification: Rust calculation/error-retention tests and scripts/test-crafts.ps1 fixture coverage verify quantities, reusable tools and missing prices. Live helper smoke test returned 146 recipes per mode at implementation time; this count will change. Native visual inspection, resource benchmarking and in-game price verification remain manual.

---

﻿# Tarkov Field Log — development handoff

Current source checkpoint: **v0.1.7**, 2026-12-27. This is a repository handoff, not proof that a release was published. Start by checking Git status and the actual source/version. Later user instructions override this document. Older progress entries describe superseded designs.

## Paste this into the next chat

> Continue development of Tarkov Field Log in E:\Programming\Codex Projects\Tarkov Tracker. Read AGENTS.md and docs/DEVELOPMENT_HANDOFF.md first, then inspect Git status and the relevant source. Preserve the existing native Rust/egui workflow, independent PvE/PvP progress, validated JSON backups, and bounded map resources. Current map behavior: Alt-Tab or clicking another application MUST keep the map open; only clicks elsewhere INSIDE the focused app dismiss it. Implement the next requested change, run the documented checks and Windows packaging workflow, and report actual results/limitations. Include copyable Git commands after each feature. Do not commit, push, tag, publish, install dependencies, or rewrite history without authorization. No next feature has been pre-authorized by this handoff; ask for the next task if none is supplied.

## Product and development priorities

- An unofficial Escape from Tarkov companion used alongside the game on Windows. Low resource use, direct interaction, fast local loading, maintainability, and few dependencies matter.
- Missions and Hideout upgrades are prepopulated checklists. Mission definitions are read-only; player completion, counters, pins, saved preferences, and route plans are editable.
- Native Rust UI, portable Windows ZIP distribution, per-user local memory, and JSON transfer between PCs. No account login, game-process integration, cloud sync, telemetry, or game overlay.
- The tools bar is inside the application, not an always-on-top desktop/game bubble. Do not introduce overlays or global hooks without a new scoped request.
- Prefer acting on clear requests over repeated confirmation. Product confirmation is still required before update downloads/installations and backup replacement.
- Every completed feature report must include Git commands. Supplying those commands does not authorize executing them.

## Repository and environment

- Workspace: E:\Programming\Codex Projects\Tarkov Tracker.
- Configured repository/update source: https://github.com/Ivandaixiv/Tarkov-Wiki-Tracker-Assistant . Check live Git state before using it; do not assume changes in this chat were committed/pushed or assets uploaded.
- Shell: Windows PowerShell. Commands below work from the repository root. Avoid Bash-only syntax and `&&` in Windows PowerShell 5.1 examples.
- Rust stable MSVC with rustfmt/clippy is configured by [rust-toolchain.toml](../rust-toolchain.toml). Windows C++ build tools and a Windows SDK are build prerequisites. Rust/Cargo are available in the current development setup; they were missing only during initial bootstrap.
- [Cargo.toml](../Cargo.toml) declares Rust 1.81; the installed stable toolchain is the tested workflow. Do not promise builds on an old compiler merely from that declaration without testing dependencies.
- Direct dependencies are pinned: eframe/egui 0.29.1 (glow/default_fonts; no browser runtime), image 0.25.10 with PNG only, serde 1.0.215, serde_json 1.0.133, directories 5.0.1, fs2 0.4.3. [Cargo.lock](../Cargo.lock) is committed/used for locked builds. No new dependency was needed for the latest UI/map fixes.
- Node and Python/Pillow are development-only tools for dataset/asset preparation. Installed users need neither of them nor Rust.

## Current UI contract

### Navigation and profiles

- Navbar: Profile dropdown, Missions, Hideout, Ammo & headsets, Guide, Search. Maps and Settings do not belong in the navbar.
- Profile dropdown changes the current session. **PvP is the default startup profile**; Settings allows a separate Startup profile preference. Runtime switches do not change that startup choice. Apply it at launch, falling back to PvP or the first available profile if unavailable.
- PvE and PvP remain independent. Profiles remain ordered as PvE then PvP internally; do not reorder their data to implement a startup default.
- Bottom-right tools: Home, Map, Settings, with a centered Hide bar action. Hidden mode retains Show tools. Visibility is saved. Home minimizes the map, clears search, resets to the contact menu, and scrolls to its top without discarding caches/progress.
- Contact menu has Traders and Others. Regular traders: Prapor, Therapist, Fence, Skier, Peacekeeper, Mechanic, Ragman, Jaeger, Ref. Others includes Lightkeeper, BTR Driver, and custom/unknown contacts. No contact missions should disappear when grouping.

### Missions

- Trader selection opens a virtualized left mission list with the selected mission's objectives on the right. No per-mission grid/cards and no mission New entry/editor form.
- Active means pinned: active missions appear first. Complete moves missions to a separate completed section. Both are exclusive toggles; toggling the selected one off returns to an unmarked default. Do not reintroduce a Planned UI action.
- Default sorting is wiki tier/loyalty-level then its quests-completed unlock requirement. Missing tiers are explicitly unspecified, not guessed. Alphabetical remains a saved option and removes tier sections while preserving pin/completed grouping.
- Tier headers collapse independently within pinned/open/completed groups for the current contact/profile. Folding must not dismiss focused objectives. This fold state is transient, not a saved project preference.
- All missions remains an alphabetical inline checklist with pagination (50 per section page). Trader navigation keeps all names in a scroller while virtualizing rendered rows.
- Counted objectives show current/target followed by minus/plus controls. Explicit quantities are parsed conservatively; do not mistake calibers, weapon model names, room numbers, or level milestones for quantities. Counts and completion stay consistent and bounded.
- Found-in-raid requirements have a muted label. Item collection and handover steps are separate; objective counters do not automatically complete the overall mission.
- Personal-note and extra-requirement editors were removed. Legacy `notes`/`requirements` values are retained in the model/backups. Location is read-only.

### Construction and style

- Fixed 340-point station cards, exact reserved geometry, bounded internal detail scrollers. Finished stations move to Completed / Max level. Preserve recipes/history and reopening controls.
- Checkbox rows are measured as one full-width hit target, with padded icon and wrapped text. Partial icons are not painted at scroll boundaries. Native text/checkbox combinations previously caused repeated clipping bugs: keep the regression tests.
- Mission rows/focus surfaces are neutral gray, not a blue section wash. Status text/borders retain green Complete and red Active meaning. Planned/unmarked is neutral. Use restrained borders, rounded corners, small static shadows, and visible hover/selection contrast; avoid distracting motion.
- Use available width. Do not restore narrow fixed-width objective panels or permanent save/backup footers.

### Search

- Hidden by default. Open with Ctrl+F or navbar Search on normal tabs. Unclaimed typing auto-opens it **only in mission browsing**, protecting active text editors and open menus.
- Close search or changing navbar tabs clears/hides it. Internal mission/caliber navigation keeps the current query. Home clears it explicitly.
- Global type-to-search pauses while the map owns interaction. Do not steal route-name, backup-path, or other editor input; preserve the first typed character exactly once.

## Critical map behavior — latest correction

**Alt-Tab, clicking another application, or app blur must NOT close/minimize the map.** This corrects the older behavior recorded in previous progress/architecture sections.

- Only a real outside click **inside the focused application** dismisses the map. Check both geometry-based dismissal and the foreign in-app layer path; both must be focus-gated.
- Map controls, owned dropdown popups, and its quick-access icon are exceptions. Explicit close, toggle, Home, and Settings actions may minimize it.
- Opens nearly as large as the current app viewport, resizable within it. Last rectangle is retained in memory for this session only. Next app session resets default map sizing.
- Selected map, pan/zoom, drafts survive map minimization. Keeping it open across app blur also keeps its active texture; do not silently release/close it merely because the game becomes foreground.
- One active map texture and at most one decode worker. Decode locally/off the UI thread only when needed. On explicit dismissal release the texture; allow a running worker to finish/drop its result rather than spawning overlapping decodes on rapid restores.
- Wheel magnification is cursor anchored; drag empty space to pan. Saved wheel sensitivity is 0.2–3; zoom is bounded. Preserve image aspect ratio.
- Route editor: New route / Edit route; click to add numbered points, drag to move, right-click to remove, Undo, Clear draft, load/save/replace/delete named plans. Save explicitly; drafts survive minimization but not process exit.
- Saved routes are per profile and map, use normalized image coordinates, and are included in JSON backups. Limits: 64 routes per profile, 2–256 points per saved route, 1–80 character names. Validate finite 0..1 coordinates and unique map/name keys. Block persistent edits during profile recovery.
- These are user annotations on offline reference maps, not automatically verified quest pins. Underlying raster maps are not modified. Review routes after future source-map changes.

## Code map and lifecycle

| Source | Responsibility / important notes |
|---|---|
| [src/main.rs](../src/main.rs) | Tracker lifecycle, header/content/Settings, profile locking/loading, startup preference, toolbar actions, cached global style, save queue, restart guard. `Tracker::new` reads/validates first; no fallback data may overwrite a blocked save. |
| [src/model.rs](../src/model.rs) | Settings, State/Profile/Entry/Objective, statuses, counters, route schema/validation, sorting. **Status::Unmarked serializes as legacy `Planned`**, alias `Unmarked`, to preserve backup compatibility; that token is not a UI state. |
| [src/catalog.rs](../src/catalog.rs) | Installs bundled definitions using stable keys. Hash lookup preserves the first existing key; refreshes allowed metadata and migrates counters without replacing progress/custom entries. |
| [src/checklist_ui.rs](../src/checklist_ui.rs) | Contact cards, tier/pin/completed virtual navigation, focus/inline objectives, construction geometry, measured checkbox paint/hit targets. |
| [src/search.rs](../src/search.rs) | Hidden search state, focus-safe event routing, Ctrl+F and reset. Leaves text events for the editor to consume once. |
| [src/quick_bar.rs](../src/quick_bar.rs) | Shared vector Home/Map/Settings controls, hide/show and map access hit rectangle. Avoid duplicating map bubble rendering. |
| [src/theme.rs](../src/theme.rs) | Neutral surfaces, static depth, status accent palette. |
| [src/map_viewer.rs](../src/map_viewer.rs) | Map window state, focused-app outside-click policy, popup ownership/layers, decode channel, pan/zoom, session drafts/route editing. Latest bug fix is here. |
| [src/map_assets.rs](../src/map_assets.rs) | Generated embedded PNG references for maps. |
| [src/traders.rs](../src/traders.rs), [src/trader_assets.rs](../src/trader_assets.rs) | Bounded, cached local portrait textures and generated asset references. |
| [src/reference.rs](../src/reference.rs) | Once-loaded immutable ammo/headset snapshot, cached sorting/query/caliber results, native tables and menus. |
| [src/ammo_chart.rs](../src/ammo_chart.rs) | Fixed linear axes, side-scrolling outliers, every-point text labels with cached collision spacing/connectors. |
| [src/storage.rs](../src/storage.rs) | AppData path, <=10 MiB import/load validation, flushed temporary save, previous-file rotation, rollback on rename failure. |
| [src/save_queue.rs](../src/save_queue.rs) | 250 ms edit coalescing, forced save on close/update, suspended retries after failure until retry/new edit. |
| [src/updater.rs](../src/updater.rs) | Once-per-launch metadata check, consent window, preparation worker/channel, installer handshake and unsaved-data guard. |

Normal update flow: apply style only if needed → updater tick/confirmation → header/search → current content → toolbar actions → map/route UI → consume dirty changes/save if due → approved-update restart handling. Do not render every mission editor or re-sort/normalize immutable data on every redraw.

## Persistence, recovery, and compatibility

- `directories::ProjectDirs::from("", "TarkovTracker", "TarkovTracker")` chooses the path. Normally `%LOCALAPPDATA%/TarkovTracker/TarkovTracker/data/profiles.json`; Settings shows the authoritative actual path. Do not change it casually or create an apparent loss of progress.
- fs2 holds an OS file lock for the app lifetime. Only one instance opens a data folder; crash/exit releases the lock.
- Schema version is 1. Settings include startup_profile, toolbar_hidden, wheel_sensitivity, mission_sort, dark_mode, text_size. Selected runtime profile and all profiles/entries/routes are saved.
- Entry IDs are profile-local and allocated monotonically via next_id. Stable catalog_key identifies supplied definitions. `notes`/`requirements` are legacy-preserved; routes use map/name identity rather than entry IDs.
- Objective fields: text, complete, optional quantity, collected, found_in_raid. Legacy checked objectives migrate to N/N, unchecked to 0/N; partial counts remain untouched on refresh.
- Routes and new preferences use serde defaults for old saves. Startup preference affects selection, not either profile's data. Avoid gratuitous schema migrations.
- Save validates, writes `profiles.json.tmp` with create_new, flushes/syncs, rotates previous to `profiles.json.bak`, renames temp to main; rollback restores the previous path on rename failure. This is recoverable rotation, not a fully transactional database.
- Corrupt/unsupported data or an interrupted-save situation blocks editing and exposes Settings recovery. Preserve originals. Never autosave default/fallback state, including after toolbar changes.
- A stale `.tmp` is intentionally preserved for inspection; move it aside only while the app is closed and after reviewing paths/content. Do not auto-delete unknown recovery files.
- Normal writes debounce for 250 ms; close/update flushes immediately. Failed writes stop repeated per-frame attempts, surface Settings recovery, and prevent closing/restarting with pending progress. Do not reintroduce an idle retry loop.
- Backup export uses a new absolute filename; restore validates first and asks before replacing all profiles. Restores explicitly invalidate mission caches. Backups are plain JSON, not encrypted.
- New-project definitions may be enriched during restore by catalog install; progress and routes must survive. Do not erase legacy/custom content just because its editor is no longer visible.

## Bundled data and assets

Verified counts from current local files: 536 missions, 69 construction levels across 27 modules, 1,998 objective/requirement lines, 298 missions with explicit tier data, 190 ammunition types across 30 calibers, 13 headset comparisons, 11 maps, 11 trader portraits.

- [data/catalog.json](../data/catalog.json), raw [Quests](../data/wiki/Quests.wikitext)/[Hideout](../data/wiki/Hideout.wikitext), and [mission-unlocks.json](../data/mission-unlocks.json): wiki snapshots. Tier comes from `LL requirement`; unlock order is `LL quests` completed, not an invented dependency depth. Missing tier information stays unspecified. This does not model every availability condition, edition/event restriction, or account unlock.
- Wiki API worked through public `api.php` endpoints even when browser/web page extraction failed. Import scripts record revisions. Do not scrape fresh data on app startup.
- [data/maps/](../data/maps/) and [data/traders/](../data/traders/): PNGs, source metadata, hashes, attribution, development source files. Map dimensions <=2048 per axis; a decoded RGBA map <=16 MiB plus transient decoder/GPU copies. Portraits <=160 per axis; encoded total about 315 KB, decoded set <=~1.1 MiB plus GPU copies. Reuse PNG support; do not add a web image loader.
- CDN thumbnails may arrive as WebP despite JPEG/PNG source names. Existing Pillow conversion scripts handle that deterministically. Do not regenerate accurate game maps with generative imagery.
- [data/reference/stats.json](../data/reference/stats.json): numeric EFT Ammo snapshot. Native table/plots are original UI code; no embedded website. Headset range/ambience pairs are a fixed manual transcription of its graphic, with fingerprint/date. The page's separate prose walking/running tests give different values and must NOT be mixed into that dataset. Ambience is an ordinal 1–5 source rating, not dB or percent. Tests are undated/patch-sensitive; do not claim exact current detection ranges.
- Armor effectiveness scores 0–6 are source guidance, not penetration probabilities/exact shots-to-kill. Graph X uses total pellet damage. Fixed scales: 6 px/damage, 7 px/penetration; the 2400-damage 40mm round extends the horizontal canvas rather than compressing ordinary ammo. Explicit axes/ticks and all point names remain visible via scrolling.
- Excluded: dynamic daily/weekly tasks, separate story chapters outside supplied quest tables, verified per-quest map pins, automatic stash/game synchronization.
- Read [data/ATTRIBUTION.md](../data/ATTRIBUTION.md), plus map/trader/reference attribution files before redistribution or refresh. App code's MIT declaration does not license game artwork or third-party datasets. Keep credits/source limitations; do not assume website code/data/artwork share one license.

### Development-only refresh commands

Run from repository root, review diffs/revisions/rights and rerun tests before shipping; these are not ordinary runtime commands:

```powershell
node scripts/import-wiki.cjs
node scripts/import-unlocks.cjs
node scripts/discover-maps.cjs
node scripts/download-maps.cjs
python scripts/convert-maps.py
node scripts/generate-map-assets.cjs
node scripts/attribute-maps.cjs
node scripts/download-traders.cjs
python scripts/convert-traders.py
node scripts/generate-trader-assets.cjs
node scripts/import-reference.cjs
cargo fmt
```

Check each script first. Reference refresh intentionally keeps the reviewed headset snapshot; manually review the source graphic before changing it. Generated Rust asset lists need formatting after regeneration. Data-count assertions may require intentional updates after a genuine source refresh, not weakening to hide incomplete imports.

## Checks, building, packaging, release updates

```powershell
cargo run --locked
cargo fmt
powershell -NoProfile -File scripts/check.ps1
powershell -NoProfile -File scripts/package.ps1 -ArchiveName tarkov-field-log-windows-v0.1.7.zip
```

- Check script: rustfmt check, clippy all targets with `-D warnings`, offline/default Rust suite, PowerShell updater fixtures, release checking. One live GitHub network test is ignored by default; run explicitly only when needed:

```powershell
cargo test --locked live_metadata_check -- --ignored
```

- Package script repeats checks, builds `--release --locked`, reads Cargo metadata and creates a ZIP in ignored `dist/`. It refuses to overwrite an existing archive. Use a new filename or preserve old output deliberately; do not delete unrelated user files.
- ZIP contains root `tarkov-tracker.exe`, README, attribution, and `release.json` with version/executable/SHA-256. Assets and updater helpers are embedded; users do not need source folders.
- Match Cargo.toml version, lockfile root package version, release manifest, and tag `vMAJOR.MINOR.PATCH`. Upload the package as a stable release asset. Pushing source alone does not create a downloadable app/update release.
- Update source is hardcoded to the repository above. One metadata-only check per launch, Settings manual check, confirmation before ZIP download/install. No recurring polling or unapproved download. Offline/check failures do not block normal launch.
- Only Windows x64 public stable releases are supported. ZIP names match `tarkov-field-log-windows*.zip`; one qualifying ZIP is accepted, or a canonical `tarkov-field-log-windows.zip` is required if multiple qualify. Source-code archives are not update packages.
- [prepare-update.ps1](../scripts/prepare-update.ps1): numeric version comparison/no downgrade, allowed GitHub URL, size/digest validation, safe ZIP paths/size, manifest-tag agreement, executable digest, PE x64 checks. Releases >=0.1.2 need a manifest. CheckOnly returns before downloading a ZIP.
- [install-update.ps1](../scripts/install-update.ps1): rechecks staged hash, signals readiness, waits for the exact parent, copies beside installed exe, keeps backup, replaces/launches, and rolls back on startup failure. Profiles are never modified. Only an owned failed-start helper/app may be stopped.
- Installer readiness precedes closing, and pending profile changes are flushed first. Temporary 100 ms readiness checks occur only during installation startup, not normal idle use. Helpers run hidden via built-in Windows PowerShell; no downloaded script is executed or system policy/registry changed.
- ZIP cap 150 MiB, expanded content cap 256 MiB, executable cap 128 MiB. App folder must be writable; no elevation requested. TLS/checksums provide integrity, not independent code signing. Builds are unsigned.
- CI: [Windows checks workflow](../.github/workflows/check.yml). Inspect current run status if asked; local success does not prove remote CI passed. No automatic production release publishing is configured by this handoff.

### Optional final package validation

This validates/extracts into a fresh ignored test folder; it does not install or run the binary:

```powershell
. ./scripts/prepare-update.ps1 -LibraryOnly
$verifyFolder = Join-Path $PWD ('target/verify-package-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $verifyFolder | Out-Null
Expand-VerifiedExecutable (Join-Path $PWD 'dist/tarkov-field-log-windows-v0.1.7.zip') (Join-Path $verifyFolder 'tarkov-tracker.exe') '0.1.7'
```

Do not publish, tag, push, install dependencies or rewrite commit history without authorization. Include commands after feature completion; ordinarily:

```powershell
git add -A
git commit -m "Describe the completed change"
git push origin main
```

Inspect staged/unstaged scope first if committing is actually requested. No commit/tag/push/release is implied by this document. User previously needed Git author attribution corrected: do not invent identity or amend/force-push casually.

## Verification and known gaps

Latest checkpoint verification: the v0.1.7 package/check workflow passed formatting, clippy with warnings denied, 50 Rust tests (one live-network test ignored by default), updater PowerShell fixtures, release checking and the Windows release build. All six map tests passed after correcting the dismissal rule. The new package is validated separately before delivery; consult the latest progress entry for final evidence. No remote CI/release status is inferred from these local checks.

- Map-policy and end-to-end headless interaction tests now explicitly exercise app blur, simulated external clicks, focus return, real in-app outside click, resource release on actual dismissal, and restore from the map button. Preserve both paths; earlier tests encoded the wrong blur behavior.
- Other regressions cover normalized routes/save/load/backups/profile isolation, stage/digest/rollback, legacy status/default preferences, actual tier/Home/card clicks, partial checkbox boundaries/large fonts, search routing, cache reuse/invalidation, and save coalescing/close guard.
- These are headless egui logical/input tests plus Windows helper/filesystem fixtures, not a human native visual review. Do not claim OS Alt-Tab/manual visual validation from them.
- Manual Windows visual/interaction passes at 100–200% scaling and small/maximized windows remain needed, especially dropdown ownership, resize, external focus and scroll boundaries.
- A full real in-place installed-app upgrade/rollback on a separate Windows test installation is still pending. Helper fixtures and live prepare/metadata smoke tests passed in earlier sessions; those do not prove the entire production restart flow.
- Updater staging files and sibling executable backups are retained for recovery; any future bounded cleanup must verify paths and preserve rollback/user files.
- Clean-PC portability, code signing/installer polish, measured idle CPU/working set/startup/gameplay coexistence remain open. Do not invent benchmark numbers.
- Data accuracy depends on source snapshots and patches. Unknown tier fields stay unknown; headset figures remain approximate. More catalog coverage, objective-map pins, dependency graphs, bulk shopping lists and game synchronization need separate scoped requirements.
- [docs/progress.md](progress.md) is chronological evidence. [architecture](architecture.md), [design](Design_System.md), [PRD](PRD.md), [decisions](decisions.md) provide context but may contain older sections. The latest user map correction and this current-state summary supersede old blur-to-minimize/manual-journal notes.

## Efficient continuation checklist

1. Read current user instructions/AGENTS and this handoff; inspect `git status`, source version, relevant modules and existing tests before assuming anything.
2. Keep the implementation native/event-driven and avoid new dependencies for routine UI/state work. No automatic subagents/automation/skills merely for process.
3. Modify only the next authorized task, preserve real progress and original/recovery files, update focused docs and add meaningful regression tests for behavioral changes.
4. Run actual checks/package build, review diff, validate the resulting ZIP when release-related. Report exact successes/failures and remaining limits.
5. Provide clickable handoff/package paths and Git commands; publish only if asked. If no further feature is supplied, ask what to build next rather than picking a roadmap item.

### Agent-environment troubleshooting

The ordinary terminal tool has intermittently failed before command startup with `helper_unknown_error: setup refresh had errors`. In this environment, scoped approved `require_escalated` project reads/checks were a working fallback. A past Node REPL fallback also existed but its availability varies; do not depend on old session/tool IDs. Report any actual approval rejection accurately and use safe alternatives.

Git under the agent account may report dubious ownership for the workspace. Prefer a per-command `git -c safe.directory='E:/Programming/Codex Projects/Tarkov Tracker' ...` for inspection; do not change global Git config unnecessarily. Shell/file operations on Windows must use one shell, literal paths, and verified targets; avoid recursive deletion of computed locations or mixing cmd/PowerShell destructive operations. The workspace and approved temp roots change between sessions; use current environment instructions.
