"""Optional maintainer tool. Generate only Piper speech from PT-BR subtitles."""
from __future__ import annotations

import array
import math
import os
import re
import subprocess
import tempfile
import urllib.request
import wave
from dataclasses import dataclass
from pathlib import Path

from piper_tts.config import SynthesisConfig
from piper_tts.voice import PiperVoice

from generate_ptbr_dub import NIGHT_CONFIG, check_flac_metadata

ROOT = Path(__file__).resolve().parent.parent
SUBTITLES_RS = ROOT / "src" / "subtitles.rs"

MODEL_BASE_URL = (
    "https://huggingface.co/rhasspy/piper-voices/resolve/main/pt/pt_BR/faber/medium"
)
MODEL_FILES = ("pt_BR-faber-medium.onnx", "pt_BR-faber-medium.onnx.json")

TARGET_SR = 22050
DEFAULT_LENGTH_SCALE = 0.88
MIN_LENGTH_SCALE = 0.72
TARGET_SPEECH_RMS = 5600.0
MAX_PEAK = 30000

# Realistic FNAF Phone Guy landline / answering-machine chain:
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


@dataclass
class Cue:
    night: int
    index: int
    start: float
    end: float
    text: str
    tts_text: str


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
    if set(result.keys()) != {1, 2, 3, 4, 5, 6}:
        raise RuntimeError(f"Expected nights 1..6 in {path}, found {sorted(result.keys())}")
    return result


def clean_tts_text(raw: str) -> str:
    """Normalize PT-BR subtitle text for clear Piper Faber pronunciation."""
    text = re.sub(r"\[[^\]]*\]", "", raw).strip()
    text = text.replace('"', "").strip()
    text = re.sub(r"\bFreddy Fazbear's Pizza\b", "Freddy Fazbear Pizza", text)
    text = re.sub(r"\bFazbear's\b", "Fazbear", text)
    text = re.sub(r"\bFredbear's\b", "Fredbear", text)
    text = re.sub(r"\bKids' Cove\b", "Kids Cove", text)
    text = re.sub(r"'(\d{2})\b", r"\1", text)
    text = re.sub(r"\bheh\b", "hã", text, flags=re.IGNORECASE)
    text = re.sub(r"\bOk\b\.?", "Certo.", text)
    text = re.sub(r"\s+", " ", text).strip()
    return text


def build_speech_cues(parsed: dict[int, list[Cue]]) -> list[Cue]:
    speech_cues: list[Cue] = []
    for night in range(1, 7):
        night_raw: list[Cue] = []
        for cue in parsed[night]:
            cleaned = clean_tts_text(cue.text)
            if not cleaned:
                continue
            night_raw.append(
                Cue(
                    night=night,
                    index=cue.index,
                    start=cue.start,
                    end=cue.end,
                    text=cue.text,
                    tts_text=cleaned,
                )
            )

        # Merge mid-sentence subtitle splits across tight gaps (<= 0.45s) when the first half
        # does not end a sentence, so speech flows naturally without rushing short chunks.
        i = 0
        while i < len(night_raw):
            cur = night_raw[i]
            if (
                i + 1 < len(night_raw)
                and not cur.tts_text.endswith((".", "!", "?", "...", ":"))
                and (night_raw[i + 1].start - cur.end) <= 0.45
                and (cur.end - cur.start) < 3.0
            ):
                nxt = night_raw[i + 1]
                cur = Cue(
                    night=cur.night,
                    index=cur.index,
                    start=cur.start,
                    end=nxt.end,
                    text=f"{cur.text} {nxt.text}",
                    tts_text=f"{cur.tts_text} {nxt.tts_text}",
                )
                i += 2
                while (
                    i < len(night_raw)
                    and not cur.tts_text.endswith((".", "!", "?", "...", ":"))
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
    """Synthesize with Piper Faber, adapt length_scale natively to fit slot, and apply phone filter."""
    sr = voice.config.sample_rate
    slot_dur = max(0.25, cue.end - cue.start - 0.02)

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

    filters: list[str] = []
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
        if rms > 1.0:
            gain = TARGET_SPEECH_RMS / rms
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


WORK = ROOT / "target" / "voice-render"
OUT = ROOT / "dub-voice"
# Exact 22050 Hz frame counts matching ffmpeg resampling of 8 kHz call 1b..6b.
FRAMES = [4144780, 2526134, 1878724, 1408023, 1150831, 1168209]


def render_voice() -> None:
    model, config = ensure_piper_model()
    voice = PiperVoice.load(model, config_path=config)
    cues = build_speech_cues(parse_subtitles(SUBTITLES_RS))
    for n, length in enumerate(FRAMES, 1):
        samples = [0] * length
        max_tempo = 1.0
        for i, cue in enumerate(cues):
            if cue.night != n:
                continue
            speech, tempo = process_cue_audio(voice, cue, WORK, i)
            max_tempo = max(max_tempo, tempo)
            start = round(cue.start * TARGET_SR)
            assert start + len(speech) <= length, (
                f"Night {n} cue {i} overflows timeline: {start + len(speech)} > {length}"
            )
            samples[start : start + len(speech)] = speech
        write_wav_mono_s16(WORK / f"{n}.wav", TARGET_SR, samples)
        print(f"Rendered speech {n} (max_tempo={max_tempo:.2f})", flush=True)


def encode() -> None:
    OUT.mkdir(exist_ok=True)
    for n, length in enumerate(FRAMES, 1):
        stem = NIGHT_CONFIG[n]["stem"]
        out = OUT / f"{stem}.flac"
        subprocess.run(
            [
                "ffmpeg",
                "-v",
                "error",
                "-y",
                "-i",
                str(WORK / f"{n}.wav"),
                "-map_metadata",
                "-1",
                "-compression_level",
                "12",
                str(out),
            ],
            check=True,
        )
        if check_flac_metadata(out)[1:] != (TARGET_SR, 1, 16, length):
            raise ValueError(f"Invalid voice track: {out}")


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    render_voice()
    encode()
