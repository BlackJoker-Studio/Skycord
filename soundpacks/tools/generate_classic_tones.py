#!/usr/bin/env python3
"""Generate the "Classic Tones" soundpack from scratch.

Every sound is synthesised here from sine partials and simple envelopes, so
the pack contains no third-party recordings and is released under CC0-1.0.
The output is deterministic: running the script twice produces identical
files (checked in CI via SHA-256).

Usage:  python3 generate_classic_tones.py <output-dir>
"""

import struct
import sys
import wave
from pathlib import Path

import numpy as np

RATE = 22050


def tone(freqs, dur, attack=0.008, release=0.12, partials=(1.0, 0.25, 0.08), vol=0.5):
    t = np.arange(int(RATE * dur)) / RATE
    sig = np.zeros_like(t)
    for f in freqs:
        for i, amp in enumerate(partials, start=1):
            sig += amp * np.sin(2 * np.pi * f * i * t)
    sig /= max(1e-9, np.max(np.abs(sig)))
    env = np.ones_like(t)
    a = max(1, int(RATE * attack))
    r = max(1, int(RATE * min(release, dur / 2)))
    env[:a] = np.linspace(0, 1, a)
    env[-r:] = np.linspace(1, 0, r) ** 2
    return sig * env * vol


def bell(freq, dur, vol=0.5):
    t = np.arange(int(RATE * dur)) / RATE
    sig = (np.sin(2 * np.pi * freq * t) + 0.35 * np.sin(2 * np.pi * freq * 2.76 * t)) * np.exp(-t * 6)
    a = int(RATE * 0.004)
    sig[:a] *= np.linspace(0, 1, a)
    return sig / np.max(np.abs(sig)) * vol


def silence(dur):
    return np.zeros(int(RATE * dur))


def seq(*parts):
    return np.concatenate(parts)


SOUNDS = {
    # two soft alternating chords, loopable
    "call-incoming": lambda: seq(
        tone([523.25, 659.25], 0.22), silence(0.04), tone([587.33, 739.99], 0.22),
        silence(0.04), tone([523.25, 659.25], 0.22), silence(0.04), tone([587.33, 739.99], 0.22),
        silence(1.1),
    ),
    # calm "waiting" pulse, loopable
    "call-outgoing": lambda: seq(tone([440.0], 0.9, attack=0.05, release=0.3, vol=0.35), silence(1.6)),
    "call-accepted": lambda: seq(bell(659.25, 0.18), bell(880.0, 0.35)),
    "call-ended": lambda: seq(bell(659.25, 0.18), bell(493.88, 0.4)),
    "message-received": lambda: seq(bell(1046.5, 0.12, vol=0.4), bell(1318.5, 0.25, vol=0.35)),
    "mention": lambda: seq(bell(1174.66, 0.1), silence(0.03), bell(1174.66, 0.1), silence(0.03), bell(1567.98, 0.3)),
    "friend-online": lambda: seq(tone([587.33], 0.12, vol=0.35), tone([783.99], 0.25, vol=0.35)),
    "friend-offline": lambda: seq(tone([783.99], 0.12, vol=0.3), tone([587.33], 0.25, vol=0.3)),
    "connected": lambda: seq(bell(523.25, 0.1), bell(659.25, 0.1), bell(783.99, 0.3)),
    "disconnected": lambda: seq(bell(783.99, 0.1), bell(659.25, 0.1), bell(415.3, 0.35)),
    # added in 0.2.0
    "notification": lambda: seq(bell(880.0, 0.1, vol=0.35), bell(1174.66, 0.28, vol=0.3)),
    "user-joined": lambda: seq(tone([493.88], 0.09, vol=0.3), tone([659.25], 0.09, vol=0.3), tone([987.77], 0.22, vol=0.3)),
    "user-left": lambda: seq(tone([987.77], 0.09, vol=0.28), tone([659.25], 0.09, vol=0.28), tone([493.88], 0.22, vol=0.28)),
    "startup": lambda: seq(
        tone([392.0], 0.14, vol=0.3), tone([523.25], 0.14, vol=0.3), tone([659.25], 0.14, vol=0.3),
        tone([523.25, 659.25, 783.99, 1046.5], 0.7, release=0.5, vol=0.35),
    ),
}


def write_wav(path: Path, samples: np.ndarray) -> None:
    pcm = np.clip(samples, -1, 1)
    data = b"".join(struct.pack("<h", int(round(s * 32000))) for s in pcm)
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(data)


def main() -> None:
    out = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    out.mkdir(parents=True, exist_ok=True)
    for name, make in SOUNDS.items():
        write_wav(out / f"{name}.wav", make())
        print(f"wrote {name}.wav")


if __name__ == "__main__":
    main()
