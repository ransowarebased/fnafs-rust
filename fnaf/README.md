# Five Nights at Freddy’s 1 in Rust

This unofficial Rust port includes source code, tests, Brazilian Portuguese subtitles
and tools for preparing local resources. Scott Cawthon owns the original game,
artwork and audio. See [third-party notices](THIRD_PARTY_NOTICES.md) for credits.

## Project status

The port covers nights 1–6 and Custom Night, with 11 camera views, door and
light controls, power management, phone calls, jumpscares and multiple endings.
Brazilian Portuguese subtitles are available independently of the optional dub.
The port has not been verified to match the original game in every situation.

## Windows quick start

**Copy `FiveNightsatFreddys.exe` into `fnaf/` beside `build.ps1`.** Open PowerShell
in that directory and run:

```powershell
.\build.ps1
```

The script extracts and validates the local assets, mixes the five PT-BR
calls, runs the tests and compiles the game. When it prints `Ready`, run:

```powershell
.\target\release\fnaf-rust.exe
```

Select **Options → Phone Voice → Portuguese (PT-BR)**. English is the default.
Press **P** to switch voices and **L** to toggle PT-BR subtitles.

### One-time requirements

Use 64-bit Windows with Rust (MSVC), Cargo, Visual Studio 2022 C++ Build Tools
with the Windows SDK, and Python 3.10+ with pip. Make sure `python` and `cargo`
work in PowerShell. The first build needs internet access for dependencies.
Use only a game copy you are authorized to use.

If your game has another filename or is installed elsewhere, give the script
its path instead of copying or renaming it.

```powershell
.\build.ps1 -GameExe "D:\Games\FNAF\FiveNightsatFreddys.exe"
```

### What the script does

- Downloads a fixed [CTFAK-CPP revision](https://github.com/Sergey004/ctfak-cpp/tree/0bf985330880f3f33c38897552e70f10ce2b5375),
  verifies the archive SHA-256 and compiles the extractor locally. Missing
  CMake, Pillow and FFmpeg dependencies are installed under `target/local-game/`
  using pip. The script reads the original EXE locally without launching or uploading it.
- Checks for 605 images, 52 sounds and 17 frames. The tested Windows release
  uses Fusion build 284. Other releases may have different resources.
- Caches the lossless pack under `target/local-game/<EXE SHA-256>/`.
  Keep the EXE in place and repeat the command for later builds.
  Use `.\build.ps1 -PrepareAssets` to force a fresh extraction.
- Mixes the [five isolated Portuguese voices](dub-voice/) with your local
  ringtones, receiver clicks and call endings. Night 4 also uses knocks,
  music box, groans and footsteps. No Piper installation is needed.
  Keep the executable, cache and mixed audio out of Git.

### Manual setup for developers

If you already have `assets-lossless/` or a CTFAK-CPP export, you can omit
the EXE and use `.\build.ps1` with those files. For the individual commands
below, install Python with Pillow (WebP support) and FFmpeg on PATH.
Run them from `fnaf/`.

Skip the preparation commands if `assets-lossless/` already contains
`manifest.json`, `images/` and `sounds/`. Otherwise put the CTFAK-CPP export
in `analysis/dump/Five Nights at Freddys/` with `JSON/application.json`,
`JSON/banks.json`, `Images/` and `Sounds/` inside it. Then run:

```powershell
python tools/prepare_assets.py
python tools/prepare_lossless_assets.py
```

For this manual layout, build directly with Cargo:

```powershell
cargo test --all-targets --locked
cargo build --release --locked
```

Custom icons are optional. Supply `art/rust-icon.ico` for the Windows executable
and matching square raw RGBA files `art/rust-icon-16.rgba`, `rust-icon-32.rgba`
and `rust-icon-64.rgba` for the window. Otherwise the build uses default icons.

To export the five mixed calls separately with the manual layout, run
`python tools/generate_ptbr_dub.py`. It replaces the files in the ignored
`dub-ptbr/` directory. Only maintainers regenerating the isolated speech
need Piper TTS and `python tools/render_ptbr_voice.py`.

## Controls and progress

| Action | Input |
| --- | --- |
| Look around | Mouse or arrow keys |
| Operate doors | A / D |
| Hold lights on | Q / E |
| Toggle monitor | Space or bottom bar |
| Switch cameras | Click the map |
| Pause / help | Esc / F1 |
| Switch phone voice / toggle PT-BR subtitles | P / L |
| Toggle sound / fullscreen | M / F11 |
| Select a character and adjust difficulty in Custom Night | Tab and arrow keys |

Progress unlocks later nights and Custom Night. The game stores progress in
`save.json` beside the executable. Press Delete on the title screen to reset it.

Known differences from the original include random event timing, audio mixing,
fonts and transitions.
