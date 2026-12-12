# Plugin format (schema 1)

> **Status:** Skycord 0.1 can install plugins, validate them, check permissions and dependencies, and enable/disable them. **Running plugin code is planned** (WebAssembly sandbox, Phase 5). The launcher says so instead of pretending plugins run.

JSON schema: [`sdk/schemas/plugin.schema.json`](../sdk/schemas/plugin.schema.json).

```json
{
  "schema": 1,
  "id": "dev.example.hello",
  "name": "Hello Skycord",
  "version": "0.1.0",
  "author": "Example",
  "license": "MIT",
  "minSkycord": "0.1.0",
  "entry": "plugin.wasm",
  "permissions": ["settings", "notifications"],
  "dependencies": { "dev.example.base": "^1.2" },
  "settings": [
    { "key": "greeting", "label": { "en": "Greeting", "de": "Begrüßung" }, "type": "text", "default": "Hi" }
  ]
}
```

## Permissions

Nothing is granted implicitly; the user approves the list.

| Permission | Meaning | Sensitive |
| --- | --- | --- |
| `settings` | read/write the plugin's own settings | |
| `styles` | add validated CSS | |
| `sounds` | play sounds from installed soundpacks | |
| `notifications` | desktop notifications | |
| `read-messages` | read messages of the open channel | yes |
| `network` | HTTPS to hosts listed in `network` (no wildcards) | yes |

There is deliberately **no** permission for Discord tokens, credentials, arbitrary files or processes – such access cannot be requested.

## Rules

* `entry` must be a `.wasm` module inside the package.
* `dependencies` map plugin ids to semver requirements; Skycord reports missing, wrong-version and disabled dependencies.
* Setting keys: 1–40 chars of `a-z A-Z 0-9 _`, unique; `choice` defaults must be one of the options.
* Unsigned third-party plugins are labelled as such.
