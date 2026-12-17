"""Render independent PT-BR tracks from subtitles, Piper and Rust synthesis."""
import subprocess
from pathlib import Path
import struct
import generate_ptbr_dub as dub

ROOT = dub.ROOT
WORK = ROOT / "target" / "synthetic-dub"
OUT = ROOT / "dub-synthetic"
FRAMES = [4555776, 2282496, 1662976, 1435648, 824832]


def render_voice():
    model, config = dub.ensure_piper_model()
    voice = dub.PiperVoice.load(model, config_path=config)
    cues = dub.build_speech_cues(dub.parse_subtitles(dub.SUBTITLES_RS))
    for n, length in enumerate(FRAMES, 1):
        samples = [0] * length
        for i, cue in enumerate(cues):
            if cue.night != n:
                continue
            speech, _ = dub.process_cue_audio(voice, cue, WORK, i)
            start = round(cue.start * dub.TARGET_SR)
            assert start + len(speech) <= length
            samples[start:start + len(speech)] = speech
        dub.write_wav_mono_s16(WORK / f"{n}.wav", dub.TARGET_SR, samples)
        print("Rendered speech", n, flush=True)


def mix():
    OUT.mkdir(exist_ok=True)
    synth = WORK / "phone_sfx.exe"
    subprocess.run(["rustc", "--edition=2021", "-O", ROOT / "tools/phone_sfx.rs", "-o", synth], check=True)
    for n, length in enumerate(FRAMES, 1):
        stem = dub.NIGHT_CONFIG[n]["stem"]
        _, samples = dub.read_wav_mono_s16(WORK / f"{n}.wav")
        fx = subprocess.check_output([synth, str(n), str(length)])
        assert len(fx) == 2 * length == 2 * len(samples)
        mixed = [v + s for v, (s,) in zip(samples, struct.iter_unpack("<h", fx))]
        assert max(map(abs, mixed)) < 32768
        wav = WORK / "mix.wav"
        dub.write_wav_mono_s16(wav, dub.TARGET_SR, mixed)
        out = OUT / f"{stem}.flac"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", wav, "-map_metadata", "-1",
                        "-compression_level", "12", out], check=True)
        assert dub.check_flac_metadata(out)[1:] == (dub.TARGET_SR, 1, 16, length)
        print(stem, length, "peak", max(map(abs, mixed)))


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    render_voice()
    mix()
