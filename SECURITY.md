# Security policy

## Reporting a vulnerability

Please **do not** open a public issue for security problems. Use GitHub's private reporting instead:
**Security → Report a vulnerability** in this repository. You will receive an answer within 7 days.

Please include affected version, steps to reproduce and impact. Extension packages that demonstrate a bypass of validation are very welcome.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x (alpha) | ✅ |

## Security model (summary)

* **No credentials:** Skycord never reads, stores or transmits Discord passwords, tokens, cookies or messages.
* **No telemetry, no ads.** The only network request is the optional update check against GitHub Releases.
* **Bridge v1 is CSS-only:** it inserts validated CSS into `discord.com` windows and never executes code inside the Discord page. `app.asar` is never modified; its SHA-256 is checked before and after installation.
* **Consent and restore:** Discord's folder is only changed after explicit consent, with a backup record; another client mod's files are never overwritten.
* **Extensions are data first:** themes cannot run code. Stylesheets reject remote URLs, `@import`, `image-set()`, escapes and legacy script vectors. Assets are inlined as data URIs.
* **Plugins** declare permissions; there is no permission for tokens, credentials, arbitrary files or processes. Execution will happen in a WebAssembly sandbox (planned).
* **Packages** are extracted with protection against path traversal, symlinks, zip bombs and unexpected file types; the `skycord.` id namespace is reserved.
* **Unsigned** third-party extensions are clearly labelled. Official release signing keys are never stored in any repository or in the client.
* **IPC:** the launcher validates every command on the Rust side and only accepts Discord paths that detection found; a strict Content Security Policy applies.

Compiled code is not claimed to be safe from reverse engineering.
