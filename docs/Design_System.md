# Design system

Native dark egui controls, readable contrast, and a compact desktop layout. Initial minimum window: 760 × 560; initial window: 1080 × 760. No game imagery, web fonts, animations, or asset downloads.

Top: identity, current profile, section tabs. Center: progress count, add/search controls, expandable entries with item counters and notes. Bottom: save status, real data path, backup controls. Display errors in text; never rely on color alone. Restore requires explicit confirmation.

Use standard keyboard-focusable widgets and wrapped requirement rows. Verify keyboard navigation, 100–200% Windows scaling, long notes, and small-window behavior before release. egui screen-reader accessibility has not been evaluated.

## Appearance and station cards
Added a Settings tab for saved Light/Dark mode and text sizing from 12 to 26 points. Older saves receive defaults. UI text styles scale without repeatedly scaling the existing style.

Missions now group by trader with alphabetical names. Map and mission-guide buttons open external wiki pages. Embedded maps and exact objective markers remain pending; external links are the current implementation. Construction uses responsive one-to-three-column cards, first unfinished level, a completion checkbox, Max level, retained recipes, and completion correction history.

## Trader cards and embedded maps
The mission landing view uses responsive trader cards with progress counts. Selecting a trader displays mission cards. Each card offers completion, built-in map access, and expandable objectives/notes. A separate All missions / list switch retains list browsing. Cards and lists are paginated to keep rendering bounded.

The resizable map window shows local reference artwork, mission directions, location selection, Fit map, zoom, and scroll panning. It uses one texture and releases it on close. Native images are capped at 2048 pixels per axis; full-resolution external artwork is linked for attribution. These are reference maps with no inferred objective pins.

## Mission focus and sort behavior
Mission cards are fixed summary buttons. Focus moves details outside the grid into a dedicated pane with compact mission navigation; no card expands against a neighboring card. Focus changes and returns use a short 160 ms fade/slide, without an idle animation loop. All missions / list is retained.

Default trader sorting uses the source's loyalty tier and completed-quests-at-tier requirement. An Alphabetical option is saved. Unknown tiers are explicitly labeled. Maps has its own navbar button, wheel zoom is cursor anchored, drag pans, and saved wheel sensitivity is available in Settings and the map window.

## Reference and counted-objective design
Ammo & headsets is a separate navbar tab with table, scatter-plot, and headset subviews. Armor comparison uses a numeric 0–6 heat scale with visible values, so interpretation does not depend on color alone. Missing source values are displayed as em dashes. Headset range is approximate and ambience is explicitly an ordinal 1–5 rating.

Quantitative mission rows place a strong current/target value first, followed by small minus/plus controls with tooltips and disabled bounds. The objective text follows. Other objectives retain native checkboxes. Found in raid appears as a small muted text label to remain visible in both light and dark mode without dominating the card. Focused mission panels and the all-missions list share these controls.

## Clear controls, card navigation, and visible chart labels
Use contrasting button fills, one-pixel borders, generous padding, and explicit selected/hover states in both themes. Navbar tabs are visible buttons. Trader cards are whole-card actions, like mission and caliber cards.

One navbar search field serves the current view. Typing outside an editor focuses it; do not steal typing from editable fields. Switching navbar tabs clears search. Keep search when selecting a trader, focusing a mission, switching reference subviews, or choosing a caliber.

Caliber selection uses a compact grid (up to six columns) with a separate All calibers button and a Caliber menu return action. Ammo names are drawn directly on the scatter plot. Collision-spaced labels have thin connector lines. Large comparison sets scroll rather than dropping names; one caliber remains compact.

## Fixed chart and construction layout
Show labeled X (total damage) and Y (penetration) axes with a consistent linear unit scale. Outliers extend the chart sideways; they must not change the pixel distance between ordinary ammunition points.

Construction cards are exactly 340 pixels high with equal column widths. Header/current level/completion stay above a bounded details scroller. All recipe/history content remains clipped to its own card. Fully complete stations move into a separate Completed section with Max level and reopening controls.

Update is a visible navbar action. Its tooltip explains download/install/restart. Status text reports checking, verified readiness, save errors, and helper failure. Do not add automatic checks or continuous idle animation.

## Status and portrait treatment
Complete mission/construction cards use muted green fills, borders, and labels. Active missions and unfinished construction cards use red. Planned missions stay neutral, and textual statuses preserve meaning without relying on color. Trader cards include small local portraits with progress summaries and remain whole-card click targets.

Scrollable checkbox rows have a reserved icon cell, a wrapping label, and inner padding. Clicking the label toggles the same checkbox; the icon remains inside the viewport at narrow widths and large text sizes. Fully completed station cards remain in Completed.

Updates moved from the navbar to Settings. A metadata-only launch check may show an Update available prompt, with Update and restart / Later. Downloads begin only after approval. Checking errors do not interrupt launch, and approval shows progress/error feedback.

## Focused map and route controls
The in-app bottom-right folded-map bubble opens/restores a resizable near-full-window workspace. Click elsewhere inside the focused app, click another in-app UI window, or close the pane to minimize. Alt-Tab and external applications leave it open. Remember size for the current session only. Retain drafts and view transform while minimized, but free the map texture. Keep the map graphic proportional rather than stretching geography.

Route overlays use an outlined amber line with numbered waypoints. Pan and Edit route are separate tools. Saved routes have names and map/profile scope. Save route explicitly persists changes; unsaved drafts are session-only. Route controls wrap with window width and the canvas consumes the remaining space.

Mission/construction details show status where applicable, location, source, and objectives. Remove personal-note and extra-requirement forms. Checkbox icon/text share a measured row with internal padding; do not paint half an icon at a scroll boundary. Focused detail frames fill their allotted width.

## Minimal workspace chrome and grouped mission navigation
Remove Maps and Settings from the top navbar. Put Search at the top right, hidden until explicitly opened or mission-area typing begins. Put map and gear controls in a compact bottom-right bar with Hide bar in its center; retain a small Show tools control and persist the hidden preference.

Selecting a trader shows lightweight mission rows on the left and one objective focus panel on the right. Active/pinned missions precede default missions, completed items have their own expandable section, and tier headings are used only in tier sorting. Alphabetical sorting keeps status grouping while removing tier headings. There is no Planned action and no mission creation/editor form. Active and Complete are toggles; turning either off returns to the default state.

Save/backup controls belong in Settings, with only genuine failures surfacing outside it. List virtualization, bounded row heights and truncated names prevent overlapping mission rows; the focus area keeps full titles and objectives readable.

## Neutral depth and profile navigation
Use a slightly lifted gray surface per mission row and focus area. Avoid a blue wash over the whole mission section. Distinguish background, panel, hover and selected layers with small luminance steps, thin borders and quiet static shadows. Retain green/red as status accents and do not introduce distracting motion.

Profile is a navbar menu; Search belongs alongside navigation. Settings exposes a Startup profile choice, defaulting to PvP, with clear next-launch wording. Home in the bottom-right bar returns to the contact menu. That menu has separate Traders and Others headings. Keep hide centered under the three quick-action icons.

Tier headers show expansion arrows and are clickable at the full row width. Collapse affects only that status section/tier and does not dismiss the objective focus. Alphabetical mode has no tier folding. Collapse is session-local, while startup profile and toolbar visibility are user preferences.

## Map dismissal correction (v0.1.7, current rule)
Alt-Tab, clicking another application, and application focus loss keep the map open. Geometry-based and foreign-UI-layer dismissal paths both require the app to be focused. A real click elsewhere inside the app still minimizes it. Its own dropdowns and the map control are exceptions; explicit Home/Settings/close actions retain their intended behavior. Earlier blur-to-minimize notes are historical and superseded.

## Craft intelligence and navigation (v0.1.8)

Bottom-right navigation now includes Crafts, Profile and Search, plus the existing tools. An unframed down arrow hides the bar. Olive/charcoal/brass colors apply in both themes, retaining neutral mission surfaces and red/green statuses.

Crafts shows best gross margin per hour and batch per station. One asynchronous PvP/PvE refresh batch runs per launch; later updates are manual. Cached estimates survive offline launches. Fees, fuel, skill modifiers and player unlock eligibility are excluded; verify in game. See [development handoff](./DEVELOPMENT_HANDOFF.md) for pricing, networking and cache details.

## Simplified navigation (v0.1.9)

The bottom-right toolbar is one text-only row: Home, Profile, Missions, Guide, Search, Map, Settings, followed by a drawn downward hide arrow. Guide is a dropdown containing Hideout, Ammo & headsets and Crafts; there is no standalone Field Guide page/message. A drawn upward arrow restores the hidden toolbar. Arrows use painter geometry instead of font glyphs, with no square button frame. At narrow widths or large text the row scrolls horizontally instead of wrapping; the hide arrow remains outside that scroll area. Existing profile separation, saved toolbar visibility and map-focus behavior are unchanged.

## Craft guide and mission controls (v0.1.10)

Crafts separates Standard stations from Event stations (Christmas/holiday/event names), with full-width station panels, labeled per-hour and per-batch rankings, prominent margins and collapsed price/unlock details. Snapshot age is human-readable; pricing assumptions/source remain available in a collapsed panel. Classification is local display logic, not a claim that an event is currently active; sections only show priced recipes supplied by the snapshot. Refresh and estimate semantics are unchanged.

Profile and Search are removed from global navigation. The Traders/Home mission controls offer a PvP/PvE mode menu beside Traders and All missions; this menu is absent in all-missions and individual-contact views. Search is available across mission views beside those same controls. Existing hidden search, Ctrl+F, unfocused typing-to-search and tab reset behavior are preserved. Startup uses the saved startup preference (PvP default); switching mode does not change that preference or either profile progress. Tier rows retain virtualization and transient collapse state, with full-width framed olive/brass headers, drawn chevrons, pointer cursor and expand/collapse tooltips.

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
