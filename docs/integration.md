# Discord integration – feasibility, status and limitations

> **Real-world status (as of v0.2.0-alpha.2):** Skycord v0.1.0 was installed with the Windows installer and the **launcher started successfully on a real Windows PC**. The first real Windows test of v0.2.0-alpha.2 showed that the revision-1 bridge was never loaded (see below; fixed). The **revision-2 integration has not yet been confirmed** on a real Discord client. Everything below about the integration is tested against simulated Discord installations (asar archives, Electron mocks, a real Electron runtime with a stand-in app) and remains **experimental** until a real-client test is reported.

## How the bridge works (revision 2, since v0.2.0-alpha.2)

Electron searches `resources/` in this order: `app.asar`, then `app`, then `default_app.asar` ([Electron fuses documentation](https://www.electronjs.org/docs/latest/tutorial/fuses)).

> **Fixed in v0.2.0-alpha.2:** revision 1 (v0.1.0 – v0.2.0-alpha.1) assumed the opposite order and put its loader into `app/` *next to* `app.asar`. Electron never loaded it, so the integration showed as installed but themes had no effect. The first real Windows test found this. Skycord now reports that layout as *installed but inactive* and offers *Repair*; with automatic restore enabled it is migrated when Skycord or Discord is started from the launcher.

Revision 2 renames Discord's `app.asar` to `_app.asar` – the file content is not changed, its SHA-256 is recorded and verified – and places the loader where Electron looks:

* normally in `resources/app/`;
* if Discord's Electron has the fuse `OnlyLoadAppFromAsar` enabled, Electron only accepts a real archive, so the loader is packed into its own small `resources/app.asar` archive;
* if the fuse `EnableEmbeddedAsarIntegrityValidation` is enabled, or the fuses cannot be read, **nothing is installed**. Skycord reads the fuses from Discord's executable (read-only) and never works around such a protection.

The loader (folder or archive) contains:

| File | Purpose |
| --- | --- |
| `package.json` | same `name`/`productName` as Discord's own (Electron derives the user-data folder from it, so logins and settings stay intact) |
| `index.js` | loader: inserts Skycord's CSS into `discord.com` windows, then starts the original app |
| `map.css` | versioned mapping from `--sky-*` tokens to Discord's CSS (revision 2 since v0.2.0) |
| `skycord.json` | paths to the compiled CSS, safe-mode flag, log file and status file |
| `skycord-install.json` | layout and SHA-256 of the renamed original |

The loader never runs code in Discord's web page (no preload, no `executeJavaScript`), makes no network requests and never reads tokens, cookies or messages. Errors are logged and swallowed so Discord always starts. Theme changes apply live.

### Installed, loaded, working

Skycord distinguishes three states and shows them on the *Discord* page:

| State | Meaning | How Skycord knows |
| --- | --- | --- |
| installed | files are arranged so that Electron loads the loader | file layout, Electron fuses, loader version, original's checksum |
| loaded | the loader runs inside a started Discord | the loader writes a small status file (versions, process id, a heartbeat every 30 s) into Skycord's data folder |
| working | the current theme CSS was inserted into a `discord.com` window | the status file records the SHA-256 of the CSS it inserted; Skycord compares it with the current theme |

The status file contains no content and no user data. After every theme change Skycord waits a few seconds for a running Discord to report the new hash and shows an error if it does not. *Check* lists every step; *Repair* restores a working arrangement. "Working" means the CSS was inserted – whether every element looks as intended on the current Discord build still needs a manual check on a real client ([#3](https://github.com/BlackJoker-Studio/Skycord/issues/3)).

Verified with a real Electron 45 runtime and a stand-in app (Linux and Windows CI): revision 1 is not loaded; both revision-2 layouts load the loader, start the original under its own name (same user-data folder) and apply theme changes live.

## After Discord updates

On Windows, Discord installs every update into a new `app-x.y.z` folder, which drops the integration. Since v0.2.0 Skycord:

* detects this case (an older version folder still has the bridge, the current one does not) and shows it on the *Discord* page;
* remembers per installation that you consented, and **re-applies the integration automatically** when Skycord starts and when you press *Launch Discord* (setting *Restore the integration automatically after Discord updates*, on by default, only for installations you agreed to);
* treats a changed `map.css` revision as "outdated" so *Repair* and automatic restore update it.

## What CSS can do reliably – the classic design in detail

| Classic element | How | Reliability |
| --- | --- | --- |
| Colours, fonts, header/sidebar/surface colours, status colours | Discord CSS variables | **good** – variables are Discord's own theming interface |
| White content areas, blue header bars | variables + header class prefixes | variables good, header bars best-effort |
| Classic context menus | `[role="menu"]`, `[role="menuitem"]` (ARIA) | **good** |
| Classic message input | `[role="textbox"][contenteditable]` | **good** |
| Optional timestamps (`layout.showTimestamps`) | `time[id^="message-timestamp-"]` + style query | **good** |
| Compact / normal view (`layout.compact`) | `li[id^="chat-messages-"]` + style query | **good** |
| Chat bubbles (`layout.bubbles`) | `[id^="message-content-"]` + style query | **good** for incoming style |
| Round avatars | `[class*="avatar"]` | best-effort |
| Classic server navigation, hide server bar | `nav[class*="guilds_"]` | best-effort (hashed class names) |
| Chat background image (Theme Studio) | `ol[data-list-id="chat-messages"]` | best-effort |

Style queries (`@container style(--sky-…)`) need Chromium 111+, which current Discord builds ship.

### Not feasible with CSS – not faked

* **Different bubbles for your own vs. others' messages.** Discord's DOM does not mark own messages in a stable, CSS-addressable way. Outgoing bubble colours are used in the launcher preview only.
* **Nostalgic call windows.** Discord's call UI has no stable selectors; restyling it would break with every Discord update. Planned only together with a future, safer integration approach.
* **Moving or restructuring layout** (e.g. a three-column classic layout with a separate info panel). CSS can recolour and resize, not rebuild Discord's structure reliably. The launcher preview shows the design target.

## Which Discord events could trigger sounds – analysis

Skycord must not read messages, tokens or credentials and must not run code inside Discord's page. Within those rules:

| Event | Possible source without private data | Assessment |
| --- | --- | --- |
| Startup / Skycord started | loader start, window creation (main process) | **feasible** |
| Connection lost / established | main-process network state (`net.isOnline`) | **feasible** (approximation: device network, not Discord's gateway) |
| New message / mention | unread badge or window flash requested by Discord (`setBadgeCount`, overlay icon, `flashFrame`) – counts only, no content | **feasible as approximation**; cannot distinguish mention from message reliably |
| Incoming / outgoing / accepted / ended call | voice state lives in the page and native modules | **not feasible** without page scripts |
| Friend online / offline | presence data lives in the page | **not feasible** without reading private data |

Playing sounds also needs an audio context outside Discord's page (a hidden Skycord window in the main process). This is **planned** as bridge v2 and not part of v0.2.0. Until then, soundpacks are managed and previewed in the launcher.

## Safety measures

* installation only after explicit consent in the launcher, with the plan shown first
* backup record before any change; the original's SHA-256 checked before and after renaming
* a foreign `app/` folder, `app.asar` folder or `_app.asar` (another client mod) is never touched
* Discord's files are only renamed, never changed or deleted; if Discord is running and its files are locked, nothing is changed
* Discords with ASAR integrity validation are left alone
* read-only installs (e.g. Snap) are detected and left alone
* safe mode (launcher setting or `SKYCORD_SAFE_MODE=1`) starts Discord without Skycord
* *Remove integration* first renames the original back (so Discord can always start), then deletes Skycord's loader folder and forgets the consent

## Terms of Service

Client modifications may violate Discord's terms. Skycord informs users before installing anything.
