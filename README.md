# Tarkov Field Log

A native Windows Escape from Tarkov checklist with saved PvE/PvP progress, appearance settings, and offline reference maps. Rust + egui; no embedded browser, server, game-process access, telemetry, or recurring background requests. One metadata-only update check runs at launch.

## Using the app
Run target/release/tarkov-tracker.exe after building, or unzip a verified portable package and run the executable. All 11 map images are embedded in the executable, so no asset folder, development tools, or online connection is needed to view them.

- Missions opens trader cards with local portraits. Select a trader to see a tiered mission list on the left and focused objectives on the right. Active missions are pinned at the top; finished missions move to Completed. Alphabetical sorting removes tier headings while keeping pin/completed sections.
- All missions retains a searchable alphabetical list, with pinned and completed sections and at most 50 expanded-list entries per section page. Trader navigation is virtualized, so all mission names remain available in its left scroller.
- Open maps and saved-route planning from the bottom-right tools bar or a mission Map action. There is no Maps navbar tab. Wheel zoom, panning, route editing, and session-only sizing remain available.
- Select a mission row to focus its objectives; other mission names remain in the left column. Toggle Active to pin/unpin and Complete to move into/out of Completed. With neither selected the mission has no status label. Mission definitions are read-only and there is no mission New entry form.
- Hideout construction shows fixed-size station cards with internal scrolling. Checkbox icons have dedicated space and labels wrap inside the viewport. Fully finished stations move to Completed with Max level and undo controls.
- The bottom-right gear opens Settings, including appearance, update checks, saved status/location, backup paths, export, restore, and save-error recovery. Hide bar is centered between Home, map, and gear controls; Show tools restores it. Visibility is saved and included in backups.
- Completed items are green and Active/pinned missions are red. Unmarked missions are neutral; no Planned option is displayed.

The dated wiki snapshot contains 536 missions and 69 Hideout levels (27 modules). It excludes separate story chapters and dynamically assigned daily/weekly tasks. Optional, event, edition-specific, and alternative requirements remain visible; check their applicability in game. Completion is manual and does not enforce in-game unlock conditions.

## Performance design
Map PNGs are resized proportionally to at most 2048 pixels on either axis. A map is decoded on a worker only when opened or changed; only one image/texture is kept, and closing the viewer releases it. A decoded RGBA map is at most 16 MiB, with additional transient decoder and GPU allocations during viewing. No map polling or preloading is used. Existing PNG-decoding code from eframe's dependency graph is reused. Numeric memory/CPU measurements during gameplay remain pending; these are implementation bounds, not measured total process usage.

## Local saves and moving PCs
The actual per-user save path is shown in the application, normally under %LOCALAPPDATA%/TarkovTracker/TarkovTracker/data/profiles.json. Moving the executable does not move progress. Export a JSON backup to a new absolute filename, copy it to the new PC, then restore it there and confirm replacement of all profiles. Data is plain JSON. Local saves retain the previous file as profiles.json.bak; unreadable data blocks editing instead of silently resetting progress. A stale profiles.json.tmp must be inspected while the application is closed before retrying a save. Only one app instance can open a profile folder.

## Development on Windows
Install Rust stable MSVC and Visual Studio Build Tools with Desktop development with C++ and a Windows SDK. Dependencies and Cargo.lock are already declared. From the project root:

~~~powershell
cargo run --locked
cargo fmt
powershell -NoProfile -File scripts/check.ps1
powershell -NoProfile -File scripts/package.ps1
~~~

The check script runs format checking, clippy with warnings denied, tests, and release checking. Packaging builds a portable ZIP in dist/ and refuses to overwrite an existing ZIP. The executable is unsigned. Clean-PC installation, manual UI interaction, and gameplay performance testing remain release verification work. Do not publish without authorization.

Asset preparation uses Node and Python/Pillow only on the development machine; users do not need them. See [map attribution and refresh instructions](data/maps/ATTRIBUTION.md). Runtime code does not download maps.

## Sources and documentation
[Catalog and artwork attribution](data/ATTRIBUTION.md) · [Architecture](docs/architecture.md) · [Product scope](docs/PRD.md) · [Design system](docs/Design_System.md) · [Verification history](docs/progress.md)
# Tarkov-Wiki-Tracker-Assistant

## Ammo and headset reference
The Ammo & headsets navbar tab includes an offline color-coded class 1–6 ammunition comparison table, caliber/search filters, a damage-versus-penetration scatter plot with hover details, and headset range/ambience comparison bars. The current snapshot contains 190 rounds, 30 calibers, and 13 headset comparisons from EFT Ammo. Tables are paginated and static comparison bars do not animate; no browser engine, background network requests, or new dependencies were added.

Headset values come from the source graphic as a single approximate dataset. Its ambience values are ratings from 1 to 5, not dB or percentages. The prose walking/running tests on the site have different results and are not mixed with the graphic. See [reference data attribution and limitations](data/reference/ATTRIBUTION.md).

## Counted mission objectives
Quantitative mission objectives begin with a saved counter such as 0/4 and use − / + buttons instead of a checkbox. Counts stop at zero and the required total; an objective becomes complete at its target and reopens if reduced. Non-quantitative objectives retain checkboxes. Found-in-raid objectives have a small muted label. Quantities come from objective text, so the bundled source's Salewa requirement is used rather than a hard-coded example quantity.

Existing completed checkboxes migrate to N/N, incomplete ones to 0/N. Partial counts survive restart, backup/restore, catalog refresh, and profile switching. Mission completion remains a separate manual status, and collecting an item does not automatically mark its handover step complete.

## Navigation, search, and chart labels
Trader cards open directly when clicked anywhere on the card; no separate View mission cards action is needed. Buttons and navbar controls have contrasting fills, visible borders, and distinct hover/selected states in light and dark mode.

Search is hidden by default. Use Ctrl+F, the top-right Search button, or start typing while browsing missions without editing another input. Other tabs do not automatically capture typing. Close search clears the filter; changing navbar tabs clears and hides it. Map editing keeps its own keyboard focus.

Ammo opens a compact, searchable caliber-card menu. Select a caliber card to open its table/chart, use Caliber menu to return, or choose the separate All calibers button. Shorthand searches such as 545 also match 5.45. Every plotted round has a plain-text name. Nearby names are spaced apart and connected to their points with subtle lines; the all-caliber plot uses a larger scrollable canvas. Chart label layout is cached and rebuilt only when its inputs, size, or theme change.

## Consistent chart axes and Hideout cards
Ammo charts use a fixed linear scale (6 pixels per total-damage point and 7 pixels per penetration point). X is Damage (total HP); Y is Penetration power. High-damage rounds extend the horizontal canvas instead of compressing normal rifle ammunition. Axis values and labels are drawn directly on the chart. All names, search, and caliber filtering remain available.

Hideout stations have uniform 340-pixel card bounds with internally scrollable details. Fully completed stations move to Completed and show Max level. Their level history and recipes remain available; undoing a completed level moves the station back to active construction.

## One-click GitHub updates
Version 0.1.3 moves update controls to Settings. On launch, a single background metadata check looks for a newer stable release in Ivandaixiv/Tarkov-Wiki-Tracker-Assistant. When one is available, a prompt offers Update and restart or Later. No release ZIP is downloaded until confirmation. Settings also lets you check manually. After approval, the existing verified download, save-before-restart, and rollback flow runs. There is no recurring polling or automatic installation. Network/check errors remain available in Settings and do not block startup. Built-in Windows PowerShell runs the short-lived helpers; no updater dependencies or system installation are needed.

The current app stays open if checking, downloading, verification, or helper startup fails. Unsaved progress blocks restart. The installer waits for this app process to exit, keeps a sibling copy of the old executable, and rolls back if replacement/startup fails. It updates only the executable and does not touch per-user profile files. The app must be extracted to a writable folder; no administrator elevation is requested. GitHub TLS and digests provide transport/integrity checks; releases are not independently code-signed.

For publishing, match Cargo.toml's app version and the release tag (vMAJOR.MINOR.PATCH). Build ZIPs with the package script so release.json includes the app version and executable digest. Attach one Windows ZIP named tarkov-field-log-windows*.zip to the stable release; when multiple Windows ZIPs exist, the canonical tarkov-field-log-windows.zip is required. Source-code archives are not installable update assets. Private repositories and prereleases are not supported.

~~~powershell
powershell -NoProfile -File scripts/package.ps1 -ArchiveName tarkov-field-log-windows-v0.1.7.zip
~~~

Publish that ZIP as v0.1.7. Older binaries without an updater need a manual installation once; later properly packaged releases can be installed after confirmation. The app refuses downgrades. Manual full-app restart/upgrade verification on a separate Windows installation remains pending.

## Trader portraits
Eleven wiki-sourced trader portraits are embedded locally as PNGs capped at 160 pixels per axis (about 315 KB encoded in total). Textures are cached on first use; there are no runtime portrait downloads. Decoded portrait pixels are bounded to about 1.1 MiB plus GPU copies for the entire set. See [portrait sources and refresh instructions](data/traders/ATTRIBUTION.md).

## Focused map workspace and route planning (v0.1.4)
The folded-map bubble is available in every app tab. It is an in-app control, not a system-wide overlay. The map opens almost as large as the current application window, supports resizing, and minimizes when you click elsewhere inside the focused app. Alt-Tab and clicks in other applications leave it open. The bubble restores it. The chosen size/position, selected map, zoom, pan, and drafts remain in memory for this session; a new app session starts at the default map size. Map textures are released when minimized, with at most one decode worker active.

Choose New route or Edit route. Click the image to add numbered waypoints, drag a waypoint to move it, or right-click one to remove it. Drag empty space to pan and use the wheel to zoom. Enter a name and choose Save route to keep the plan. Saved routes are separated by profile and map, included in backups, and can be loaded, edited, replaced, or deleted. Undo and Clear draft affect the current draft. Unsaved edits survive minimizing but are discarded when the app exits; Save route is required for persistence. Limits are 256 waypoints per route and 64 saved routes per profile.

Personal notes and extra-requirement editors are removed from mission/construction details. Existing legacy values remain in saved projects. Location metadata is read-only; completion controls, objectives, counts, and wiki links remain available. Checkbox rows are measured as full-width controls with padded icons and wrapped text, and partial icons are omitted at scroller boundaries. Content and search fields use the available window width. Global type-to-search pauses while the map is open so it does not steal route-planner input.

## UI and performance cleanup (v0.1.5)
Navigation, mission focus, Settings, styling, and persistence now have separate responsibilities. Immutable mission text and tier/alphabetical order are cached; live status grouping does not rebuild these caches. Trader rows are virtualized, off-screen construction details are skipped, and ammo base ordering/caliber search results are reused. Appearance styles are reapplied only after preference changes.

Rapid edits are coalesced into a save after 250 ms of inactivity. Closing the app or preparing an approved update forces pending progress to disk first. Failed writes stop retrying on every frame, open Settings for recovery, and keep the app open until progress is saved. Toolbar changes cannot overwrite profile data blocked for recovery. No new dependencies were added. These are verified implementation improvements; gameplay CPU/memory benchmarking and native visual review remain pending.

## Profiles, grouped contacts, and visual hierarchy (v0.1.6)
Profile and Search are navbar controls. Profile opens a menu for switching the current PvE/PvP session. The app starts in PvP by default; choose a different Startup profile in Settings to change what opens next launch. Both profiles retain their progress and routes. The startup choice is independent of a temporary navbar switch. Old saves receive the PvP default; unavailable profile choices fall back safely.

Home in the bottom-right tools bar returns to the top of the trader menu and clears the current search. That menu is separated into Traders (the regular menu traders, including Ref) and Others (in-world contacts such as Lightkeeper and BTR Driver, plus custom contacts). Missions remain available in both groups.

Tier headers are clickable. Collapsing a tier hides its list rows while leaving the focused objectives available. Pinned/open/completed tier groups collapse independently within the current contact/profile view. Alphabetical mode ignores tier collapse and shows all matching missions. Mission rows and the objective area now use neutral gray surfaces, with subtle borders, rounded corners, and small static shadows. Status colors remain accents; the whole mission area is no longer blue.

## Development handoff
Give the next development chat [DEVELOPMENT_HANDOFF.md](docs/DEVELOPMENT_HANDOFF.md). It describes current behavior, architecture, persistence, source assets, verification, releases, and known gaps. Only in-app outside clicks dismiss maps; loss of application focus does not.

## Craft intelligence and navigation (v0.1.8)

Bottom-right navigation now includes Crafts, Profile and Search, plus the existing tools. An unframed down arrow hides the bar. Olive/charcoal/brass colors apply in both themes, retaining neutral mission surfaces and red/green statuses.

Crafts shows best gross margin per hour and batch per station. One asynchronous PvP/PvE refresh batch runs per launch; later updates are manual. Cached estimates survive offline launches. Fees, fuel, skill modifiers and player unlock eligibility are excluded; verify in game. See [development handoff](./docs/DEVELOPMENT_HANDOFF.md) for pricing, networking and cache details.

## Simplified navigation (v0.1.9)

The bottom-right toolbar is one text-only row: Home, Profile, Missions, Guide, Search, Map, Settings, followed by a drawn downward hide arrow. Guide is a dropdown containing Hideout, Ammo & headsets and Crafts; there is no standalone Field Guide page/message. A drawn upward arrow restores the hidden toolbar. Arrows use painter geometry instead of font glyphs, with no square button frame. At narrow widths or large text the row scrolls horizontally instead of wrapping; the hide arrow remains outside that scroll area. Existing profile separation, saved toolbar visibility and map-focus behavior are unchanged.

## Craft guide and mission controls (v0.1.10)

Crafts separates Standard stations from Event stations (Christmas/holiday/event names), with full-width station panels, labeled per-hour and per-batch rankings, prominent margins and collapsed price/unlock details. Snapshot age is human-readable; pricing assumptions/source remain available in a collapsed panel. Classification is local display logic, not a claim that an event is currently active; sections only show priced recipes supplied by the snapshot. Refresh and estimate semantics are unchanged.

Profile and Search are removed from global navigation. The Traders/Home mission controls offer a PvP/PvE mode menu beside Traders and All missions; this menu is absent in all-missions and individual-contact views. Search is available across mission views beside those same controls. Existing hidden search, Ctrl+F, unfocused typing-to-search and tab reset behavior are preserved. Startup uses the saved startup preference (PvP default); switching mode does not change that preference or either profile progress. Tier rows retain virtualization and transient collapse state, with full-width framed olive/brass headers, drawn chevrons, pointer cursor and expand/collapse tooltips.

## Mission details and source refresh (v0.1.11)

Missions navigation is a neutral clickable button: return to Traders from another mission view/page, with no action when already on Traders. Mission details use a single Status dropdown: Available is the default, Active keeps priority grouping, Complete keeps completed grouping. Selecting Active/Complete again clears it back to Available; explicitly choosing Available also clears status. Closing without choosing does not modify it. Objectives have a completion summary and spacing/separators; source links remain compact.

On source refresh, read-only catalog mission objectives reconcile by exact text. Exact matches keep progress; changed/new objectives start incomplete; removed objective definitions and their counters move into an archived_objectives field (additive schema-1 field, validated and included in backups). Existing IDs, mission status, custom entries, construction edits, notes and both profiles remain intact. Previous progress is available under a collapsed mission details section; review updated objectives even if a mission was marked complete. Never infer equivalence from similar wording. Older app versions will not retain the new archive field when they save, so prefer the new version and keep backups.

Source check at 2026-12-28T00:42:55.691Z: wiki revisions Quests 373385 / Hideout 373381, 536 missions, 69 construction levels, unlock metadata rechecked. Verified objective change: Gunsmith Master - Part 1 now specifies a black HK 416A5. EFT Ammo: 190 ammo rows re-fetched, numeric values unchanged; 13 headset comparisons rechecked against the unchanged graphic SHA-256 (original transcription date retained). Eleven map assets and eleven trader portraits re-downloaded/reconverted from the same reviewed source file selections; PNG hashes unchanged, attribution retained. Craft refresh helper smoke-tested against both modes in scratch output only; runtime will refresh on next launch. See [refresh report](data/refresh-report.json) for provenance and limitations. Community sources may lag patches; this is not certification that every recent game change is documented.

## Quest maps and trader navigation (v0.1.12)

Quest Map, Status and Wiki guide are on one coordinated action row (wrapping only when necessary). Wiki guide is a theme-styled button opening the original source URL. Contact mission views include a horizontally scrollable portrait strip for quick switching without returning Home; all contacts remain selectable independently of mission search. Switching updates the mission focus and transient tier scope, retaining progress and cached small portraits. All-missions remains paginated without the strip.

Quest-opened maps use the right mission-detail pane position/size, overriding a previous full-window map placement. Inline all-missions quests use a bounded detail-width fallback. The map is resizable after the initial placement and remembers that size within the session; the general map library retains its near-window default on a new session. The map toolbar is one horizontally scrollable row: map selection, Fit, Pan, Edit route, Routes and View. Routes contains saved-route/draft operations; View contains zoom/sensitivity, objectives, interaction help and creator attribution. Record actual popup layer IDs as map-owned, not only derived ComboBox IDs, so menu interactions do not dismiss the map. Inside-app outside clicks still minimize; external app focus loss still leaves it open. Offline asset limits, lazy decoding and saved-route validation are unchanged.

## Live map checklist and saved craft layout (v0.1.13)

Quest maps have an expandable left objective tab with a drawn horizontal chevron, sharing the exact mission checkbox/item-count renderer and the normal save queue. The panel edits the original profile entry by ID, not a copied checklist; context is bound to profile name so identical IDs in another mode cannot receive edits. The general map library has no quest tab. Sidebar visibility is session-only; progress remains persistent, and recovery/read-only states disable editing.

The tools bar slides vertically over 220 ms through egui animation, with unconstrained offscreen positioning rather than clipping/resizing. An up-chevron restore control remains available when hidden; outgoing controls are noninteractive. Repaints stop once the transition settles; there is no animation timer/polling at idle. Toolbar hidden preference stays persisted as before.

Crafts displays only one best recipe per station: per hour by default, with a toggle next to Update best crafts for per batch. Ranking, collapsed station names and station order are validated additive global Settings fields (craft_per_batch, craft_collapsed, craft_order), included in profile saves and backups. Older saves default to per-hour/all-expanded/alphabetical. Reorder using Drag to reorder or Up/Down buttons, within Standard/Event sections. Saved unavailable station names retain their ordering for later snapshots. These are presentation preferences only: no extra network requests, price calculations or refresh schedules were introduced.

Verification covers live map counter edits and cross-profile isolation, intermediate toolbar slide positions, craft ranking/card collapse UI, settings defaults/round-trip validation and station reordering. Native Windows visual/drag testing and manual backup/restore remain manual checks.
