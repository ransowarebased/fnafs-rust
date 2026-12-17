#!/usr/bin/env python3
"""Generate Brazilian Portuguese (PT-BR) synthetic Phone Guy dubbing (.flac)
using Piper TTS (`pt_BR-faber-medium`), synced to `src/subtitles.rs` and
the original WAV durations in `assets/sounds/`.

Model files (`pt_BR-faber-medium.onnx` + `.onnx.json`) are cached outside the
repository in `%LOCALAPPDATA%/fnaf-ptbr-dub/piper-voices` (or `/tmp` on POSIX)
and automatically downloaded from HuggingFace (`rhasspy/piper-voices`) if missing.

Outputs:
  dub-ptbr/voiceover1c.flac
  dub-ptbr/voiceover2a.flac
  dub-ptbr/voiceover3.flac
  dub-ptbr/voiceover4.flac
  dub-ptbr/voiceover5.flac
"""

from __future__ import annotations

import array
import math
import os
import random
import re
import struct
import subprocess
import sys
import tempfile
import urllib.request
import wave
from dataclasses import dataclass
from pathlib import Path

from piper_tts.config import SynthesisConfig
from piper_tts.voice import PiperVoice

ROOT = Path(__file__).resolve().parent.parent
SUBTITLES_RS = ROOT / "src" / "subtitles.rs"
SOUNDS_DIR = ROOT / "assets" / "sounds"
OUT_DIR = ROOT / "dub-ptbr"

MODEL_BASE_URL = (
    "https://huggingface.co/rhasspy/piper-voices/resolve/main/pt/pt_BR/faber/medium"
)
MODEL_FILES = ("pt_BR-faber-medium.onnx", "pt_BR-faber-medium.onnx.json")

TARGET_SR = 22050
DEFAULT_LENGTH_SCALE = 0.88
MIN_LENGTH_SCALE = 0.72
TARGET_SPEECH_RMS = 3400.0
MAX_PEAK = 28000

# Realistic FNAF 1 Phone Guy landline / answering-machine chain:
# analog carbon-mic soft-clipping -> 8 kHz narrowband telephone crunch ->
# steep bandpass (560-2200 Hz) -> nasal handset midrange peak (~1150 Hz) ->
# tight office/handset reflection -> punchy AGC compression -> 22050 Hz.
PHONE_FILTER = (
    "volume=2.2,asoftclip=type=tanh,"
    "aresample=8000,"
    "highpass=f=560,highpass=f=560,"
    "lowpass=f=2200,lowpass=f=2200,"
    "equalizer=f=1150:width_type=o:width=0.9:g=6.5,"
    "equalizer=f=850:width_type=o:width=0.9:g=3.0,"
    "aecho=0.8:0.85:22:0.15,"
    "acompressor=threshold=-20dB:ratio=6:attack=3:release=50,"
    "aresample=22050"
)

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

NIGHT_5_CREEPY_LINES = [
    "A alegria e a força silenciosa preenchem a sala. A energia oculta desperta nas máquinas.",
    "Eles caminham no escuro atrás da porta, observando cada movimento seu na vigilância.",
    "Você não deveria estar aqui esta noite. Estamos esperando você no fim do corredor.",
]


@dataclass
class Cue:
    night: int
    index: int
    start: float
    end: float
    text: str
    tts_text: str
    is_eerie: bool = False


def get_model_cache_dir() -> Path:
    local_app = os.environ.get("LOCALAPPDATA")
    base = Path(local_app) if local_app else Path(tempfile.gettempdir())
    return base / "fnaf-ptbr-dub" / "piper-voices"


def ensure_piper_model() -> tuple[Path, Path]:
    cache = get_model_cache_dir()
    cache.mkdir(parents=True, exist_ok=True)
    for fn in MODEL_FILES:
        dst = cache / fn
        if not dst.exists() or dst.stat().st_size < 100:
            print(f"Downloading {fn} into {cache} ...")
            urllib.request.urlretrieve(f"{MODEL_BASE_URL}/{fn}", dst)
    return cache / MODEL_FILES[0], cache / MODEL_FILES[1]


def parse_subtitles(path: Path) -> dict[int, list[Cue]]:
    src = path.read_text(encoding="utf-8")
    block_re = re.compile(
        r"const\s+NIGHT_(\d)_CUES:\s*&\[SubtitleCue\]\s*=\s*&\[(.*?)\];",
        re.DOTALL,
    )
    cue_re = re.compile(
        r'SubtitleCue\s*\{\s*start:\s*([0-9.]+),\s*end:\s*([0-9.]+),\s*text:\s*"((?:\\.|[^"\\])*)",?\s*\}',
        re.DOTALL,
    )
    result: dict[int, list[Cue]] = {}
    for bmatch in block_re.finditer(src):
        night = int(bmatch.group(1))
        body = bmatch.group(2)
        cues: list[Cue] = []
        for idx, cmatch in enumerate(cue_re.finditer(body)):
            start = float(cmatch.group(1))
            end = float(cmatch.group(2))
            raw_text = cmatch.group(3).replace('\\"', '"').replace("\\\\", "\\")
            cues.append(
                Cue(
                    night=night,
                    index=idx,
                    start=start,
                    end=end,
                    text=raw_text,
                    tts_text="",
                )
            )
        result[night] = cues
    if set(result.keys()) != {1, 2, 3, 4, 5}:
        raise RuntimeError(f"Expected nights 1..5 in {path}, found {sorted(result.keys())}")
    return result


def clean_tts_text(raw: str) -> str:
    """Normalize PT-BR subtitle text for clear Piper Faber pronunciation."""
    text = re.sub(r"\[[^\]]*\]", "", raw).strip()
    text = text.replace('"', "").strip()
    text = re.sub(r"\bFreddy Fazbear's Pizza\b", "Freddy Fazbear Pizza", text)
    text = re.sub(r"\bFazbear's\b", "Fazbear", text)
    text = re.sub(r"'(\d{2})\b", r"\1", text)
    text = re.sub(r"\bheh\b", "hã", text, flags=re.IGNORECASE)
    text = re.sub(r"\bOk\b\.?", "Certo.", text)
    text = re.sub(r"\s+", " ", text).strip()
    return text


def build_speech_cues(parsed: dict[int, list[Cue]]) -> list[Cue]:
    speech_cues: list[Cue] = []
    for night in range(1, 6):
        night_raw: list[Cue] = []
        eerie_idx = 0
        for cue in parsed[night]:
            if night == 5:
                if cue.text.startswith("[telefone"):
                    continue
                eerie_text = NIGHT_5_CREEPY_LINES[
                    min(eerie_idx, len(NIGHT_5_CREEPY_LINES) - 1)
                ]
                eerie_idx += 1
                night_raw.append(
                    Cue(
                        night=night,
                        index=cue.index,
                        start=cue.start,
                        end=cue.end,
                        text=cue.text,
                        tts_text=eerie_text,
                        is_eerie=True,
                    )
                )
                continue

            cleaned = clean_tts_text(cue.text)
            if not cleaned:
                continue

            start = cue.start
            end = cue.end
            # Night 4 cue "[melodia do Freddy tocando] Sabe..." keeps the music box up to 53.68s
            if night == 4 and "[melodia do Freddy" in cue.text:
                start = 53.72
                end = 54.48

            night_raw.append(
                Cue(
                    night=night,
                    index=cue.index,
                    start=start,
                    end=end,
                    text=cue.text,
                    tts_text=cleaned,
                    is_eerie=False,
                )
            )

        # Merge mid-sentence subtitle splits across tight gaps (<= 0.45s) when the first half
        # does not end a sentence, so speech flows naturally without rushing short chunks.
        i = 0
        while i < len(night_raw):
            cur = night_raw[i]
            if (
                not cur.is_eerie
                and i + 1 < len(night_raw)
                and not night_raw[i + 1].is_eerie
                and not cur.tts_text.endswith((".", "!", "?", "..."))
                and (night_raw[i + 1].start - cur.end) <= 0.45
                and (cur.end - cur.start) < 3.0
            ):
                nxt = night_raw[i + 1]
                merged_text = f"{cur.tts_text} {nxt.tts_text}"
                cur = Cue(
                    night=cur.night,
                    index=cur.index,
                    start=cur.start,
                    end=nxt.end,
                    text=f"{cur.text} {nxt.text}",
                    tts_text=merged_text,
                    is_eerie=False,
                )
                i += 2
                # Chain one more continuation if still mid-sentence and adjacent (e.g. legal disclaimer)
                while (
                    i < len(night_raw)
                    and not night_raw[i].is_eerie
                    and not cur.tts_text.endswith((".", "!", "?", "..."))
                    and (night_raw[i].start - cur.end) <= 0.25
                ):
                    nxt2 = night_raw[i]
                    cur = Cue(
                        night=cur.night,
                        index=cur.index,
                        start=cur.start,
                        end=nxt2.end,
                        text=f"{cur.text} {nxt2.text}",
                        tts_text=f"{cur.tts_text} {nxt2.tts_text}",
                        is_eerie=False,
                    )
                    i += 1
                speech_cues.append(cur)
            else:
                speech_cues.append(cur)
                i += 1

    return speech_cues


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


def trim_silence(samples: list[int], sr: int, thresh: int = 160, pad_ms: float = 15.0) -> list[int]:
    if not samples:
        return samples
    first = 0
    while first < len(samples) and abs(samples[first]) < thresh:
        first += 1
    last = len(samples) - 1
    while last > first and abs(samples[last]) < thresh:
        last -= 1
    if first >= last:
        return samples
    pad = int(sr * pad_ms / 1000.0)
    return samples[max(0, first - pad) : min(len(samples), last + pad + 1)]


def synthesize_piper_samples(voice: PiperVoice, text: str, length_scale: float) -> list[int]:
    cfg = SynthesisConfig(
        length_scale=length_scale,
        noise_scale=0.667,
        noise_w_scale=0.8,
        sentence_silence=0.05,
    )
    pcm = bytearray()
    for chunk in voice.synthesize(text, cfg):
        pcm.extend(chunk.audio_int16_bytes)
    arr = array.array("h")
    arr.frombytes(pcm)
    return trim_silence(list(arr), voice.config.sample_rate)


def build_atempo_chain(factor: float) -> list[str]:
    filters: list[str] = []
    remaining = factor
    while remaining > 2.0:
        filters.append("atempo=2.0")
        remaining /= 2.0
    while remaining < 0.5:
        filters.append("atempo=0.5")
        remaining /= 0.5
    if abs(remaining - 1.0) > 1e-3:
        filters.append(f"atempo={remaining:.4f}")
    return filters


def process_cue_audio(
    voice: PiperVoice, cue: Cue, work_dir: Path, idx: int
) -> tuple[list[int], float]:
    """Synthesize with Piper Faber, adapt length_scale natively to fit slot, and apply phone/eerie filters."""
    sr = voice.config.sample_rate
    slot_dur = max(0.25, cue.end - cue.start - 0.02)

    if cue.is_eerie:
        samples = synthesize_piper_samples(voice, cue.tts_text, length_scale=1.05)
        raw_wav = work_dir / f"raw_{idx:03d}.wav"
        write_wav_mono_s16(raw_wav, sr, samples)

        # Heavy pitch-down & slowed creepy cadence, robotic flanger + echo + bitcrush + bandpass.
        pitch_factor = 0.64
        pitched_dur = (len(samples) / float(sr)) / pitch_factor
        filters: list[str] = [
            f"asetrate={int(round(sr * pitch_factor))}",
            f"aresample={TARGET_SR}",
        ]
        tempo = 1.0
        if pitched_dur > slot_dur:
            tempo = pitched_dur / slot_dur
            filters.extend(build_atempo_chain(tempo))
        filters.extend(
            [
                "flanger=delay=5:depth=8:regen=65:speed=2.4",
                "tremolo=f=12:d=0.35",
                "aecho=0.8:0.75:55|120:0.50|0.35",
                "acrusher=bits=5:mode=log",
                "highpass=f=220",
                "lowpass=f=2600",
                "acompressor=threshold=-16dB:ratio=5",
            ]
        )
    else:
        length_scale = DEFAULT_LENGTH_SCALE
        samples = synthesize_piper_samples(voice, cue.tts_text, length_scale=length_scale)
        base_dur = len(samples) / float(sr)

        # First adapt Piper's native length_scale (no pitch/time-stretch artifacts)
        if base_dur > slot_dur:
            target_scale = max(MIN_LENGTH_SCALE, length_scale * (slot_dur / base_dur) * 0.96)
            if target_scale < length_scale - 0.02:
                samples = synthesize_piper_samples(voice, cue.tts_text, length_scale=target_scale)
                base_dur = len(samples) / float(sr)

        raw_wav = work_dir / f"raw_{idx:03d}.wav"
        write_wav_mono_s16(raw_wav, sr, samples)

        filters = []
        tempo = 1.0
        if base_dur > slot_dur:
            tempo = base_dur / slot_dur
            filters.extend(build_atempo_chain(tempo))
        filters.extend([PHONE_FILTER, f"aresample={TARGET_SR}"])

    proc_wav = work_dir / f"proc_{idx:03d}.wav"
    subprocess.run(
        [
            "ffmpeg",
            "-y",
            "-loglevel",
            "error",
            "-i",
            str(raw_wav),
            "-af",
            ",".join(filters),
            "-ac",
            "1",
            "-ar",
            str(TARGET_SR),
            "-sample_fmt",
            "s16",
            str(proc_wav),
        ],
        check=True,
    )

    _, out_samples = read_wav_mono_s16(proc_wav)
    out_samples = trim_silence(out_samples, TARGET_SR, thresh=90, pad_ms=10.0)
    max_frames = int(math.floor(slot_dur * TARGET_SR))
    if len(out_samples) > max_frames:
        out_samples = out_samples[:max_frames]

    if out_samples:
        rms = math.sqrt(sum(s * s for s in out_samples) / len(out_samples))
        target_rms = TARGET_SPEECH_RMS * (0.95 if cue.is_eerie else 1.0)
        if rms > 1.0:
            gain = target_rms / rms
            peak = max(abs(s) for s in out_samples)
            if peak * gain > MAX_PEAK:
                gain = MAX_PEAK / float(peak)
            out_samples = [int(round(s * gain)) for s in out_samples]

        # 5ms anti-click fade-in/out
        fade = min(int(TARGET_SR * 0.005), len(out_samples) // 4)
        for k in range(fade):
            w = k / float(fade)
            out_samples[k] = int(round(out_samples[k] * w))
            out_samples[-1 - k] = int(round(out_samples[-1 - k] * w))

    return out_samples, tempo


def resample_wav_to_22050(src_wav: Path, work_dir: Path, tag: str, extra_af: str | None = None) -> list[int]:
    out_wav = work_dir / f"orig_{tag}.wav"
    cmd = ["ffmpeg", "-y", "-loglevel", "error", "-i", str(src_wav)]
    if extra_af:
        cmd.extend(["-af", extra_af])
    cmd.extend(["-ac", "1", "-ar", str(TARGET_SR), "-sample_fmt", "s16", str(out_wav)])
    subprocess.run(cmd, check=True)
    _, samples = read_wav_mono_s16(out_wav)
    return samples


def get_wav_duration(path: Path) -> float:
    with wave.open(str(path), "rb") as w:
        return w.getnframes() / float(w.getframerate())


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
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    onnx_path, json_path = ensure_piper_model()
    voice = PiperVoice.load(onnx_path, config_path=json_path)
    print(f"Loaded Piper voice: {onnx_path.name} ({voice.config.sample_rate} Hz)")

    parsed = parse_subtitles(SUBTITLES_RS)
    speech_cues = build_speech_cues(parsed)
    print(
        f"Parsed {sum(len(v) for v in parsed.values())} subtitle cues -> "
        f"{len(speech_cues)} natural speech phrases."
    )

    with tempfile.TemporaryDirectory(prefix="fnaf_ptbr_piper_") as tmp:
        work_dir = Path(tmp)
        cues_by_night: dict[int, list[tuple[Cue, list[int]]]] = {n: [] for n in range(1, 6)}
        max_tempo = 1.0
        atempo_count = 0
        for idx, cue in enumerate(speech_cues):
            samples, tempo = process_cue_audio(voice, cue, work_dir, idx)
            if tempo > 1.01:
                atempo_count += 1
                max_tempo = max(max_tempo, tempo)
            cues_by_night[cue.night].append((cue, samples))

        print(
            f"Synthesized & filtered all speech phrases "
            f"(atempo needed on {atempo_count} phrases, max atempo={max_tempo:.2f}x)."
        )

        # Pre-filter clean SFX for Night 4 (door knocks, Freddy music box, groans + deep steps)
        knock_samples = resample_wav_to_22050(
            SOUNDS_DIR / "knock2.wav",
            work_dir,
            "knock2_phone",
            extra_af="aresample=8000,highpass=f=480,lowpass=f=2400,aresample=22050,volume=0.80",
        )
        musicbox_samples = resample_wav_to_22050(
            SOUNDS_DIR / "music box.wav",
            work_dir,
            "musicbox_phone",
            extra_af="aresample=8000,highpass=f=480,lowpass=f=2400,aresample=22050,volume=0.45",
        )
        groan_samples = resample_wav_to_22050(
            SOUNDS_DIR / "Vocals_Breaths_S_35972012.wav",
            work_dir,
            "groan_phone",
            extra_af="aresample=8000,highpass=f=420,lowpass=f=2400,aresample=22050,volume=0.65",
        )
        steps_samples = resample_wav_to_22050(
            SOUNDS_DIR / "deep steps.wav",
            work_dir,
            "steps_phone",
            extra_af="aresample=8000,highpass=f=350,lowpass=f=2200,aresample=22050,volume=0.35",
        )

        total_bytes = 0
        for night in range(1, 6):
            cfg = NIGHT_CONFIG[night]
            stem = cfg["stem"]
            orig_wav = SOUNDS_DIR / f"{stem}.wav"
            orig_dur = get_wav_duration(orig_wav)
            total_frames = int(round(orig_dur * TARGET_SR))
            timeline = [0] * total_frames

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
            orig_22k = resample_wav_to_22050(orig_wav, work_dir, stem)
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

            # 3. Place synthesized PT-BR speech phrases at exact subtitle timestamps.
            for cue, samples in cues_by_night[night]:
                pos = int(round(cue.start * TARGET_SR))
                end_pos = min(total_frames, pos + len(samples))
                for j in range(end_pos - pos):
                    timeline[pos + j] += samples[j]

            # Write timeline WAV and encode to FLAC compression level 12.
            timeline_wav = work_dir / f"{stem}_timeline.wav"
            write_wav_mono_s16(timeline_wav, TARGET_SR, timeline)

            out_flac = OUT_DIR / f"{stem}.flac"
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
            flac_dur = flac_frames / float(sr)
            size = out_flac.stat().st_size
            total_bytes += size
            print(
                f"Night {night}: {out_flac.name} | magic={magic.decode('ascii')} | "
                f"{sr}Hz {ch}ch {bps}bit | dur={flac_dur:.3f}s (orig={orig_dur:.3f}s) | "
                f"size={size / 1024:.1f} KiB ({size} bytes)"
            )

        print(f"Total dub-ptbr size: {total_bytes / (1024 * 1024):.2f} MiB ({total_bytes} bytes)")

    return 0


if __name__ == "__main__":
    sys.exit(main())
