#!/usr/bin/env python3
"""Prepare external assets from a local CTFAK-CPP dump (Python stdlib only).

This script was written for this Rust port; no extractor source is incorporated.
Input provenance: the user's FiveNightsatFreddys2.exe, decoded by CTFAK-CPP
(https://github.com/Sergey004/ctfak-cpp, AGPL-3.0). The original artwork/audio
remain Scott Cawthon's property. This script downloads no game resources.
Animation speed * 0.6 is the port's chosen FPS conversion; raw speeds and repeat
counts are preserved too. This is asset preparation, not behavior verification.
"""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import wave


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_EXE = ROOT.parents[1] / "fnaf2-rustport/reference/FiveNightsatFreddys2.exe"


def png_dimensions(path: Path) -> tuple[int, int]:
    with path.open("rb") as stream:
        head = stream.read(24)
    if len(head) != 24 or head[:8] != b"\x89PNG\r\n\x1a\n" or head[12:16] != b"IHDR":
        raise ValueError(f"Invalid PNG: {path}")
    return struct.unpack(">II", head[16:24])


def copy_file(source: Path, target: Path) -> None:
    target.parent.mkdir(parents=True, exist_ok=True)
    # Avoid copying the large sound bank again on an unchanged repeated run.
    if (not target.exists() or source.stat().st_size != target.stat().st_size
            or source.stat().st_mtime_ns != target.stat().st_mtime_ns):
        shutil.copy2(source, target)


def encode_animation(oid: str, aid: str, animation: dict, images: dict) -> dict:
    frames = animation["frames"]
    missing = [handle for handle in frames if str(handle) not in images]
    if missing:
        raise ValueError(f"Object {oid}, animation {aid}: missing images {missing}")
    return {
        "frames": frames,
        "fps": round(animation["maxSpeed"] * 0.6, 6),
        "repeat": animation["repeat"],
        "back_to": animation["backTo"],
        "min_speed": animation["minSpeed"],
        "max_speed": animation["maxSpeed"],
    }


def prepare(dump: Path, destination: Path, executable: Path | None) -> dict:
    app = json.loads((dump / "JSON/application.json").read_text(encoding="utf-8"))
    banks = json.loads((dump / "JSON/banks.json").read_text(encoding="utf-8"))
    expected = {"images": 804, "sounds": 66, "frames": 27}
    observed = {"images": len(banks["images"]), "sounds": len(banks["sounds"]),
                "frames": len(app["frames"])}
    if observed != expected:
        raise ValueError(f"Unexpected FNAF 2 dump counts: {observed}; expected {expected}")

    manifest = {"version": 1, "images": {}, "objects": {}, "sounds": {},
                "source": {"name": app["name"], "author": app["author"],
                           "product_build": app["productBuild"], "counts": observed,
                           "frame_names": [f["name"] for f in app["frames"]]},
                "object_names": {}, "sound_names_raw": {}}
    if executable and executable.is_file():
        digest = hashlib.sha256()
        with executable.open("rb") as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
        manifest["source"]["sha256"] = digest.hexdigest()

    for image in banks["images"]:
        handle = str(image["handle"])
        relative = f"images/{handle}.png"
        source = dump / "Images" / f"{handle}.png"
        dimensions = png_dimensions(source)
        if dimensions != (image["width"], image["height"]):
            raise ValueError(f"Image {handle}: PNG and bank dimensions differ")
        copy_file(source, destination / relative)
        manifest["images"][handle] = {
            "file": relative, "width": dimensions[0], "height": dimensions[1],
            "hotspot_x": image["hotspotX"], "hotspot_y": image["hotspotY"]}

    for obj in app["objects"]:
        oid = str(obj["handle"])
        manifest["object_names"][oid] = obj["name"]
        animations = obj.get("common", {}).get("animations", {})
        if not animations:
            continue
        manifest["objects"][oid] = {}
        for aid, directions in animations.items():
            if not directions:
                continue
            dir_keys = sorted(directions, key=lambda d: int(d))
            primary = "0" if "0" in directions else dir_keys[0]
            entry = encode_animation(oid, aid, directions[primary], manifest["images"])
            if set(directions) != {"0"}:
                entry["directions"] = {
                    d: encode_animation(oid, aid, directions[d], manifest["images"])
                    for d in dir_keys
                }
            manifest["objects"][oid][aid] = entry

    for sound in banks["sounds"]:
        raw_name = sound["name"]
        name = raw_name.rstrip("\x00")
        # Match the dumper's filenames, preserving punctuation, spaces and case.
        candidates = [p for p in (dump / "Sounds").iterdir() if p.stem == name]
        if len(candidates) != 1 or name in manifest["sounds"]:
            raise ValueError(f"Missing or ambiguous sound: {name!r}")
        source = candidates[0]
        relative = "sounds/" + source.name
        target = destination / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        if source.suffix.lower() == ".wav":
            try:
                with wave.open(str(source), "rb") as wav:
                    pcm = wav.getcomptype() == "NONE" and wav.getsampwidth() in (1, 2)
            except wave.Error:
                pcm = False
            if not pcm:
                ffmpeg = shutil.which("ffmpeg")
                if not ffmpeg:
                    raise ValueError(f"Sound {name!r} requires ffmpeg for PCM conversion")
                subprocess.run([ffmpeg, "-nostdin", "-loglevel", "error", "-y", "-i",
                                str(source), "-c:a", "pcm_s16le", str(target)], check=True)
            else:
                copy_file(source, target)
        elif source.suffix.lower() == ".ogg":
            copy_file(source, target)
        else:
            ffmpeg = shutil.which("ffmpeg")
            if not ffmpeg:
                raise ValueError(f"Sound {name!r} requires ffmpeg for WAV conversion")
            relative = "sounds/" + name + ".wav"
            subprocess.run([ffmpeg, "-nostdin", "-loglevel", "error", "-y", "-i",
                            str(source), "-c:a", "pcm_s16le", str(destination / relative)],
                           check=True)
        manifest["sounds"][name] = relative
        manifest["sound_names_raw"][str(sound["handle"])] = raw_name

    destination.mkdir(parents=True, exist_ok=True)
    encoded = json.dumps(manifest, ensure_ascii=False, separators=(",", ":")) + "\n"
    temporary = destination / "manifest.json.tmp"
    temporary.write_text(encoded, encoding="utf-8")
    temporary.replace(destination / "manifest.json")
    return manifest


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dump", type=Path,
                        default=ROOT / "analysis/dump/Five Nights at Freddys 2")
    parser.add_argument("--output", type=Path, default=ROOT / "assets")
    parser.add_argument("--exe", type=Path, default=DEFAULT_EXE)
    args = parser.parse_args()
    manifest = prepare(args.dump, args.output, args.exe)
    print(json.dumps({"counts": manifest["source"]["counts"],
                      "animated_objects": len(manifest["objects"]),
                      "manifest": str(args.output / "manifest.json")}, ensure_ascii=False))


if __name__ == "__main__":
    main()
