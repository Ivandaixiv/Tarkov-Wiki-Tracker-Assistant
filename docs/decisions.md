# Decisions

## Native Rust + egui
Chosen provisionally from the user's Rust preference and low-resource requirement. Native rendering avoids an embedded browser and JavaScript toolchain. The actual memory/CPU advantage must be measured. eframe handles the window/rendering; serde handles versioned JSON; directories locates per-user data; fs2 provides an OS-released exclusive lock.

## Local versioned JSON
The first increment has small, user-owned datasets and needs easy backups. JSON keeps storage inspectable and portable with few dependencies. Backup rotation limits accidental overwrite risk. SQLite should be reconsidered if query volume, catalog size, or transactional requirements justify it.

## Manual journal before catalog
No current, verified game data was provided. Do not invent task requirements or silently import a third-party catalog. A licensed data source and update policy are a separate decision. General guide text is explicitly advisory.

## Portable Windows distribution
Begin with a single executable ZIP. Users need no development runtime after packaging. Installer choice and code signing follow clean-PC validation. No toolchain or packages were installed during bootstrap.

## Current-state clarification
The manual-journal-first decision above records the initial bootstrap only. The app now bundles a wiki catalog and reference data. Use [the development handoff](DEVELOPMENT_HANDOFF.md), current source and current user instructions for present behavior. In v0.1.7 application blur no longer dismisses maps; only an outside click inside the focused app does.
