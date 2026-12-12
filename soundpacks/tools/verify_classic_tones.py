#!/usr/bin/env python3
"""Regenerate Classic Tones and compare with the committed files (±1 LSB tolerance)."""
import subprocess, sys, tempfile, wave
from pathlib import Path
import numpy as np

here = Path(__file__).resolve().parent
committed = here.parent / "classic-tones" / "sounds"
with tempfile.TemporaryDirectory() as tmp:
    subprocess.run([sys.executable, str(here / "generate_classic_tones.py"), tmp], check=True, capture_output=True)
    bad = 0
    for f in sorted(committed.glob("*.wav")):
        def read(p):
            with wave.open(str(p)) as w:
                return np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").astype(int)
        a, b = read(f), read(Path(tmp) / f.name)
        ok = a.shape == b.shape and int(np.max(np.abs(a - b))) <= 1
        print(("ok  " if ok else "DIFF"), f.name)
        bad += not ok
sys.exit(1 if bad else 0)
