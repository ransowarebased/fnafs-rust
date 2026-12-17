#!/usr/bin/env python3
"""Package local source PNG/PCM resources without changing decoded pixels/audio.

No resources are downloaded. Original FNAF artwork/audio belong to Scott Cawthon.
WebP is used only when all decoded RGBA bytes match, including RGB under alpha0;
otherwise the original PNG is retained byte for byte. Audio can be packaged as
lossless FLAC (default, verified PCM-identical against source WAV) or copied WAV.
This validates resource identity, not equivalence of the renderer/composition.
"""
from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import wave

from PIL import Image, features

ROOT = Path(__file__).resolve().parents[1]
EXPECTED_IMAGES = 804
EXPECTED_SOUNDS = 66


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def image_job(source: Path, output: Path, handle: str, info: dict, method: int) -> dict:
    original = source / info["file"]
    original_bytes = original.read_bytes()
    with Image.open(original) as image:
        rgba = image.convert("RGBA")
        size = rgba.size
        pixels = rgba.tobytes()
        relative = str(Path(info["file"]).with_suffix(".webp")).replace("\\", "/")
        target = output / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        rgba.save(target, format="WEBP", lossless=True, exact=True, quality=100, method=method)
    with Image.open(target) as packed:
        same = packed.size == size and packed.convert("RGBA").tobytes() == pixels
    fallback = not same
    if fallback:
        # Preserve even invisible RGB for platforms/encoders that canonicalize it.
        relative = info["file"]
        target = output / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(original, target)
    with Image.open(target) as packed:
        decoded = packed.convert("RGBA")
        if decoded.size != size or decoded.tobytes() != pixels:
            raise ValueError(f"RGBA differs for image {handle}")
    return {"handle": handle, "file": relative, "width": size[0], "height": size[1],
            "source_sha256": sha256(original_bytes), "rgba_sha256": sha256(pixels),
            "pack_sha256": sha256(target.read_bytes()), "bytes": target.stat().st_size,
            "rgba_identical": True, "png_fallback": fallback}


def sound_job(source: Path, output: Path, name: str, relative: str,
              audio_format: str, ffmpeg: str | None, flac_level: int) -> dict:
    original = source / relative
    data = original.read_bytes()
    if not (data[:4] == b"RIFF" and data[8:12] == b"WAVE"):
        raise ValueError(f"Expected original WAV for {name}")
    with wave.open(str(original), "rb") as orig_wav:
        orig_params = (orig_wav.getnchannels(), orig_wav.getsampwidth(), orig_wav.getframerate())
        orig_pcm = orig_wav.readframes(orig_wav.getnframes())
    if audio_format == "wav":
        target = output / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(original, target)
        packed = target.read_bytes()
        if packed != data:
            raise ValueError(f"Audio differs for {name}")
        return {"name": name, "file": relative, "bytes": len(data),
                "channels": orig_params[0], "sampwidth": orig_params[1], "sample_rate": orig_params[2],
                "source_sha256": sha256(data), "pack_sha256": sha256(packed),
                "pcm_identical": True, "byte_identical": True}

    assert ffmpeg is not None
    flac_relative = str(Path(relative).with_suffix(".flac")).replace("\\", "/")
    target = output / flac_relative
    target.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [ffmpeg, "-nostdin", "-loglevel", "error", "-y", "-i", str(original),
         "-vn", "-c:a", "flac", "-compression_level", str(flac_level), str(target)],
        check=True, capture_output=True,
    )
    packed = target.read_bytes()
    if packed[:4] != b"fLaC":
        raise ValueError(f"Invalid FLAC output for {name}")
    pcm_codec = "pcm_u8" if orig_params[1] == 1 else "pcm_s16le"
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
        tmp_path = Path(tmp.name)
    try:
        subprocess.run(
            [ffmpeg, "-nostdin", "-loglevel", "error", "-y", "-i", str(target),
             "-c:a", pcm_codec, str(tmp_path)],
            check=True, capture_output=True,
        )
        with wave.open(str(tmp_path), "rb") as dec_wav:
            dec_params = (dec_wav.getnchannels(), dec_wav.getsampwidth(), dec_wav.getframerate())
            dec_pcm = dec_wav.readframes(dec_wav.getnframes())
    finally:
        tmp_path.unlink(missing_ok=True)
    if dec_params != orig_params or dec_pcm != orig_pcm:
        raise ValueError(f"Decoded FLAC PCM differs for {name}")
    return {"name": name, "file": flac_relative, "bytes": len(packed),
            "channels": orig_params[0], "sampwidth": orig_params[1], "sample_rate": orig_params[2],
            "source_sha256": sha256(data), "pack_sha256": sha256(packed),
            "pcm_identical": True, "byte_identical": False}


def total_bytes(root: Path) -> int:
    return sum(p.stat().st_size for p in root.rglob("*") if p.is_file())


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=ROOT / "assets")
    parser.add_argument("--output", type=Path, default=ROOT / "assets-lossless")
    parser.add_argument("--report", type=Path, default=ROOT / "analysis/lossless-validation.json")
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument("--method", type=int, choices=range(7), default=4)
    parser.add_argument("--audio", choices=("flac", "wav"), default="flac")
    parser.add_argument("--flac-level", type=int, choices=range(13), default=12)
    args = parser.parse_args()
    if args.source.resolve() == args.output.resolve():
        parser.error("Output must be a separate directory to preserve originals")
    if not features.check("webp"):
        parser.error("Pillow with WebP support is required")
    ffmpeg = shutil.which("ffmpeg") if args.audio == "flac" else None
    if args.audio == "flac" and not ffmpeg:
        parser.error("Existing ffmpeg on PATH is required for FLAC packaging")
    manifest_bytes = (args.source / "manifest.json").read_bytes()
    manifest = json.loads(manifest_bytes)
    if len(manifest["images"]) != EXPECTED_IMAGES or len(manifest["sounds"]) != EXPECTED_SOUNDS:
        parser.error(f"Expected complete original pack: {EXPECTED_IMAGES} images and {EXPECTED_SOUNDS} sounds")
    if any(not x["file"].lower().endswith(".png") for x in manifest["images"].values()):
        parser.error("Source must contain original PNGs, not a lossy pack")
    images_dir = args.output / "images"
    if images_dir.is_dir():
        for stale in images_dir.rglob("*"):
            if stale.is_file():
                stale.unlink()
    sounds_dir = args.output / "sounds"
    if sounds_dir.is_dir():
        stale_ext = ".wav" if args.audio == "flac" else ".flac"
        for stale in sounds_dir.rglob(f"*{stale_ext}"):
            stale.unlink()
    started = time.monotonic()
    images, sounds = [], []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        jobs = [pool.submit(image_job, args.source, args.output, key, info, args.method)
                for key, info in manifest["images"].items()]
        jobs += [pool.submit(sound_job, args.source, args.output, name, relative,
                             args.audio, ffmpeg, args.flac_level)
                 for name, relative in manifest["sounds"].items()]
        for count, job in enumerate(as_completed(jobs), 1):
            item = job.result()
            if "handle" in item:
                images.append(item)
                manifest["images"][item["handle"]]["file"] = item["file"]
            else:
                sounds.append(item)
                manifest["sounds"][item["name"]] = item["file"]
            if count % 100 == 0 or count == len(jobs):
                print(f"Verified {count}/{len(jobs)}", flush=True)
    images.sort(key=lambda row: int(row["handle"]))
    sounds.sort(key=lambda row: row["name"])
    manifest.setdefault("source", {})["compression"] = {
        "images": "WebP lossless with exact RGBA validation; original PNG fallback",
        "sounds": "FLAC lossless with sample-identical PCM validation"
        if args.audio == "flac" else "original PCM WAV, byte-for-byte identical",
        "lossy": False}
    args.output.mkdir(parents=True, exist_ok=True)
    packed_manifest = json.dumps(manifest, ensure_ascii=False, separators=(",", ":")) + "\n"
    (args.output / "manifest.json").write_text(packed_manifest, encoding="utf8")
    png_fallbacks = [x["file"] for x in images if x["png_fallback"]]
    wav_8bit = [x["name"] for x in sounds if x["sampwidth"] == 1]
    report = {"utc": datetime.now(timezone.utc).isoformat(),
              "source": str(args.source.resolve()), "output": str(args.output.resolve()),
              "source_manifest_sha256": sha256(manifest_bytes),
              "source_executable": manifest.get("source", {}),
              "image_count": len(images), "sound_count": len(sounds),
              "images_rgba_identical": all(x["rgba_identical"] for x in images),
              "sounds_pcm_identical": all(x["pcm_identical"] for x in sounds),
              "sounds_byte_identical": all(x["byte_identical"] for x in sounds),
              "png_fallback_count": len(png_fallbacks),
              "png_fallbacks": png_fallbacks,
              "wav_8bit_count": len(wav_8bit),
              "wav_8bit_names": wav_8bit,
              "source_bytes": total_bytes(args.source), "output_bytes": total_bytes(args.output),
              "elapsed_seconds": round(time.monotonic()-started, 2),
              "images": images, "sounds": sounds,
              "scope": "Resource equality only; rendering/composition must be validated separately"}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf8")
    print(json.dumps({k: v for k, v in report.items()
                      if k not in {"images", "sounds", "source_executable"}},
                     ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
