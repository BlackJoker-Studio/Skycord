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
| `color.textMuted` | `--sky-color-text-muted` | color | `#56646f` |
| `color.link` | `--sky-color-link` | color | `#0b6fb3` |
| `color.accent` | `--sky-color-accent` | color | `#1672bb` |
| `color.accentText` | `--sky-color-accent-text` | color | `#ffffff` |
| `color.border` | `--sky-color-border` | color | `#c5d3de` |
| `color.selection` | `--sky-color-selection` | color | `#cfe6f7` |
| `color.bubbleIn` | `--sky-color-bubble-in` | color | `#ffffff` |
| `color.bubbleInText` | `--sky-color-bubble-in-text` | color | `#1f2a33` |
| `color.bubbleOut` | `--sky-color-bubble-out` | color | `#dff1fc` |
| `color.bubbleOutText` | `--sky-color-bubble-out-text` | color | `#1f2a33` |
| `color.statusOnline` | `--sky-color-status-online` | color | `#3b962c` |
| `color.statusIdle` | `--sky-color-status-idle` | color | `#d99a00` |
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
| `effect.gradients` | `--sky-effect-gradients` | flag | `false` |
<!-- tokens:end -->

Tokens added in SDK 0.2 – `color.titlebarText`, `color.chatBackground`, `layout.compact`, `layout.showTimestamps`, `layout.bubbles` and, since Skycord 0.2.0-alpha.3, `effect.gradients` – require `"minSkycord": "0.2.0"` (the validator enforces this, because older Skycord versions reject unknown tokens). Pre-releases count as their release: a theme requiring `0.2.0` runs on `0.2.0-alpha.1`.

The `layout.*` switches are applied in Discord through CSS style queries; see [integration.md](integration.md) for what is reliable and what is best-effort.

## Derived palette and contrast (since Skycord 0.2.0-alpha.3)

Next to the `--sky-*` tokens, Skycord emits derived colours as `--sky-x-*` (for example `--sky-x-text`, `--sky-x-hover`, `--sky-x-input`, `--sky-x-tooltip`, `--sky-x-accent`, `--sky-x-titlebar-image`). They are computed by `skycord_sdk::palette` from the tokens:

* text colours are checked against WCAG AA (4.5:1) on every surface they appear on and repaired automatically if needed – near-white text on a brand colour keeps its colour and the background is darkened slightly instead;
* hover/pressed states, borders, inputs, tooltips, mentions and scrollbars follow the theme's light or dark character;
* `effect.gradients: "true"` adds subtle classic gradients to header bars, sidebars and buttons.

`skycord-validate` prints the contrast report for every theme. With `--strict` (used in this repository's CI) a text colour below 3:1 fails validation. A theme whose `appearance` does not match its background brightness gets a warning.

## Official themes

All official themes pass `--strict` without warnings.

| Theme | Character |
| --- | --- |
| Skycord Standard (no theme selected) | the SDK defaults: calm white and blue-grey, readable everywhere |
| Classic 2009 | silver-blue frames with a soft gloss, dense lists, transcript without bubbles, Tahoma, nearly square avatars |
| Classic 2012 | reference look: blue header bars with a subtle gradient, white content, light-blue selection, soft bubbles, no neon |
| Classic 2015 | flat clear cyan-blue, light grey lists, roomy rounded bubbles, slightly larger font |
| Classic Dark | deep blue-grey surfaces, calm blue accents, readable contrast, no neon |
| Modern Classic | light header bars, softer blue, generous radii, calm greys |

## Theme Studio

The launcher's **Theme Studio** edits every token visually and saves the result as a regular theme package in the `user.*` namespace. Saved themes pass the same validation as imported ones and can be exported as `.skypkg`. Since 0.2.0-alpha.3 it offers:

* colour editor with picker, HEX and RGB input, classic palettes and per-setting reset;
* contrast badge per colour and a full contrast report;
* Discord view (coloured exactly as in Discord), the classic Skycord concept view and an original-vs-changed comparison;
* support level of every setting and Discord area;
* undo/redo (Ctrl+Z / Ctrl+Y), automatic local drafts, duplicate, import and export;
* a chat background image (PNG/JPG/WebP, max. 4 MiB, content-checked).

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
