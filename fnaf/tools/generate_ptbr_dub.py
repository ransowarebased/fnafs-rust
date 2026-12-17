"""Mix voice-only PT-BR tracks with local effects using FFmpeg, without Piper."""
from __future__ import annotations

import argparse
import os
import array
import random
import struct
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET_SR = 22050


def sound(stem: str) -> Path:
    pack = Path(os.environ.get("FNAF_ASSETS", ROOT / "assets-lossless"))
    candidates = [(pack, "flac"), (pack, "wav")]
    if "FNAF_ASSETS" not in os.environ:
        candidates.append((ROOT / "assets", "wav"))
    for directory, ext in candidates:
        path = directory / "sounds" / f"{stem}.{ext}"
        if path.is_file():
            return path
    raise FileNotFoundError(f"Missing local sound {stem}. Prepare the game assets first.")


NIGHT_CONFIG: dict[int, dict] = {
    1: {
        "stem": "voiceover1c",
        # Preserve original 3 rings + pickup click (0..18.50s) and hangup tail (203.85..end).
        "sfx_windows": [(0.0, 18.50), (203.85, None)],
        "call_start": 18.50,
        "call_end": 203.85,
    },
    2: {
        "stem": "voiceover2a",
        "sfx_windows": [(0.0, 18.30), (100.05, None)],
        "call_start": 18.30,
        "call_end": 100.05,
    },
    3: {
        "stem": "voiceover3",
        "sfx_windows": [(0.0, 19.30), (72.55, None)],
        "call_start": 19.30,
        "call_end": 72.55,
    },
    4: {
        "stem": "voiceover4",
        # Preserve rings+pickup (0..17.30) and final scream + hangup (58.18..end).
        # Door banging (27.35..28.30), Toreador March (52.35..54.45), and groans+steps
        # (54.55..57.15) are mixed from clean SFX WAVs to eliminate English speech bleed.
        "sfx_windows": [
            (0.0, 17.30),
            (58.18, None),
        ],
        "call_start": 17.30,
        "call_end": 58.20,
    },
    5: {
        "stem": "voiceover5",
        # Preserve rings+pickup (0..17.08) and final hangup click (36.02..end).
        "sfx_windows": [(0.0, 17.08), (36.02, None)],
        "call_start": 17.08,
        "call_end": 36.02,
    },
}

def read_wav_mono_s16(path: Path) -> tuple[int, list[int]]:
    with wave.open(str(path), "rb") as w:
        sr = w.getframerate()
        ch = w.getnchannels()
        sw = w.getsampwidth()
        n = w.getnframes()
        raw = w.readframes(n)
    if sw != 2:
        raise RuntimeError(f"Expected 16-bit PCM in {path}, got {sw * 8}-bit")
    data = array.array("h")
    data.frombytes(raw)
    if ch == 1:
        return sr, list(data)
    mono = [int(sum(data[i * ch + c] for c in range(ch)) / ch) for i in range(n)]
    return sr, mono


def write_wav_mono_s16(path: Path, sr: int, samples: list[int]) -> None:
    arr = array.array("h", (max(-32768, min(32767, int(s))) for s in samples))
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(arr.tobytes())


def resample_wav_to_22050(src_wav: Path, work_dir: Path, tag: str, extra_af: str | None = None) -> list[int]:
    out_wav = work_dir / f"orig_{tag}.wav"
    cmd = ["ffmpeg", "-y", "-loglevel", "error", "-i", str(src_wav)]
    if extra_af:
        cmd.extend(["-af", extra_af])
    cmd.extend(["-ac", "1", "-ar", str(TARGET_SR), "-sample_fmt", "s16", str(out_wav)])
    subprocess.run(cmd, check=True)
    _, samples = read_wav_mono_s16(out_wav)
    return samples


def check_flac_metadata(flac_path: Path) -> tuple[bytes, int, int, int, int]:
    """Read magic bytes and STREAMINFO block from a FLAC file."""
    data = flac_path.read_bytes()
    magic = data[:4]
    if magic != b"fLaC":
        raise RuntimeError(f"{flac_path} does not start with fLaC (got {magic!r})")
    info = data[8:42]
    val = struct.unpack(">Q", info[10:18])[0]
    sr = (val >> 44) & 0xFFFFF
    channels = ((val >> 41) & 0x7) + 1
    bps = ((val >> 36) & 0x1F) + 1
    total_samples = val & 0xFFFFFFFFF
    return magic, sr, channels, bps, total_samples


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "dub-ptbr")
    out_dir = parser.parse_args().out.resolve()
    if out_dir != ROOT / "dub-ptbr" and ROOT / "target" not in out_dir.parents:
        parser.error("Output must be dub-ptbr or a subdirectory of target")
    out_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out_dir) as tmp:
        work_dir = Path(tmp)
        # Pre-filter clean SFX for Night 4 (door knocks, Freddy music box, groans + deep steps)
        knock_samples = resample_wav_to_22050(
            sound("knock2"),
            work_dir,
            "knock2_phone",
            extra_af="aresample=8000,highpass=f=480,lowpass=f=2400,aresample=22050,volume=0.80",
        )
        musicbox_samples = resample_wav_to_22050(
            sound("music box"),
            work_dir,
            "musicbox_phone",
            extra_af="aresample=8000,highpass=f=480,lowpass=f=2400,aresample=22050,volume=0.45",
        )
        groan_samples = resample_wav_to_22050(
            sound("Vocals_Breaths_S_35972012"),
            work_dir,
            "groan_phone",
            extra_af="aresample=8000,highpass=f=420,lowpass=f=2400,aresample=22050,volume=0.65",
        )
        steps_samples = resample_wav_to_22050(
            sound("deep steps"),
            work_dir,
            "steps_phone",
            extra_af="aresample=8000,highpass=f=350,lowpass=f=2200,aresample=22050,volume=0.35",
        )

        total_bytes = 0
        for night in range(1, 6):
            cfg = NIGHT_CONFIG[night]
            stem = cfg["stem"]
            orig_wav = sound(stem)
            voice = ROOT / "dub-voice" / f"{stem}.flac"
            timeline = resample_wav_to_22050(voice, work_dir, "speech")
            total_frames = len(timeline)
            orig_22k = resample_wav_to_22050(orig_wav, work_dir, stem)
            if abs(len(orig_22k) - total_frames) > 2:
                raise ValueError(f"Local recording duration mismatch for {stem}")

            # 1. Subtle band-limited landline hiss during the active call (matches ~24 RMS in voiceover1c.wav).
            rng = random.Random(1987 + night)
            c_start = int(round(cfg["call_start"] * TARGET_SR))
            c_end = min(total_frames, int(round(cfg["call_end"] * TARGET_SR)))
            floor_amp = 150.0 if night == 5 else 42.0
            lp = 0.0
            prev_white = 0.0
            for i in range(c_start, c_end):
                white = rng.uniform(-1.0, 1.0)
                hp = white - 0.85 * prev_white
                prev_white = white
                lp = 0.55 * lp + 0.45 * hp
                timeline[i] += int(round(lp * floor_amp))

            # 2. Preserve original rings, pickup/hangup clicks, and Night 4 clean SFX.
            fade_len = int(TARGET_SR * 0.025)
            for w_start, w_end in cfg["sfx_windows"]:
                i0 = max(0, int(round(w_start * TARGET_SR)))
                i1 = total_frames if w_end is None else min(total_frames, int(round(w_end * TARGET_SR)))
                i1 = min(i1, len(orig_22k))
                seg_len = i1 - i0
                if seg_len <= 0:
                    continue
                for j in range(seg_len):
                    w = 1.0
                    if w_start > 0.0 and j < fade_len:
                        w = min(w, j / float(fade_len))
                    if w_end is not None and j >= seg_len - fade_len:
                        w = min(w, (seg_len - 1 - j) / float(fade_len))
                    timeline[i0 + j] += int(round(orig_22k[i0 + j] * w))

            # Night 4: place clean phone-filtered SFX (door knocks, Freddy music box, groans+steps)
            if night == 4:
                sfx_overlays = [
                    (27.35, 0.95, knock_samples),
                    (52.35, 2.15, musicbox_samples),
                    (54.55, 2.55, groan_samples),
                    (54.55, 2.55, steps_samples),
                ]
                s_fade = int(TARGET_SR * 0.030)
                for s_start, s_dur, s_buf in sfx_overlays:
                    i0 = int(round(s_start * TARGET_SR))
                    slen = min(int(round(s_dur * TARGET_SR)), len(s_buf))
                    for j in range(slen):
                        w = 1.0
                        if j < s_fade:
                            w = j / float(s_fade)
                        elif j >= slen - s_fade:
                            w = (slen - 1 - j) / float(s_fade)
                        if i0 + j < total_frames:
                            timeline[i0 + j] += int(round(s_buf[j] * w))

            # Write timeline WAV and encode to FLAC compression level 12.
            timeline_wav = work_dir / f"{stem}_timeline.wav"
            write_wav_mono_s16(timeline_wav, TARGET_SR, timeline)

            out_flac = out_dir / f"{stem}.flac"
            subprocess.run(
                [
                    "ffmpeg",
                    "-y",
                    "-loglevel",
                    "error",
                    "-i",
                    str(timeline_wav),
                    "-ac",
                    "1",
                    "-ar",
                    str(TARGET_SR),
                    "-sample_fmt",
                    "s16",
                    "-compression_level",
                    "12",
                    str(out_flac),
                ],
                check=True,
            )

            magic, sr, ch, bps, flac_frames = check_flac_metadata(out_flac)
            if (sr, ch, bps, flac_frames) != (TARGET_SR, 1, 16, total_frames):
                raise ValueError(f"Invalid mix: {out_flac}")
            flac_dur = flac_frames / float(sr)
            size = out_flac.stat().st_size
            total_bytes += size
            print(
                f"Night {night}: {out_flac.name} | magic={magic.decode('ascii')} | "
                f"{sr}Hz {ch}ch {bps}bit | dur={flac_dur:.3f}s | "
                f"size={size / 1024:.1f} KiB ({size} bytes)"
            )

        print(f"Total dub-ptbr size: {total_bytes / (1024 * 1024):.2f} MiB ({total_bytes} bytes)")

    return 0


if __name__ == "__main__":
    sys.exit(main())
