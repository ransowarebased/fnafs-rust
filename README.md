# fnafs-rust

A collection of unofficial Rust ports of the Five Nights at Freddy’s games.
Each game has its own directory for source code, tests, tools and documentation.

**This repository does not include Scott Cawthon’s proprietary game files.**
The original executables, artwork, icons, music, sound effects and voice recordings
are excluded, along with extracted game data and builds that embed those resources.
The original games and their assets belong to Scott Cawthon.

You’ll need to supply your own authorized local resources to build and run a port.
The first port includes Brazilian Portuguese subtitles and a dubbing tool.
The five included tracks use Piper speech and independently synthesized effects.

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

### Local requirements

From the repository root, switch to the project directory before running the
remaining commands.

```powershell
cd fnaf
```

A fresh clone needs additional local files
before it can build. Use only resources you have permission to use.

- **Game data** — The build reads `assets-lossless/manifest.json` and the files
  it references. The preparation scripts require Python, Pillow, FFmpeg, the
  original executable and a local CTFAK-CPP dump in `analysis/dump/Five Nights at Freddys/`.
  By default, the scripts expect `FiveNightsatFreddys.exe` in the repository root.
  Use the `--exe` option of `tools/prepare_assets.py` to specify a different location.
- **Window icons** — Supply your own raw RGBA files in `art/` named
  `rust-icon-16.rgba`, `rust-icon-32.rgba` and `rust-icon-64.rgba`. Each file
  must be square with the indicated size in pixels. Windows MSVC builds also
  require `art/rust-icon.ico` and the Windows SDK.

### Optional Brazilian Portuguese dubbing

Listen to the [five PT-BR calls](fnaf/dub-synthetic/). The build uses these FLACs
by default. A local mix in `dub-ptbr/` takes precedence for the corresponding night.

To render the included version, run `python tools/render_synthetic_dub.py`
with Python, Piper TTS, FFmpeg and Rust installed. The renderer uses subtitle
timings and [procedural Rust effects](fnaf/tools/phone_sfx.rs). It does not read
game recordings. The bell, receiver clicks, knocks, chimes, footsteps and
distorted voices are synthesized independently.

The separate local tracks in `dub-ptbr/` mix speech with original ringtones and sound
effects, so Git ignores this directory. To regenerate the tracks locally, install
Piper TTS and FFmpeg, prepare the WAV files in `assets/sounds/` and run:

```powershell
python tools/generate_ptbr_dub.py
```

The script reads `src/subtitles.rs` and downloads the voice model if needed.
Regenerate the tracks before building to include them in the executable.

### Build and test

With Rust installed and local resources ready, run:

```powershell
cargo test --all-targets --locked
cargo build --release --locked
```

On Windows the executable is `target/release/fnaf-rust.exe`. The alternative
`./build.ps1 -PrepareAssets` also prepares resources using the default paths.
It copies the executable to the repository root and removes the previous
`FiveNightsAtFreddys-Rust.exe` there if present.

The executable embeds local game resources. Keep binaries and screenshots
out of version control. Run with `--smoke-test` to capture screenshots locally.

### Controls and progress

| Action | Input |
| --- | --- |
| Look around | Mouse or arrow keys |
| Operate doors | A / D |
| Hold lights on | Q / E |
| Toggle monitor | Space or bottom bar |
| Switch cameras | Click the map |
| Pause / help | Esc / F1 |
| Toggle sound / fullscreen | M / F11 |
| Select a character and adjust difficulty in Custom Night | Tab and arrow keys |

Progress unlocks later nights and Custom Night. The game stores progress in
`save.json` beside the executable. Press Delete on the title screen to reset it.

Known differences from the original include random event timing, audio mixing,
fonts and transitions.
