# Plugins

| Folder | Id | Permissions |
| --- | --- | --- |
| `examples/message-size/` | `dev.example.message-size` | settings, styles |
| `examples/hello-skycord/` | `dev.example.hello-skycord` | settings, notifications |

Both are written in the WebAssembly text format (`plugin.wat`); `plugin.wasm` is built from it with `cargo run -p skycord-wat2wasm` and CI checks that the two match. They run in Skycord's WebAssembly sandbox since v0.2.0. Format and host API: [docs/plugin-format.md](../docs/plugin-format.md).
