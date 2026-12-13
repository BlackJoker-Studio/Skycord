#!/usr/bin/env python3
"""Tests for verify_update_signature.py – run: python3 scripts/test_verify_update_signature.py"""
import base64
import hashlib
import os
import sys
import unittest
from pathlib import Path

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

sys.path.insert(0, str(Path(__file__).parent))
import verify_update_signature as v  # noqa: E402


def make(data: bytes, name: str, key=None, kid=None):
    key = key or Ed25519PrivateKey.generate()
    kid = kid or os.urandom(8)
    raw = key.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw)
    pub = base64.b64encode(b"untrusted comment: minisign public key\n" + base64.b64encode(b"Ed" + kid + raw) + b"\n").decode()
    sig = key.sign(hashlib.blake2b(data, digest_size=64).digest())
    trusted = f"timestamp:1700000000\tfile:{name}"
    glob = key.sign(sig + trusted.encode())
    text = f"untrusted comment: x\n{base64.b64encode(b'ED' + kid + sig).decode()}\ntrusted comment: {trusted}\n{base64.b64encode(glob).decode()}\n"
    return pub, base64.b64encode(text.encode()).decode(), key, kid


class T(unittest.TestCase):
    name = "Skycord_0.2.0-alpha.2_x64-setup.exe"

    def test_valid(self):
        pub, sig, _, _ = make(b"abc", self.name)
        self.assertIn("file:" + self.name, v.verify(pub, b"abc", sig, "0.2.0-alpha.2"))

    def test_tampered_file(self):
        pub, sig, _, _ = make(b"abc", self.name)
        with self.assertRaisesRegex(ValueError, "does not match"):
            v.verify(pub, b"abd", sig, "0.2.0-alpha.2")

    def test_other_key(self):
        pub, _, _, kid = make(b"abc", self.name)
        _, sig, _, _ = make(b"abc", self.name, kid=kid)  # same key id, different key
        with self.assertRaisesRegex(ValueError, "does not match"):
            v.verify(pub, b"abc", sig, "0.2.0-alpha.2")
        _, sig2, _, _ = make(b"abc", self.name)  # different key id
        with self.assertRaisesRegex(ValueError, "signed with key"):
            v.verify(pub, b"abc", sig2, "0.2.0-alpha.2")

    def test_wrong_version(self):
        pub, sig, _, _ = make(b"abc", self.name)
        with self.assertRaisesRegex(ValueError, "expected version"):
            v.verify(pub, b"abc", sig, "0.2.0-alpha.1")

    def test_repository_key_matches_app_key_id(self):
        pub = (Path(__file__).parent.parent / "updates" / "updater-public-key.txt").read_text()
        pk = base64.b64decode(base64.b64decode(pub).decode().splitlines()[1])
        self.assertEqual(v.key_id_hex(pk[2:10]), "67568095C09BE04C")


if __name__ == "__main__":
    unittest.main()
