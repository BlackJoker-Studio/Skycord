# My First Theme (example)

A documented starter theme for Skycord ≥ 0.2.0. It is an example, not a bundled theme.

## Use it

1. Copy this folder and give it a new name, e.g. `sunny-blue`.
2. In `theme.json` change at least `id` (your own namespace, e.g. `dev.yourname.sunny-blue`), `name`, `author` and `description`.
3. Validate it from a terminal: `cargo run -p skycord-validate -- path/to/sunny-blue`. All problems are listed at once with line numbers.
4. Install it: Skycord → *Themes* → *Import folder …*, then preview and activate it. To update it, edit the files and install the folder again.

## Files

| File | Purpose |
| --- | --- |
| `theme.json` | id, name, author, version, description, compatibility (`minSkycord`), appearance and design tokens (colours, typography, layout) |
| `theme.css` | optional stylesheet using the `--sky-*` variables |
| `preview.png` | optional preview image (png/jpg/webp) – add a `"preview": "preview.png"` entry |

All tokens with types and defaults: [docs/theme-format.md](../../../docs/theme-format.md). Tokens you leave out use the documented default.

Themes are data, never code: JavaScript is never executed, remote URLs and `@import` are rejected.

---

**Deutsch:** Ordner kopieren, `id`/`name`/`author` in `theme.json` ändern, mit `cargo run -p skycord-validate -- <ordner>` prüfen und in Skycord unter *Themes → Ordner importieren …* installieren.
