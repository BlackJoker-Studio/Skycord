<p align="center">
  <img src="assets/branding/banner.png" alt="Skycord – Modern Discord. Classic Experience." width="100%">
</p>

<p align="center">
  <strong>Modern Discord. Classic Experience.</strong><br>
  A modding platform that brings the look and feel of classic 2009–2015 desktop messengers to the Discord desktop client.
</p>

<p align="center">
  <a href="https://github.com/BlackJoker-Studio/Skycord/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/BlackJoker-Studio/Skycord/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Status: Alpha" src="https://img.shields.io/badge/status-0.2.0--alpha.1-1f7fe0">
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

## Status – 0.2.0-alpha.1 "Classic Revival"

Tested on a real Windows PC so far: **v0.1.0 installs and the launcher starts.** The Discord integration has **not yet been confirmed** on a real Discord client – see [docs/testing.md](docs/testing.md).

| Feature | State |
| --- | --- |
| **In-app updates**: signed, stable/beta/alpha channels, progress (%, MB, speed), release notes, auto-restart, optional automatic install, tray notice, data snapshot | ✅ working (end-to-end tested on Linux; Windows installer path pending a real-PC run) |
| Launcher (Tauri 2, Rust, React): classic blue title bar, dark mode, responsive, German/English | ✅ working |
| Five official themes: Classic 2009, Classic 2012, Classic 2015, Classic Dark, Modern Classic | ✅ working |
| **Theme Studio**: edit every token with live preview, background image, save, import/export `.skypkg` | ✅ working |
| Soundpacks: preview, per-event volume, **create your own pack** with content-checked files | ✅ working |
| **Plugin runtime**: WebAssembly sandbox, permissions, CPU/memory limits, settings, auto-disable, developer mode | ✅ working |
| Discord detection, launch, diagnostics, logs, safe mode, repair, complete removal | ✅ working |
| Discord integration (CSS only, consent + backup + automatic restore after Discord updates) | 🧪 experimental, unconfirmed on real Discord |
| Playing sounds on Discord events | 🗓️ planned ([analysis](docs/integration.md#which-discord-events-could-trigger-sounds--analysis)) |
| Marketplace with public package index | 🗓️ planned |

### Updating

From v0.2.0 on Skycord updates itself (Update Center). **v0.1.0 cannot update itself** – install v0.2.0-alpha.1 over it once; settings and themes are kept. Details: [docs/updates.md](docs/updates.md).

## Screenshots of the current alpha

Real screenshots of the launcher as it runs today:

| Overview | Theme Studio | Plugins (developer mode) |
| --- | --- | --- |
| ![Launcher overview](assets/screenshots/v0.2-overview.png) | ![Theme Studio](assets/screenshots/v0.2-theme-studio.png) | ![Plugins](assets/screenshots/v0.2-plugins.png) |

| Update Center | Dark mode | Integration consent |
| --- | --- | --- |
| ![Update Center with download progress](assets/screenshots/v0.2-update-progress.png) | ![Dark mode](assets/screenshots/v0.2-dark.png) | ![Integration consent dialog](assets/screenshots/launcher-alpha-integration-consent.png) |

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
cargo run -p skycord-validate -- themes/classic-2012                 # validate like Skycord does
cargo run -p skycord-wat2wasm -- plugin.wat plugin.wasm              # build a WAT plugin
```

* [Theme format](docs/theme-format.md) – design tokens and validated stylesheets
* [Plugin format](docs/plugin-format.md) – manifest, permissions, dependencies
* [Soundpack format](docs/soundpack-format.md) – events and audio files
* [Packaging](docs/packaging.md) – `.skypkg` archives
* [Updates](docs/updates.md) – channels, signing, security
* [Testing status](docs/testing.md) and [AI-assisted development](AI_DEVELOPMENT.md)
* [Architecture](docs/architecture.md) and [Discord integration](docs/integration.md) – how it fits together, limitations included

## Repository layout

```
assets/       branding, design concepts, screenshots
docs/         public documentation
sdk/          Rust SDK crate, validator CLI, wat2wasm, JSON schemas, TypeScript types
themes/       official themes (Classic 2009, 2012, 2015, Dark, Modern Classic)
updates/      update channel manifests (written by CI after a release is approved)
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

Aktueller Stand: **0.2.0-alpha.1**. Neu: signierte In-App-Updates (Kanäle Stable/Beta/Alpha, Fortschrittsanzeige, automatischer Neustart, Datensicherung), fünf offizielle Themes, Theme Studio, eigene Soundpacks, WebAssembly-Plugin-Laufzeit mit Berechtigungen und Limits, klassische Titelleiste und Dark Mode. Auf einem echten Windows-PC bestätigt ist bisher: v0.1.0 installiert und der Launcher startet. Die Discord-Integration ist noch **nicht** an einem echten Discord bestätigt und bleibt experimentell. Von v0.1.0 einmalig manuell auf v0.2.0-alpha.1 aktualisieren; danach kommen Updates direkt über die App.

Skycord ist ein inoffizielles Projekt. Client-Modifikationen können gegen die Discord-Nutzungsbedingungen verstoßen. Skycord liest keine Tokens, Passwörter oder Nachrichten und sendet keine Telemetrie.
