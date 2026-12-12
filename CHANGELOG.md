# Changelog

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org).

## [Unreleased] – 0.1.0-alpha

### Added
- Extension SDK 0.1.0: manifest formats for themes, plugins and soundpacks (schema 1), validation rules, stylesheet checker, package validator and the `skycord-validate` CLI.
- JSON schemas and TypeScript type definitions for all manifests.
- Official theme **Classic 2012** and soundpack **Classic Tones** (sounds synthesised by a reproducible script, CC0-1.0).
- Example plugin manifest `dev.example.hello`.
- Official branding, design concepts and real alpha screenshots.
- Documentation: architecture, Discord integration (including limitations), formats, packaging.

### Launcher (closed source, shipped in releases)
- Tauri 2 launcher with German and English UI, theme manager with live preview, soundpack manager, plugin manager (validation only), Discord detection and launch, experimental CSS-only integration with consent, backup and restore, update check, diagnostics, logs, safe mode, repair, complete removal, system tray.
