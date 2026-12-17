use macroquad::{
    audio::{self, PlaySoundParams, Sound},
    prelude::*,
};
use serde::Deserialize;
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::HashMap,
    future::Future,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::Arc,
    task::{Context, Poll, Waker},
};

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));
}

const MAX_TEXTURE_BYTES: usize = 64 * 1024 * 1024;
const MAX_TEXTURE_COUNT: usize = 64;
const TEXTURE_STALE_FRAMES: u64 = 90;
const TEXTURE_STALE_FLOOR_BYTES: usize = 12 * 1024 * 1024;

const MAX_SFX_CACHE_BYTES: usize = 16 * 1024 * 1024;
const STREAM_THRESHOLD_BYTES: usize = 4 * 1024 * 1024;
const STREAM_CHUNK_MIN_SEC: f64 = 4.5;
const STREAM_CHUNK_TARGET_SEC: f64 = 6.0;
const STREAM_CHUNK_MAX_SEC: f64 = 7.5;
const STREAM_OVERLAP_SEC: f64 = 0.05;
const STREAM_RETIRE_DRAIN_SEC: f64 = 0.20;

#[derive(Deserialize)]
pub struct ImageInfo {
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub hotspot_x: i32,
    pub hotspot_y: i32,
}

#[derive(Deserialize)]
pub struct Animation {
    pub frames: Vec<u32>,
    pub fps: f64,
    #[serde(default)]
    pub back_to: usize,
    #[serde(default)]
    pub directions: HashMap<u32, Animation>,
}

#[derive(Deserialize)]
pub struct Manifest {
    pub images: HashMap<u32, ImageInfo>,
    pub objects: HashMap<u32, HashMap<u32, Animation>>,
    pub sounds: HashMap<String, String>,
}

struct CachedTexture {
    tex: Texture2D,
    last_used: u64,
    bytes: usize,
}

#[derive(Clone)]
enum AudioBytes {
    Static(&'static [u8]),
    Shared(Arc<[u8]>),
}

impl AsRef<[u8]> for AudioBytes {
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::Static(s) => s,
            Self::Shared(s) => s,
        }
    }
}

struct FlacStream {
    source: AudioBytes,
    reader: claxon::FlacReader<Cursor<AudioBytes>>,
    sample_rate: u32,
    channels: u16,
    bits_per_sample: u32,
    looped: bool,
    eof: bool,
    pending: Vec<i16>,
    block_buf: Vec<i32>,
    prev_overlap: Vec<i16>,
    advance_at: Option<f64>,
}

impl FlacStream {
    fn new_at(source: AudioBytes, looped: bool, start_sec: f64) -> Result<Self, String> {
        let reader =
            claxon::FlacReader::new(Cursor::new(source.clone())).map_err(|e| e.to_string())?;
        let info = reader.streaminfo();
        let channels = u16::try_from(info.channels).map_err(|_| "Unsupported channel count")?;
        if channels == 0 || info.sample_rate == 0 {
            return Err("Invalid FLAC streaminfo".into());
        }
        let mut stream = Self {
            source,
            reader,
            sample_rate: info.sample_rate,
            channels,
            bits_per_sample: info.bits_per_sample,
            looped,
            eof: false,
            pending: Vec::new(),
            block_buf: Vec::new(),
            prev_overlap: Vec::new(),
            advance_at: None,
        };
        if start_sec.is_finite() && start_sec > 0.0 {
            stream.skip_to(start_sec)?;
        }
        Ok(stream)
    }

    fn push_block(&mut self, block: &claxon::Block, start_frame: usize) {
        let frames = block.duration() as usize;
        if start_frame >= frames {
            return;
        }
        let bch = block.channels() as usize;
        let src_bps = self.bits_per_sample;
        self.pending.reserve((frames - start_frame) * bch);
        for s in start_frame..frames {
            for c in 0..bch {
                let raw = block.sample(c as u32, s as u32);
                let sample = if src_bps <= 16 {
                    (raw << (16 - src_bps)) as i16
                } else {
                    (raw >> (src_bps - 16)).clamp(i16::MIN as i32, i16::MAX as i32) as i16
                };
                self.pending.push(sample);
            }
        }
    }

    fn skip_to(&mut self, start_sec: f64) -> Result<(), String> {
        let skip_frames = (start_sec * self.sample_rate as f64).round() as u64;
        if skip_frames == 0 {
            return Ok(());
        }
        let mut frames_seen = 0u64;
        while !self.eof {
            let mut blocks = self.reader.blocks();
            let buf = std::mem::take(&mut self.block_buf);
            match blocks.read_next_or_eof(buf) {
                Ok(Some(block)) => {
                    let dur = block.duration() as u64;
                    if frames_seen + dur <= skip_frames {
                        frames_seen += dur;
                        self.block_buf = block.into_buffer();
                        continue;
                    }
                    let offset = (skip_frames - frames_seen) as usize;
                    self.push_block(&block, offset);
                    self.block_buf = block.into_buffer();
                    break;
                }
                Ok(None) => {
                    self.eof = true;
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        // Ensure at least 10 ms is buffered before applying the seek fade-in.
        let fade_target = (self.sample_rate as usize) / 100;
        self.fill_until(fade_target)?;
        let ch = self.channels as usize;
        let pending_frames = self.pending.len() / ch;
        let fade_frames = fade_target.min(pending_frames);
        for f in 0..fade_frames {
            let gain = (f as f32 + 0.5) / fade_frames as f32;
            let base = f * ch;
            for c in 0..ch {
                self.pending[base + c] = (self.pending[base + c] as f32 * gain).round() as i16;
            }
        }
        Ok(())
    }

    fn reset_reader(&mut self) -> Result<(), String> {
        self.reader =
            claxon::FlacReader::new(Cursor::new(self.source.clone())).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn fill_until(&mut self, needed_frames: usize) -> Result<(), String> {
        let ch = self.channels as usize;
        let needed_samples = needed_frames * ch;
        let mut wraps = 0u8;
        while self.pending.len() < needed_samples && !self.eof {
            let mut blocks = self.reader.blocks();
            let buf = std::mem::take(&mut self.block_buf);
            match blocks.read_next_or_eof(buf) {
                Ok(Some(block)) => {
                    self.push_block(&block, 0);
                    self.block_buf = block.into_buffer();
                }
                Ok(None) => {
                    if self.looped && wraps < 2 {
                        wraps += 1;
                        self.reset_reader()?;
                    } else {
                        self.eof = true;
                    }
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(())
    }

    fn next_chunk_wav(&mut self) -> Result<Option<Vec<u8>>, String> {
        let sr = self.sample_rate as usize;
        let ch = self.channels as usize;
        let overlap_frames = ((sr as f64 * STREAM_OVERLAP_SEC).round() as usize).max(1);
        let min_frames = ((sr as f64 * STREAM_CHUNK_MIN_SEC).round() as usize).max(overlap_frames);
        let target_frames =
            ((sr as f64 * STREAM_CHUNK_TARGET_SEC).round() as usize).max(min_frames);
        let max_frames = ((sr as f64 * STREAM_CHUNK_MAX_SEC).round() as usize).max(target_frames);

        self.fill_until(max_frames + overlap_frames)?;
        let pending_frames = self.pending.len() / ch;
        if pending_frames == 0 && self.prev_overlap.is_empty() {
            return Ok(None);
        }

        let has_more = !self.eof || pending_frames > max_frames + overlap_frames;
        let prev_frames = self.prev_overlap.len() / ch;

        let (split_frames, tail_frames) = if !has_more || pending_frames <= overlap_frames {
            (pending_frames, 0usize)
        } else {
            let max_split = max_frames.min(pending_frames - overlap_frames);
            let min_split = min_frames.min(max_split);
            let split = pick_quiet_split(&self.pending, ch, min_split, max_split, overlap_frames);
            (split, overlap_frames)
        };

        let out_frames = prev_frames + split_frames + tail_frames;
        let mut pcm = Vec::with_capacity(out_frames * ch);

        if prev_frames > 0 {
            for f in 0..prev_frames {
                let gain = (f as f32 + 0.5) / prev_frames as f32;
                let base = f * ch;
                for c in 0..ch {
                    pcm.push((self.prev_overlap[base + c] as f32 * gain).round() as i16);
                }
            }
            self.prev_overlap.clear();
        }

        let body_samples = split_frames * ch;
        pcm.extend_from_slice(&self.pending[..body_samples]);

        if tail_frames > 0 {
            let tail_start = body_samples;
            let tail_end = tail_start + tail_frames * ch;
            self.prev_overlap
                .extend_from_slice(&self.pending[tail_start..tail_end]);
            for f in 0..tail_frames {
                let gain = 1.0 - (f as f32 + 0.5) / tail_frames as f32;
                let base = tail_start + f * ch;
                for c in 0..ch {
                    pcm.push((self.pending[base + c] as f32 * gain).round() as i16);
                }
            }
            self.pending.drain(..tail_end);
        } else {
            self.pending.drain(..body_samples);
        }

        let advance_at = if has_more && tail_frames > 0 {
            Some((prev_frames + split_frames) as f64 / sr as f64)
        } else {
            None
        };
        self.advance_at = advance_at;
        let wav = encode_pcm16_wav(self.channels, self.sample_rate, &pcm)?;
        Ok(Some(wav))
    }
}

fn pick_quiet_split(
    pending: &[i16],
    ch: usize,
    min_split: usize,
    max_split: usize,
    window_frames: usize,
) -> usize {
    if max_split <= min_split || window_frames == 0 {
        return min_split;
    }
    let step = (window_frames / 2).max(256);
    let mut best_pos = min_split;
    let mut best_energy = u64::MAX;
    let mut pos = min_split;
    while pos <= max_split {
        let start = pos * ch;
        let end = ((pos + window_frames) * ch).min(pending.len());
        if end > start {
            let energy: u64 = pending[start..end]
                .iter()
                .map(|&s| s.unsigned_abs() as u64)
                .sum();
            if energy < best_energy {
                best_energy = energy;
                best_pos = pos;
                if energy == 0 {
                    break;
                }
            }
        }
        pos += step;
    }
    best_pos
}

fn encode_pcm16_wav(channels: u16, sample_rate: u32, pcm: &[i16]) -> Result<Vec<u8>, String> {
    let data_len = u32::try_from(pcm.len() * 2).map_err(|_| "Decoded WAV exceeds 4 GB")?;
    let block_align = channels * 2;
    let byte_rate = sample_rate * block_align as u32;
    let riff_len = data_len + 36;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_len.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for &sample in pcm {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    Ok(wav)
}

fn load_sound_sync(wav_or_ogg: &[u8]) -> Result<Sound, String> {
    let mut future = std::pin::pin!(audio::load_sound_from_bytes(wav_or_ogg));
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(Ok(sound)) => Ok(sound),
        Poll::Ready(Err(e)) => Err(e.to_string()),
        Poll::Pending => Err("Sound decode not immediately ready".into()),
    }
}

struct CachedSfx {
    sound: Sound,
    bytes: usize,
    last_used: u64,
}

struct ChannelVoice {
    sample: String,
    path: String,
    sound: Sound,
    duration: f64,
    elapsed: f64,
    remaining: Option<f64>,
    stream: Option<FlacStream>,
    chunk_elapsed: f64,
    cached: bool,
}

struct RetiringSound {
    channel: Option<u8>,
    sound: Sound,
    ttl: f64,
}

pub struct Assets {
    pub root: PathBuf,
    pub manifest: Manifest,
    textures: HashMap<u32, CachedTexture>,
    texture_bytes: usize,
    frame: u64,
    lower_sounds: HashMap<String, String>,
    validated_audio_count: usize,
    enabled: bool,
    paused: bool,
    durations: RefCell<HashMap<String, f64>>,
    sfx_cache: RefCell<HashMap<String, CachedSfx>>,
    sfx_cache_bytes: RefCell<usize>,
    sfx_use_seq: Cell<u64>,
    channels: RefCell<HashMap<u8, ChannelVoice>>,
    channel_volumes: RefCell<[u8; 256]>,
    retiring: RefCell<Vec<RetiringSound>>,
    external: bool,
}

impl Assets {
    /// Load embedded assets unless `--assets [dir]` or `FNAF_ASSETS` overrides
    /// the asset directory with an external pack on disk.
    pub fn open_with_override(default_root: &Path) -> Result<Self, String> {
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--assets" {
                let path = args
                    .next()
                    .filter(|next| !next.starts_with('-'))
                    .map(PathBuf::from)
                    .unwrap_or_else(|| default_root.to_path_buf());
                return Self::open(&path);
            }
            if let Some(dir) = arg.strip_prefix("--assets=") {
                if !dir.is_empty() {
                    return Self::open(Path::new(dir));
                }
            }
        }
        if let Some(env_dir) = std::env::var_os("FNAF_ASSETS").filter(|s| !s.is_empty()) {
            return Self::open(Path::new(&env_dir));
        }
        Self::embedded(default_root)
    }

    pub fn embedded(root: &Path) -> Result<Self, String> {
        let manifest: Manifest = serde_json::from_slice(
            embedded::file("manifest.json").ok_or("Embedded manifest missing")?,
        )
        .map_err(|e| e.to_string())?;
        for info in manifest.images.values() {
            if embedded::file(&info.file).is_none() {
                return Err(format!("Missing embedded image {}", info.file));
            }
        }
        Ok(Self::build(root, manifest, false))
    }

    pub fn open(root: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(root.join("manifest.json"))
            .map_err(|e| format!("{}: {e}", root.display()))?;
        let manifest: Manifest =
            serde_json::from_slice(&bytes).map_err(|e| format!("Manifest: {e}"))?;
        for image in manifest.images.values() {
            if !root.join(&image.file).is_file() {
                return Err(format!("Missing image: {}", image.file));
            }
        }
        Ok(Self::build(root, manifest, true))
    }

    fn build(root: &Path, manifest: Manifest, external: bool) -> Self {
        let lower_sounds = manifest
            .sounds
            .keys()
            .map(|k| (k.to_ascii_lowercase(), k.clone()))
            .collect();
        Self {
            root: root.into(),
            manifest,
            textures: HashMap::new(),
            texture_bytes: 0,
            frame: 0,
            lower_sounds,
            validated_audio_count: 0,
            enabled: true,
            paused: false,
            durations: RefCell::new(HashMap::new()),
            sfx_cache: RefCell::new(HashMap::new()),
            sfx_cache_bytes: RefCell::new(0),
            sfx_use_seq: Cell::new(0),
            channels: RefCell::new(HashMap::new()),
            channel_volumes: RefCell::new([100; 256]),
            retiring: RefCell::new(Vec::new()),
            external,
        }
    }

    fn read(&self, file: &str) -> Result<Cow<'static, [u8]>, String> {
        if self.external {
            std::fs::read(self.root.join(file))
                .map(Cow::Owned)
                .map_err(|e| e.to_string())
        } else {
            embedded::file(file)
                .map(Cow::Borrowed)
                .ok_or_else(|| format!("Missing embedded file {file}"))
        }
    }

    fn resolve_external_path(&self, file: &str) -> PathBuf {
        let direct = self.root.join(file);
        if direct.is_file() {
            return direct;
        }
        if file.starts_with("dub-ptbr/") {
            if let Some(parent) = self.root.parent() {
                let sibling = parent.join(file);
                if sibling.is_file() {
                    return sibling;
                }
            }
        }
        direct
    }

    fn audio_exists(&self, file: &str) -> bool {
        if self.external {
            self.resolve_external_path(file).is_file()
        } else {
            embedded::file(file).is_some()
        }
    }

    fn read_audio_header(&self, file: &str) -> Result<Cow<'static, [u8]>, String> {
        if !self.external {
            return embedded::file(file)
                .map(Cow::Borrowed)
                .ok_or_else(|| format!("Missing embedded file {file}"));
        }
        let path = self.resolve_external_path(file);
        let mut f = std::fs::File::open(&path).map_err(|e| e.to_string())?;
        let mut head = [0u8; 64];
        let mut filled = 0usize;
        while filled < head.len() {
            let n = f.read(&mut head[filled..]).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        if head[..filled].starts_with(b"fLaC") {
            return Ok(Cow::Owned(head[..filled].to_vec()));
        }
        std::fs::read(&path)
            .map(Cow::Owned)
            .map_err(|e| e.to_string())
    }

    fn read_audio_bytes(&self, file: &str) -> Result<AudioBytes, String> {
        if self.external {
            let data =
                std::fs::read(self.resolve_external_path(file)).map_err(|e| e.to_string())?;
            Ok(AudioBytes::Shared(Arc::from(data)))
        } else {
            embedded::file(file)
                .map(AudioBytes::Static)
                .ok_or_else(|| format!("Missing embedded file {file}"))
        }
    }

    /// Validate headers and index sample-clock durations without eagerly
    /// decoding all 66 FLACs into resident PCM buffers at startup.
    pub async fn load_audio(&mut self) {
        self.validated_audio_count = 0;
        let mut durations = self.durations.borrow_mut();
        for (name, path) in &self.manifest.sounds {
            match self.read_audio_header(path) {
                Ok(bytes) => {
                    if let Some(duration) = audio_duration(&bytes) {
                        durations.insert(path.clone(), duration);
                        self.validated_audio_count += 1;
                    } else {
                        eprintln!("Audio {name}: invalid duration header");
                    }
                }
                Err(e) => eprintln!("Audio {name}: {e}"),
            }
        }
    }

    pub fn loaded_audio_count(&self) -> usize {
        self.validated_audio_count
    }

    pub fn begin_frame(&mut self) {
        self.frame += 1;
        if self.texture_bytes > TEXTURE_STALE_FLOOR_BYTES {
            let frame = self.frame;
            let mut freed = 0usize;
            // Dropping evicted CachedTexture drops its sole Texture2D Arc,
            // triggering macroquad's TextureSlotGuarded::drop GPU release.
            self.textures.retain(|_, entry| {
                if frame.saturating_sub(entry.last_used) >= TEXTURE_STALE_FRAMES {
                    freed += entry.bytes;
                    false
                } else {
                    true
                }
            });
            self.texture_bytes = self.texture_bytes.saturating_sub(freed);
        }
    }

    pub fn size(&self, id: u32) -> (f32, f32) {
        self.manifest
            .images
            .get(&id)
            .map(|i| (i.width as f32, i.height as f32))
            .unwrap_or((0., 0.))
    }

    pub fn hotspot(&self, id: u32) -> (f32, f32) {
        self.manifest
            .images
            .get(&id)
            .map(|i| (i.hotspot_x as f32, i.hotspot_y as f32))
            .unwrap_or((0., 0.))
    }

    fn evict_textures_for(&mut self, incoming_bytes: usize) {
        while self.texture_bytes + incoming_bytes > MAX_TEXTURE_BYTES
            || self.textures.len() >= MAX_TEXTURE_COUNT
        {
            let Some((&victim_id, _)) = self
                .textures
                .iter()
                .filter(|(_, entry)| entry.last_used < self.frame)
                .min_by_key(|(_, entry)| entry.last_used)
            else {
                break;
            };
            if let Some(removed) = self.textures.remove(&victim_id) {
                self.texture_bytes = self.texture_bytes.saturating_sub(removed.bytes);
            }
        }
    }

    fn texture(&mut self, id: u32) -> Option<&Texture2D> {
        if !self.textures.contains_key(&id) {
            let info = self.manifest.images.get(&id)?;
            let tex_bytes = (info.width as usize)
                .saturating_mul(info.height as usize)
                .saturating_mul(4);
            let bytes = self.read(&info.file).ok()?;
            let tex = if info.file.ends_with(".webp") {
                let rgba =
                    ::image::load_from_memory_with_format(&bytes, ::image::ImageFormat::WebP)
                        .ok()?
                        .to_rgba8();
                Texture2D::from_rgba8(rgba.width() as u16, rgba.height() as u16, rgba.as_raw())
            } else {
                Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png))
            };
            tex.set_filter(FilterMode::Linear);
            self.evict_textures_for(tex_bytes);
            self.textures.insert(
                id,
                CachedTexture {
                    tex,
                    last_used: self.frame,
                    bytes: tex_bytes,
                },
            );
            self.texture_bytes += tex_bytes;
        }
        let entry = self.textures.get_mut(&id)?;
        entry.last_used = self.frame;
        Some(&entry.tex)
    }

    pub fn sprite(&mut self, id: u32, x: f32, y: f32, alpha: f32) {
        let (w, h) = self.size(id);
        self.image(id, x, y, w, h, alpha);
    }

    pub fn image(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
        if let Some(tex) = self.texture(id) {
            draw_texture_ex(
                tex,
                x,
                y,
                Color::new(1., 1., 1., alpha.clamp(0., 1.)),
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    ..Default::default()
                },
            );
        }
    }

    pub fn anim(&self, object: u32, animation: u32, time: f64, looped: bool) -> u32 {
        self.anim_dir(object, animation, 0, time, looped)
    }

    pub fn anim_dir(&self, object: u32, animation: u32, dir: u32, time: f64, looped: bool) -> u32 {
        let Some(base) = self
            .manifest
            .objects
            .get(&object)
            .and_then(|o| o.get(&animation))
        else {
            return u32::MAX;
        };
        let a = base
            .directions
            .get(&dir)
            .or_else(|| base.directions.get(&0))
            .unwrap_or(base);
        let frame = (time.max(0.) * a.fps) as usize;
        resolve_anim_frame(a, frame, looped)
    }

    fn resolve_sound(&self, name: &str) -> Option<(String, String)> {
        if let Some(canonical) = self.lower_sounds.get(&name.to_ascii_lowercase()) {
            return Some((canonical.clone(), self.manifest.sounds[canonical].clone()));
        }
        if let Some(rest) = name.strip_prefix("dub-ptbr/") {
            let stem = rest.strip_suffix(".flac").unwrap_or(rest);
            let dub_rel = format!("dub-ptbr/{stem}.flac");
            let canonical = self.lower_sounds.get(&stem.to_ascii_lowercase()).cloned();
            if self.audio_exists(&dub_rel) {
                return Some((canonical.unwrap_or_else(|| stem.to_string()), dub_rel));
            }
            if let Some(canonical) = canonical {
                return Some((canonical.clone(), self.manifest.sounds[&canonical].clone()));
            }
        }
        if let Some(rest) = name.strip_prefix("sounds/") {
            let stem = rest
                .strip_suffix(".flac")
                .or_else(|| rest.strip_suffix(".wav"))
                .or_else(|| rest.strip_suffix(".ogg"))
                .unwrap_or(rest);
            if let Some(canonical) = self.lower_sounds.get(&stem.to_ascii_lowercase()) {
                return Some((canonical.clone(), self.manifest.sounds[canonical].clone()));
            }
        }
        None
    }

    fn ensure_duration(&self, path: &str, bytes: &[u8]) -> f64 {
        if let Some(&dur) = self.durations.borrow().get(path) {
            return dur;
        }
        let dur = audio_duration(bytes).unwrap_or(0.);
        if dur > 0. {
            self.durations.borrow_mut().insert(path.to_string(), dur);
        }
        dur
    }

    fn next_sfx_seq(&self) -> u64 {
        let seq = self.sfx_use_seq.get().wrapping_add(1);
        self.sfx_use_seq.set(seq);
        seq
    }

    fn sample_in_use_elsewhere(&self, name: &str, except_channel: u8) -> bool {
        self.channels
            .borrow()
            .iter()
            .any(|(&ch, v)| ch != except_channel && v.sample.eq_ignore_ascii_case(name))
    }

    fn evict_sfx_cache_for(&self, incoming_bytes: usize) {
        let mut cache = self.sfx_cache.borrow_mut();
        let mut total = self.sfx_cache_bytes.borrow_mut();
        while *total + incoming_bytes > MAX_SFX_CACHE_BYTES {
            let active_channels = self.channels.borrow();
            let victim = cache
                .iter()
                .filter(|(k, _)| !active_channels.values().any(|v| v.path == **k))
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone());
            drop(active_channels);
            let Some(victim_key) = victim else {
                break;
            };
            // Dropping CachedSfx drops its sole Sound Arc, calling quad-snd delete().
            if let Some(removed) = cache.remove(&victim_key) {
                *total = total.saturating_sub(removed.bytes);
            }
        }
    }

    fn acquire_short_sound(
        &self,
        cache_key: &str,
        source: &AudioBytes,
        quad_snd_bytes: usize,
        allow_cache: bool,
    ) -> Result<(Sound, bool), String> {
        let seq = self.next_sfx_seq();
        if allow_cache {
            if let Some(entry) = self.sfx_cache.borrow_mut().get_mut(cache_key) {
                entry.last_used = seq;
                return Ok((entry.sound.clone(), true));
            }
        }
        let wav_or_ogg = decode_audio_bytes(source.as_ref())?;
        let sound = load_sound_sync(&wav_or_ogg)?;
        if allow_cache {
            self.evict_sfx_cache_for(quad_snd_bytes);
            let mut cache = self.sfx_cache.borrow_mut();
            let mut total = self.sfx_cache_bytes.borrow_mut();
            if *total + quad_snd_bytes <= MAX_SFX_CACHE_BYTES {
                cache.insert(
                    cache_key.to_string(),
                    CachedSfx {
                        sound: sound.clone(),
                        bytes: quad_snd_bytes,
                        last_used: seq,
                    },
                );
                *total += quad_snd_bytes;
                return Ok((sound, true));
            }
        }
        Ok((sound, false))
    }

    /// Play a sample on a Fusion channel (1..=32). Long FLAC files (> 4 MiB decoded)
    /// and seeked streams (`start_sec > 0.0`) stream in ~6 s chunks.
    pub fn play_channel(&self, name: &str, channel: u8, volume: u8, looped: bool) {
        self.play_channel_impl(name, channel, volume, looped, 0.0);
    }

    pub fn play_channel_at(&self, name: &str, channel: u8, volume: u8, start_sec: f64) {
        self.play_channel_impl(name, channel, volume, false, start_sec);
    }

    /// Switch an active Phone Guy call (`call 1b`..`call 6b`) mid-stream between
    /// English (`sounds/call Xb.flac`) and PT-BR (`dub-ptbr/call Xb.flac`).
    pub fn reload_dub_track(&self, channel: u8, dub_ptbr: bool) -> bool {
        let info = self
            .channels
            .borrow()
            .get(&channel)
            .map(|v| (v.sample.clone(), v.elapsed));
        let Some((sample, elapsed)) = info else {
            return false;
        };
        let target = if dub_ptbr {
            format!("dub-ptbr/{sample}.flac")
        } else {
            sample
        };
        let volume = self.channel_volume(channel);
        self.play_channel_at(&target, channel, volume, elapsed);
        true
    }

    fn play_channel_impl(&self, name: &str, channel: u8, volume: u8, looped: bool, start_sec: f64) {
        let Some((name, path)) = self.resolve_sound(name) else {
            return;
        };
        let Ok(source) = self.read_audio_bytes(&path) else {
            return;
        };
        let duration = self.ensure_duration(&path, source.as_ref());
        let est_bytes = estimated_quad_snd_bytes(duration);
        let offset = if start_sec.is_finite() && start_sec > 0.0 {
            start_sec
        } else {
            0.0
        };

        self.stop_channel(channel);
        let clamped_vol = volume.min(100);
        self.channel_volumes.borrow_mut()[channel as usize] = clamped_vol;
        if !looped && offset >= duration && duration > 0.0 {
            return;
        }
        let remaining_dur = (duration - offset).max(0.0);
        let effective_vol = if self.is_audible() {
            clamped_vol as f32 / 100.
        } else {
            0.
        };

        if source.as_ref().starts_with(b"fLaC")
            && (est_bytes > STREAM_THRESHOLD_BYTES || offset > 0.0)
        {
            let mut stream = match FlacStream::new_at(source, looped, offset) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Channel stream init error {name}: {e}");
                    return;
                }
            };
            let wav = match stream.next_chunk_wav() {
                Ok(Some(w)) => w,
                Ok(None) => return,
                Err(e) => {
                    eprintln!("Channel stream decode error {name}: {e}");
                    return;
                }
            };
            let sound = match load_sound_sync(&wav) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Channel stream load error {name}: {e}");
                    return;
                }
            };
            audio::play_sound(
                &sound,
                PlaySoundParams {
                    looped: false,
                    volume: effective_vol,
                },
            );
            self.channels.borrow_mut().insert(
                channel,
                ChannelVoice {
                    sample: name,
                    path,
                    sound,
                    duration,
                    elapsed: offset,
                    remaining: if looped { None } else { Some(remaining_dur) },
                    stream: Some(stream),
                    chunk_elapsed: 0.0,
                    cached: false,
                },
            );
            return;
        }

        let in_use_elsewhere = self.sample_in_use_elsewhere(&name, channel);
        let allow_cache = !in_use_elsewhere && est_bytes <= STREAM_THRESHOLD_BYTES;
        let (sound, cached) = match self.acquire_short_sound(&path, &source, est_bytes, allow_cache)
        {
            Ok(res) => res,
            Err(e) => {
                eprintln!("Channel sound decode error {name}: {e}");
                return;
            }
        };
        if cached {
            audio::stop_sound(&sound);
        }
        audio::play_sound(
            &sound,
            PlaySoundParams {
                looped,
                volume: effective_vol,
            },
        );
        self.channels.borrow_mut().insert(
            channel,
            ChannelVoice {
                sample: name,
                path,
                sound,
                duration,
                elapsed: offset,
                remaining: if looped { None } else { Some(duration) },
                stream: None,
                chunk_elapsed: 0.0,
                cached,
            },
        );
    }

    pub fn stop_channel(&self, channel: u8) {
        self.retiring
            .borrow_mut()
            .retain(|r| r.channel != Some(channel));
        if let Some(voice) = self.channels.borrow_mut().remove(&channel) {
            audio::stop_sound(&voice.sound);
        }
    }

    pub fn set_channel_volume(&self, channel: u8, volume: u8) {
        let volume = volume.min(100);
        self.channel_volumes.borrow_mut()[channel as usize] = volume;
        let effective = if self.is_audible() {
            volume as f32 / 100.
        } else {
            0.
        };
        if let Some(voice) = self.channels.borrow().get(&channel) {
            audio::set_sound_volume(&voice.sound, effective);
        }
        for r in self.retiring.borrow().iter() {
            if r.channel == Some(channel) {
                audio::set_sound_volume(&r.sound, effective);
            }
        }
    }

    pub fn channel_volume(&self, channel: u8) -> u8 {
        self.channel_volumes.borrow()[channel as usize]
    }

    pub fn channel_playing(&self, channel: u8) -> bool {
        self.channels.borrow().contains_key(&channel)
    }

    pub fn update_audio(&self, dt: f64) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        // Drained RetiringSound drops its sole Sound Arc, freeing the quad-snd voice.
        self.retiring.borrow_mut().retain_mut(|r| {
            r.ttl -= dt;
            r.ttl > 0.
        });

        let volumes = *self.channel_volumes.borrow();
        let mut retiring = self.retiring.borrow_mut();
        self.channels.borrow_mut().retain(|&ch, voice| {
            if voice.remaining.is_none() && voice.duration > 0.0 {
                voice.elapsed = (voice.elapsed + dt) % voice.duration;
            } else {
                voice.elapsed += dt;
            }
            if let Some(time) = &mut voice.remaining {
                *time -= dt;
                if *time <= 0. {
                    if voice.stream.is_some() || !voice.cached {
                        retiring.push(RetiringSound {
                            channel: Some(ch),
                            sound: voice.sound.clone(),
                            ttl: STREAM_RETIRE_DRAIN_SEC,
                        });
                    }
                    return false;
                }
            }
            if let Some(stream) = &mut voice.stream {
                voice.chunk_elapsed += dt;
                if let Some(advance_at) = stream.advance_at {
                    if voice.chunk_elapsed >= advance_at {
                        let overshoot = (voice.chunk_elapsed - advance_at).min(0.03);
                        match stream.next_chunk_wav() {
                            Ok(Some(wav)) => match load_sound_sync(&wav) {
                                Ok(new_sound) => {
                                    let effective = if self.is_audible() {
                                        volumes[ch as usize] as f32 / 100.
                                    } else {
                                        0.
                                    };
                                    audio::play_sound(
                                        &new_sound,
                                        PlaySoundParams {
                                            looped: false,
                                            volume: effective,
                                        },
                                    );
                                    let old_sound = std::mem::replace(&mut voice.sound, new_sound);
                                    retiring.push(RetiringSound {
                                        channel: Some(ch),
                                        sound: old_sound,
                                        ttl: STREAM_RETIRE_DRAIN_SEC,
                                    });
                                    voice.chunk_elapsed = overshoot;
                                }
                                Err(e) => eprintln!("Stream chunk load error: {e}"),
                            },
                            Ok(None) => {}
                            Err(e) => eprintln!("Stream chunk decode error: {e}"),
                        }
                    }
                }
            }
            true
        });
    }

    pub fn stop(&self, name: &str) {
        if let Some((name, _)) = self.resolve_sound(name) {
            let channels: Vec<u8> = self
                .channels
                .borrow()
                .iter()
                .filter(|(_, v)| v.sample == name)
                .map(|(ch, _)| *ch)
                .collect();
            for ch in channels {
                self.stop_channel(ch);
            }
        }
    }

    pub fn stop_all(&self) {
        self.retiring.borrow_mut().clear();
        for voice in self.channels.borrow().values() {
            audio::stop_sound(&voice.sound);
        }
        self.channels.borrow_mut().clear();
    }

    fn is_audible(&self) -> bool {
        self.enabled && !self.paused
    }

    fn refresh_volumes(&self) {
        let audible = self.is_audible();
        let volumes = self.channel_volumes.borrow();
        for (channel, voice) in self.channels.borrow().iter() {
            audio::set_sound_volume(
                &voice.sound,
                if audible {
                    volumes[*channel as usize] as f32 / 100.
                } else {
                    0.
                },
            );
        }
        for r in self.retiring.borrow().iter() {
            if let Some(ch) = r.channel {
                audio::set_sound_volume(
                    &r.sound,
                    if audible {
                        volumes[ch as usize] as f32 / 100.
                    } else {
                        0.
                    },
                );
            }
        }
    }

    pub fn set_paused(&mut self, paused: bool) {
        if self.paused != paused {
            self.paused = paused;
            self.refresh_volumes();
        }
    }

    pub fn toggle_audio(&mut self) {
        self.enabled = !self.enabled;
        self.refresh_volumes();
    }
}

fn resolve_anim_frame(anim: &Animation, frame: usize, looped: bool) -> u32 {
    if anim.frames.is_empty() {
        return u32::MAX;
    }
    let idx = if frame < anim.frames.len() {
        frame
    } else if looped {
        let start = anim.back_to.min(anim.frames.len() - 1);
        start + (frame - start) % (anim.frames.len() - start)
    } else {
        anim.frames.len() - 1
    };
    anim.frames[idx]
}

fn estimated_quad_snd_bytes(duration_sec: f64) -> usize {
    if !duration_sec.is_finite() || duration_sec <= 0. {
        return 0;
    }
    (duration_sec * 44100.0).ceil() as usize * 2 * 4
}

fn decode_audio_bytes(bytes: &[u8]) -> Result<Cow<'_, [u8]>, String> {
    if !bytes.starts_with(b"fLaC") {
        return Ok(Cow::Borrowed(bytes));
    }
    let mut reader = claxon::FlacReader::new(bytes).map_err(|e| e.to_string())?;
    let info = reader.streaminfo();
    let channels = u16::try_from(info.channels).map_err(|_| "Unsupported channel count")?;
    let sample_rate = info.sample_rate;
    let src_bps = info.bits_per_sample;
    let out_bps: u16 = if src_bps <= 8 {
        8
    } else if src_bps <= 16 {
        16
    } else {
        32
    };
    let bytes_per_sample = (out_bps / 8) as usize;
    let est_samples = info.samples.unwrap_or(0) as usize * channels as usize;
    let mut wav = Vec::with_capacity(44 + est_samples * bytes_per_sample);
    let block_align = channels * (out_bps / 8);
    let byte_rate = sample_rate * block_align as u32;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&0u32.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&out_bps.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&0u32.to_le_bytes());

    let mut block_buf = Vec::new();
    let mut blocks = reader.blocks();
    loop {
        match blocks.read_next_or_eof(block_buf) {
            Ok(Some(block)) => {
                let frames = block.duration() as usize;
                let bch = block.channels() as usize;
                for s in 0..frames {
                    for c in 0..bch {
                        let sample = block.sample(c as u32, s as u32);
                        match out_bps {
                            8 => {
                                let shifted = sample << (8 - src_bps);
                                wav.push((shifted + 128).clamp(0, 255) as u8);
                            }
                            16 => {
                                let shifted = (sample << (16 - src_bps)) as i16;
                                wav.extend_from_slice(&shifted.to_le_bytes());
                            }
                            _ => {
                                let shifted = sample << (32 - src_bps);
                                wav.extend_from_slice(&shifted.to_le_bytes());
                            }
                        }
                    }
                }
                block_buf = block.into_buffer();
            }
            Ok(None) => break,
            Err(e) => return Err(e.to_string()),
        }
    }

    let total_len = wav.len();
    let data_len = u32::try_from(total_len - 44).map_err(|_| "Decoded WAV exceeds 4 GB")?;
    let riff_len = data_len + 36;
    wav[4..8].copy_from_slice(&riff_len.to_le_bytes());
    wav[40..44].copy_from_slice(&data_len.to_le_bytes());
    Ok(Cow::Owned(wav))
}

/// Parse source sample-clock duration from `fLaC` `STREAMINFO`, `OggS`, or `RIFF`
/// headers without decoding PCM.
fn audio_duration(bytes: &[u8]) -> Option<f64> {
    if bytes.starts_with(b"fLaC") {
        let block_header = bytes.get(4..8)?;
        if (block_header[0] & 0x7f) != 0 {
            return None;
        }
        let block_len = u32::from_be_bytes([0, block_header[1], block_header[2], block_header[3]]);
        if block_len < 34 {
            return None;
        }
        let streaminfo = bytes.get(8..42)?;
        let packed = u64::from_be_bytes(streaminfo[10..18].try_into().ok()?);
        let sample_rate = (packed >> 44) as u32;
        let total_samples = packed & ((1u64 << 36) - 1);
        return (sample_rate > 0 && total_samples > 0)
            .then_some(total_samples as f64 / sample_rate as f64);
    }
    if bytes.starts_with(b"OggS") {
        let mut offset = 0usize;
        let mut sample_rate = None;
        let mut last_granule = 0u64;
        while bytes.get(offset..offset + 4) == Some(b"OggS") {
            let header = bytes.get(offset..offset + 27)?;
            let count = header[26] as usize;
            let lacing = bytes.get(offset + 27..offset + 27 + count)?;
            let body_len: usize = lacing.iter().map(|v| *v as usize).sum();
            let body = bytes.get(offset + 27 + count..offset + 27 + count + body_len)?;
            if body.starts_with(b"\x01vorbis") && body.len() >= 16 {
                sample_rate = Some(u32::from_le_bytes(body[12..16].try_into().ok()?));
            }
            let granule = u64::from_le_bytes(header[6..14].try_into().ok()?);
            if granule != u64::MAX {
                last_granule = last_granule.max(granule);
            }
            offset += 27 + count + body_len;
        }
        let rate = sample_rate?;
        return (rate > 0).then_some(last_granule as f64 / rate as f64);
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE") {
        let mut offset = 12usize;
        let mut rate = None;
        let mut data = None;
        while let Some(header) = bytes.get(offset..offset + 8) {
            let size = u32::from_le_bytes(header[4..8].try_into().ok()?) as usize;
            let body = bytes.get(offset + 8..offset + 8 + size)?;
            if &header[..4] == b"fmt " && size >= 12 {
                rate = Some(u32::from_le_bytes(body[8..12].try_into().ok()?));
            }
            if &header[..4] == b"data" {
                data = Some(size);
            }
            offset += 8 + size + (size & 1);
        }
        let rate = rate?;
        return (rate > 0).then_some(data? as f64 / rate as f64);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{
        audio_duration, decode_audio_bytes, embedded, estimated_quad_snd_bytes, Assets, AudioBytes,
        FlacStream, Manifest, MAX_TEXTURE_BYTES, STREAM_THRESHOLD_BYTES,
    };

    #[test]
    fn embedded_manifest_images_and_directional_animations_are_valid() {
        assert_eq!(MAX_TEXTURE_BYTES, 64 * 1024 * 1024);
        let assets = Assets::embedded(std::path::Path::new(".")).unwrap();
        assert_eq!(assets.manifest.images.len(), 804);
        assert_eq!(assets.manifest.sounds.len(), 66);

        // Object 320 has directions 0, 8, 16, 24 with 2 frames each at 3 fps.
        assert_eq!(assets.anim_dir(320, 0, 0, 0.0, true), 245);
        assert_eq!(assets.anim_dir(320, 0, 0, 0.4, true), 597);
        assert_eq!(assets.anim_dir(320, 0, 8, 0.0, true), 598);
        assert_eq!(assets.anim_dir(320, 0, 16, 0.4, true), 633);
        assert_eq!(assets.anim_dir(320, 0, 24, 0.0, true), 634);
        assert_eq!(assets.anim_dir(320, 0, 24, 0.4, true), 635);
        assert_eq!(assets.anim(320, 0, 0.0, true), 245);
        // Undefined direction falls back cleanly to primary direction 0.
        assert_eq!(assets.anim_dir(355, 0, 8, 0.0, true), 665);
        assert_eq!(assets.anim_dir(355, 0, 16, 0.4, true), 668);
        assert_eq!(assets.anim_dir(999_999, 0, 0, 0.0, false), u32::MAX);
    }

    #[test]
    fn embedded_audio_durations_and_flac_decoding_are_valid() {
        let manifest: Manifest =
            serde_json::from_slice(embedded::file("manifest.json").unwrap()).unwrap();
        for (name, path) in manifest.sounds {
            let bytes = embedded::file(&path).unwrap();
            let duration =
                audio_duration(bytes).unwrap_or_else(|| panic!("No duration for {name}"));
            assert!(duration > 0. && duration < 1200., "{name}: {duration}");
            let decoded = decode_audio_bytes(bytes)
                .unwrap_or_else(|e| panic!("FLAC decode failed for {name}: {e}"));
            assert!(decoded.starts_with(b"RIFF") || decoded.starts_with(b"OggS"));
        }
    }

    #[test]
    fn invalid_audio_has_no_fabricated_duration() {
        assert_eq!(audio_duration(b"OggS"), None);
        assert_eq!(audio_duration(b"fLaC"), None);
        assert_eq!(audio_duration(b"garbage"), None);
    }

    #[test]
    fn long_flac_streaming_chunks_are_bounded_and_complete() {
        let manifest: Manifest =
            serde_json::from_slice(embedded::file("manifest.json").unwrap()).unwrap();
        let path = &manifest.sounds["call 1b"];
        let bytes = embedded::file(path).unwrap();
        let dur = audio_duration(bytes).unwrap();
        assert!(estimated_quad_snd_bytes(dur) > STREAM_THRESHOLD_BYTES);

        let mut stream = FlacStream::new_at(AudioBytes::Static(bytes), false, 0.0).unwrap();
        let mut chunks = 0usize;
        let mut covered_sec = 0.0f64;
        while let Some(wav) = stream.next_chunk_wav().unwrap() {
            assert!(wav.starts_with(b"RIFF"));
            let data_bytes = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            let chunk_dur =
                (data_bytes / (2 * stream.channels as usize)) as f64 / stream.sample_rate as f64;
            assert!(estimated_quad_snd_bytes(chunk_dur) < 4 * 1024 * 1024);
            if let Some(adv) = stream.advance_at {
                covered_sec += adv;
            } else {
                covered_sec += chunk_dur;
            }
            chunks += 1;
            assert!(chunks < 100);
        }
        assert!(chunks >= 25, "expected chunked stream, got {chunks}");
        assert!(
            (covered_sec - dur).abs() < 0.25,
            "covered={covered_sec}, dur={dur}"
        );
    }

    #[test]
    fn looped_flac_stream_wraps_continuously() {
        let manifest: Manifest =
            serde_json::from_slice(embedded::file("manifest.json").unwrap()).unwrap();
        let path = &manifest.sounds["Music_Box_Melody_Playful"];
        let bytes = embedded::file(path).unwrap();
        let dur = audio_duration(bytes).unwrap();
        let mut stream = FlacStream::new_at(AudioBytes::Static(bytes), true, 0.0).unwrap();
        let mut covered_sec = 0.0f64;
        for _ in 0..8 {
            let _wav = stream.next_chunk_wav().unwrap().unwrap();
            assert!(stream.advance_at.is_some());
            covered_sec += stream.advance_at.unwrap();
        }
        assert!(covered_sec > dur);
    }

    #[test]
    fn dub_ptbr_resolution_and_mid_call_seek_cover_remaining_duration() {
        let assets = Assets::embedded(std::path::Path::new(".")).unwrap();
        for stem in [
            "call 1b", "call 2b", "call 3b", "call 4b", "call 5b", "call 6b",
        ] {
            let dub_rel = format!("dub-ptbr/{stem}.flac");
            let en_rel = assets.manifest.sounds[stem].clone();
            let resolved = assets.resolve_sound(&dub_rel);
            let sounds_resolved = assets.resolve_sound(&en_rel);
            assert_eq!(sounds_resolved, Some((stem.to_string(), en_rel.clone())));

            let en_dur = audio_duration(embedded::file(&en_rel).unwrap()).unwrap();
            assert!(estimated_quad_snd_bytes(en_dur) > STREAM_THRESHOLD_BYTES);

            let target_bytes = if assets.audio_exists(&dub_rel) {
                assert_eq!(resolved, Some((stem.to_string(), dub_rel.clone())));
                let dub_bytes = assets.read_audio_bytes(&dub_rel).unwrap();
                let dub_dur = audio_duration(dub_bytes.as_ref()).unwrap();
                assert!(
                    (dub_dur - en_dur).abs() < 0.2,
                    "{stem}: {dub_dur} vs {en_dur}"
                );
                dub_bytes
            } else {
                assert_eq!(resolved, Some((stem.to_string(), en_rel.clone())));
                AudioBytes::Static(embedded::file(&en_rel).unwrap())
            };

            let target_dur = audio_duration(target_bytes.as_ref()).unwrap();
            let seek_sec = (target_dur * 0.5).min(target_dur - 1.0);
            let mut seek_stream = FlacStream::new_at(target_bytes, false, seek_sec).unwrap();
            let mut rem_covered = 0.0f64;
            let mut rem_chunks = 0usize;
            while let Some(wav) = seek_stream.next_chunk_wav().unwrap() {
                assert!(wav.starts_with(b"RIFF"));
                let data_bytes = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
                let chunk_dur = (data_bytes / (2 * seek_stream.channels as usize)) as f64
                    / seek_stream.sample_rate as f64;
                if let Some(adv) = seek_stream.advance_at {
                    rem_covered += adv;
                } else {
                    rem_covered += chunk_dur;
                }
                rem_chunks += 1;
                assert!(rem_chunks < 60);
            }
            let expected_rem = target_dur - seek_sec;
            assert!(
                (rem_covered - expected_rem).abs() < 0.25,
                "{stem}: seeked covered={rem_covered} vs expected={expected_rem}"
            );
        }
    }
}
