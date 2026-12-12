# Security policy

## Reporting a vulnerability

Please **do not** open a public issue for security problems. Use GitHub's private reporting instead:
**Security → Report a vulnerability** in this repository. You will receive an answer within 7 days.

Please include affected version, steps to reproduce and impact. Extension packages that demonstrate a bypass of validation are very welcome.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.2.x (alpha) | ✅ |
| 0.1.x (alpha) | ❌ – please update to 0.2.0-alpha.1 |

## Security model (summary)

* **No credentials:** Skycord never reads, stores or transmits Discord passwords, tokens, cookies or messages.
* **No telemetry, no ads.** The only network request is the optional update check against GitHub Releases.
* **Bridge v1 is CSS-only:** it inserts validated CSS into `discord.com` windows and never executes code inside the Discord page. `app.asar` is never modified; its SHA-256 is checked before and after installation.
* **Consent and restore:** Discord's folder is only changed after explicit consent, with a backup record; another client mod's files are never overwritten.
* **Extensions are data first:** themes cannot run code. Stylesheets reject remote URLs, `@import`, `image-set()`, escapes and legacy script vectors. Assets are inlined as data URIs.
* **Plugins** run in a Wasmtime sandbox: only host functions covered by declared permissions are linked, no WASI/files/network/processes, instruction budget and 32 MiB memory limit, CSS output validated, auto-disable after three failures. There is no permission for tokens or credentials.
* **Updates** are minisign-signed; the client verifies the signature and the signed version against the public key compiled into it (key id `67568095C09BE04C`), rejects unsigned, tampered and older builds, snapshots the database first, and contains no GitHub token. The private key exists only as a protected GitHub Actions secret. See [docs/updates.md](docs/updates.md).
* **Supply chain:** cargo-deny (licences, advisories, sources) and npm audit run in CI; every release ships a CycloneDX SBOM (Rust and npm) and the full third-party licence texts.
* **Packages** are extracted with protection against path traversal, symlinks, zip bombs and unexpected file types; the `skycord.` id namespace is reserved.
* **Unsigned** third-party extensions are clearly labelled. Official release signing keys are never stored in any repository or in the client.
* **IPC:** the launcher validates every command on the Rust side and only accepts Discord paths that detection found; a strict Content Security Policy applies.

Compiled code is not claimed to be safe from reverse engineering.
