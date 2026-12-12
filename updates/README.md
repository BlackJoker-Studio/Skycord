# Update channels

Installed Skycord apps (v0.2.0 and newer) poll these files:

| File | Contains |
| --- | --- |
| `stable.json` | newest stable release |
| `beta.json` | newest beta or stable release |
| `alpha.json` | newest alpha, beta or stable release |

They are written **only** by the *Publish update manifests* workflow after a maintainer publishes a tested release. Each entry points to a signed installer of that GitHub release; the app verifies the signature against the public key built into Skycord and rejects anything unsigned, tampered or older. Do not edit these files by hand.

A channel file that does not exist yet simply means "no update available".
