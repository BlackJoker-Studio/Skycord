#!/usr/bin/env python3
"""Verify a Skycord updater signature (Tauri / minisign, Ed25519) before an
update channel is allowed to point to a release asset.

Usage: verify_update_signature.py <pubkey-file> <file> <file.sig> <expected-version>

The public key is the one built into Skycord (updates/updater-public-key.txt,
key id 67568095C09BE04C). This is the same check the installed app performs,
done once more before publishing so a wrong or broken signature never reaches
an update channel. It says nothing about Windows Authenticode, which Skycord
does not use yet.
Requires: pip install cryptography
"""
import base64
import hashlib
import sys

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey


def key_id_hex(b: bytes) -> str:
    return b[::-1].hex().upper()


def verify(pub_b64: str, data: bytes, sig_b64: str, expected_version: str) -> str:
    pub_lines = base64.b64decode(pub_b64.strip()).decode().splitlines()
    pk = base64.b64decode(pub_lines[1])
    if pk[:2] != b"Ed":
        raise ValueError("unexpected public key algorithm")
    key_id, pubkey = pk[2:10], pk[10:42]

    sig_lines = base64.b64decode(sig_b64.strip()).decode().splitlines()
    sig = base64.b64decode(sig_lines[1])
    alg, sig_key_id, signature = sig[:2], sig[2:10], sig[10:74]
    trusted = sig_lines[2].split("trusted comment: ", 1)[1]
    global_sig = base64.b64decode(sig_lines[3])
    if sig_key_id != key_id:
        raise ValueError(f"signed with key {key_id_hex(sig_key_id)}, Skycord trusts {key_id_hex(key_id)}")
    if alg not in (b"ED", b"Ed"):
        raise ValueError("unsupported signature algorithm")
    msg = hashlib.blake2b(data, digest_size=64).digest() if alg == b"ED" else data
    k = Ed25519PublicKey.from_public_bytes(pubkey)
    try:
        k.verify(signature, msg)
        k.verify(global_sig, signature + trusted.encode())
    except InvalidSignature:
        raise ValueError("signature does not match the file") from None
    if f"_{expected_version}_" not in trusted:
        raise ValueError(f"signature was made for '{trusted}', expected version {expected_version}")
    return f"key {key_id_hex(key_id)} – {trusted}"


def main(argv):
    if len(argv) != 5:
        print(__doc__)
        return 2
    _, pub_path, path, sig_path, version = argv
    try:
        info = verify(open(pub_path).read(), open(path, "rb").read(), open(sig_path).read(), version)
    except (ValueError, IndexError) as e:
        print(f"FAIL: {path}: {e}")
        return 1
    print(f"ok: {path} – {info}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
