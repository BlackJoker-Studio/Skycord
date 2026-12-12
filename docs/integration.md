# Discord integration – feasibility, status and limitations

> **Real-world status (as of v0.2.0-alpha.1):** Skycord v0.1.0 was installed with the Windows installer and the **launcher started successfully on a real Windows PC**. The **Discord integration itself has not yet been confirmed** on a real Discord client. Everything below about the integration is tested against a simulated Discord installation (asar archive, Electron mocks) and remains **experimental** until a real-client test is reported.

## How bridge v1 works

Electron looks for `resources/app` before `resources/app.asar`. Skycord adds a small `app/` folder next to Discord's untouched `app.asar`:

| File | Purpose |
| --- | --- |
| `package.json` | same `name`/`productName` as Discord's own (Electron derives the user-data folder from it, so logins and settings stay intact) |
| `index.js` | loader: inserts Skycord's CSS into `discord.com` windows, then starts the original app |
| `map.css` | versioned mapping from `--sky-*` tokens to Discord's CSS (revision 2 since v0.2.0) |
| `skycord.json` | paths to the compiled CSS, safe-mode flag and log file |

The loader never runs code in Discord's web page (no preload, no `executeJavaScript`), makes no network requests and never reads tokens, cookies or messages. Errors are logged and swallowed so Discord always starts. Theme changes apply live.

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
* backup record before any change; `app.asar` SHA-256 checked before and after
* a foreign `app/` folder (another client mod) is never touched
* read-only installs (e.g. Snap) are detected and left alone
* safe mode (launcher setting or `SKYCORD_SAFE_MODE=1`) starts Discord without Skycord
* *Remove integration* deletes the folder and restores the stock client and forgets the consent

## Terms of Service

Client modifications may violate Discord's terms. Skycord informs users before installing anything.
