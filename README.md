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

### Brazilian Portuguese dubbing

The [five voice tracks](fnaf/dub-voice/) contain only Piper speech. The initial
silence leaves room for the phone to ring. Subtitles work independently.

Install Python 3.10+ and FFmpeg before building. Cargo runs
`tools/generate_ptbr_dub.py` automatically. The mixer takes the rings,
receiver clicks and call endings from local recordings. For Night 4 it also
mixes local knocks, music box, groans and footsteps under the Portuguese speech.
It reads `assets-lossless/sounds/` first and can fall back to WAVs in
`assets/sounds/`. The final mixes are embedded from Cargo’s build directory.
Building and playing require no Piper model or voice download.

To export the mixes separately, run the following from `fnaf/`. This replaces
the five local files in `dub-ptbr/`, which Git ignores.

```powershell
python tools/generate_ptbr_dub.py
```

Only maintainers regenerating the isolated voices need Piper TTS.
`python tools/render_ptbr_voice.py` reads `src/subtitles.rs`, downloads
the Faber voice model if missing and replaces the speech files in `dub-voice/`.
Keep all mixes and game recordings out of that directory.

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
