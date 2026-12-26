"""Generate 4 seamlessly-looping cozy RPG background music tracks (WAV, 22050 Hz 16-bit mono):
  - audio/bgm/bgm_village.wav  (村莊：輕鬆溫暖 — F major, 92 BPM, 24 bars ≈ 62.6s)
  - audio/bgm/bgm_battle.wav   (戰鬥：緊張有節奏 — D minor, 136 BPM, 32 bars ≈ 56.5s)
  - audio/bgm/bgm_gather.wav   (採集：輕快熱鬧 — G major, 118 BPM, 32 bars ≈ 65.1s)
  - audio/bgm/bgm_base.wav     (據點：悠閒經營感 — C major, 84 BPM, 24 bars ≈ 68.6s)
Uses pure Python stdlib (zero external deps) with circular delay reverb so the loop seam is mathematically seamless!
"""
import array
import math
from pathlib import Path
import random
import wave

BASE_DIR = Path(__file__).resolve().parent.parent
OUT_DIR = BASE_DIR / "audio" / "bgm"
OUT_DIR.mkdir(parents=True, exist_ok=True)
SR = 22050

NOTE_FREQ = {}
_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
for octv in range(1, 7):
    for i, nm in enumerate(_NAMES):
        midi = (octv + 1) * 12 + i
        NOTE_FREQ[f"{nm}{octv}"] = 440.0 * (2.0 ** ((midi - 69) / 12.0))


def _mix_note(buf, start_s, dur_s, freq, amp, inst="flute"):
    n = len(buf)
    i0 = int(start_s * SR)
    m = int(dur_s * SR)
    if m <= 0:
        return
    inv_sr = 1.0 / SR
    tau = 2.0 * math.pi
    att = min(0.06, dur_s * 0.22) if inst in ("flute", "pad") else min(0.008, dur_s * 0.15)
    rel = min(0.18, dur_s * 0.35) if inst in ("flute", "pad") else min(0.12, dur_s * 0.45)
    for k in range(m):
        t = k * inv_sr
        if t < att:
            env = t / att
        elif t > dur_s - rel:
            env = max(0.0, (dur_s - t) / rel)
        else:
            env = 1.0
        if inst == "harp":
            env *= math.exp(-t * 3.8)
            val = math.sin(tau * freq * t) + 0.35 * math.sin(tau * 2 * freq * t) + 0.12 * math.sin(tau * 3 * freq * t)
        elif inst == "kalimba":
            env *= math.exp(-t * 5.2)
            val = math.sin(tau * freq * t) + 0.22 * math.sin(tau * 2.0 * freq * t) + 0.08 * math.sin(tau * 4.0 * freq * t)
        elif inst == "flute":
            vib = 1.0 + 0.004 * math.sin(tau * 5.2 * t)
            val = 0.85 * math.sin(tau * freq * vib * t) + 0.18 * math.sin(tau * 2 * freq * vib * t)
        elif inst == "pad":
            val = 0.65 * math.sin(tau * freq * t) + 0.25 * math.sin(tau * 1.003 * freq * t) + 0.12 * math.sin(tau * 2 * freq * t)
        elif inst == "bass":
            env *= math.exp(-t * 2.2)
            val = 0.82 * math.sin(tau * freq * t) + 0.28 * math.sin(tau * 2 * freq * t)
        elif inst == "lead":
            env *= math.exp(-t * 1.6)
            val = 0.60 * math.sin(tau * freq * t) + 0.32 * math.sin(tau * 2 * freq * t) + 0.16 * math.sin(tau * 3 * freq * t)
        else:
            val = math.sin(tau * freq * t)
        idx = (i0 + k) % n
        buf[idx] += val * env * amp


def _mix_drum(buf, start_s, kind, amp, rng):
    n = len(buf)
    i0 = int(start_s * SR)
    if kind == "kick":
        m = int(0.16 * SR)
        phase = 0.0
        for k in range(m):
            t = k / SR
            f = 135.0 * math.exp(-t * 22.0) + 46.0
            phase += 2.0 * math.pi * f / SR
            buf[(i0 + k) % n] += math.sin(phase) * math.exp(-t * 18.0) * amp
    elif kind == "snare":
        m = int(0.12 * SR)
        for k in range(m):
            t = k / SR
            nz = rng.uniform(-1.0, 1.0)
            tone = math.sin(2.0 * math.pi * 195.0 * t) * math.exp(-t * 36.0)
            buf[(i0 + k) % n] += (nz * 0.68 + tone * 0.32) * math.exp(-t * 24.0) * amp
    elif kind == "hat":
        m = int(0.05 * SR)
        for k in range(m):
            t = k / SR
            buf[(i0 + k) % n] += rng.uniform(-1.0, 1.0) * math.exp(-t * 72.0) * amp


def _apply_circular_reverb(buf, delay_s=0.22, feedback=0.28):
    n = len(buf)
    d = int(delay_s * SR)
    out = array.array("f", [0.0]) * n
    for i in range(n):
        out[i] = buf[i] + feedback * buf[(i - d) % n] + (feedback * 0.5) * buf[(i - d * 2) % n]
    # Gentle 1-pole low-pass for cozy warmth
    alpha = 0.42
    prev = 0.0
    for i in range(n):
        prev = prev + alpha * (out[i] - prev)
        out[i] = prev
    return out


def _save_wav(path, buf):
    peak = max(1e-6, max(abs(x) for x in buf))
    gain = 0.88 / peak
    pcm = array.array("h", (max(-32767, min(32767, int(x * gain * 32767))) for x in buf))
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(SR)
        wf.writeframes(pcm.tobytes())
    dur = len(buf) / SR
    sz = path.stat().st_size / 1e6
    print(f"Saved BGM {path.name} | {dur:.1f}s | {sz:.2f} MB")


def gen_village():
    # F major, 92 BPM, 24 bars (4/4) ≈ 62.6s
    beat = 60.0 / 92.0
    bars = 24
    buf = array.array("f", [0.0]) * int(bars * 4 * beat * SR)
    prog = [
        ("F3", ["F4", "A4", "C5"]), ("D3", ["F4", "A4", "D5"]),
        ("A#2", ["D4", "F4", "A#4"]), ("C3", ["E4", "G4", "C5"]),
    ]
    mel = [
        [(0, "A5", 1.5), (1.5, "G5", 0.5), (2, "F5", 1.0), (3, "C5", 1.0)],
        [(0, "D5", 1.0), (1, "F5", 1.0), (2, "A5", 2.0)],
        [(0, "G5", 1.5), (1.5, "F5", 0.5), (2, "D5", 1.0), (3, "F5", 1.0)],
        [(0, "E5", 1.0), (1, "G5", 1.0), (2, "C5", 2.0)],
    ]
    for b in range(bars):
        t0 = b * 4 * beat
        bass_n, ch = prog[b % 4]
        _mix_note(buf, t0, 3.8 * beat, NOTE_FREQ[bass_n], 0.24, "bass")
        for cn in ch:
            _mix_note(buf, t0, 3.9 * beat, NOTE_FREQ[cn], 0.08, "pad")
        for step in range(8):
            _mix_note(buf, t0 + step * 0.5 * beat, 0.9 * beat, NOTE_FREQ[ch[step % 3]], 0.14, "harp")
        if b >= 4 or b % 2 == 0:
            for off, mn, d in mel[(b + (0 if b < 12 else 0)) % 4]:
                octave_shift = 1.0 if b < 16 else (0.5 if mn.startswith("A") else 1.0)
                _mix_note(buf, t0 + off * beat, d * beat * 0.92, NOTE_FREQ[mn] * octave_shift, 0.20, "flute")
    _save_wav(OUT_DIR / "bgm_village.wav", _apply_circular_reverb(buf, 0.24, 0.30))


def gen_battle():
    # D minor, 136 BPM, 32 bars ≈ 56.5s
    beat = 60.0 / 136.0
    bars = 32
    rng = random.Random(42)
    buf = array.array("f", [0.0]) * int(bars * 4 * beat * SR)
    prog = [
        ("D3", ["D4", "F4", "A4"]), ("A#2", ["D4", "F4", "A#4"]),
        ("C3", ["E4", "G4", "C5"]), ("A2", ["C#4", "E4", "A4"]),
    ]
    mel = [
        [(0, "D5", 0.5), (0.5, "F5", 0.5), (1, "A5", 1.0), (2, "G5", 0.5), (2.5, "F5", 0.5), (3, "E5", 1.0)],
        [(0, "D5", 1.0), (1, "A#4", 0.5), (1.5, "D5", 0.5), (2, "F5", 1.5), (3.5, "E5", 0.5)],
        [(0, "G5", 0.5), (0.5, "E5", 0.5), (1, "C5", 1.0), (2, "G5", 1.0), (3, "F5", 1.0)],
        [(0, "E5", 1.0), (1, "C#5", 1.0), (2, "A4", 1.0), (3, "C#5", 0.5), (3.5, "E5", 0.5)],
    ]
    for b in range(bars):
        t0 = b * 4 * beat
        bass_n, ch = prog[b % 4]
        for s in range(8):
            _mix_note(buf, t0 + s * 0.5 * beat, 0.42 * beat, NOTE_FREQ[bass_n] * (1.0 if s % 2 == 0 else 1.5 if s == 7 else 1.0), 0.25, "bass")
            _mix_drum(buf, t0 + s * 0.5 * beat, "hat", 0.08, rng)
        for k in (0, 2):
            _mix_drum(buf, t0 + k * beat, "kick", 0.36, rng)
        for k in (1, 3):
            _mix_drum(buf, t0 + k * beat, "snare", 0.24, rng)
        for cn in ch:
            _mix_note(buf, t0, 0.45 * beat, NOTE_FREQ[cn], 0.12, "lead")
            _mix_note(buf, t0 + 2 * beat, 0.45 * beat, NOTE_FREQ[cn], 0.12, "lead")
        for off, mn, d in mel[b % 4]:
            _mix_note(buf, t0 + off * beat, d * beat * 0.88, NOTE_FREQ[mn], 0.20, "lead")
    _save_wav(OUT_DIR / "bgm_battle.wav", _apply_circular_reverb(buf, 0.16, 0.22))


def gen_gather():
    # G major, 118 BPM, 32 bars ≈ 65.1s
    beat = 60.0 / 118.0
    bars = 32
    rng = random.Random(7)
    buf = array.array("f", [0.0]) * int(bars * 4 * beat * SR)
    prog = [
        ("G3", ["G4", "B4", "D5"]), ("C3", ["C4", "E4", "G4"]),
        ("D3", ["D4", "F#4", "A4"]), ("G3", ["B4", "D5", "G5"]),
    ]
    mel = [
        [(0, "G5", 0.5), (0.5, "A5", 0.5), (1, "B5", 1.0), (2, "G5", 0.5), (2.5, "D5", 0.5), (3, "B5", 1.0)],
        [(0, "C5", 0.5), (0.5, "E5", 0.5), (1, "G5", 1.0), (2, "E5", 1.0), (3, "D5", 1.0)],
        [(0, "F#5", 0.5), (0.5, "A5", 0.5), (1, "D5", 1.0), (2, "A5", 0.5), (2.5, "G5", 0.5), (3, "F#5", 1.0)],
        [(0, "G5", 1.0), (1, "D5", 0.5), (1.5, "E5", 0.5), (2, "G5", 2.0)],
    ]
    for b in range(bars):
        t0 = b * 4 * beat
        bass_n, ch = prog[b % 4]
        _mix_note(buf, t0, 1.5 * beat, NOTE_FREQ[bass_n], 0.22, "bass")
        _mix_note(buf, t0 + 2 * beat, 1.5 * beat, NOTE_FREQ[bass_n] * 1.5, 0.16, "bass")
        _mix_drum(buf, t0, "kick", 0.20, rng)
        _mix_drum(buf, t0 + 2 * beat, "kick", 0.16, rng)
        for s in (1, 3):
            _mix_drum(buf, t0 + s * beat, "hat", 0.10, rng)
        for s in range(8):
            _mix_note(buf, t0 + s * 0.5 * beat, 0.48 * beat, NOTE_FREQ[ch[s % 3]], 0.13, "kalimba")
        for off, mn, d in mel[b % 4]:
            _mix_note(buf, t0 + off * beat, d * beat * 0.85, NOTE_FREQ[mn], 0.19, "kalimba")
    _save_wav(OUT_DIR / "bgm_gather.wav", _apply_circular_reverb(buf, 0.18, 0.24))


def gen_base():
    # C major, 84 BPM, 24 bars ≈ 68.6s
    beat = 60.0 / 84.0
    bars = 24
    buf = array.array("f", [0.0]) * int(bars * 4 * beat * SR)
    prog = [
        ("C3", ["E4", "G4", "B4"]), ("A2", ["C4", "E4", "G4"]),
        ("F2", ["A3", "C4", "E4"]), ("G2", ["B3", "D4", "F4"]),
    ]
    mel = [
        [(0, "G5", 2.0), (2, "E5", 1.0), (3, "C5", 1.0)],
        [(0, "E5", 1.5), (1.5, "D5", 0.5), (2, "C5", 2.0)],
        [(0, "F5", 1.0), (1, "A5", 1.0), (2, "G5", 1.0), (3, "E5", 1.0)],
        [(0, "D5", 2.0), (2, "G4", 1.0), (3, "B4", 1.0)],
    ]
    for b in range(bars):
        t0 = b * 4 * beat
        bass_n, ch = prog[b % 4]
        _mix_note(buf, t0, 3.8 * beat, NOTE_FREQ[bass_n], 0.22, "bass")
        for cn in ch:
            _mix_note(buf, t0, 3.9 * beat, NOTE_FREQ[cn], 0.09, "pad")
        for s in range(4):
            _mix_note(buf, t0 + s * beat, 1.4 * beat, NOTE_FREQ[ch[s % 3]], 0.11, "harp")
        if b >= 2:
            for off, mn, d in mel[b % 4]:
                _mix_note(buf, t0 + off * beat, d * beat * 0.94, NOTE_FREQ[mn], 0.17, "kalimba")
    _save_wav(OUT_DIR / "bgm_base.wav", _apply_circular_reverb(buf, 0.28, 0.32))


def main():
    gen_village()
    gen_battle()
    gen_gather()
    gen_base()
    print("=== WAVE 10 BGM DONE (4 loopable WAVs) ===")


if __name__ == "__main__":
    main()
