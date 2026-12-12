# Roadmap

Versions follow [Semantic Versioning](https://semver.org). Each phase is a GitHub milestone.
Everything not marked ✅ is planned or in progress and is labelled that way in the app.

## Repository model

| Repository | Visibility | Contents |
| --- | --- | --- |
| `Skycord` | public | SDK, themes, plugins, soundpacks, docs, branding, releases, issues |
| `Skycord-Core` | private | Rust core, Tauri launcher, Discord integration bridge, release pipeline |

The core consumes the public SDK by path (both repositories are checked out side by side in CI), so the extension interface is always the published one.

## Phase 1 – Foundation ✅
Rust workspaces, SDK crate and validator, security primitives (SHA-256, Ed25519 verification, safe extraction), SQLite settings, CI.

## Phase 2 – Launcher ✅
Tauri 2 launcher with German/English UI, settings, Discord detection, logs, diagnostics, safe mode, repair, complete removal, system tray, official branding.

## Phase 3 – Integration 🧪
Feasibility study and exchangeable bridge v1 (CSS-only, consent, backup, restore). Open: re-apply automatically after Discord updates; Windows field testing.

## Phase 4 – Classic Experience (in progress)
✅ Classic 2012 theme and the soundpack system. Planned: Classic 2009, Classic 2015, Classic Dark, Modern Classic; custom emoticon pack; playing sounds on Discord events.

## Phase 5 – SDK
Planned: WebAssembly (Wasmtime) plugin runtime with the permission model already defined in the SDK; plugin settings UI; developer mode.

## Phase 6 – Marketplace
Planned: public, reviewable package index in this repository (`index/`), search, filters, compatibility checks, security labels, reporting. A backend service can replace the static index later.

## Phase 7 – Release
Planned: security review, signed Windows installer, signed updates (stable/beta, later nightly) with rollback, `v0.1.0-alpha` release.

## Later
Linux and macOS builds (architecture is prepared; detection already covers both).
