# Tarkov Field Log

## Purpose and architecture
Windows-first, offline Escape from Tarkov mission and Hideout construction tracker.
Rust + eframe/egui native UI; no browser runtime, server, game-process integration, or background polling.
- src/main.rs: native interface and application lifecycle.
- src/model.rs: versioned profiles, entries, item requirements, validation, domain tests.
- src/storage.rs: local JSON persistence, backup rotation, validated imports, storage tests.
- docs/: product scope, design, architecture, decisions, and progress.

## Commands
- cargo run: development launch.
- cargo fmt: format Rust.
- powershell -NoProfile -File scripts/check.ps1: format, lint, tests, release check.
- powershell -NoProfile -File scripts/package.ps1: verify, build portable Windows ZIP.

## Rules
Keep dependencies minimal and preserve the native, event-driven architecture. Do not add networking, account login, telemetry, overlays, or process inspection without a scoped requirement.
Keep PvE and PvP progress separate. Validate every import before replacing state; preserve old saves and reject unknown schema versions. Never silently reset corrupted data.
Game data changes frequently: never present manually entered or unverified requirements as a current official catalog. Keep guides separate from player progress.
Run format, clippy with warnings denied, tests, and a release build after substantive changes; report unavailable checks honestly. Verify persistence and backup/restore manually on Windows.
Do not install dependencies, publish, push, or deploy without authorization. Dependency declarations are proposals until first authorized restore.
Commit Cargo.lock after the first authorized dependency resolution, then use locked builds for releases. Update relevant docs when behavior changes. Do not bloat these instructions.

## Map assets
Keep maps offline, lazy-loaded, and bounded to one active texture/decode. Minimize only on clicks elsewhere inside the focused app; Alt-Tab/app blur must keep the map open; keep map size and drafts session-only, and persist explicitly saved routes per profile using validated normalized coordinates. Regenerate assets only with explicit source review and preserve creator attribution. Map changes require decoding/dimension tests. Trader missions use virtualized tier/pin/completed navigation with focused objectives; the all-missions view remains paginated. Mission definitions are read-only.

After completing each feature, include copyable Git commands in the report. Providing commands does not authorize executing commits or pushes.

## Update releases
GitHub update checks are the scoped exception to offline runtime behavior. Run one metadata-only check per launch, with confirmation before download/install, and keep manual checking in Settings. Do not schedule recurring checks. Match Cargo.toml version, stable release tag, and the package script's release.json manifest. Verify downloads and preserve rollback; never change profile files in updater helpers. Run scripts/test-update.ps1 (also included in the check script) after updater changes. Do not publish a release without authorization.

Keep search hidden until requested; only mission browsing auto-routes unclaimed typing. Store tools-bar visibility in Settings. Coalesce progress saves, force them before close/restart, and never repeatedly retry failed writes on redraw.

Use the saved startup-profile preference (PvP default) on launch without altering either profile's progress. Tier collapse is transient per contact/profile; Home returns to the grouped Traders/Others menu. Keep mission surfaces neutral with restrained status accents and static depth.

Craft profitability is a scoped networking exception: one background refresh batch per launch for both modes, manual refresh only thereafter, no automatic retry/polling. Preserve cached results on failure; never write player profiles from the craft helper. Estimates exclude fees/fuel/skill adjustments and unavailable-price recipes. Run scripts/test-crafts.ps1 after pricing changes.
