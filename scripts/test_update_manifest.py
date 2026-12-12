#!/usr/bin/env python3
"""Tests for update_manifest.py – run: python3 scripts/test_update_manifest.py"""
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import update_manifest as um  # noqa: E402


class T(unittest.TestCase):
    def test_semver(self):
        self.assertTrue(um.newer("0.2.0", "0.2.0-alpha.9"))
        self.assertTrue(um.newer("0.2.0-alpha.10", "0.2.0-alpha.9"))
        self.assertTrue(um.newer("0.2.0-beta.1", "0.2.0-alpha.5"))
        self.assertFalse(um.newer("0.1.9", "0.2.0-alpha.1"))
        self.assertFalse(um.newer("0.2.0", "0.2.0"))

    def test_channels(self):
        self.assertEqual(um.channel_of("0.2.0-alpha.1"), "alpha")
        self.assertEqual(um.channel_of("0.2.0-beta.2"), "beta")
        self.assertEqual(um.channel_of("1.0.0"), "stable")

    def run_main(self, out, tag, sig=True):
        d = Path(out)
        sig_file = d / "s.sig"
        sig_file.write_text("SIGNATURE")
        name = f"Skycord_{tag[1:]}_x64-setup.exe"
        args = ["--tag", tag, "--pub-date", "2026-12-12T00:00:00Z", "--out", str(d / "updates"),
                "--asset", f"{name}=https://example.invalid/{name}"]
        if sig:
            args += ["--sig", f"{name}.sig={sig_file}"]
        return um.main(args)

    def test_publish_flow(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(self.run_main(tmp, "v0.2.0-alpha.2"), 0)
            alpha = json.loads((Path(tmp) / "updates/alpha.json").read_text())
            self.assertEqual(alpha["version"], "0.2.0-alpha.2")
            self.assertEqual(alpha["platforms"]["windows-x86_64"]["signature"], "SIGNATURE")
            self.assertFalse((Path(tmp) / "updates/stable.json").exists())
            # an older alpha must not downgrade the channel
            self.assertEqual(self.run_main(tmp, "v0.2.0-alpha.1"), 3)
            self.assertEqual(json.loads((Path(tmp) / "updates/alpha.json").read_text())["version"], "0.2.0-alpha.2")
            # a stable release reaches every channel
            self.assertEqual(self.run_main(tmp, "v0.2.0"), 0)
            for ch in ["stable", "beta", "alpha"]:
                self.assertEqual(json.loads((Path(tmp) / f"updates/{ch}.json").read_text())["version"], "0.2.0")

    def test_unsigned_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(SystemExit):
                self.run_main(tmp, "v0.2.0-alpha.3", sig=False)


if __name__ == "__main__":
    unittest.main()
