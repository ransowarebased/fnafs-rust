"""Prepare a private, content-addressed asset pack for build.ps1."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parent.parent
CACHE = ROOT / "target" / "local-game"
REV = "0bf985330880f3f33c38897552e70f10ce2b5375"
ZIP_HASH = "f648cad55f7a2e8438d9fff516e9bfd669e18970c81a8d3036bbba9a7ea7b4e9"
EXPECTED_FILES = 804 + 66


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def run(*args, **kwargs):
    subprocess.run(args, check=True, stdout=sys.stderr, **kwargs)


def extractor():
    sibling = ROOT.parent / "fnaf" / "tools" / "ctfak-cpp" / "build" / "Release" / "ctfak-cpp.exe"
    if sibling.is_file():
        return sibling
    base = CACHE / REV[:12]
    build = base / "build"
    binary = build / "Release" / "ctfak-cpp.exe"
    if binary.is_file():
        return binary
    base.mkdir(parents=True, exist_ok=True)
    cmake = shutil.which("cmake")
    if not cmake:
        cmake = CACHE / "python/cmake/data/bin/cmake.exe"
        if not cmake.is_file():
            install_local("cmake>=3.25,<5")
    archive = base / "source.zip"
    if not archive.exists() or digest(archive) != ZIP_HASH:
        print("Downloading pinned CTFAK-CPP source from GitHub...", file=sys.stderr)
        url = f"https://codeload.github.com/Sergey004/ctfak-cpp/zip/{REV}"
        with urllib.request.urlopen(url, timeout=90) as response, archive.open("wb") as out:
            shutil.copyfileobj(response, out)
    if digest(archive) != ZIP_HASH:
        raise SystemExit("CTFAK-CPP archive checksum mismatch. Aborting.")
    with zipfile.ZipFile(archive) as z:
        z.extractall(base)
    src = base / f"ctfak-cpp-{REV}"
    # Match the struct definitions in the pinned revision when compiling with MSVC.
    for header in ("FrameRuntime.h", "FrameRuntimeEvents.h"):
        path = src / "src" / "plugins" / header
        text = path.read_text(encoding="utf8")
        for name in ("Frame", "ObjectInfo", "GameData"):
            text = text.replace(f"class {name};", f"struct {name};")
        path.write_text(text, encoding="utf8")
    run(cmake, "-S", src, "-B", build, "-A", "x64", "-DCTFAKPP_REPACKER_ONLY=OFF")
    run(cmake, "--build", build, "--config", "Release", "--target", "ctfak-cpp", "--parallel", "4")
    return binary.resolve(strict=True)


def prepare(exe, force):
    if not exe.is_file():
        raise SystemExit(f"Missing original Windows game: {exe}")
    key = digest(exe)
    folder = CACHE / key
    pack = folder / "assets-lossless"
    if not force and (pack / "manifest.json").is_file():
        data = json.loads((pack / "manifest.json").read_text(encoding="utf8"))
        files = [i["file"] for i in data["images"].values()] + list(data["sounds"].values())
        if (data["source"].get("sha256") == key and len(files) == EXPECTED_FILES
                and all((pack / f).is_file() for f in files)):
            print("Using cached local game data.", file=sys.stderr)
            return pack
    tool = extractor()
    folder.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        work = Path(tmp)
        dump = work / "dump"
        dump.mkdir()
        print("Exporting local game images, sounds and metadata...", file=sys.stderr)
        with (folder / "extract.log").open("wb") as log:
            subprocess.run([tool, "-path", exe, "-dumps", dump, "-tool", "Image Dumper",
                            "-tool", "Sound Dumper", "-tool", "Export Structure as JSON",
                            "-closeonfinish"], stdin=subprocess.DEVNULL, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=300)
        exports = list(dump.glob("*/JSON/application.json"))
        if len(exports) != 1:
            raise SystemExit(f"Unsupported export. Check {folder / 'extract.log'}")
        raw = work / "assets"
        run(sys.executable, ROOT / "tools/prepare_assets.py", "--exe", exe,
            "--dump", exports[0].parents[1], "--output", raw)
        run(sys.executable, ROOT / "tools/prepare_lossless_assets.py", "--source", raw,
            "--output", work / "pack", "--report", folder / "validation.json")
        if pack.exists():
            pack.rename(work / "previous")
        (work / "pack").rename(pack)
    return pack


def install_local(*packages):
    deps = CACHE / "python"
    run(sys.executable, "-m", "pip", "install", "--disable-pip-version-check",
        "--only-binary=:all:", "--target", deps, *packages)


def dependencies():
    deps = CACHE / "python"
    os.environ["PYTHONPATH"] = str(deps) + os.pathsep + os.environ.get("PYTHONPATH", "")
    os.environ["PYTHON"] = sys.executable
    os.environ["PATH"] = str(CACHE / "bin") + os.pathsep + os.environ["PATH"]
    if not shutil.which("ffmpeg"):
        install_local("imageio-ffmpeg==0.6.0")
        binary = next((deps / "imageio_ffmpeg/binaries").glob("ffmpeg*.exe"))
        (CACHE / "bin").mkdir(exist_ok=True)
        shutil.copyfile(binary, CACHE / "bin/ffmpeg.exe")
    probe = "from PIL import features; raise SystemExit(not features.check('webp'))"
    if subprocess.run([sys.executable, "-c", probe], stderr=subprocess.DEVNULL).returncode:
        install_local("Pillow>=10")
        run(sys.executable, "-c", probe)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path)
    parser.add_argument("--force", action="store_true")
    args = parser.parse_args()
    os.chdir(ROOT)
    CACHE.mkdir(parents=True, exist_ok=True)
    exe = args.exe or ROOT / "FiveNightsatFreddys2.exe"
    if not exe.is_file():
        fallback_exe = ROOT.parents[1] / "fnaf2-rustport/reference/FiveNightsatFreddys2.exe"
        if fallback_exe.is_file():
            exe = fallback_exe
    manual = ROOT / "analysis/dump/Five Nights at Freddys 2"
    if args.exe and not exe.is_file():
        parser.error(f"Missing original game: {exe}")
    has_dump = (manual / "JSON/application.json").is_file()
    has_pack = (ROOT / "assets-lossless/manifest.json").is_file()
    if not exe.is_file() and not has_dump and not has_pack:
        parser.error("Place FiveNightsatFreddys2.exe beside build.ps1, or pass -GameExe PATH.")
    dependencies()
    os.environ.pop("FNAF_ASSETS", None)
    if exe.is_file():
        os.environ["FNAF_ASSETS"] = str(prepare(exe.resolve(), args.force))
    elif args.force or not has_pack:
        run(sys.executable, "tools/prepare_assets.py")
        run(sys.executable, "tools/prepare_lossless_assets.py")
    run("cargo", "test", "--all-targets", "--locked")
    run("cargo", "build", "--release", "--locked")
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    binary = target / "release/fnaf2-rust.exe"
    if not binary.is_file():
        raise SystemExit(f"Expected release executable at {binary}")
    print("Ready:", binary)


if __name__ == "__main__":
    main()
