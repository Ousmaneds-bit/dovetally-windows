"""Renders Dovetally's notification chimes to WAV for Windows notifications.

The same soft marimba the web app plays (Dovetally src/lib/sound.ts): each
note is a sine "bar" that rings and fades, plus a bright overtone near 3.93x
that dies in a few hundredths of a second (the wooden "tock"), softened by a
one-pole low-pass like a mallet's felt. Run: python3 scripts/render-chimes.py
"""
import math
import struct
import wave
from pathlib import Path

RATE = 44100
RING = 0.55
MASTER = 0.32 * 0.8  # the web chime at its default volume, a touch of headroom

C5, E5, G4, G5 = 523.25, 659.25, 392.0, 783.99
PHRASES = {
    "approval": [(C5, 0.0, 1.0), (G5, 0.13, 1.0)],
    "task": [(E5, 0.0, 0.9), (E5 * 2, 0.012, 0.22)],
    "reminder": [(G4, 0.0, 0.7), (C5, 0.12, 0.7), (E5, 0.24, 0.75)],
    "insight": [(C5, 0.0, 0.65), (E5, 0.1, 0.65)],
}


def envelope(t, peak, attack, decay):
    """Exponential rise to peak over attack, then exponential fall to ~0 by decay."""
    if t < 0:
        return 0.0
    floor = 0.0001
    if t < attack:
        return floor * (peak / floor) ** (t / attack)
    if t < decay:
        return peak * (floor / peak) ** ((t - attack) / (decay - attack))
    return 0.0


def render(notes):
    length = max(at for _, at, _ in notes) + RING + 0.05
    n = int(length * RATE)
    out = [0.0] * n
    for freq, at, gain in notes:
        for i in range(n):
            t = i / RATE - at
            if t < 0 or t > RING:
                continue
            body = envelope(t, gain, 0.004, RING) * math.sin(2 * math.pi * freq * t)
            tock = envelope(t, gain * 0.35, 0.002, 0.07) * math.sin(2 * math.pi * freq * 3.93 * t)
            out[i] += body + tock
    # Mallet felt: one-pole low-pass at 4.2 kHz.
    a = math.exp(-2 * math.pi * 4200 / RATE)
    y = 0.0
    for i, x in enumerate(out):
        y = (1 - a) * x + a * y
        out[i] = y * MASTER
    return out


def write(path, samples):
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<h", max(-32767, min(32767, int(s * 32767)))) for s in samples))


if __name__ == "__main__":
    out = Path(__file__).resolve().parent.parent / "src-tauri" / "sounds"
    out.mkdir(parents=True, exist_ok=True)
    for name, notes in PHRASES.items():
        samples = render(notes)
        write(out / f"{name}.wav", samples)
        print(f"{name}.wav  {len(samples) / RATE:.2f}s  peak {max(abs(s) for s in samples):.2f}")
    # Quiet hours and "sound off": Windows plays its own sound when none is set.
    write(out / "silence.wav", [0.0] * int(0.05 * RATE))
    print("silence.wav")
