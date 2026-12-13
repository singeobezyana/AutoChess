#!/usr/bin/env python3
"""
Generate non-harsh Wuxing Auto-Chess BGM loops & crisp combat/UI SFX as .wav files.
Follows the `bgm-bed` anti-harshness synthesis recipe:
  - Pure additive sine harmonics (1..3, weighted 0.55**h) — zero sawtooth Nyquist foldback
  - 85 Hz high-pass + 2-stage 2500 Hz low-pass (-12 dB/oct) for BGM beds
Outputs 22050 Hz 16-bit WAV into assets/audio/ for Bevy 0.15 native WAV playback.
"""

import json
import math
import os
import struct
import wave

SAMPLE_RATE = 22050
OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "audio")


def clamp(v: float) -> float:
    return max(-0.98, min(0.98, v))


def additive_note(freq: float, t: float, env: float, harmonics: int = 3) -> float:
    val = 0.0
    for h in range(1, harmonics + 1):
        f = freq * h
        if f > 660.0 and h > 1:
            continue
        val += (0.55 ** (h - 1)) * math.sin(2.0 * math.pi * f * t)
    return val * env


def highpass_1pole(samples: list[float], fc: float, sr: int = SAMPLE_RATE) -> list[float]:
    rc = 1.0 / (2.0 * math.pi * fc)
    dt = 1.0 / sr
    alpha = rc / (rc + dt)
    out = [0.0] * len(samples)
    prev_y = 0.0
    prev_x = 0.0
    for i, x in enumerate(samples):
        y = alpha * (prev_y + x - prev_x)
        out[i] = y
        prev_y = y
        prev_x = x
    return out


def lowpass_2stage(samples: list[float], fc: float, sr: int = SAMPLE_RATE) -> list[float]:
    k = 1.0 - math.exp(-2.0 * math.pi * fc / sr)
    buf = samples
    for _ in range(2):
        out = [0.0] * len(buf)
        y = 0.0
        for i, x in enumerate(buf):
            y += k * (x - y)
            out[i] = y
        buf = out
    return buf


def save_wav(samples: list[float], name: str, stereo: bool = False) -> dict:
    os.makedirs(OUT_DIR, exist_ok=True)
    peak = max((abs(s) for s in samples), default=1.0) or 1.0
    if peak > 0.90:
        scale = 0.88 / peak
        samples = [s * scale for s in samples]

    rms = math.sqrt(sum(s * s for s in samples) / max(1, len(samples)))
    rms_db = 20.0 * math.log10(max(rms, 1e-9))

    wav_path = os.path.join(OUT_DIR, f"{name}.wav")
    with wave.open(wav_path, "wb") as wf:
        wf.setnchannels(2 if stereo else 1)
        wf.setsampwidth(2)
        wf.setframerate(SAMPLE_RATE)
        if stereo:
            data = struct.pack(
                f"<{len(samples) * 2}h",
                *[int(clamp(s) * 32767.0) for s in samples for _ in (0, 1)],
            )
        else:
            data = struct.pack(
                f"<{len(samples)}h",
                *[int(clamp(s) * 32767.0) for s in samples],
            )
        wf.writeframes(data)

    return {
        "file": f"assets/audio/{name}.wav",
        "duration_s": round(len(samples) / SAMPLE_RATE, 3),
        "rms_dbfs": round(rms_db, 2),
        "bytes": os.path.getsize(wav_path),
    }


def build_bgm_prep() -> list[float]:
    """24-second seamless Eastern pentatonic Prep loop (D major pentatonic)."""
    dur = 24.0
    n = int(dur * SAMPLE_RATE)
    buf = [0.0] * n

    chords = [
        (0.0, 6.0, [146.83, 220.00, 293.66]),
        (6.0, 6.0, [164.81, 246.94, 329.63]),
        (12.0, 6.0, [185.00, 220.00, 293.66]),
        (18.0, 6.0, [146.83, 220.00, 329.63]),
    ]
    for start, length, freqs in chords:
        s0 = int(start * SAMPLE_RATE)
        slen = int(length * SAMPLE_RATE)
        for i in range(slen):
            t = i / SAMPLE_RATE
            env = math.sin(math.pi * (i / slen)) ** 0.75
            val = sum(math.sin(2.0 * math.pi * f * t) for f in freqs) / len(freqs)
            buf[(s0 + i) % n] += val * env * 0.16

    melody = [
        (0.0, 293.66, 1.4), (1.5, 329.63, 1.2), (3.0, 369.99, 1.5), (4.5, 440.00, 1.4),
        (6.0, 493.88, 1.6), (7.5, 440.00, 1.2), (9.0, 369.99, 1.4), (10.5, 329.63, 1.4),
        (12.0, 587.33, 1.6), (13.5, 493.88, 1.2), (15.0, 440.00, 1.5), (16.5, 369.99, 1.4),
        (18.0, 329.63, 1.5), (19.5, 369.99, 1.3), (21.0, 440.00, 1.4), (22.5, 293.66, 1.4),
    ]
    for start, freq, length in melody:
        s0 = int(start * SAMPLE_RATE)
        slen = int(length * SAMPLE_RATE)
        for i in range(slen):
            t = i / SAMPLE_RATE
            atk = min(1.0, t / 0.025)
            dec = math.exp(-t * 2.4)
            buf[(s0 + i) % n] += additive_note(freq, t, atk * dec) * 0.24

    buf = highpass_1pole(buf, 85.0)
    buf = lowpass_2stage(buf, 2400.0)
    return buf


def build_bgm_combat() -> list[float]:
    """16-second seamless War3 x Wuxing pentatonic battle loop (120 BPM)."""
    dur = 16.0
    n = int(dur * SAMPLE_RATE)
    buf = [0.0] * n
    beat = 0.5

    for b in range(32):
        s0 = int(b * beat * SAMPLE_RATE)
        accent = 1.0 if (b % 4 == 0) else 0.55
        slen = int(0.20 * SAMPLE_RATE)
        for i in range(slen):
            t = i / SAMPLE_RATE
            f = 155.0 * math.exp(-t * 6.0) + 108.0
            env = math.exp(-t * 16.0) * accent
            buf[(s0 + i) % n] += math.sin(2.0 * math.pi * f * t) * env * 0.20

    scale = [293.66, 349.23, 392.00, 440.00, 523.25, 587.33]
    pattern = [0, 3, 2, 3, 4, 3, 2, 1, 0, 2, 3, 4, 5, 4, 3, 2]
    for step in range(32):
        freq = scale[pattern[step % len(pattern)]]
        s0 = int(step * beat * SAMPLE_RATE)
        slen = int(0.40 * SAMPLE_RATE)
        for i in range(slen):
            t = i / SAMPLE_RATE
            atk = min(1.0, t / 0.012)
            dec = math.exp(-t * 4.5)
            buf[(s0 + i) % n] += additive_note(freq, t, atk * dec) * 0.24

    for bar, root in enumerate([146.83, 174.61, 196.00, 146.83]):
        s0 = int(bar * 4.0 * SAMPLE_RATE)
        slen = int(4.0 * SAMPLE_RATE)
        for i in range(slen):
            t = i / SAMPLE_RATE
            env = math.sin(math.pi * (i / slen)) ** 0.5
            v = math.sin(2.0 * math.pi * root * t) + 0.7 * math.sin(2.0 * math.pi * (root * 1.5) * t)
            buf[(s0 + i) % n] += v * env * 0.11

    buf = highpass_1pole(buf, 85.0)
    buf = lowpass_2stage(buf, 2500.0)
    return buf


def make_sfx_chime(freqs: list[float], step: float, dur: float, gain: float = 0.35) -> list[float]:
    n = int(dur * SAMPLE_RATE)
    buf = [0.0] * n
    for idx, f in enumerate(freqs):
        s0 = int(idx * step * SAMPLE_RATE)
        for i in range(s0, n):
            t = (i - s0) / SAMPLE_RATE
            env = min(1.0, t / 0.008) * math.exp(-t * 7.5)
            buf[i] += (math.sin(2.0 * math.pi * f * t) + 0.35 * math.sin(4.0 * math.pi * f * t)) * env * gain
    return lowpass_2stage(buf, 3600.0)


def make_sfx_impact(f_start: float, f_end: float, dur: float, decay: float, gain: float = 0.45) -> list[float]:
    n = int(dur * SAMPLE_RATE)
    buf = [0.0] * n
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        f = f_end + (f_start - f_end) * math.exp(-t * decay)
        phase += 2.0 * math.pi * f / SAMPLE_RATE
        env = math.exp(-t * decay)
        buf[i] = math.sin(phase) * env * gain
    return buf


def main() -> None:
    manifest = {"provider": "local-synth-bgm-bed", "tracks": []}
    manifest["tracks"].append(save_wav(build_bgm_prep(), "bgm_prep"))
    manifest["tracks"].append(save_wav(build_bgm_combat(), "bgm_combat"))

    sfx_specs = {
        "sfx_buy": make_sfx_chime([587.33, 880.0], 0.05, 0.30),
        "sfx_star_up": make_sfx_chime([440.0, 587.33, 739.99, 880.0, 1174.66], 0.07, 0.68),
        "sfx_craft": make_sfx_chime([329.63, 493.88, 659.25, 987.77], 0.06, 0.55),
        "sfx_deploy": make_sfx_impact(220.0, 95.0, 0.16, 22.0, 0.42),
        "sfx_attack_melee": make_sfx_impact(340.0, 120.0, 0.13, 28.0, 0.30),
        "sfx_attack_ranged": make_sfx_impact(920.0, 420.0, 0.11, 30.0, 0.20),
        "sfx_spell": make_sfx_chime([523.25, 659.25, 783.99, 1046.5], 0.04, 0.45, 0.26),
        "sfx_freeze": make_sfx_chime([1318.5, 1760.0, 2093.0], 0.03, 0.34, 0.20),
        "sfx_victory": make_sfx_chime([293.66, 369.99, 440.0, 587.33, 739.99], 0.09, 0.90),
        "sfx_defeat": make_sfx_chime([293.66, 261.63, 220.0, 164.81], 0.14, 0.98),
    }
    for name, samples in sfx_specs.items():
        manifest["tracks"].append(save_wav(samples, name))

    meta_path = os.path.join(OUT_DIR, "audio_manifest.json")
    with open(meta_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2)
    print(f"Generated {len(manifest['tracks'])} WAV audio assets into {OUT_DIR}")


if __name__ == "__main__":
    main()
