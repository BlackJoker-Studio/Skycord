# Roadmap

Versions follow [Semantic Versioning](https://semver.org). Each phase is a GitHub milestone. Everything not marked ✅ is planned or in progress and is labelled that way in the app.

## Repository model

| Repository | Visibility | Contents |
| --- | --- | --- |
| `Skycord` | public | SDK, themes, plugins, soundpacks, docs, branding, update channels, releases, issues |
| `Skycord-Core` | private | Rust core, Tauri launcher, Discord bridge, plugin runtime, release pipeline |

## v0.1.0 – first alpha ✅
Foundation, launcher, detection, experimental CSS bridge, Classic 2012, Classic Tones. Real Windows test: installer + launcher start confirmed.

## v0.2.0 – Classic Revival (alpha 1 in testing)
* ✅ **In-app updater** (Tauri 2): signed artifacts, channel manifests, progress, release notes, restart, optional auto-install, tray notice, data snapshot and recovery, downgrade protection
* ✅ Stabilisation: automatic restore of the integration after Discord updates, outdated-map detection, version single source, launcher polish
* ✅ Five official themes, map revision 2 (bubbles, compact view, timestamps, context menus, input)
* ✅ Theme Studio, soundpack creator with content checks
* ✅ WebAssembly plugin runtime (host API v1) with permissions, limits, auto-disable, developer mode, examples
* ✅ Dependency/licence checks, SBOM, third-party notices, AI-development disclosure
* ⏳ Real-PC verification on Windows: integration on live Discord, updater via NSIS
* ⏳ Stable 0.2.0 only after the real Windows test

## v0.3.0 – planned
* Bridge v2: sounds on Discord events within the privacy rules (startup, connection, unread/mention approximation – see [integration analysis](docs/integration.md))
* Classic emoticon pack (own artwork)
* Plugin host API v2 (`sounds` permission, more events)

## v0.4.0 – Marketplace (planned)
Public, reviewable package index in this repository, search, filters, compatibility checks, security labels, reporting; community package signing.

## Later
Linux and macOS builds of the launcher (detection already covers both; the updater supports AppImage).
