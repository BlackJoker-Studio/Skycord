# Theme format (schema 1)

A theme is **data, never code**: a `theme.json` manifest with design tokens and an optional, validated stylesheet. JSON schema: [`sdk/schemas/theme.schema.json`](../sdk/schemas/theme.schema.json).

```
my-theme/
├── theme.json        required
├── theme.css         optional, validated
├── preview.png       optional (png/jpg/webp)
└── img/…             optional assets referenced from theme.css
```

## Manifest

```json
{
  "schema": 1,
  "id": "dev.yourname.ocean",
  "name": { "en": "Ocean", "de": "Ozean" },
  "version": "1.0.0",
  "author": "Your Name",
  "license": "MIT",
  "minSkycord": "0.1.0",
  "appearance": "light",
  "description": "Calm blue messenger look.",
  "tokens": { "color.accent": "#1f7fe0", "radius.bubble": "10px" },
  "stylesheet": "theme.css",
  "soundpack": "skycord.classic-tones"
}
```

* `id` – lowercase reverse-DNS, 3–64 chars. `skycord.*` is reserved for official extensions.
* `name`, `description`, `tagline` – plain string or `{ "en": …, "de": … }`.
* Unknown fields and unknown tokens are rejected, so typos surface immediately.
* `soundpack` is only a suggestion; the user decides.

## Tokens

Each token compiles to a CSS custom property. Tokens you leave out use the default.

<!-- tokens:start -->
| Token | CSS variable | Type | Default |
| --- | --- | --- | --- |
| `color.background` | `--sky-color-background` | color | `#ffffff` |
| `color.surface` | `--sky-color-surface` | color | `#f4f7fa` |
| `color.surfaceAlt` | `--sky-color-surface-alt` | color | `#e6edf3` |
| `color.sidebar` | `--sky-color-sidebar` | color | `#eef3f7` |
| `color.titlebar` | `--sky-color-titlebar` | color | `#d9e6f0` |
| `color.titlebarText` | `--sky-color-titlebar-text` | color | `#1f2a33` |
| `color.chatBackground` | `--sky-color-chat-background` | color | `#ffffff` |
| `color.text` | `--sky-color-text` | color | `#1f2a33` |
| `color.textMuted` | `--sky-color-text-muted` | color | `#5d6b77` |
| `color.link` | `--sky-color-link` | color | `#0b6fb3` |
| `color.accent` | `--sky-color-accent` | color | `#1688d6` |
| `color.accentText` | `--sky-color-accent-text` | color | `#ffffff` |
| `color.border` | `--sky-color-border` | color | `#c5d3de` |
| `color.selection` | `--sky-color-selection` | color | `#cfe6f7` |
| `color.bubbleIn` | `--sky-color-bubble-in` | color | `#ffffff` |
| `color.bubbleInText` | `--sky-color-bubble-in-text` | color | `#1f2a33` |
| `color.bubbleOut` | `--sky-color-bubble-out` | color | `#dff1fc` |
| `color.bubbleOutText` | `--sky-color-bubble-out-text` | color | `#1f2a33` |
| `color.statusOnline` | `--sky-color-status-online` | color | `#5cb531` |
| `color.statusIdle` | `--sky-color-status-idle` | color | `#f4b400` |
| `color.statusDnd` | `--sky-color-status-dnd` | color | `#d93a3a` |
| `color.statusOffline` | `--sky-color-status-offline` | color | `#9aa7b2` |
| `color.danger` | `--sky-color-danger` | color | `#c62f2f` |
| `font.family` | `--sky-font-family` | font | `"Segoe UI", Tahoma, Arial, sans-serif` |
| `font.size` | `--sky-font-size` | length | `13px` |
| `font.sizeSmall` | `--sky-font-size-small` | length | `11px` |
| `radius.avatar` | `--sky-radius-avatar` | length | `50%` |
| `radius.bubble` | `--sky-radius-bubble` | length | `6px` |
| `radius.control` | `--sky-radius-control` | length | `3px` |
| `spacing.unit` | `--sky-spacing-unit` | length | `4px` |
| `spacing.listRow` | `--sky-spacing-list-row` | length | `28px` |
| `animation.duration` | `--sky-animation-duration` | duration | `120ms` |
| `layout.hideServerBar` | `--sky-layout-hide-server-bar` | flag | `false` |
| `layout.compact` | `--sky-layout-compact` | flag | `false` |
| `layout.showTimestamps` | `--sky-layout-show-timestamps` | flag | `true` |
| `layout.bubbles` | `--sky-layout-bubbles` | flag | `true` |
<!-- tokens:end -->

Tokens added in SDK 0.2 – `color.titlebarText`, `color.chatBackground`, `layout.compact`, `layout.showTimestamps`, `layout.bubbles` – require `"minSkycord": "0.2.0"` (the validator enforces this, because older Skycord versions reject unknown tokens). Pre-releases count as their release: a theme requiring `0.2.0` runs on `0.2.0-alpha.1`.

The `layout.*` switches are applied in Discord through CSS style queries; see [integration.md](integration.md) for what is reliable and what is best-effort.

## Official themes

| Theme | Character |
| --- | --- |
| Classic 2009 | dense lists, transcript without bubbles, Tahoma, square-ish avatars |
| Classic 2012 | reference look: blue header, white content, soft bubbles |
| Classic 2015 | flatter, bright cyan-blue, roomy rounded bubbles |
| Classic Dark | deep blue-grey surfaces, calm blue accents, no neon |
| Modern Classic | classic structure, softer blue, generous radii |

## Theme Studio

The launcher's **Theme Studio** edits every token visually with a live preview, can add a chat background image (PNG/JPG/WebP, max. 4 MiB, content-checked) and saves the result as a regular theme package in the `user.*` namespace. Saved themes pass the same validation as imported ones and can be exported as `.skypkg`.

## Stylesheet rules

The stylesheet may use the variables above. To keep themes safe, Skycord rejects:

* `url(…)` pointing anywhere outside the package (no `http:`, `//`, `/`, `..`); allowed asset types: png, jpg, jpeg, webp, gif, woff2 (inlined as data URIs at compile time)
* `@import`, `image-set()`, `expression(`, `javascript:`, `behavior:`, `-moz-binding`
* backslash escapes, `<`, control characters, unbalanced braces, files over 256 KiB

All problems are reported at once with line numbers. Validate locally:

```bash
cargo run -p skycord-validate -- path/to/my-theme
```

## How themes reach Discord

The core compiles tokens + stylesheet into one CSS file. The experimental integration bridge maps `--sky-*` variables onto Discord's own variables using a versioned map, so a Discord UI change requires updating that map – not your theme. Coverage of Discord's UI is partial in 0.1; the launcher's live preview shows the intended design.
