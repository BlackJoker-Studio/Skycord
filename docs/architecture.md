# Architecture

```
┌──────────────────────── Skycord-Core (private) ────────────────────────┐
│  Launcher (Tauri 2)                                                     │
│   React + TypeScript UI ── IPC (validated, CSP) ── Rust commands        │
│                                     │                                   │
│  skycord-core      settings (SQLite) · extensions · theme compiler ·    │
│                    sounds · update check · logging                      │
│  skycord-security  SHA-256 · Ed25519 verify · safe extraction · paths   │
│  skycord-discord   detection · asar reader · bridge v1 (exchangeable)   │
└──────────────┬──────────────────────────────────────────────────────────┘
               │ depends on (path, same commit in CI)
┌──────────────▼──────────── Skycord (public) ────────────────────────────┐
│  sdk/rust  manifests · validation · CSS checker · package validator     │
│  sdk/validator · sdk/schemas · sdk/types                                │
│  themes/ · plugins/ · soundpacks/ · docs/ · assets/                     │
└─────────────────────────────────────────────────────────────────────────┘
```

## Principles

* **Core independent of Discord's UI.** The core only produces data (settings, compiled CSS). Everything Discord-specific lives in the bridge, which carries its own version number and can be replaced without touching themes or settings.
* **One validation path.** Bundled and community extensions pass the same SDK validation; the public validator is identical to what the launcher runs.
* **Local only.** Data lives in the user's app-data folder (`%APPDATA%\BlackJoker\Skycord\data` on Windows). No telemetry; the only network access is the optional update check.
* **Reversible.** Every change to Discord's folder is consented, recorded and reversible; safe mode disables Skycord without uninstalling.

## Data folder

```
skycord.db            settings, extension records, sound settings (SQLite, migrations)
extensions/themes|plugins|soundpacks/<id>/
bridge/active-theme.css   compiled CSS read by the bridge
bridge/safe-mode          present while safe mode is on
backups/bridge-*.json     records of every integration change
logs/skycord.log.*        daily rotated logs (7 kept), bridge.log
```

## Planned components

* **Plugin engine:** Wasmtime host implementing the permission model from the SDK.
* **Marketplace:** static, reviewable package index in this repository, later a backend.
* **Update manager:** Tauri updater with signed artifacts, stable/beta channels, rollback.
