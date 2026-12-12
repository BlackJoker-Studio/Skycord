#!/usr/bin/env python3
"""Write Tauri updater manifests (updates/<channel>.json) for a published release.

Usage (from GitHub Actions after a release is published):
    update_manifest.py --tag v0.2.0-alpha.1 --notes-file notes.md \
        --asset NAME=URL ... --sig NAME=PATH_TO_SIG ... --pub-date 2026-12-12T20:00:00Z

Rules
* The release channel comes from the tag: `-alpha.N` → alpha, `-beta.N` → beta,
  no pre-release → stable. A release is offered on its own channel and on all
  less stable ones (stable → stable, beta, alpha; beta → beta, alpha).
* A manifest is only replaced by a strictly newer SemVer version, so publishing
  an older release can never downgrade users.
* Only signed artifacts are listed; without a .sig file nothing is written.
"""
import argparse
import json
import re
import sys
from pathlib import Path

CHANNELS = {"stable": ["stable", "beta", "alpha"], "beta": ["beta", "alpha"], "alpha": ["alpha"]}

# installer file → updater platform keys (generic + bundle specific)
PLATFORMS = [
    (re.compile(r"_x64-setup\.exe$"), ["windows-x86_64", "windows-x86_64-nsis"]),
    (re.compile(r"_amd64\.AppImage$"), ["linux-x86_64", "linux-x86_64-appimage"]),
]

SEMVER = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$")


def parse(v):
    m = SEMVER.match(v)
    if not m:
        raise ValueError(f"not a semantic version: {v}")
    major, minor, patch, pre = m.groups()
    return int(major), int(minor), int(patch), pre


def newer(a, b):
    """True if version a > b (SemVer 2.0 precedence)."""
    pa, pb = parse(a), parse(b)
    if pa[:3] != pb[:3]:
        return pa[:3] > pb[:3]
    if pa[3] is None or pb[3] is None:
        return pa[3] is None and pb[3] is not None
    for x, y in zip(pa[3].split("."), pb[3].split(".")):
        if x == y:
            continue
        if x.isdigit() and y.isdigit():
            return int(x) > int(y)
        if x.isdigit() != y.isdigit():
            return not x.isdigit()
        return x > y
    return len(pa[3].split(".")) > len(pb[3].split("."))


def channel_of(version):
    pre = parse(version)[3]
    if pre is None:
        return "stable"
    if pre.startswith("beta"):
        return "beta"
    if pre.startswith("alpha"):
        return "alpha"
    raise ValueError(f"unsupported pre-release label: {pre}")


def build(version, notes, pub_date, assets, sigs):
    platforms = {}
    for name, url in assets.items():
        for pattern, keys in PLATFORMS:
            if pattern.search(name):
                sig = sigs.get(name + ".sig")
                if not sig:
                    raise SystemExit(f"refusing: {name} has no signature")
                for k in keys:
                    platforms[k] = {"signature": sig, "url": url}
    if not platforms:
        raise SystemExit("refusing: release has no updater artifacts")
    return {"version": version, "notes": notes, "pub_date": pub_date, "platforms": platforms}


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--tag", required=True)
    ap.add_argument("--notes-file")
    ap.add_argument("--pub-date", required=True)
    ap.add_argument("--asset", action="append", default=[], help="NAME=URL")
    ap.add_argument("--sig", action="append", default=[], help="NAME=PATH")
    ap.add_argument("--out", default="updates")
    a = ap.parse_args(argv)

    version = a.tag.lstrip("v")
    parse(version)
    notes = Path(a.notes_file).read_text(encoding="utf-8").strip() if a.notes_file else ""
    assets = dict(x.split("=", 1) for x in a.asset)
    sigs = {k: Path(p).read_text(encoding="utf-8").strip() for k, p in (x.split("=", 1) for x in a.sig)}
    manifest = build(version, notes, a.pub_date, assets, sigs)

    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    changed = []
    for ch in CHANNELS[channel_of(version)]:
        target = out / f"{ch}.json"
        if target.exists():
            current = json.loads(target.read_text(encoding="utf-8")).get("version", "0.0.0")
            if not newer(version, current):
                print(f"{ch}: keeping {current} (not older than {version})")
                continue
        target.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        changed.append(ch)
        print(f"{ch}: now {version}")
    return 0 if changed else 3


if __name__ == "__main__":
    sys.exit(main())
