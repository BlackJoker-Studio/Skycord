# Plugins (schema 1, host API v1)

Since **v0.2.0** plugins run in an isolated **WebAssembly sandbox** (Wasmtime). A plugin is a `.wasm` module plus a `plugin.json` manifest. JSON schema: [`sdk/schemas/plugin.schema.json`](../sdk/schemas/plugin.schema.json).

## What a plugin can do in v0.2

* run when Skycord builds the theme output for Discord (event `theme-compile`) and on demand in developer mode (`manual`)
* read and write **its own** settings (declared in the manifest)
* contribute **validated CSS** that is appended to the active theme in Discord
* write log lines and short notifications shown in the launcher

It **cannot** read files, use the network, start processes, access Discord, tokens or messages, or run JavaScript.

## Manifest

```json
{
  "schema": 1,
  "id": "dev.example.message-size",
  "name": { "en": "Message size", "de": "Nachrichtengröße" },
  "version": "0.2.0",
  "author": "Example",
  "license": "MIT",
  "minSkycord": "0.2.0",
  "entry": "plugin.wasm",
  "permissions": ["settings", "styles"],
  "settings": [
    { "key": "size", "label": "Message size", "type": "choice", "options": ["small", "normal", "large"], "default": "normal" }
  ]
}
```

## Permissions

| Permission | Host functions | Available in host API v1 |
| --- | --- | --- |
| *(none)* | `log` | ✅ |
| `settings` | `setting_get`, `setting_set` | ✅ |
| `styles` | `add_css` | ✅ |
| `notifications` | `notify` (shown in the launcher) | ✅ |
| `sounds` | – | ❌ planned |
| `read-messages` | – | ❌ not provided |
| `network` | – | ❌ not provided |

A module that imports a function without declaring its permission, imports anything outside the `skycord` module (e.g. WASI), or declares an unavailable permission is **refused before it runs**. There is no permission for tokens, credentials, files or processes.

## Host ABI v1

All strings are UTF-8, passed as `(pointer, length)` into the plugin's exported `memory`.

**Imports** (module `skycord`):

| Function | Signature | Result |
| --- | --- | --- |
| `log` | `(level i32, ptr i32, len i32)` | – (`0` debug, `1` info, `2` warn, `3` error) |
| `setting_get` | `(key_ptr, key_len, out_ptr, out_cap) -> i32` | full length of the value (copies at most `out_cap` bytes), `-1` if unknown |
| `setting_set` | `(key_ptr, key_len, val_ptr, val_len) -> i32` | `0` ok, `-1` unknown key or invalid value |
| `add_css` | `(ptr, len) -> i32` | `0` ok, `-2` budget exceeded, `-3` rejected by the stylesheet rules |
| `notify` | `(ptr, len) -> i32` | `0` ok, `-2` too many |

**Exports:**

| Export | Required | Meaning |
| --- | --- | --- |
| `memory` | yes | linear memory |
| `skycord_init() -> i32` | yes | called on every run; `0` = success |
| `skycord_api_version() -> i32` | recommended | must return `1` |
| `skycord_alloc(len) -> ptr` + `skycord_on_event(ptr, len) -> i32` | optional | receive the event name |

## Limits and failure handling

| Limit | Value |
| --- | --- |
| Instruction budget (fuel) per call | 50 000 000 |
| Linear memory | 32 MiB |
| Instances / memories / tables | 1 / 1 / 4 |
| CSS per run | 64 KiB, validated like theme stylesheets, no `url()` |
| Log lines / notifications per run | 200 / 10 |

A plugin that traps, exceeds a limit or returns a non-zero code counts a failure. **After three consecutive failures it is disabled automatically**; the launcher shows the reason. Enabling it again resets the counter.

## Building

Any language that compiles to `wasm32` without WASI works. The examples are written in the WebAssembly text format and built with the SDK tool:

```bash
cargo run -p skycord-wat2wasm -- plugins/examples/message-size/plugin.wat plugins/examples/message-size/plugin.wasm
cargo run -p skycord-validate -- plugins/examples/message-size
```

`skycord-validate` performs the same static checks as the runtime (valid module, imports vs. permissions, `skycord_init` present). Developer mode in the launcher shows each plugin's logs, CSS output and errors and can run plugins on demand.

## Examples

* [`plugins/examples/message-size`](../plugins/examples/message-size) – settings + styles: changes the chat message size in Discord
* [`plugins/examples/hello-skycord`](../plugins/examples/hello-skycord) – settings + notifications: minimal starting point
