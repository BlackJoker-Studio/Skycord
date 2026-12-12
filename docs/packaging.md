# Packaging extensions (`.skypkg`)

A `.skypkg` is a plain ZIP archive with the manifest at its root. The launcher also accepts `.zip` files and unpacked folders.

```bash
cd my-theme && zip -r ../my-theme.skypkg . -x '.*'
```

## What the installer enforces

* at most 500 files, 16 MiB per file, 64 MiB in total (checked while streaming, not only from headers)
* no absolute paths, `..`, backslashes, symlinks or hidden files
* allowed file types: json, css, png, jpg, jpeg, webp, gif, woff2, wav, ogg, mp3, wasm, md, txt
* exactly one manifest (`theme.json`, `plugin.json` or `soundpack.json`), validated with the SDK
* extraction into a staging folder first; a failing package never touches installed extensions
* the archive's SHA-256 is recorded and shown in the launcher

## Signatures

Official packages and updates will be signed with Ed25519; the client only contains public keys. Third-party packages are currently unsigned and labelled so. A signing flow for community authors is planned together with the marketplace index.
