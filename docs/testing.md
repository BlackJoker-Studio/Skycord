# Testing and verification status

## Real-hardware tests (performed by the maintainer)

| Date | Version | Platform | Result |
| --- | --- | --- | --- |
| 2026-12-12 | 0.1.0 | Windows (real PC) | Installer ran; **launcher started successfully**. Discord integration **not yet confirmed**. |

Real-client verification of the Discord integration and of the in-app updater on Windows is still open and part of the v0.2.0 alpha test.

## Automated tests (every CI run)

| Area | What is tested |
| --- | --- |
| SDK (public) | manifests, token rules, stylesheet attacks (remote URLs, `@import`, escapes, `</style>`), package validation, audio magic bytes, static plugin module checks |
| Core | storage migrations, snapshots and recovery, settings, extension install/upgrade/removal, `.skypkg` import, theme compilation, Theme Studio save/edit/export/re-import, soundpack creator incl. renamed-executable rejection, plugin integration incl. auto-disable |
| Security | path traversal, symlinks, zip bombs, Ed25519 signatures |
| Discord bridge | install/update/remove against a simulated installation, `app.asar` untouched, foreign mods never overwritten, loss after Discord update, outdated map revision; loader executed with a mocked Electron |
| Plugin sandbox | permissions enforced at link time, unknown imports (e.g. WASI) refused, fuel exhaustion, memory limit, traps, API version, CSS validation; public example plugins executed end to end |
| Launcher UI | localisation completeness (DE/EN, every SDK token labelled), no hard-coded UI text |
| Updates | manifest generator: channels, SemVer precedence, never downgrades, unsigned assets refused |

## End-to-end update test

`Skycord-Core/scripts/e2e-update/run.sh` builds two signed versions with a throwaway key, serves a local update channel and checks:

1. version A downloads, verifies, installs version B and restarts as B;
2. settings, sound settings and extensions are byte-for-byte unchanged; a pre-update snapshot exists;
3. a tampered artifact is rejected (signature) and nothing is replaced;
4. an older, genuinely signed build announced as newer is rejected (signed-version check).

**Result for v0.2.0-alpha.1 (2026-12-12, Linux, final release dependencies):** all four checks passed – `0.2.0-alpha.1 → 0.2.0-alpha.1.1` installed and restarted, user data unchanged with a pre-update snapshot, the tampered artifact was rejected by the signature check, and the old build announced as newer was rejected by the signed-version check. A manual run additionally confirmed the start-up banner, release notes and the progress display (%, MB, MB/s). The test runs on Linux (AppImage); the Windows installer path uses the same verification code but is installed by NSIS and still needs a real-PC run.
