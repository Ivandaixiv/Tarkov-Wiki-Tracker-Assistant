# Progress

## 2026-12-26 initial implementation
- Inspected an empty workspace; Git and Node are available. Rust/Cargo and a .NET SDK were not found.
- Normal terminal tool failed at process setup. Used the available Node execution tool for filesystem work and child processes.
- Added a Rust native journal implementation, independent PvE/PvP profiles, item progress, general guide, local save rotation, validated JSON transfer, and single-instance protection.
- Added project instructions, setup/product/design/architecture docs, editor settings, check and package scripts, and Windows CI configuration.

## Verification
Git was initialized without a commit or remote. Both PowerShell scripts passed parser validation. Running the check script stopped correctly with the missing-Rust prerequisite message (exit 1). Source/configuration whitespace and file presence were inspected. Rust formatting, clippy, tests, release compilation, UI behavior, performance, and clean-PC portability are NOT verified because no Rust toolchain is installed. Cargo.lock is intentionally pending real dependency resolution; no fabricated lockfile is supplied. CI has not run.

Git reports a sandbox/account ownership mismatch; inspection used a command-scoped safe.directory override. No global Git setting was changed.

## Next steps
1. Install the Rust MSVC toolchain and Windows C++ build tools with user authorization.
2. Authorize dependency resolution; generate and commit Cargo.lock, run cargo fmt, then run the check script and fix any compiler/lint findings.
3. Run the app and verify startup, both profile states, restart persistence, invalid imports, backup transfer, second-instance rejection, and recovery from malformed/interrupted saves.
4. Measure idle CPU/working set and run the packaged ZIP on a clean Windows PC.
5. Confirm game-data source/update preference; implement a verified mission and construction catalog with guide content.

## 2026-12-26 wiki checklist catalog
Retrieved the Quests and Hideout pages through the public MediaWiki API and saved raw wikitext plus a normalized attributed snapshot. Added 536 mission checklists, all 69 numbered levels found across 27 Hideout modules, and 1,998 checklist lines. Bundled data is installed idempotently in each profile and after backup restoration. Original progress and custom entries remain intact. Added persistent per-objective checkboxes, wiki source links, collapsed entry lists, and catalog regression coverage.

Verification: cargo fmt; scripts/check.ps1 passed format, clippy with warnings denied, all 5 tests, and release checking. Audited 69 extracted levels against 69 numeric level rows in the source. Rust is now installed; earlier bootstrap toolchain limitations are historical. UI interaction and clean-PC testing remain pending. No dependencies added.

Final verification: cargo build --release --locked succeeded and produced target/release/tarkov-tracker.exe (4,918,784 bytes). Final formatting, clippy, all 5 tests, catalog integrity (605 unique source keys), and diff whitespace checks passed. Source API reports CC BY-NC-SA and links to Fandom licensing; attribution reflects that report rather than assuming the older BY-SA license. Runtime UI interaction remains unverified.

## Saved settings and checklist layout
Implemented saved light/dark mode and text-size settings, trader grouping, external mission/map guide links, and responsive station cards with next-level advancement, max-level state, retained recipes, and undo-completion controls. Existing saves and backups receive appearance defaults and refreshed trader/map metadata without replacing user progress.

Verification: project check script passed format, clippy, 7 tests, and release checking. Added regression coverage for settings round trips, old-save defaults, invalid font sizes, station advancement and recipe preservation, and trader/map metadata migration. Native UI interaction, Windows scaling, and exact objective map pins remain unverified/not implemented respectively.

## Embedded map and mission view increment
Maps are now built into the executable and viewable offline. The previous external-link-only limitation is superseded. Added 11 location maps, mission directions, location selection, fit/zoom/scroll controls, bounded off-thread decoding, and release of map textures on close. Added trader cards and mission cards while retaining All missions / list. Mission rendering is limited to 18 cards or 50 list rows per page. No save schema or completion semantics changed.

Verification: format, clippy with warnings denied, all 10 tests, release checking, and release compilation passed. Asset tests decoded all 11 maps and verified every catalog map reference is covered, dimensions are at most 2048 per axis, and decoded pixel bytes are at most 16 MiB per image. Headless egui smoke tests rendered trader cards, mission cards, and the all-missions list at 760/1080 widths and 16/26 point text without altering progress. The final executable includes approximately 32.8 MB of encoded maps and is 38,163,456 bytes. Manual native visual verification and measured idle/gameplay CPU/working set remain pending. Maps are reference artwork, not verified per-objective pin layers.

Asset preparation initially received WebP thumbnails despite JPEG/PNG source names. Used already installed Pillow to convert to PNG and constrain dimensions; the application reuses its existing PNG decoder. No system software was installed. Source URLs, revisions, metadata, dimensions, and SHA-256 hashes are retained in data/maps/manifest.json.

## Navbar maps, wheel zoom, and mission focus
Maps has an independent navbar button. Map wheel input is consumed only over the canvas, zoom is exponential and bounded from 0.02× to 4×, and the world point under the pointer stays anchored. Dragging pans the same texture; zoom never reloads assets. Wheel sensitivity (0.2–3) is saved with backward-compatible defaults in Settings and in the map window.

Trader mission cards default to loyalty tier then the wiki's LL quests-completed requirement, with alphabetical ties and an optional saved Alphabetical override. Unknown tiers follow known tiers; missing counts are shown as unlisted. This sorts stated unlock requirements and does not guarantee in-game availability or enforce all conditions. The refreshed source metadata is in data/mission-unlocks.json, with per-page revision IDs. 298 of 536 missions have explicit tier values. Existing progress survives metadata updates.

Card bodies no longer expand objectives inside the grid. Clicking a card opens a focused detail pane beside a compact, independently scrollable mission list; returning to cards fades out the detail pane. Switching focus uses a 160 ms fade/slide, with redraws requested only while animating. All missions / list remains a paginated alphabetical view.

Verification: format, clippy with warnings denied, all 13 tests, release checking, and release build passed. Added cursor-anchor/zoom-bound tests, tier/count sorting with alphabetical override, old-setting defaults and preference round trips, and focused-mode rendering at both supported widths and text sizes. Native pointer behavior and the visual feel of transitions still need manual Windows verification; rendering was tested headlessly.

## Offline ammo/headset reference and counted objectives
Added a separate Ammo & headsets navbar tab with a source-labeled offline snapshot of 190 ammunition types across 30 calibers and 13 headset comparisons. Native views include a paginated armor-class comparison table, a hoverable damage/penetration scatter plot, and range/ambience bars. Expanded bullet details include velocity, fragmentation, recoil, accuracy, effective range, headshot range, and subsonic search. The reference snapshot is parsed once on first access; no new dependencies, runtime requests, web engine, or continuously animated charts were added.

Headset numbers were transcribed from the graphic linked on EFT Ammo, with its fingerprint and original snapshot date retained. The site's separate prose walking/running test gives different figures and is not mixed into the graphic dataset. UI and attribution make clear that ranges are approximate and ambience is a 1–5 rating, not dB or percent. Only normalized numerical data is included; original site HTML, software, prose, and artwork are not bundled.

Numeric mission subtasks now have leading current/target counters with bounded minus/plus controls and muted Found in raid labels. Added backward-compatible objective fields, conservative quantity parsing, validation, profile-local migration, and persistence tests. Old checked boxes become full counters; existing partial progress survives catalog refresh and JSON backups. Model numbers, room numbers, decimal caliber labels, and level milestones do not become guessed item counts. Overall mission completion and handover steps remain separate.

Verification: scripts/check.ps1 passed formatting, clippy with warnings denied, all 18 tests, and release checking; cargo build --release --locked passed. Tests cover source-data integrity, reference views in light/dark at large text, counter bounds, old-save migration, persistence, idempotent catalog installation, and profile isolation. Final diff whitespace and importer syntax checks passed. The navbar wraps to keep the added reference tab accessible. Manual Windows visual interaction and gameplay resource measurements remain pending.

Created dist/tarkov-field-log-windows-ammo-counters.zip (35,100,748 bytes), preserving the older package. No commit or push was performed. Per user preference, future feature-completion reports include copyable Git commands.

## Navigation and chart usability fixes
Implemented plain-text names for every ammo bubble, collision-spaced labels and connectors, a cached label layout, higher-contrast native controls, whole-card trader navigation, compact caliber-card browsing with an independent All calibers action, and tolerant caliber shorthand search. Replaced separate mission/reference queries with one navbar search. It resets on navbar transitions and safely accepts typing from browsing controls without intercepting active text editors. Search also filters headset names, guide sections, and settings labels. Existing progress and appearance preferences are unchanged.

Verification: scripts/check.ps1 passed formatting, clippy with warnings denied, all 23 tests, and release checking; cargo build --release --locked succeeded. New tests cover label presence, canvas bounds and non-overlap for all plotted rounds at 13/21 point text; pointer clicks on trader/card titles opening the expected view; caliber shorthand matching; first-character preservation; protected notes editing; and unfocused-window behavior. Final diff and formatting checks passed. Native visual/interaction verification on Windows remains pending; these UI tests run through headless egui.

No dependencies or source datasets changed. Label placement runs only when layout inputs change; redraws reuse cached text and positions. A fresh feature ZIP is created under dist/ without replacing earlier packages. No commit or push performed.

## Fixed chart scale, bounded Hideout cards, and manual release updates (v0.1.2)
Changed the ammo plot to fixed linear damage/penetration units with explicit X/Y titles, regular ticks, and side scrolling. Adding the 2400-damage 40mm round extends chart width instead of compressing ordinary rounds. Added a regression for unchanged normal-round spacing with/without the outlier.

Construction stations now use exact 340-pixel card rectangles, clipped child content and internal detail scrolling. Fully complete stations move to Completed with Max level and retain recipes/history/undo. A headless geometry test caught content-measured grid overlap on the initial pass; deterministic section/card bounds now pass non-overlap checks at 760/1080 widths and large text.

Added an explicit Update navbar action for this repository's stable GitHub releases. Preparation is off the UI thread and validates numeric version ordering, asset source/size/SHA-256, archive paths/limits, version manifest, executable digest, and Windows x64 PE headers. The current app waits for the installer readiness handshake and successful progress saving before closing. Replacement retains the old executable and rolls back on copy/launch failure; the installer never changes profiles. No startup checks, scheduled downloads, system installs, dependencies, or elevated installation are added. Built-in PowerShell helpers are embedded and staged only for user-requested updates.

Release packaging includes release.json (version/executable/digest). The app/Cargo.lock version is now 0.1.2. Publish matching stable tags and use the package script for every future update. During live verification the newest public release was v0.1.1; this build correctly reported current and refused a downgrade.

Verification: scripts/check.ps1 passed formatting, clippy with warnings denied, all 26 Rust tests, updater PowerShell tests, and release checking. The package script successfully built dist/tarkov-field-log-windows-v0.1.2.zip. The actual new ZIP passed manifest/version/digest/PE validation. Local updater tests exercised successful replacement and rollback using isolated fixture files, unsafe ZIP rejection, missing/mismatched manifests, version ordering, disallowed download hosts, absent digests, size limits, and wrong architectures. A live preparation smoke test downloaded and verified the public v0.1.1 ZIP without executing or installing it. No real profile or installed app was replaced. End-to-end live app restart/upgrade and manual Windows visual testing remain pending.

No release, tag, commit, or push was published by this session. The owner must upload this package as v0.1.2; older versions without an Update button require a manual install once.

## Settings updates, startup consent, status colors, portraits, and checkbox visibility (v0.1.3)
Moved manual update controls into Settings. Added one asynchronous metadata-only release check at launch, with a confirmation prompt for newer installable releases. Later dismisses without downloading; approval begins the existing verified download/save/restart/rollback path and displays progress or errors. Startup/network failures do not block the app. Updated durable instructions to reflect this explicitly requested exception to offline operation. Version/lockfile and the update manifest are aligned at 0.1.3.

Complete mission/construction cards are green; Active missions and unfinished construction cards are red, with Planned missions neutral. Applied matching status labels to lists, focused details, and subtasks. Added 11 locally embedded trader portraits, capped at 160 pixels per axis and totaling 315,039 encoded bytes. Portrait textures are cached; no runtime image requests or new dependencies are used. Source files, hashes, attribution, and refresh scripts are retained under data/traders/.

Replaced long combined checkbox widgets with a reserved icon cell and a wrapping, clickable, accessibility-linked label. Added padding within bounded construction scrollers. Existing fixed station-card geometry, recipes, statuses, and saved profile data are preserved. Also normalized an existing UTF-16 fragment inside README.md to UTF-8 while preserving its appended title text, so GitHub can display the document normally.

Verification: scripts/check.ps1 passed format, clippy with warnings denied, 31 Rust tests (the one network test is intentionally ignored in the offline suite), updater PowerShell tests, and release checking. The ignored live Rust metadata-check test was explicitly run and passed. A separate live positive check using CheckOnly detected a newer release without creating the supplied download folder. Headless UI tests exercised the actual Later button, whole trader-card clicks with portraits, status palette semantics in both themes, fixed card bounds, and checkbox/label containment at 26-point text in 260/320-pixel scrollers. All 11 portraits decoded and covered the catalog trader names.

The package script built dist/tarkov-field-log-windows-v0.1.3.zip. Its final ZIP passed manifest/version/executable digest and Windows x64 checks. The packaged README was refreshed after encoding normalization. No existing installed app, user profiles, release, tag, commit, or remote branch was modified. Full live in-place upgrade and manual native visual testing remain pending. Publish this package as v0.1.3 using the documented release workflow.

## Focus-only map workspace, route plans, simplified details, and screenshot clipping fixes (v0.1.4)
Added an always-available in-app folded-map bubble at the bottom-right. The map opens near full app size, supports resizing, and minimizes on outside/foreign-window clicks or app focus loss. Its own dropdowns and the bubble remain interactive. Session rectangle, selected map, zoom/pan, and per-profile/map drafts survive minimization; a fresh app session returns to default sizing. Map textures are dropped while hidden; a running decode is allowed to finish rather than spawning overlapping workers on rapid restores.

Added named route plans with normalized waypoints: click to add, drag to move, right-click to remove, undo, clear, load, replace/save, and confirmed saved-route deletion. Plans are profile-local and part of normal JSON save/load/backups; old profiles default to no routes. Validation enforces finite in-bounds coordinates, 2–256 points, bounded names, and 64 routes per profile. Unsaved drafts remain session-only. Read-only data recovery disables persistent route edits. Map editing keeps keyboard input within its own controls rather than routing it to background search.

Removed personal guide-note and additional-requirement editors while retaining legacy stored values. Location is read-only and construction avoids duplicate status controls. Focused details and shared search use available width. Replaced nested checkbox layouts with one measured full-width hit target, a padded icon, and text galley. Partial icon painting at scroll boundaries is omitted rather than showing half a box. This directly addresses the supplied screenshots; fixed-height construction geometry and status colors are retained.

Verification: scripts/check.ps1 and the package script passed formatting, strict clippy, 36 Rust tests (one unrelated live network test intentionally ignored), updater PowerShell tests, release checking, and the Windows release build. Added/extended tests for outside-click/blur policy, near-full initial size, session reset behavior, actual drawing and saving, fast waypoint drag, bubble restoration, normalized zoom/pan geometry, route JSON compatibility/validation, profile isolation, real filesystem route persistence, and clipped-icon painting. The exact v0.1.4 package passed update manifest/version/digest and Windows x64 validation. Native Windows visual validation and full live in-place upgrade remain pending.

Created dist/tarkov-field-log-windows-v0.1.4.zip without overwriting older releases. No map source assets, dependencies, installed app, user profiles, remote branch, tag, or release were changed. The bubble is intentionally within the application, not a global/game overlay. No commit or push performed; publish the new ZIP as v0.1.4 using the documented workflow.
