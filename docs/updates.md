# Updates

Since **v0.2.0-alpha.1** Skycord updates itself from inside the app using the official Tauri 2 updater.

## For users

* **Update Center** (sidebar → *Updates*): check manually, read the release notes, install with one click. The download shows percent, MB and speed; Skycord restarts automatically afterwards.
* **On start** Skycord checks for updates (can be turned off). If one is available, a banner appears in the app and the tray icon shows *Install update vX …*.
* **Automatic installation** is optional and off by default.
* **Channels:** *Stable* (stable only), *Beta* (beta + stable), *Alpha* (everything). Alpha is the default during the alpha phase.
* **Your data stays:** settings, themes, plugins and soundpacks live in your user data folder (`%APPDATA%\BlackJoker\Skycord\data` on Windows), which installers never touch. No uninstall is needed.

### One-time switch from v0.1.0

v0.1.0 does not contain the updater yet, so it **cannot update itself**. Install v0.2.0-alpha.1 once by hand:

1. Download `Skycord_0.2.0-alpha.1_x64-setup.exe` from the [release](https://github.com/BlackJoker-Studio/Skycord/releases).
2. Run it – it upgrades the existing installation in place (same app id, same install folder). Do **not** uninstall first.
3. Your settings, themes and soundpacks are kept; all later versions arrive through the Update Center.

## How it works

```
tag v0.2.0-alpha.2 in Skycord-Core
  └─ release.yml (GitHub Actions, Windows)
       build NSIS installer → sign with TAURI_SIGNING_PRIVATE_KEY (GitHub secret)
       └─ DRAFT release in BlackJoker-Studio/Skycord: .exe + .exe.sig + SHA256SUMS
maintainer tests the draft on Windows → "Publish release"
  └─ publish-updates.yml (this repository)
       reads the .sig assets → writes updates/alpha.json (and beta/stable when applicable)
installed apps poll https://raw.githubusercontent.com/BlackJoker-Studio/Skycord/main/updates/<channel>.json
  └─ download → verify signature → back up database → install → restart
```

## Security

| Threat | Protection |
| --- | --- |
| Tampered or unsigned installer | Ed25519 (minisign) signature verified against the public key compiled into Skycord; failure aborts before anything is installed |
| Manifest pointing to an old, genuinely signed build (downgrade attack) | `requireSignedVersion`: the signed version inside the signature must match the announced version, and only newer versions are offered |
| Accidental downgrade by publishing an old release | manifest generator only ever moves a channel forward (SemVer precedence) |
| Leaked credentials | the client contains no GitHub token and no private key; the private signing key exists only as a protected GitHub Actions secret |
| Plain HTTP | production builds accept HTTPS endpoints only; the release workflow refuses insecure updater settings |
| Failed installation | the old version keeps running; the next start reports the failure and offers to restore the pre-update data snapshot |
| Database damaged after an update | Skycord automatically restores the newest pre-update snapshot (last five are kept in `backups/`) |

Signing key fingerprint (minisign key id): `67568095C09BE04C`.

## Limitations

* Windows installs updates through the NSIS installer in *passive* mode (a small progress window appears); Linux AppImage replaces the file in place. macOS is not supported yet.
* "Rollback" covers your **data** (automatic snapshot and restore) and failed installations (the previous version stays). Going back to an older *program* version means installing its installer from the releases page manually – the updater never downgrades on purpose.
