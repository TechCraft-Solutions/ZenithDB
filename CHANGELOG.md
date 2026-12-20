# Changelog

All notable changes to ZenithDB are documented here.

## [Unreleased]

### Changed
- Release builds follow forge-ci v1.10 → v1.16.
- Android launcher icons moved into the app.

## [0.1.0] - 2026-12-20
### Added
- First Forge-era release: `forge-era` promoted to `master`.
- Release workflow, launchers and desktop entry.
- KomiStore-ready README and MIT license.
- Shared app icon, plus env docs for `FORGE_BUNDLE_ID` and the managed keys.
### Changed
- Thin shell delegates boot to the forge library; the Dioxus shell boots after the GPUI removal.
- Hub secrets wired and forge-ci bumped to v1.9; forge/nosql_orm re-pinned.
### Fixed
- Missing `new_connection` action.
