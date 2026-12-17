# fnafs-rust

A collection of unofficial Rust ports of the Five Nights at Freddy’s games.
Each game has its own directory for source code, tests, tools and documentation.

**This repository does not include Scott Cawthon’s proprietary game files.**
The original executables, artwork, icons, music, sound effects and voice recordings
are excluded, along with extracted game data and builds that embed those resources.
The original games and their assets belong to Scott Cawthon.

You’ll need to supply your own authorized local resources to build and run a port.
Both ports include Brazilian Portuguese subtitles and isolated Piper speech tracks.
The build mixes the voices with sound effects from your local game files.

## Collection

| Game | Directory | Status |
| --- | --- | --- |
| Five Nights at Freddy’s | [`fnaf/`](fnaf/) | [Source and build guide](fnaf/README.md) |
| Five Nights at Freddy’s 2 | [`fnaf2/`](fnaf2/) | [Source and build guide](fnaf2/README.md) |
| Five Nights at Freddy’s 3 | `fnaf3/` | Reserved |
| Five Nights at Freddy’s 4 | `fnaf4/` | Reserved |
| Five Nights at Freddy’s: Sister Location | `fnafsl/` | Reserved |

## Five Nights at Freddy’s

See the [third-party notices](fnaf/THIRD_PARTY_NOTICES.md) for credits and licenses.

### Project status

The port covers nights 1–6 and Custom Night, with 11 camera views, door and
light controls, power management, phone calls, jumpscares and multiple endings.
Brazilian Portuguese subtitles are available independently of the optional dub.
The port has not been verified to match the original game in every situation.

## Windows quick start for the first game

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
- Mixes the [five isolated Portuguese voices](fnaf/dub-voice/) with your local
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

The build includes the armored bear icon. Windows uses `art/armored-bear.ico`
for the executable, and the game window uses the matching 16, 32 and 64 pixel
RGBA files in `art/`. No manual icon setup is required.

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
