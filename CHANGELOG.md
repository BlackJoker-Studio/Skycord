# Changelog

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org).

## [Unreleased] – 0.2.0-alpha.3 (in development)

### Added
- SDK: `skycord_sdk::color` (colour parsing, WCAG contrast, contrast repair) and `skycord_sdk::palette` (derived `--sky-x-*` palette and contrast report) – theme engine 2.0.
- SDK: token `effect.gradients` (subtle classic gradients; needs `minSkycord` 0.2.0, supported from Skycord 0.2.0-alpha.3).
- `skycord-validate` prints a contrast report for themes; `--strict` fails text below 3:1. CI validates official themes with `--strict`.

### Changed
- All official themes reworked (0.3.0) and the SDK defaults ("Skycord Standard") tuned so that every theme passes the contrast check without warnings. Classic 2012 and Classic 2009 use subtle gradients.
- Docs: results of the first manual test on a real Discord client, theme engine 2.0, support levels.

### Added (earlier, 0.2.0-alpha.2)
- SDK: sound events `notification`, `user-joined`, `user-left` (need `minSkycord` 0.2.0).
- Classic Tones 0.2.0: synthesised sounds for the new events (CC0, deterministic).
- `themes/examples/my-first-theme`: documented starter theme.

### Fixed
- CI validates every folder that contains a `theme.json`, including examples.

## [0.2.0-alpha.1] – Classic Revival (in testing)

### Added
- **In-app updater** using the official Tauri 2 updater plugin: stable/beta/alpha channels from `updates/<channel>.json` in this repository, signed artifacts verified against the public key built into Skycord (`requireSignedVersion` against downgrade tricks), download progress in %, MB and MB/s, release notes, automatic restart, optional automatic installation, start-up check, tray notice, database snapshot before every update and automatic recovery.
- Release pipeline: signed draft releases, manifests published only after a maintainer publishes the release, never downgrading a channel.
- Four new official themes: Classic 2009, Classic 2015, Classic Dark, Modern Classic; Classic 2012 updated.
- SDK 0.2.0: tokens `color.titlebarText`, `color.chatBackground`, `layout.compact`, `layout.showTimestamps`, `layout.bubbles` (need `minSkycord` 0.2.0); audio content (magic-byte) checks; static WebAssembly plugin checks; `skycord-wat2wasm` tool; pre-releases now satisfy their release in compatibility checks.
- Plugin host API v1 with two runnable example plugins (`message-size`, `hello-skycord`).
- Docs: updates, plugin host ABI, integration feasibility (CSS limits, sound-event analysis), testing status, AI-assisted development.
- CI: cargo-deny licence/advisory checks, example plugin binary checks, manifest generator tests.

### Launcher (closed source, shipped in releases)
- Theme Studio, soundpack creator, WebAssembly plugin runtime with permissions, limits, auto-disable and developer mode.
- Classic blue title bar, classic scrollbars, dark mode, responsive layout, typing-dots loading animation, error dialogs, compact overview.
- Integration restored automatically after Discord updates (only where you consented), map revision 2.

### Known limitations
- The Discord integration is not yet confirmed on a real Discord client.
- Sounds are not yet played on Discord events.
- v0.1.0 cannot update itself; install v0.2.0-alpha.1 over it once.

## [0.1.0] – first alpha

### Added
- Extension SDK 0.1.0: manifest formats for themes, plugins and soundpacks (schema 1), validation rules, stylesheet checker, package validator and the `skycord-validate` CLI.
- JSON schemas and TypeScript type definitions for all manifests.
- Official theme **Classic 2012** and soundpack **Classic Tones** (sounds synthesised by a reproducible script, CC0-1.0).
- Example plugin manifest `dev.example.hello`.
- Official branding, design concepts and real alpha screenshots.
- Documentation: architecture, Discord integration (including limitations), formats, packaging.

### Launcher (closed source, shipped in releases)
- Tauri 2 launcher with German and English UI, theme manager with live preview, soundpack manager, plugin manager (validation only), Discord detection and launch, experimental CSS-only integration with consent, backup and restore, update check, diagnostics, logs, safe mode, repair, complete removal, system tray.
