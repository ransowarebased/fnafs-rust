# Five Nights at Freddy’s 2 in Rust

This unofficial Rust port includes source code, tests, Brazilian Portuguese subtitles
and six Portuguese voice tracks generated with Piper. Scott Cawthon owns the original game,
artwork and audio.

## Windows quick start

**Copy `FiveNightsatFreddys2.exe` into `fnaf2/` beside `build.ps1`.** Open PowerShell
in that directory and run:

```powershell
.\build.ps1
```

The script extracts and validates the local assets, runs the tests and compiles the
game. When it prints `Ready`, run:

```powershell
.\target\release\fnaf2-rust.exe
```

### One-time requirements

Use 64-bit Windows with Rust (MSVC), Cargo, Visual Studio 2022 C++ Build Tools
with the Windows SDK, and Python 3.10+ with pip. Make sure `python` and `cargo`
work in PowerShell. The first build needs internet access for dependencies.
Use only a game copy you are authorized to use.

If your game has another filename or is installed elsewhere, give the script
its path instead of copying or renaming it.

```powershell
.\build.ps1 -GameExe "D:\Games\FNAF2\FiveNightsatFreddys2.exe"
```

### What the script does

- Downloads a fixed [CTFAK-CPP revision](https://github.com/Sergey004/ctfak-cpp/tree/0bf985330880f3f33c38897552e70f10ce2b5375),
  verifies the archive SHA-256 and compiles the extractor locally. Missing
  CMake, Pillow and FFmpeg dependencies are installed under `target/local-game/`
  using pip. The script reads the original EXE locally without launching or uploading it.
- Caches the lossless pack under `target/local-game/<EXE SHA-256>/`.
  Keep the EXE in place and repeat the command for later builds.
  Use `.\build.ps1 -PrepareAssets` to force a fresh extraction.

### Brazilian Portuguese audio

The six FLAC files in [dub-voice/](dub-voice/) contain synthesized speech.
During the build, `tools/generate_ptbr_dub.py` uses FFmpeg to mix each track
with the phone sounds from your local copy of the game. You do not need Piper
to build the game. Keep the mixed audio and compiled executable out of Git.

### Manual setup for developers

If you already have `assets-lossless/` (`manifest.json`, `images/`, `sounds/`),
you can build directly with Cargo:

```powershell
cargo test --all-targets --locked
cargo build --release --locked
```

The build includes the custom `armored-bear-2` icon. Windows uses
`art/armored-bear-2.ico` for the executable, and the game window uses the matching
16, 32 and 64 pixel RGBA files in `art/`. No manual icon setup is required.

The game launches in stretched fullscreen (`1024x768` stretched to fill the display);
press `F11` at any time to toggle between fullscreen and `1024x768` windowed mode,
or switch `Fullscreen Scale` between `Stretched (Fill)` and `Original (4:3)` in
the `OPTIONS` menu.

Progress is stored in `%LOCALAPPDATA%\fnafs-rust\fnaf2\save.json` and audio,
subtitle, and display settings are stored in `%LOCALAPPDATA%\fnafs-rust\fnaf2\config.json`
(falling back to `%USERPROFILE%\AppData\Local\fnafs-rust\fnaf2\`, or beside the
executable if neither environment variable is set).
