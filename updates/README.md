# Update channels

Installed Skycord apps (v0.2.0 and newer) poll these files:

| File | Contains |
| --- | --- |
| `stable.json` | newest stable release |
| `beta.json` | newest beta or stable release |
| `alpha.json` | newest alpha, beta or stable release |

They are written **only** by the *Publish update manifests* workflow after a maintainer publishes a tested release. Each entry points to a signed installer of that GitHub release; the app verifies the signature against the public key built into Skycord and rejects anything unsigned, tampered or older. Before a channel is updated, the workflow checks every installer once more: it must have a signature made with the key in [`updater-public-key.txt`](updater-public-key.txt) (key id `67568095C09BE04C`, the same key built into Skycord) for exactly this version, and it must match the release's `SHA256SUMS.txt`. Do not edit these files by hand.

These are **updater signatures** (minisign/Ed25519). They are not Windows Authenticode signatures; the installers are currently not Authenticode-signed, so Windows SmartScreen may warn.

A channel file that does not exist yet simply means "no update available".
