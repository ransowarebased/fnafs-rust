# fnafs-rust

A collection of unofficial Rust ports of the Five Nights at Freddy’s games.
Each game has its own directory for source code, tests, tools and documentation.

**This repository does not include Scott Cawthon’s proprietary game files.**
The original executables, artwork, icons, music, sound effects and voice recordings
are excluded, along with extracted game data and builds that embed those resources.
The original games and their assets belong to Scott Cawthon.

You’ll need to supply your own authorized local resources to build and run a port.
The first port includes Brazilian Portuguese subtitles and a dubbing tool.
The five included tracks contain only Piper speech. The build adds sound effects from your local game files.

## Collection

| Game | Directory | Status |
| --- | --- | --- |
| Five Nights at Freddy’s | [`fnaf/`](fnaf/) | [Source and build guide](fnaf/README.md) |
| Five Nights at Freddy’s 2 | `fnaf2/` | Reserved |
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

## Build on Windows with PT-BR phone calls

**Cargo mixes the five calls automatically.** You supply the local game data.
The repository provides the Portuguese speech. English is the default voice on
first launch, so select **Options → Phone Voice → Portuguese (PT-BR)** after building.

### 1. Check the prerequisites

Install Rust and Cargo for Windows MSVC, the Visual Studio C++ build tools,
the Windows SDK, Python 3.10+ and FFmpeg. Start PowerShell in the repository
root and run the following commands. Stay in `fnaf` for the rest of this guide.

```powershell
cd fnaf
cargo --version
python --version
ffmpeg -version
python -m pip install Pillow
python -c "from PIL import features; assert features.check('webp'), 'Pillow needs WebP support'"
```

You do not need Piper TTS or a voice model to build or play.

### 2. Supply your local game data

Use only game files you are authorized to use. Choose the first case that applies.

- **Already have a complete lossless pack from this port?** Place its
  `manifest.json`, `images/` and `sounds/` directly inside `fnaf/assets-lossless/`.
  Skip to step 3.
- **Already have a CTFAK-CPP export?** Use the folder layout below.
- **Only have the original Windows executable?** Open your copy in
  [CTFAK-CPP](https://github.com/Sergey004/ctfak-cpp), select **Dump Everything**
  and **Export Structure as JSON**, and keep the exported images, sounds and JSON
  together. See [third-party notices](fnaf/THIRD_PARTY_NOTICES.md) for the extractor revision
  used for this port. Copying the executable alone will not create these files.

The default input layout is relative to the repository root.

```text
fnaf/
  analysis/
    dump/
      Five Nights at Freddys/
        JSON/
          application.json
          banks.json
        Images/
          <number>.png
        Sounds/
          <original sound files>
```

Keep the exported filenames intact. From `fnaf/`, run each command in order.
Stop if either script reports an error.

```powershell
python tools/prepare_assets.py
python tools/prepare_lossless_assets.py
```

For an export stored elsewhere, replace the first command with
`python tools/prepare_assets.py --dump "D:\Exports\Five Nights at Freddys"`.
Point `--dump` at the folder containing `JSON`, `Images` and `Sounds`.
The optional `--exe` argument records a checksum of the original executable.
It does not extract assets.

The first script checks for 605 images, 52 sounds and 17 frames and creates
`assets/`. The second creates `assets-lossless/`. Check the result before compiling.

```powershell
Test-Path .\assets-lossless\manifest.json
Get-ChildItem .\assets-lossless\sounds\voiceover*
```

Expect `True` and five calls named `voiceover1c`, `voiceover2a`, `voiceover3`,
`voiceover4` and `voiceover5`. Keep the entire sound bank, including the
separate effects for Night 4.

### 3. Provide a local window icon

The build needs three raw RGBA files and a Windows icon. If you already have
all four files in `art/`, skip this step. Otherwise, save your own square PNG
(at least 256 × 256 pixels) as `fnaf/art/rust-icon.png`. This PowerShell snippet
creates the required files and replaces any existing icons with those names.

```powershell
@'
from pathlib import Path
from PIL import Image

art = Path("art")
icon = Image.open(art / "rust-icon.png").convert("RGBA")
for size in (16, 32, 64):
    pixels = icon.resize((size, size), Image.Resampling.LANCZOS)
    (art / f"rust-icon-{size}.rgba").write_bytes(pixels.tobytes())
icon.save(art / "rust-icon.ico", sizes=[(s, s) for s in (16, 32, 48, 64, 128, 256)])
'@ | python -
```

### 4. Compile and start the game

```powershell
cargo test --all-targets --locked
cargo build --release --locked
.\target\release\fnaf-rust.exe
```

During compilation, `build.rs` runs `tools/generate_ptbr_dub.py`. It combines
the [five voice tracks](fnaf/dub-voice/) with local rings, receiver clicks and call
endings. Night 4 also uses knocks, music box, groans and footsteps. The mixer
looks in `assets-lossless/sounds/` first, then in `assets/sounds/` for WAVs.
Cargo embeds the resulting mixes in the executable. Keep the executable,
extracted files and mixed audio out of version control.

Alternatively, after setting up the default dump path and icons, you can run
`.\build.ps1 -PrepareAssets` from `fnaf/` to prepare, test and build in one step.
This script also copies the result to `FNAF Rust.exe` in the repository root
and removes `FiveNightsAtFreddys-Rust.exe` there if present. For a local
graphics and audio check, run `.\target\release\fnaf-rust.exe --smoke-test`.

### 5. Switch to Portuguese

On the title screen, open **Options** and click **Phone Voice** until it shows
**Portuguese (PT-BR)**. The **PT-BR Subtitles** setting is independent and
defaults to **ON**. The game saves both choices in `save.json`.

Press **P** to switch voices or **L** to toggle subtitles. Start Night 1 and
let the phone ring. You should hear the local ringtone followed by Portuguese
speech. If the call is in English, check **Phone Voice** before rebuilding.

### Optional audio tools

- To listen to the finished mixes outside the game, run
  `python tools/generate_ptbr_dub.py`. This replaces the five files in the
  ignored `dub-ptbr/` folder. Cargo builds its own copies separately.
- Only maintainers regenerating the isolated speech need Piper TTS.
  `python tools/render_ptbr_voice.py` reads `src/subtitles.rs`, downloads
  the Faber model if missing and replaces the tracks in `dub-voice/`.
  Never put game recordings or mixed audio in that folder.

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
