# AI-assisted development

Skycord is developed with substantial help from an AI assistant (Claude by Anthropic). This document explains what that means, so users and contributors can judge the project accurately.

## What the AI does

* writes most of the source code, tests, CI workflows and documentation, following the maintainer's specifications;
* runs builds, linters and automated tests in a sandboxed Linux environment and fixes what fails;
* produces the real screenshots in this repository by running the launcher under a virtual display;
* manages commits, branches and pull requests on the maintainer's behalf.

## What humans do

* the maintainer (BlackJoker Studio) defines requirements, owns all design and release decisions, and approves releases;
* **real-hardware testing** – e.g. installing on Windows – is done by the maintainer; results are recorded in [docs/testing.md](docs/testing.md);
* all signing keys are created and held by the maintainer; the AI never sees private keys (they live only in protected GitHub secrets).

## Rules the project follows because of this

* **No invented results.** Test counts, benchmarks and compatibility claims in docs and release notes come from runs that actually happened. Anything not verified on real hardware is marked *experimental* or *planned*.
* **No unverifiable assets.** Logos and design concepts come from the maintainer; sounds are synthesised by a script in this repository.
* **Same review bar as human code.** Formatting, Clippy with warnings as errors, TypeScript strict mode, ESLint, unit and integration tests, dependency and license checks run in CI for every change.
* **Security-relevant code** (package extraction, signature checks, plugin sandbox, updater) is covered by negative tests that attempt the attack (path traversal, tampered updates, downgrades, undeclared plugin permissions, endless loops).

If you find behaviour that contradicts these docs, please report it – see [SUPPORT.md](SUPPORT.md).
