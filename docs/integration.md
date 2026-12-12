# Discord integration – feasibility and limitations

## How bridge v1 works

Electron looks for `resources/app` before `resources/app.asar`. Skycord adds a small `app/` folder next to Discord's untouched `app.asar`:

| File | Purpose |
| --- | --- |
| `package.json` | same `name`/`productName` as Discord's own (Electron derives the user-data folder from it, so logins and settings stay intact) |
| `index.js` | loader: inserts Skycord's CSS into `discord.com` windows, then starts the original app |
| `map.css` | versioned mapping from `--sky-*` tokens to Discord's CSS variables |
| `skycord.json` | paths to the compiled CSS, safe-mode flag and log file |

The loader never runs code in Discord's web page (no preload, no `executeJavaScript`), makes no network requests and never reads tokens, cookies or messages. Errors are logged and swallowed so Discord always starts. The CSS file is watched, so theme changes apply live.

## Safety measures

* installation only after explicit consent in the launcher, with the plan shown first
* backup record before any change; `app.asar` SHA-256 checked before and after
* a foreign `app/` folder (another client mod) is never touched
* read-only installs (e.g. Snap) are detected and left alone
* safe mode (launcher setting or `SKYCORD_SAFE_MODE=1`) starts Discord without Skycord
* *Remove integration* deletes the folder and restores the stock client

## Known limitations

* **Discord updates** install into a new `app-x.y.z` folder on Windows, which removes the integration. The launcher shows it as not installed; *Install integration* or *Repair* re-applies it. Automatic re-application is planned.
* **CSS only:** colours, fonts, radii and avatars follow the theme; Discord's layout is not restructured. The full classic layout shown in the launcher preview and the design concept is the long-term target, not what 0.1 delivers inside Discord.
* **Variable names change.** Discord renames CSS variables occasionally; `map.css` lists old and new names and is the only file that needs updating.
* **Sounds on Discord events** need a renderer hook and are planned.
* **Terms of Service:** client modifications may violate Discord's terms. Skycord informs users before installing.
* Tested automatically against a simulated installation (asar archive and Electron mocks). Field testing on Windows 10/11 is part of Phase 3.
