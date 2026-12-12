#!/usr/bin/env python3
"""Regenerate token docs and JSON schemas from sdk/rust/src (single source of truth).

Run from the repository root:  python3 sdk/tools/generate_docs.py
CI runs it and fails if the committed files differ.
"""
import json, re
from pathlib import Path

root = Path(__file__).resolve().parents[2]
theme_rs = (root / "sdk/rust/src/theme.rs").read_text()
tokens = re.findall(r'\(\s*"([a-zA-Z.]+)",\s*TokenType::(\w+),\s*"((?:[^"\\]|\\.)*)",?\s*\)', theme_rs)
perms = ["settings", "styles", "sounds", "notifications", "read-messages", "network"]
sp_rs = (root / "sdk/rust/src/soundpack.rs").read_text()
events = re.findall(r'Self::\w+ => "([a-z-]+)"', sp_rs)

def css_var(n):
    return "--sky-" + re.sub(r"[A-Z]", lambda m: "-" + m.group(0).lower(), n.replace(".", "-"))

PATTERNS = {
    "Color": r"^(transparent|#([0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})|(rgb|rgba|hsl|hsla)\(.*\))$",
    "Font": r"^[A-Za-z0-9 ,\"'-]+$",
    "Length": r"^(0|[0-9]{1,4}(\.[0-9]{1,3})?(px|rem|em|%))$",
    "Duration": r"^[0-9]{1,4}ms$",
    "Flag": r"^(true|false)$",
}

common = {
    "schema": {"const": 1},
    "id": {"type": "string", "pattern": r"^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+$", "minLength": 3, "maxLength": 64},
    "name": {"$ref": "#/$defs/text"},
    "version": {"type": "string", "description": "Semantic version"},
    "author": {"type": "string", "minLength": 1, "maxLength": 64},
    "description": {"$ref": "#/$defs/text"},
    "license": {"type": "string", "description": "SPDX expression"},
    "minSkycord": {"type": "string"},
    "homepage": {"type": "string", "pattern": "^https://"},
}
defs = {
    "text": {"oneOf": [{"type": "string"}, {"type": "object", "propertyNames": {"pattern": "^[a-z]{2}$"}, "additionalProperties": {"type": "string"}}]},
    "path": {"type": "string", "pattern": r"^(?!/)(?!.*\.\.)[A-Za-z0-9_.\-/]+$", "maxLength": 200},
}
required = ["schema", "id", "name", "version", "author", "license", "minSkycord"]

def schema(title, extra_props, extra_req):
    return {
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": f"https://raw.githubusercontent.com/BlackJoker-Studio/Skycord/main/sdk/schemas/{title}.schema.json",
        "title": f"Skycord {title} manifest (schema 1)",
        "type": "object",
        "additionalProperties": False,
        "required": required + extra_req,
        "properties": {**common, **extra_props},
        "$defs": defs,
    }

theme = schema("theme", {
    "appearance": {"enum": ["light", "dark"]},
    "tokens": {"type": "object", "additionalProperties": False,
               "properties": {n: {"type": "string", "pattern": PATTERNS[t], "default": d.replace('\\"', '"')} for n, t, d in tokens}},
    "stylesheet": {"$ref": "#/$defs/path"},
    "preview": {"$ref": "#/$defs/path"},
    "soundpack": common["id"],
    "tagline": {"$ref": "#/$defs/text"},
}, ["appearance"])
plugin = schema("plugin", {
    "entry": {"allOf": [{"$ref": "#/$defs/path"}, {"pattern": r"\.wasm$"}]},
    "permissions": {"type": "array", "uniqueItems": True, "items": {"enum": perms}},
    "network": {"type": "array", "items": {"type": "string"}},
    "dependencies": {"type": "object", "additionalProperties": {"type": "string", "description": "semver requirement"}},
    "settings": {"type": "array", "items": {"type": "object", "required": ["key", "label", "type"],
        "properties": {"key": {"type": "string"}, "label": {"$ref": "#/$defs/text"}, "type": {"enum": ["toggle", "text", "choice"]},
                       "default": {}, "options": {"type": "array", "items": {"type": "string"}}}}},
}, ["entry"])
sound = schema("soundpack", {
    "sounds": {"type": "object", "minProperties": 1, "additionalProperties": False,
               "properties": {e: {"allOf": [{"$ref": "#/$defs/path"}, {"pattern": r"\.(wav|ogg|mp3)$"}]} for e in events}},
}, ["sounds"])

out = root / "sdk/schemas"
out.mkdir(exist_ok=True)
for name, s in [("theme", theme), ("plugin", plugin), ("soundpack", sound)]:
    (out / f"{name}.schema.json").write_text(json.dumps(s, indent=2, ensure_ascii=False) + "\n")

rows = "\n".join(f"| `{n}` | `{css_var(n)}` | {t.lower()} | `{d.replace(chr(92) + chr(34), chr(34))}` |" for n, t, d in tokens)
doc = root / "docs/theme-format.md"
text = doc.read_text()
start, end = "<!-- tokens:start -->", "<!-- tokens:end -->"
table = f"{start}\n| Token | CSS variable | Type | Default |\n| --- | --- | --- | --- |\n{rows}\n{end}"
doc.write_text(re.sub(re.escape(start) + r".*?" + re.escape(end), lambda _: table, text, flags=re.S))
print(f"{len(tokens)} tokens, {len(events)} events, {len(perms)} permissions")
