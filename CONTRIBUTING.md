# Contributing to Skycord

Thanks for helping! This repository contains everything that is public: the SDK, themes, plugins, soundpacks, documentation and branding. The core is closed source; bugs in it are reported here as issues.

## Ground rules

* Be kind – see the [Code of Conduct](CODE_OF_CONDUCT.md).
* No self-bots, automation of user actions, anti-detection tricks or anything that touches tokens or credentials. Such contributions are rejected.
* Do not use Skype logos, sounds or graphics, or other assets you have no rights to.

## Commits and versions

* Commit messages follow [Conventional Commits](https://www.conventionalcommits.org): `feat(sdk): …`, `fix(themes): …`, `docs: …`, `chore(ci): …`.
* Extensions and the SDK use [Semantic Versioning](https://semver.org).

## Branches

* `main` is always releasable and protected by CI.
* Work happens on `feat/…`, `fix/…` or `docs/…` branches and is merged through pull requests.

## Submitting an extension

1. Put it in its own folder under `themes/`, `plugins/` or `soundpacks/`, using an id in your own reverse-DNS namespace (e.g. `dev.yourname.my-theme`). The `skycord.` namespace is reserved.
2. Validate it: `cargo run -p skycord-validate -- themes/my-theme`.
3. Include a license (SPDX id in the manifest) and only assets you are allowed to share.
4. Open a pull request using the template.

## Development checks

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -p skycord-validate -- themes/* soundpacks/classic-tones plugins/examples/*
```
