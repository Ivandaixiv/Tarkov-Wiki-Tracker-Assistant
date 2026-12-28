# Architecture

The executable owns an in-memory State and an exclusive operating-system file lock for its local data directory. egui renders only on input or requested redraws. There is no service, embedded browser, network client, or game integration.

State contains schema_version, selected_profile, and independent profiles. Each profile owns monotonically allocated entry IDs. Entries contain a mission/construction kind, manual status, location, free-form guide notes, and item requirements. Completing requirements does not automatically complete a mission.

Load and import validate schema version, profile selection, IDs, titles, and quantities. Files over 10 MB are refused. On edit the app serializes valid state to a new temporary file, flushes it, moves the previous main save to .bak, and renames the temporary file into place. This rotation is recoverable but is not a transactional database; crashes can leave intermediate files. Startup blocks editing if the main file is corrupt or missing with a backup present. A stale .tmp is preserved for manual review.

Exports use the same versioned format. Imports validate before persisting and only then replace the live state. A running application holds an fs2 file lock, released by the OS even after a crash. A second instance shows a startup error.

Application code uses manual data only. Future catalog data should live separately from player progress and carry source attribution, game version, and fetch date. Preserve stable identifiers and define migrations before adding catalog sync.

Platform target: Windows MSVC. Linux/macOS portability is not configured or verified. Packaging produces a portable ZIP. Installer support, signing, and clean-PC validation remain release work.

## Bundled wiki catalog
src/catalog.rs installs data/catalog.json into both profiles using stable source keys. New optional fields on saved entries deserialize old backups without changing schema version. Installation adds missing entries; it preserves existing objective definitions and completion flags. Objective checkboxes are saved independently from overall mission status. Raw source revisions, attribution, coverage, and refresh policy are documented in data/README.md. Runtime remains offline.

## Saved presentation and catalog metadata
State.settings contains appearance and validated text sizing with serde defaults for old backups. Catalog metadata now includes trader and map names identified in objective text. Installation refreshes only these metadata fields, preserving objective completion, recipes, notes, and statuses. scripts/catalog-metadata.cjs derives metadata from the saved source and is called during future wiki imports.

src/checklist_ui.rs groups missions and renders station cards. Station identity comes from stable catalog keys; level ordering is numeric. Map buttons open the user's browser without adding runtime network requests or embedding a browser engine. Exact objective locations and embedded map imagery are not implemented.

## Offline maps and trader cards (current behavior)
External-map-only behavior is superseded. src/map_viewer.rs displays embedded PNG assets from src/map_assets.rs. The viewer accepts a mission title, direction text, and suggested locations. Decoding runs in one worker with bounded dimensions/allocation and a bounded result channel. It requests a redraw on completion rather than polling. Only the selected decoded map and texture are retained; the texture is released on close. Image PNG support reuses an existing transitive dependency as a direct dependency, without additional decoder packages.

Mission navigation now starts with trader cards; selecting one shows mission cards. All missions / list remains available. Rendering is bounded to 18 mission cards or 50 list rows per page. UI selection and map cache are transient and never replace saved progress. Map world images are offline references; exact objective coordinates and automated pins remain outside current coverage.

## Unlock metadata and focused mission state
Optional tier and unlock_order fields are migrated from catalog metadata without replacing progress. Settings persists MissionSort and wheel_sensitivity with serde defaults; imported values are validated. scripts/import-unlocks.cjs refreshes mission infobox metadata and revision identifiers; scripts/catalog-metadata.cjs reapplies the saved metadata during normal catalog refreshes. Tier means wiki loyalty level; unlock_order is the wiki LL quests-completed threshold, not an invented graph depth. Exact dependency graphs and player availability remain outside current scope.

MissionView owns transient focus and closing state, reset on profile/trader navigation. Detail editing lives outside the card grid. egui animations request repaint only until the 160 ms focus transition settles. The map canvas uses the existing one-texture cache; wheel zoom changes its draw transform rather than decoding another image.

## Reference snapshots and objective counters
src/reference.rs loads data/reference/stats.json once on first tab access using OnceLock. It renders an original native armor-score table, bounded scatter plot, and headset bar comparisons. Ammo tables are paginated at 30 rows. No web runtime, runtime networking, extra image assets, or new dependencies are involved. Numeric source values and source limitations are retained; headset range/ambience values come from the site's graphic, kept separate from the different prose test results. Snapshot attribution and refresh instructions are in data/reference/ATTRIBUTION.md.

Objective adds optional quantity, collected, and found_in_raid fields with serde defaults. On catalog installation, explicit leading task counts are inferred conservatively from action phrases; weapon model numbers, decimal calibers, room numbers, and level milestones are not treated as quantities. Completed legacy checkboxes become full counters. Existing counter values are never reset by catalog refresh. Import validation rejects invalid counter targets, out-of-range values, and inconsistent completion flags. Counters are updated through bounded setters, and each UI row has a stable objective ID.

## Shared search and cached ammo label layout
src/search.rs owns the shared search widget ID, safe keyboard-to-search routing, and navigation reset. It requests focus while leaving egui text/paste events in place, so the editor consumes each character once. Focused TextEdit state, pointer presses, and app focus are checked to protect other editors and background windows. src/main.rs owns the query; reference views receive it instead of retaining a second search string. Navbar changes clear the query and release keyboard focus. Internal view navigation retains it.

src/theme.rs defines contrasting button visuals for both themes. Trader and caliber cards use native buttons over the full card area.

src/ammo_chart.rs computes point positions and label placements relative to its scrollable canvas. It caches font galleys and placement rectangles keyed by filtered rounds, canvas size, text size, and text color. All valid plotted points get a label; nearby labels are displaced without overlap, with connector lines preserving association. Tests validate all dataset labels at normal and large text sizes. The all-caliber canvas grows instead of hiding text. No new dependency, network request, map asset, save schema, or background animation is introduced.

## Fixed geometry and update lifecycle
Ammo axes now use fixed pixels per unit instead of fitting the current maximum into a fixed width. Axis limits grow in 100-damage and 20-penetration increments; normal damage spacing is unchanged when the 2400-damage outlier is added. Axis names and ticks remain explicit. The large chart scrolls horizontally and retains cached labels.

Hideout layout reserves the complete section rectangle and computes exact card positions, independent of egui Grid's content measurement or previous-frame cache. Each station gets a clipped child UI and a bounded internal ScrollArea. Active and fully completed stations are partitioned before rendering. Existing recipes, status, history, and undo remain intact.

src/updater.rs is an opt-in state machine: background prepare, verified ready, installer readiness handshake, save guard, then restart. scripts/prepare-update.ps1 reads only the configured repository's latest stable release and validates numeric version ordering, source URI, asset size/digest, ZIP paths/size, manifest/tag agreement, executable digest, and PE x64 architecture. scripts/install-update.ps1 waits for the exact parent, copies beside the target, keeps a backup, replaces and starts the app, and rolls back on replacement/startup failure. Only the just-launched update app/helper may be stopped after a startup timeout; no game or unrelated process is inspected or terminated.

Helpers are embedded in the executable and written to a unique temporary staging directory only when Update is clicked. PowerShell is launched hidden with structured arguments; no downloaded script is executed and no system execution policy is modified. Normal operation stays offline. During installer startup only, the UI checks its readiness/error signal at 100 ms intervals for at most 15 seconds; otherwise completion is event-driven. No profile schema changes or new dependencies were introduced.

The package script now includes release.json with the app version and SHA-256 executable digest. New update releases require the manifest; tag/version mismatches are rejected. Windows release downloads are kept separate from repository/source archives. The app version is bumped to 0.1.2, above the verified published v0.1.1 release.

## Startup confirmation, portrait cache, and bounded checkbox rows (v0.1.3)
Update controls live in Settings. The app starts one asynchronous metadata-only GitHub check per process launch. The shared updater state is polled from the main update lifecycle even while Settings is hidden. A valid newer release opens a confirmation window; Later dismisses it without downloading or starting an installer. Approval begins the existing validated preparation and save/restart path, with progress/error feedback. Metadata failures do not block startup and can be inspected/retried in Settings. No recurring launch polling is introduced.

The helper's CheckOnly switch exits before staging/downloading a release ZIP. The Rust wrapper does not probe the app folder for write permission during a metadata-only check. Download/preparation remains behind user confirmation, preserving the unsaved-data guard and rollback. The app and release manifest version are now 0.1.3.

src/traders.rs and generated src/trader_assets.rs embed 11 PNG portraits from data/traders/. Images retain source attribution and are capped at 160 pixels per axis. The existing PNG decoder is reused, with textures cached in the transient MissionView. Unknown/custom traders fall back to text. No runtime portrait network requests or new dependencies are added.

Semantic status fills/strokes are centralized in theme: Complete is green, Active is red, and Planned missions remain neutral. Construction cards use Active styling until every level is complete. Status text accompanies color. Checkbox rows reserve a separate icon cell and wrap a clickable, accessibility-linked text label into the remaining width. Padded scrolling content keeps the checkbox hit/paint area away from the clip edge; fixed construction-card geometry remains unchanged.

## Focused route workspace and simplified details (v0.1.4)
MapViewer now renders an always-available vector map bubble in the bottom-right of the app, independent of tab content. The workspace opens near the current viewport bounds and remembers its last rectangle in memory only. Pointer presses outside its window or in a different app UI layer minimize it; its own popups and the bubble are excluded. Application focus loss does not minimize it; only in-app outside clicks dismiss it. Closing the map pane behaves as minimize. Window geometry is never serialized, and a fresh MapViewer/context resets it next launch.

Minimization drops the texture while retaining the selected map, view transform, and drafts. A decode already running is allowed to complete via the bounded channel; hidden results are discarded. Restoring does not start a second overlapping decode. Normal idle operation uses no map polling or animation.

Profile.routes is an optional serde-defaulted array of named RoutePlan objects. Each stores a canonical map name and 2–256 normalized image points. Names and finite in-bounds coordinates are validated; routes are unique by map/name with a 64-route cap per profile. Existing saves load with empty routes. Explicit saves use the existing JSON/backup pipeline. Read-only recovery mode disables route saves/deletions and preference writes. Drafts and a bounded 16-step point history are transient per profile/map; normalized coordinates keep routes aligned during resize, zoom, and pan. The edit tool supports click-to-add, drag-to-move, right-click removal, undo, clear, saved-plan loading/replacement/deletion.

Checkboxes are now single measured full-row widgets with a reserved padded icon and text galley, not nested horizontal layouts. Their hit target and accessibility metadata cover the whole row. Icons are painted only when completely inside the clip region; text can wrap and scroll naturally. Notes/extra-requirement editors and redundant construction status controls were removed; legacy fields remain in the model/backups. Location is read-only. Focused detail frames and the shared search use available width. Background type-to-search routing is disabled while the map owns focus.

## Tiered mission workspace and minimal chrome (v0.1.5)
Trader mission grids are replaced by a stable left navigation list and focused objectives on the right. Active is a pinned flag and Complete moves items into a completed section. Neither flag means the default unmarked state; there is no Planned UI action. The legacy JSON token is preserved for backup compatibility. Tier/unlock ordering creates tier headings within active/default/completed groups; Alphabetical removes those tier headings. All missions remains a paginated inline list.

The left navigation uses fixed-height truncated rows with hover details and virtualization, so it retains all names without rendering every mission control. Immutable mission search metadata and base ordering are cached per profile/query/sort/trader, with explicit invalidation after restore and conservative rebuilding on profile/entry-count changes. Status partitioning remains live so pin/completion edits are immediately reflected. Catalog installation now uses a first-key-preserving hash index instead of repeatedly scanning all entries.

Search is a transient hidden control. Ctrl+F and the top-right button explicitly open it on any normal tab; unclaimed typing opens it only in mission browsing. Editing another text input or interacting with a focused map does not trigger it. Closing/navigation clears the query. The map and Settings controls share one bottom-right tools bar, with a centered hide action and a small restore control when hidden. Settings.toolbar_hidden defaults to false for old saves and is serialized in the existing project format.

Save status, path, export, restore and retry controls are now part of Settings. Only real data-recovery/save failures show a global notice. SaveQueue debounces rapid changes for 250 ms, flushes on close/update, prevents close with unsaved errors, and suspends repeated failed I/O until retry or a new edit. Rendering still updates immediately. Blocked recovery state never writes fallback/default data, even if transient toolbar visibility changes.

Global appearance is reapplied only when the saved theme/font size changes. Construction geometry is reserved for all items, but off-screen details are not built. Reference snapshots are sorted once, and query/caliber match sets are reused. Map and Settings icons are drawn once by the shared toolbar instead of duplicate bubble/navigation code. No new packages or network activity were introduced.

## Collapsible tiers, startup profiles, grouped contacts, and neutral depth (v0.1.6)
Tier rows now carry a stable section/tier key and render a collapse toggle while retaining virtualization. Collapsed children are omitted from the row model; pinned/open/completed tiers are independent. Collapse state resets with the contact/profile scope and is ignored by alphabetical navigation. Focused objectives remain selected even when their tier is folded.

Settings.startup_profile is a serde-defaulted name (PvP). State.apply_startup_profile chooses the configured profile at app launch, falling back to PvP or the first available profile. Runtime Profile-menu switches do not alter that preference. The profile array/order and both profiles' progress remain intact. Configuration is saved through the existing debounced/forced-save pipeline, and old saves remain readable.

The navbar contains Profile, main views, and Search. The shared bottom-right bar now has Home, Map, Settings and a centered hide action. Home resets only transient mission navigation/search and scrolls the contact menu back to the top while reusing cached metadata/portraits. The menu partitions the existing snapshot into regular traders (Prapor, Therapist, Fence, Skier, Peacekeeper, Mechanic, Ragman, Jaeger, Ref) and other contacts, including Lightkeeper/BTR Driver/custom contacts.

Mission rows and focused surfaces use neutral grays; colored status text/borders retain state meaning. Palette layers, rounded corners and six-point static shadows provide depth without animation, extra textures, or new dependencies. Contact-card textures, immutable search/sort caches and off-screen/virtual rendering remain unchanged.

## Map dismissal correction (v0.1.7, current rule)
Alt-Tab, clicking another application, and application focus loss keep the map open. Geometry-based and foreign-UI-layer dismissal paths both require the app to be focused. A real click elsewhere inside the app still minimizes it. Its own dropdowns and the map control are exceptions; explicit Home/Settings/close actions retain their intended behavior. Earlier blur-to-minimize notes are historical and superseded.

## Craft intelligence and navigation (v0.1.8)

Bottom-right navigation now includes Crafts, Profile and Search, plus the existing tools. An unframed down arrow hides the bar. Olive/charcoal/brass colors apply in both themes, retaining neutral mission surfaces and red/green statuses.

Crafts shows best gross margin per hour and batch per station. One asynchronous PvP/PvE refresh batch runs per launch; later updates are manual. Cached estimates survive offline launches. Fees, fuel, skill modifiers and player unlock eligibility are excluded; verify in game. See [development handoff](./DEVELOPMENT_HANDOFF.md) for pricing, networking and cache details.

## Mission details and source refresh (v0.1.11)

Missions navigation is a neutral clickable button: return to Traders from another mission view/page, with no action when already on Traders. Mission details use a single Status dropdown: Available is the default, Active keeps priority grouping, Complete keeps completed grouping. Selecting Active/Complete again clears it back to Available; explicitly choosing Available also clears status. Closing without choosing does not modify it. Objectives have a completion summary and spacing/separators; source links remain compact.

On source refresh, read-only catalog mission objectives reconcile by exact text. Exact matches keep progress; changed/new objectives start incomplete; removed objective definitions and their counters move into an archived_objectives field (additive schema-1 field, validated and included in backups). Existing IDs, mission status, custom entries, construction edits, notes and both profiles remain intact. Previous progress is available under a collapsed mission details section; review updated objectives even if a mission was marked complete. Never infer equivalence from similar wording. Older app versions will not retain the new archive field when they save, so prefer the new version and keep backups.

Source check at 2026-12-28T00:42:55.691Z: wiki revisions Quests 373385 / Hideout 373381, 536 missions, 69 construction levels, unlock metadata rechecked. Verified objective change: Gunsmith Master - Part 1 now specifies a black HK 416A5. EFT Ammo: 190 ammo rows re-fetched, numeric values unchanged; 13 headset comparisons rechecked against the unchanged graphic SHA-256 (original transcription date retained). Eleven map assets and eleven trader portraits re-downloaded/reconverted from the same reviewed source file selections; PNG hashes unchanged, attribution retained. Craft refresh helper smoke-tested against both modes in scratch output only; runtime will refresh on next launch. See [refresh report](../data/refresh-report.json) for provenance and limitations. Community sources may lag patches; this is not certification that every recent game change is documented.

## Quest maps and trader navigation (v0.1.12)

Quest Map, Status and Wiki guide are on one coordinated action row (wrapping only when necessary). Wiki guide is a theme-styled button opening the original source URL. Contact mission views include a horizontally scrollable portrait strip for quick switching without returning Home; all contacts remain selectable independently of mission search. Switching updates the mission focus and transient tier scope, retaining progress and cached small portraits. All-missions remains paginated without the strip.

Quest-opened maps use the right mission-detail pane position/size, overriding a previous full-window map placement. Inline all-missions quests use a bounded detail-width fallback. The map is resizable after the initial placement and remembers that size within the session; the general map library retains its near-window default on a new session. The map toolbar is one horizontally scrollable row: map selection, Fit, Pan, Edit route, Routes and View. Routes contains saved-route/draft operations; View contains zoom/sensitivity, objectives, interaction help and creator attribution. Record actual popup layer IDs as map-owned, not only derived ComboBox IDs, so menu interactions do not dismiss the map. Inside-app outside clicks still minimize; external app focus loss still leaves it open. Offline asset limits, lazy decoding and saved-route validation are unchanged.

## Live map checklist and saved craft layout (v0.1.13)

Quest maps have an expandable left objective tab with a drawn horizontal chevron, sharing the exact mission checkbox/item-count renderer and the normal save queue. The panel edits the original profile entry by ID, not a copied checklist; context is bound to profile name so identical IDs in another mode cannot receive edits. The general map library has no quest tab. Sidebar visibility is session-only; progress remains persistent, and recovery/read-only states disable editing.

The tools bar slides vertically over 220 ms through egui animation, with unconstrained offscreen positioning rather than clipping/resizing. An up-chevron restore control remains available when hidden; outgoing controls are noninteractive. Repaints stop once the transition settles; there is no animation timer/polling at idle. Toolbar hidden preference stays persisted as before.

Crafts displays only one best recipe per station: per hour by default, with a toggle next to Update best crafts for per batch. Ranking, collapsed station names and station order are validated additive global Settings fields (craft_per_batch, craft_collapsed, craft_order), included in profile saves and backups. Older saves default to per-hour/all-expanded/alphabetical. Reorder using Drag to reorder or Up/Down buttons, within Standard/Event sections. Saved unavailable station names retain their ordering for later snapshots. These are presentation preferences only: no extra network requests, price calculations or refresh schedules were introduced.

Verification covers live map counter edits and cross-profile isolation, intermediate toolbar slide positions, craft ranking/card collapse UI, settings defaults/round-trip validation and station reordering. Native Windows visual/drag testing and manual backup/restore remain manual checks.
