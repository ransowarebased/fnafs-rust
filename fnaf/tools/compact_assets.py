#!/usr/bin/env python3
"""Build an optional lossy WebP/Vorbis asset pack without modifying originals.

Requires Pillow with WebP and an existing ffmpeg on PATH. No assets downloaded.
Original artwork/audio remain the property of Scott Cawthon. Compression is a
packaging option, not a claim of visual or waveform equivalence to the source.
"""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import json
from pathlib import Path
import shutil
import subprocess
import time

from PIL import Image, ImageChops, features


ROOT = Path(__file__).resolve().parents[1]


def total_bytes(directory: Path) -> int:
    return sum(path.stat().st_size for path in directory.rglob("*") if path.is_file())


def compress_image(source: Path, target: Path, quality: int, method: int) -> None:
    target.parent.mkdir(parents=True, exist_ok=True)
    with Image.open(source) as original:
        original.load()
        converted = original.convert("RGBA" if "A" in original.getbands() else "RGB")
        # Original counter/word glyphs keep exact RGB as well as exact alpha.
        glyphs = {52,81,82,84,85,86,87,123,128,146,249,*range(252,261),
                  187,*range(191,200),*range(556,566),251,447,207,208,189,475,481}
        converted.save(target, format="WEBP", quality=quality, method=method,
                       alpha_quality=100, lossless=int(source.stem) in glyphs)
        # WebP's RGB is lossy; dimensions and the alpha plane must remain exact.
        with Image.open(target) as packed:
            if packed.size != original.size:
                raise ValueError(f"Changed dimensions: {target}")
            if "A" in converted.getbands():
                packed_alpha = packed.convert("RGBA").getchannel("A")
                if ImageChops.difference(converted.getchannel("A"), packed_alpha).getbbox():
                    raise ValueError(f"Changed alpha plane: {target}")


def compress_sound(ffmpeg: str, source: Path, target: Path, quality: int) -> None:
    target.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([ffmpeg, "-nostdin", "-loglevel", "error", "-y", "-i", str(source),
                    "-vn", "-c:a", "libvorbis", "-q:a", str(quality), "-threads", "1",
                    str(target)], check=True, capture_output=True)
    with target.open("rb") as stream:
        if stream.read(4) != b"OggS":
            raise ValueError(f"Invalid Ogg output: {target}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=ROOT / "assets")
    parser.add_argument("--output", type=Path, default=ROOT / "assets-compact")
    parser.add_argument("--quality", type=int, default=85)
    parser.add_argument("--method", type=int, default=4)
    parser.add_argument("--audio-quality", type=int, default=3)
    parser.add_argument("--workers", type=int, default=4)
    args = parser.parse_args()
    if args.source.resolve() == args.output.resolve():
        parser.error("Output must be a separate directory to preserve the source")
    if not 0 <= args.quality <= 100 or not 0 <= args.method <= 6:
        parser.error("WebP quality must be 0..100 and method 0..6")
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg or not features.check("webp"):
        parser.error("Existing ffmpeg and Pillow WebP support are required")
    manifest = json.loads((args.source / "manifest.json").read_text(encoding="utf-8"))
    start = time.monotonic()
    jobs = []
    with ThreadPoolExecutor(max_workers=args.workers) as executor:
        for image in manifest["images"].values():
            original_path = image["file"]
            compressed_path = str(Path(original_path).with_suffix(".webp")).replace("\\", "/")
            jobs.append(executor.submit(compress_image, args.source / original_path,
                                        args.output / compressed_path, args.quality, args.method))
            image["file"] = compressed_path
        for name, original_path in manifest["sounds"].items():
            compressed_path = str(Path(original_path).with_suffix(".ogg")).replace("\\", "/")
            jobs.append(executor.submit(compress_sound, ffmpeg, args.source / original_path,
                                        args.output / compressed_path, args.audio_quality))
            manifest["sounds"][name] = compressed_path
        for completed, job in enumerate(as_completed(jobs), 1):
            job.result()
            if completed % 100 == 0 or completed == len(jobs):
                print(f"Converted and checked {completed}/{len(jobs)}", flush=True)
    manifest.setdefault("source", {})["compression"] = {
        "images": "WebP lossy RGB, lossless alpha", "quality": args.quality,
        "method": args.method, "sounds": "Ogg Vorbis", "audio_quality": args.audio_quality}
    args.output.mkdir(parents=True, exist_ok=True)
    temporary = args.output / "manifest.json.tmp"
    temporary.write_text(json.dumps(manifest, ensure_ascii=False, separators=(",", ":")) + "\n",
                         encoding="utf-8")
    temporary.replace(args.output / "manifest.json")
    print(json.dumps({"source_bytes": total_bytes(args.source),
                      "compact_bytes": total_bytes(args.output),
                      "image_count": len(manifest["images"]),
                      "sound_count": len(manifest["sounds"]),
                      "seconds": round(time.monotonic() - start, 1)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
