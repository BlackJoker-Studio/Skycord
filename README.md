<p align="center">
  <img src="assets/branding/banner.png" alt="Skycord – Modern Discord. Classic Experience." width="100%">
</p>

<p align="center">
  <strong>Modern Discord. Classic Experience.</strong><br>
  A modding platform that brings the look and feel of classic 2009–2015 desktop messengers to the Discord desktop client.
</p>

<p align="center">
  <a href="https://github.com/BlackJoker-Studio/Skycord/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/BlackJoker-Studio/Skycord/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Status: Alpha" src="https://img.shields.io/badge/status-alpha%200.1.0-1f7fe0">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%2F11-1f7fe0">
  <img alt="SDK license" src="https://img.shields.io/badge/SDK-MIT-2fb344">
</p>

> [!IMPORTANT]
> Skycord is an **unofficial** project and is not affiliated with, endorsed by or connected to Discord Inc.
> Modifying the Discord client may violate [Discord's Terms of Service](https://discord.com/terms). Use it at your own risk.
> Skycord never reads tokens, passwords or messages, sends no telemetry and does not automate any user actions.

**Deutsch:** Eine deutsche Kurzbeschreibung findest du [weiter unten](#deutsch).

---

## What Skycord is

Skycord is **not** a separate messenger and **not** a Discord clone. It consists of:

| Part | Where | License |
| --- | --- | --- |
| Skycord core, desktop launcher, Discord integration bridge | private repository (`Skycord-Core`) | proprietary |
| Extension SDK (Rust crate, JSON schemas, TypeScript types, validator) | [`sdk/`](sdk) | MIT |
| Official and example themes | [`themes/`](themes) | MIT |
| Example plugins | [`plugins/`](plugins) | MIT |
| Soundpacks and their generator | [`soundpacks/`](soundpacks) | CC0-1.0 |
| Documentation | [`docs/`](docs) | CC-BY-4.0 |
| Branding | [`assets/branding/`](assets/branding) | see [assets/README.md](assets/README.md) |

Community developers can build and publish themes, plugins and soundpacks with the public SDK alone – no access to the core is needed.

## Status – Alpha 0.1.0 (in development)

| Feature | State |
| --- | --- |
| Desktop launcher (Tauri 2, Rust, React) with German and English UI | ✅ working |
| Theme manager: live preview, import (`.skypkg`, `.zip`, folder), validation, restore default | ✅ working |
| Official theme **Classic 2012** | ✅ working |
| Soundpack manager: preview, per-event volume, mute, import | ✅ working |
| Official soundpack **Classic Tones** (synthesised, CC0) | ✅ working |
| Discord installation detection and "Launch Discord" | ✅ working |
| Diagnostics, logs, safe mode, repair, complete removal | ✅ working |
| Discord integration bridge (CSS only, consent + backup + restore) | 🧪 experimental |
| Playing sounds on Discord events | 🗓️ planned |
| Plugin execution (WebAssembly sandbox) – plugins can already be installed and validated | 🗓️ planned |
| Marketplace with public package index | 🗓️ planned |
| Signed automatic updates with rollback (update *check* already works) | 🗓️ planned |

No binary release has been published yet. The first alpha build will appear under [Releases](https://github.com/BlackJoker-Studio/Skycord/releases) once the Windows installer has been tested.

## Screenshots of the current alpha

These are real screenshots of the launcher as it runs today:

| Overview | Themes with live preview | Integration consent |
| --- | --- | --- |
| ![Launcher overview](assets/screenshots/launcher-alpha-overview.png) | ![Theme manager](assets/screenshots/launcher-alpha-themes.png) | ![Integration consent dialog](assets/screenshots/launcher-alpha-integration-consent.png) |

## Design concepts

> [!NOTE]
> The following images are **design concepts**, not screenshots. They define the visual direction; version numbers, names and figures shown in them are illustrative only.

| Launcher concept | Classic 2012 concept |
| --- | --- |
| ![Launcher design concept](assets/previews/launcher-concept.png) | ![Classic 2012 design concept](assets/previews/classic-2012-concept.png) |

## Build extensions

```bash
git clone https://github.com/BlackJoker-Studio/Skycord
cd Skycord
cargo run -p skycord-validate -- themes/classic-2012   # validate like Skycord does
```

* [Theme format](docs/theme-format.md) – design tokens and validated stylesheets
* [Plugin format](docs/plugin-format.md) – manifest, permissions, dependencies
* [Soundpack format](docs/soundpack-format.md) – events and audio files
* [Packaging](docs/packaging.md) – `.skypkg` archives
* [Architecture](docs/architecture.md) and [Discord integration](docs/integration.md) – how it fits together, limitations included

## Repository layout

```
assets/       branding, design concepts, screenshots
docs/         public documentation
sdk/          Rust SDK crate, validator CLI, JSON schemas, TypeScript types
themes/       official themes (Classic 2012)
plugins/      example plugins
soundpacks/   official soundpacks and the generator script
```

## Contributing, security, support

* [CONTRIBUTING.md](CONTRIBUTING.md) – Conventional Commits, how to submit extensions
* [SECURITY.md](SECURITY.md) – report vulnerabilities privately
* [SUPPORT.md](SUPPORT.md) – where to ask for help
* [ROADMAP.md](ROADMAP.md) and [CHANGELOG.md](CHANGELOG.md)

---

## Deutsch

Skycord bringt das Gefühl klassischer Desktop-Messenger (2009–2015) in den Discord-Desktop-Client – als erweiterbare Modding-Plattform mit proprietärem Core und offenem SDK. Dieses öffentliche Repository enthält SDK, Themes, Plugins, Soundpacks, Dokumentation und Branding; Core, Launcher und Integrationslogik liegen im privaten Repository.

Aktueller Stand: **Alpha 0.1.0 in Entwicklung**. Launcher, Theme-Manager mit Live-Vorschau, Soundpack-Verwaltung, Discord-Erkennung und Diagnose funktionieren; die Discord-Integration ist experimentell (nur CSS, mit Zustimmung, Sicherung und Wiederherstellung). Plugin-Ausführung, Marketplace und automatische Updates sind geplant.

Skycord ist ein inoffizielles Projekt. Client-Modifikationen können gegen die Discord-Nutzungsbedingungen verstoßen. Skycord liest keine Tokens, Passwörter oder Nachrichten und sendet keine Telemetrie.
