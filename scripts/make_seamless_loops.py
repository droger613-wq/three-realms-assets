"""Convert all 7 Lyria BGM MP3 tracks in audio/bgm/ into true seamless loops!
Steps per track:
  1. Decode MP3 -> 44.1 kHz stereo PCM via ffmpeg
  2. Trim leading dead silence (keep 10ms pre-attack)
  3. Trim trailing dead silence & fade-out tail using adaptive RMS threshold
  4. Apply equal-power cosine crossfade wrapping the tail over the head (zero-click seam!)
  5. Export both clean loop-ready MP3 (192 kbps, overwriting audio/bgm/bgm_*.mp3)
     and gapless OGG Vorbis (q=5, audio/bgm/bgm_*.ogg) for Bevy/WASM!
"""
import array
import math
from pathlib import Path
import subprocess

BASE_DIR = Path(__file__).resolve().parent.parent
BGM_DIR = BASE_DIR / "audio" / "bgm"
SR = 44100
CH = 2

CONFIG = {
    "bgm_village":  dict(tail_thresh=0.32, xfade_s=4.5),
    "bgm_battle_2": dict(tail_thresh=0.40, xfade_s=4.0),
    "bgm_battle_3": dict(tail_thresh=0.40, xfade_s=4.0),
    "bgm_battle_4": dict(tail_thresh=0.38, xfade_s=4.0),
    "bgm_battle_5": dict(tail_thresh=0.40, xfade_s=4.0),
    "bgm_boss":     dict(tail_thresh=0.35, xfade_s=4.0),
    "bgm_night":    dict(tail_thresh=0.16, xfade_s=5.5),
}


def _decode_pcm(mp3_path: Path):
    raw = subprocess.check_output(
        ["ffmpeg", "-v", "error", "-i", str(mp3_path), "-f", "s16le", "-ac", str(CH), "-ar", str(SR), "-"]
    )
    pcm = array.array("h")
    pcm.frombytes(raw)
    return pcm


def _window_rms(pcm, start_fr, length_fr, step=2):
    end_fr = min(len(pcm) // CH, start_fr + length_fr)
    s = 0.0
    cnt = 0
    for fr in range(start_fr, end_fr, step):
        idx = fr * CH
        l = pcm[idx] / 32768.0
        r = pcm[idx + 1] / 32768.0
        s += 0.5 * (l * l + r * r)
        cnt += 1
    return math.sqrt(s / max(1, cnt))


def process_track(mp3_path: Path):
    stem = mp3_path.stem
    cfg = CONFIG[stem]
    pcm = _decode_pcm(mp3_path)
    total_fr = len(pcm) // CH
    orig_dur = total_fr / SR

    # Compute median RMS over 0.5s windows
    win_half = SR // 2
    all_rms = [_window_rms(pcm, i, win_half, step=4) for i in range(0, total_fr - win_half, win_half)]
    med_rms = sorted(all_rms)[len(all_rms) // 2]

    # 1. Trim leading dead silence (10ms windows)
    win_lead = SR // 100
    lead_thresh = max(0.004, 0.03 * med_rms)
    start_fr = 0
    while start_fr + win_lead < total_fr and _window_rms(pcm, start_fr, win_lead, step=1) < lead_thresh:
        start_fr += win_lead
    start_fr = max(0, start_fr - int(0.01 * SR))

    # 2. Trim trailing silence / fade-out (50ms windows)
    win_tail = SR // 20
    tail_thresh = cfg["tail_thresh"] * med_rms
    end_fr = total_fr
    while end_fr - win_tail > start_fr + SR * 20 and _window_rms(pcm, end_fr - win_tail, win_tail, step=2) < tail_thresh:
        end_fr -= win_tail

    # 3. Equal-power crossfade wrap: blend tail[0:xfade] (fading out) with head[0:xfade] (fading in)
    xfade_fr = int(cfg["xfade_s"] * SR)
    body_len = end_fr - start_fr - xfade_fr
    assert body_len > SR * 30, f"{stem} trimmed too short: {body_len / SR:.1f}s"

    out = array.array("h", [0]) * (body_len * CH)
    # Copy middle unchanged region first
    mid_start = (start_fr + xfade_fr) * CH
    mid_end = (end_fr - xfade_fr) * CH
    out[xfade_fr * CH:] = pcm[mid_start:mid_end]

    # Equal-power crossfade on first xfade_fr frames
    tail_base = (end_fr - xfade_fr) * CH
    head_base = start_fr * CH
    half_pi = math.pi * 0.5
    for i in range(xfade_fr):
        t = i / (xfade_fr - 1)
        g_out = math.cos(t * half_pi)  # tail fades 1 -> 0
        g_in = math.sin(t * half_pi)   # head fades 0 -> 1
        oi = i * CH
        hi = head_base + oi
        ti = tail_base + oi
        for c in range(CH):
            v = int(pcm[ti + c] * g_out + pcm[hi + c] * g_in)
            out[oi + c] = -32767 if v < -32767 else (32767 if v > 32767 else v)

    # Check seam continuity (last 0.5s vs first 0.5s RMS)
    rms_head = _window_rms(out, 0, win_half, step=2)
    rms_tail = _window_rms(out, body_len - win_half, win_half, step=2)
    jump_l = abs(out[0] - out[(body_len - 1) * CH]) / 32768.0
    jump_r = abs(out[1] - out[(body_len - 1) * CH + 1]) / 32768.0

    # Write temp WAV -> encode gapless OGG + clean MP3
    raw_bytes = out.tobytes()
    ogg_out = BGM_DIR / f"{stem}.ogg"
    mp3_tmp = BGM_DIR / f"{stem}.loop_tmp.mp3"
    subprocess.run(
        ["ffmpeg", "-y", "-v", "error", "-f", "s16le", "-ar", str(SR), "-ac", str(CH), "-i", "-",
         "-c:a", "libvorbis", "-q:a", "5", str(ogg_out)],
        input=raw_bytes, check=True,
    )
    subprocess.run(
        ["ffmpeg", "-y", "-v", "error", "-f", "s16le", "-ar", str(SR), "-ac", str(CH), "-i", "-",
         "-c:a", "libmp3lame", "-b:a", "192k", str(mp3_tmp)],
        input=raw_bytes, check=True,
    )
    mp3_tmp.replace(mp3_path)

    new_dur = body_len / SR
    lead_cut = start_fr / SR
    tail_cut = (total_fr - end_fr) / SR
    ogg_mb = ogg_out.stat().st_size / 1e6
    mp3_mb = mp3_path.stat().st_size / 1e6
    print(
        f"[OK] {stem:13s} | {orig_dur:5.1f}s -> {new_dur:5.1f}s "
        f"(cut lead {lead_cut:.2f}s, tail {tail_cut:.2f}s, xfade {cfg['xfade_s']:.1f}s) | "
        f"seamRMS {rms_tail:.3f}->{rms_head:.3f} jump={max(jump_l,jump_r):.4f} | "
        f"OGG={ogg_mb:.2f}MB MP3={mp3_mb:.2f}MB"
    )


def main():
    for stem in ("bgm_village", "bgm_battle_2", "bgm_battle_3", "bgm_battle_4", "bgm_battle_5", "bgm_boss", "bgm_night"):
        p = BGM_DIR / f"{stem}.mp3"
        assert p.exists(), f"Missing {p}"
        process_track(p)
    print("=== ALL 7 LYRIA BGM TRACKS CONVERTED TO SEAMLESS LOOPS (OGG + MP3) ===")


if __name__ == "__main__":
    main()
