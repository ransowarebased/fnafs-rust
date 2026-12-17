#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod render;
mod subtitles;

use assets::Assets;
use fnaf2_rust::minigames::{
    DreamCutscene, DreamErrorScreen, Event as MgEvent, FoxyGoGoGo, GiveGiftsGiveLife, InputState,
    MinigameCrash, MinigameEnd, MinigameLoad, SaveThem, SpriteDraw, TakeCake,
};
use fnaf2_rust::presentation::{
    CustomAnimatronic, CustomNightState, MaskTransition, MonitorTransition, SaveProgress, ScreenId,
    TitleMenuState, TitleOption, TitleVisual,
};
use fnaf2_rust::rng::{clock_seed, FusionRng};
use fnaf2_rust::simulation::{
    CustomAi, Event as SimEvent, Game, Killer, MaskState as SimMaskState, MonitorState, Status,
    STEP,
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[cfg(custom_window_icon)]
fn window_icon() -> macroquad::miniquad::conf::Icon {
    macroquad::miniquad::conf::Icon {
        small: *include_bytes!("../art/armored-bear-2-16.rgba"),
        medium: *include_bytes!("../art/armored-bear-2-32.rgba"),
        big: *include_bytes!("../art/armored-bear-2-64.rgba"),
    }
}

fn is_test_mode_args() -> bool {
    std::env::args().any(|a| a == "--smoke-test" || a == "--golden-exit-test" || a == "--licenses")
}

fn window_conf() -> Conf {
    Conf {
        window_title: "FNAF 2 Rust".into(),
        window_width: 1024,
        window_height: 768,
        window_resizable: true,
        fullscreen: !is_test_mode_args(),
        high_dpi: true,
        #[cfg(custom_window_icon)]
        icon: Some(window_icon()),
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[cfg(windows)]
mod frame_pace {
    use std::ffi::c_void;
    use std::time::Duration;

    const CREATE_WAITABLE_TIMER_HIGH_RESOLUTION: u32 = 0x0000_0002;
    const TIMER_ALL_ACCESS: u32 = 0x001F_0003;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateWaitableTimerExW(
            lp_timer_attributes: *const c_void,
            lp_timer_name: *const u16,
            dw_flags: u32,
            dw_desired_access: u32,
        ) -> *mut c_void;
        fn SetWaitableTimer(
            h_timer: *mut c_void,
            lp_due_time: *const i64,
            l_period: i32,
            pfn_completion_routine: *const c_void,
            lp_arg_to_completion_routine: *const c_void,
            f_resume: i32,
        ) -> i32;
        fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    pub struct HighResTimer(*mut c_void);

    impl HighResTimer {
        pub fn new() -> Self {
            let handle = unsafe {
                CreateWaitableTimerExW(
                    std::ptr::null(),
                    std::ptr::null(),
                    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                    TIMER_ALL_ACCESS,
                )
            };
            Self(handle)
        }

        pub fn sleep(&self, dur: Duration) {
            if dur.is_zero() {
                return;
            }
            if !self.0.is_null() {
                let due: i64 = -((dur.as_nanos() / 100).max(1) as i64);
                unsafe {
                    if SetWaitableTimer(self.0, &due, 0, std::ptr::null(), std::ptr::null(), 0) != 0
                    {
                        WaitForSingleObject(self.0, 0xFFFF_FFFF);
                        return;
                    }
                }
            }
            std::thread::sleep(dur);
        }
    }

    impl Drop for HighResTimer {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod frame_pace {
    use std::time::Duration;

    pub struct HighResTimer;

    impl HighResTimer {
        pub fn new() -> Self {
            Self
        }

        pub fn sleep(&self, dur: Duration) {
            if !dur.is_zero() {
                std::thread::sleep(dur);
            }
        }
    }
}

#[cfg(windows)]
fn is_halloween() -> bool {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    let mut st = std::mem::MaybeUninit::<SystemTime>::uninit();
    unsafe {
        GetLocalTime(st.as_mut_ptr());
        let st = st.assume_init();
        st.month == 10 && st.day == 31
    }
}

#[cfg(not(windows))]
fn is_halloween() -> bool {
    false
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct SaveFileRaw {
    level: u8,
    beatgame: bool,
    beat6: bool,
    beat7: bool,
    challenges: [bool; 10],
    cine: u32,
    turn: u8,
    lives: u8,
}

impl Default for SaveFileRaw {
    fn default() -> Self {
        let p = SaveProgress::default();
        Self {
            level: p.level,
            beatgame: p.beatgame,
            beat6: p.beat6,
            beat7: p.beat7,
            challenges: p.challenges,
            cine: p.cine,
            turn: p.turn,
            lives: p.lives,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SaveFileRaw", into = "SaveFileRaw")]
struct SaveFile {
    progress: SaveProgress,
}

impl From<SaveFileRaw> for SaveFile {
    fn from(raw: SaveFileRaw) -> Self {
        Self {
            progress: SaveProgress {
                level: raw.level,
                beatgame: raw.beatgame,
                beat6: raw.beat6,
                beat7: raw.beat7,
                challenges: raw.challenges,
                cine: raw.cine,
                turn: raw.turn,
                lives: raw.lives,
            },
        }
    }
}

impl From<SaveFile> for SaveFileRaw {
    fn from(save: SaveFile) -> Self {
        Self {
            level: save.progress.level,
            beatgame: save.progress.beatgame,
            beat6: save.progress.beat6,
            beat7: save.progress.beat7,
            challenges: save.progress.challenges,
            cine: save.progress.cine,
            turn: save.progress.turn,
            lives: save.progress.lives,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct ConfigFile {
    #[serde(default = "default_true")]
    subtitles: bool,
    dub_ptbr: bool,
    #[serde(default = "default_true")]
    pub stretch_fullscreen: bool,
}

impl Default for ConfigFile {
    fn default() -> Self {
        Self {
            subtitles: true,
            dub_ptbr: false,
            stretch_fullscreen: true,
        }
    }
}

fn write_json_atomic<T: Serialize>(value: &T, path: &Path, label: &str) {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        if let Err(err) = std::fs::create_dir_all(parent) {
            eprintln!("{label} dir error: {err}");
            return;
        }
    }
    if let Ok(bytes) = serde_json::to_vec_pretty(value) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, bytes).is_ok() {
            if let Err(err) = std::fs::rename(&tmp, path) {
                eprintln!("{label} error: {err}");
            }
        }
    }
}

impl SaveFile {
    fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .map(|mut s| {
                s.progress.level = s.progress.level.clamp(1, 8);
                s.progress.turn = s.progress.turn.min(5);
                s
            })
            .unwrap_or_default()
    }

    fn save(&self, path: &Path) {
        write_json_atomic(self, path, "Save");
    }
}

impl ConfigFile {
    fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .unwrap_or_default()
    }

    fn save(&self, path: &Path) {
        write_json_atomic(self, path, "Config");
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StoragePaths {
    save: PathBuf,
    config: PathBuf,
}

fn resolve_storage_paths_from(
    test_mode: bool,
    local_appdata: Option<&std::ffi::OsStr>,
    userprofile: Option<&std::ffi::OsStr>,
    exe_dir: Option<&Path>,
    temp_dir: &Path,
) -> StoragePaths {
    if test_mode {
        return StoragePaths {
            save: temp_dir.join("fnaf2-rust-test-save.json"),
            config: temp_dir.join("fnaf2-rust-test-config.json"),
        };
    }
    let base_dir = if let Some(dir) = local_appdata.filter(|s| !s.is_empty()) {
        PathBuf::from(dir).join("fnafs-rust").join("fnaf2")
    } else if let Some(profile) = userprofile.filter(|s| !s.is_empty()) {
        PathBuf::from(profile)
            .join("AppData")
            .join("Local")
            .join("fnafs-rust")
            .join("fnaf2")
    } else if let Some(dir) = exe_dir {
        dir.to_path_buf()
    } else {
        PathBuf::from(".")
    };
    StoragePaths {
        save: base_dir.join("save.json"),
        config: base_dir.join("config.json"),
    }
}

fn resolve_storage_paths(test_mode: bool) -> StoragePaths {
    let local_appdata = std::env::var_os("LOCALAPPDATA");
    let userprofile = std::env::var_os("USERPROFILE");
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    resolve_storage_paths_from(
        test_mode,
        local_appdata.as_deref(),
        userprofile.as_deref(),
        exe_dir.as_deref(),
        &std::env::temp_dir(),
    )
}

fn display_viewport(screen_w: f32, screen_h: f32, stretch: bool) -> (Vec2, Vec2) {
    let sw = screen_w.max(1.0);
    let sh = screen_h.max(1.0);
    if stretch {
        (Vec2::ZERO, vec2(sw, sh))
    } else {
        let scale = (sw / render::SCREEN_W).min(sh / render::SCREEN_H);
        let dest = vec2(render::SCREEN_W * scale, render::SCREEN_H * scale);
        let offset = vec2((sw - dest.x) * 0.5, (sh - dest.y) * 0.5);
        (offset, dest)
    }
}

fn map_mouse_to_game(mx: f32, my: f32, screen_w: f32, screen_h: f32, stretch: bool) -> Vec2 {
    let (offset, dest) = display_viewport(screen_w, screen_h, stretch);
    vec2(
        (mx - offset.x) / (dest.x / render::SCREEN_W),
        (my - offset.y) / (dest.y / render::SCREEN_H),
    )
}

fn asset_root() -> PathBuf {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--assets" {
            if let Some(next) = args.next().filter(|s| !s.starts_with('-')) {
                return PathBuf::from(next);
            }
        } else if let Some(dir) = arg.strip_prefix("--assets=") {
            if !dir.is_empty() {
                return PathBuf::from(dir);
            }
        }
    }
    if let Some(env_dir) = std::env::var_os("FNAF_ASSETS").filter(|s| !s.is_empty()) {
        return PathBuf::from(env_dir);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("assets");
        }
    }
    PathBuf::from("assets")
}

fn camera(target: Option<RenderTarget>) -> Camera2D {
    Camera2D {
        render_target: target,
        ..Camera2D::from_display_rect(Rect::new(0., 0., render::SCREEN_W, render::SCREEN_H))
    }
}

fn inside(p: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    Rect::new(x, y, w, h).contains(p)
}

fn load_ui_font() -> Option<Font> {
    for path in [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\consola.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
                return Some(font);
            }
        }
    }
    None
}

fn seed_u64() -> u64 {
    let clock = u64::from(clock_seed());
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    nanos ^ (clock << 16) ^ 0x9E37_79B9_7F4A_7C15
}

fn fade_in_secs(screen: ScreenId) -> f64 {
    screen
        .fade_in_ms()
        .map(|ms| f64::from(ms) / 1000.0)
        .unwrap_or(0.0)
}

fn fade_out_secs(screen: ScreenId) -> f64 {
    screen
        .fade_out_ms()
        .map(|ms| f64::from(ms) / 1000.0)
        .unwrap_or(0.0)
}

fn toy_bonnie_slide_pos(ticks: u32) -> (f32, f32) {
    let t = ticks as f32;
    if t < 40.0 {
        let k = t / 40.0;
        (1876.0 + (981.0 - 1876.0) * k, 432.0 - 4.0 * k)
    } else if t < 170.0 {
        let wobble = (t - 40.0) * 0.14;
        (
            981.0 + wobble.sin() * 24.0,
            428.0 + (wobble * 1.7).cos() * 4.0,
        )
    } else {
        let k = ((t - 170.0) / 40.0).clamp(0.0, 1.0);
        (981.0 + (1882.0 - 981.0) * k, 428.0 + 13.0 * k)
    }
}

fn mask_sway_offset(t: f64, mask_on: bool) -> (f32, f32) {
    if mask_on {
        ((t * 1.8).sin() as f32 * 8.0, (t * 2.7).cos() as f32 * 5.0)
    } else {
        (0.0, 0.0)
    }
}

fn to_render_sprites(src: &[SpriteDraw], dst: &mut Vec<render::MinigameSprite>) {
    dst.clear();
    dst.extend(src.iter().map(|s| render::MinigameSprite {
        image: s.image,
        x: s.x,
        y: s.y,
        hot_x: s.hot_x,
        hot_y: s.hot_y,
        alpha: s.alpha,
        layer: s.layer,
        screen_locked: s.screen_locked,
    }));
}

#[derive(Clone, Copy)]
struct ConfettiParticle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    elapsed: f64,
}

enum ActiveActivity {
    None,
    Dream(DreamCutscene),
    DreamError(DreamErrorScreen),
    MinigameLoad(MinigameLoad),
    MinigameEnd(MinigameEnd),
    MinigameCrash(MinigameCrash),
    TakeCake(TakeCake),
    GiveGifts(GiveGiftsGiveLife),
    FoxyGo(FoxyGoGoGo),
    SaveThem(SaveThem),
}

impl ActiveActivity {
    fn drain_and_apply(&mut self, assets: &Assets) -> (Option<ScreenId>, bool) {
        let events = match self {
            Self::None => return (None, false),
            Self::Dream(s) => s.drain_events(),
            Self::DreamError(s) => s.drain_events(),
            Self::MinigameLoad(s) => s.drain_events(),
            Self::MinigameEnd(s) => s.drain_events(),
            Self::MinigameCrash(s) => s.drain_events(),
            Self::TakeCake(s) => s.drain_events(),
            Self::GiveGifts(s) => s.drain_events(),
            Self::FoxyGo(s) => s.drain_events(),
            Self::SaveThem(s) => s.drain_events(),
        };
        let mut next_frame = None;
        let mut exit_app = false;
        for ev in events {
            match ev {
                MgEvent::StopAll => assets.stop_all(),
                MgEvent::Sample {
                    sample,
                    channel,
                    looped,
                } => {
                    let vol = assets.channel_volume(channel);
                    assets.play_channel(sample, channel, vol, looped);
                }
                MgEvent::ChannelVolume { channel, volume } => {
                    assets.set_channel_volume(channel, volume);
                }
                MgEvent::FinishToFrame(target) => next_frame = Some(target),
                MgEvent::ExitApplication => exit_app = true,
            }
        }
        (next_frame, exit_app)
    }
}

struct FrameInput {
    mouse: Vec2,
    click: bool,
    enter: bool,
    dt: f64,
}

struct RenderContext<'a> {
    target: &'a RenderTarget,
    scene_target: &'a RenderTarget,
    perspective_material: Option<&'a render::PerspectiveMaterial>,
    ui_font: Option<&'a Font>,
    mouse: Vec2,
    smoke: bool,
}

struct RenderScratch {
    sprites: Vec<render::MinigameSprite>,
    confetti: Vec<(f32, f32, f64)>,
}

struct HostState {
    screen: ScreenId,
    options_open: bool,
    opt_selected: usize,
    title_selected: usize,
    title_visual: TitleVisual,
    title_menu: TitleMenuState,
    title_confirm_accum: f64,
    custom_state: CustomNightState,
    custom_selected: Option<usize>,
    custom_hold_target: Option<(CustomAnimatronic, i8)>,
    current_night: u8,
    custom_ai: CustomAi,
    doing_custom: Option<u8>,
    all_are_20: bool,
    voices: [bool; 6],
    halloween: bool,
    rng: FusionRng,
    rare_roll_matched: bool,
    static_minigame_roll: bool,
    phase: f64,
    fade_in_elapsed: f64,
    pending_fade: Option<(ScreenId, f64)>,
    confetti: Vec<ConfettiParticle>,
    confetti_timer: f64,
    win_cheered: bool,
    win_saved: bool,
    game: Game,
    monitor_transition: MonitorTransition,
    mask_transition: MaskTransition,
    prev_monitor_state: MonitorState,
    prev_mask_state: SimMaskState,
    prev_viewing: u8,
    prev_disruption: u32,
    cam_blip_elapsed: Option<f64>,
    phone_elapsed: f64,
    activity: ActiveActivity,
}

impl HostState {
    fn new(save: &SaveFile, halloween: bool) -> Self {
        let seed = clock_seed();
        let mut rng = FusionRng::new(seed);
        let rare_roll_matched = rng.random(1000) + 1 == 1;
        Self {
            screen: ScreenId::Warning,
            options_open: false,
            opt_selected: 0,
            title_selected: 0,
            title_visual: TitleVisual::new(seed),
            title_menu: TitleMenuState::from_progress(&save.progress),
            title_confirm_accum: 0.0,
            custom_state: CustomNightState::new(),
            custom_selected: None,
            custom_hold_target: None,
            current_night: save.progress.continue_night(),
            custom_ai: [0; 10],
            doing_custom: None,
            all_are_20: false,
            voices: [false; 6],
            halloween,
            rng,
            rare_roll_matched,
            static_minigame_roll: false,
            phase: 0.0,
            fade_in_elapsed: 0.0,
            pending_fade: None,
            confetti: Vec::new(),
            confetti_timer: 0.0,
            win_cheered: false,
            win_saved: false,
            game: Game::new(1, seed_u64(), [0; 10]),
            monitor_transition: MonitorTransition::default(),
            mask_transition: MaskTransition::default(),
            prev_monitor_state: MonitorState::Closed,
            prev_mask_state: SimMaskState::Off,
            prev_viewing: 0,
            prev_disruption: 0,
            cam_blip_elapsed: None,
            phone_elapsed: 0.0,
            activity: ActiveActivity::None,
        }
    }

    fn apply_sim_events(&mut self, assets: &Assets, dub_ptbr: bool) -> (Option<ScreenId>, bool) {
        let mut next = None;
        let mut exit_app = false;
        for ev in self.game.drain_events() {
            match ev {
                SimEvent::StopAll => assets.stop_all(),
                SimEvent::Sample(sample) => assets.play_channel(sample, 12, 100, false),
                SimEvent::PlayChannel {
                    sample,
                    channel,
                    volume,
                    looped,
                } => {
                    if channel == 21 && sample.starts_with("call ") {
                        self.phone_elapsed = 0.0;
                        if dub_ptbr {
                            let dub = format!("dub-ptbr/{sample}.flac");
                            assets.play_channel(&dub, channel, volume, looped);
                        } else {
                            assets.play_channel(sample, channel, volume, looped);
                        }
                    } else {
                        assets.play_channel(sample, channel, volume, looped);
                    }
                }
                SimEvent::ChannelVolume { channel, volume } => {
                    assets.set_channel_volume(channel, volume);
                    if channel == 21 && volume == 0 && self.game.call_muted {
                        for sample in [
                            "call 1b", "call 2b", "call 3b", "call 4b", "call 5b", "call 6b",
                        ] {
                            assets.stop(sample);
                        }
                    }
                }
                SimEvent::StopChannel { channel } => assets.stop_channel(channel),
                SimEvent::Win => next = Some(ScreenId::NextDay),
                SimEvent::JumpscareFinished => next = Some(ScreenId::Static),
                SimEvent::ExitApplication => exit_app = true,
            }
        }
        (next, exit_app)
    }

    fn enter_screen(
        &mut self,
        target: ScreenId,
        save: &mut SaveFile,
        dub_ptbr: bool,
        save_path: &Path,
        assets: &Assets,
        smoke: bool,
    ) {
        self.pending_fade = None;
        self.screen = target;
        self.options_open = false;
        self.phase = 0.0;
        self.fade_in_elapsed = 0.0;
        self.title_confirm_accum = 0.0;
        self.custom_hold_target = None;
        self.activity = ActiveActivity::None;

        if target.stops_all_audio_on_enter() {
            assets.stop_all();
        }

        match target {
            ScreenId::Warning => {
                self.rare_roll_matched = self.rng.random(1000) + 1 == 1;
            }
            ScreenId::Title => {
                let seed = clock_seed() ^ self.rng.state();
                self.title_visual = TitleVisual::new(seed);
                self.title_menu = TitleMenuState::from_progress(&save.progress);
                self.title_selected = self.title_menu.option_selected as usize;
                self.doing_custom = None;
                self.all_are_20 = false;
                assets.play_channel(TitleVisual::AUDIO_STATIC_SAMPLE, 1, 50, false);
                assets.play_channel(TitleVisual::AUDIO_MUSIC_SAMPLE, 2, 100, true);
                assets.set_channel_volume(3, 100);
            }
            ScreenId::WhatDay => {
                assets.play_channel("blip3", 1, 100, false);
                self.rare_roll_matched = self.rng.random(1000) + 1 == 1;
            }
            ScreenId::Wait => {}
            ScreenId::Night => {
                self.game = Game::new(self.current_night, seed_u64(), self.custom_ai);
                self.game.play_voice = self.voices;
                self.game.plushies = save.progress.challenges;
                self.game.halloween = self.halloween;
                self.monitor_transition = MonitorTransition::default();
                self.mask_transition = MaskTransition::default();
                self.prev_monitor_state = self.game.monitor_state;
                self.prev_mask_state = self.game.mask_state;
                self.prev_viewing = self.game.viewing;
                self.prev_disruption = 0;
                self.cam_blip_elapsed = None;
                self.phone_elapsed = 0.0;
                if !smoke {
                    let _ = self.apply_sim_events(assets, dub_ptbr);
                } else {
                    self.game.drain_events();
                }
            }
            ScreenId::Static => {
                assets.set_channel_volume(1, 100);
                assets.play_channel("stare", 1, 100, true);
                self.static_minigame_roll = self.rng.random(10) + 1 == 1;
                self.doing_custom = None;
            }
            ScreenId::GameOver => {
                self.doing_custom = None;
                self.rare_roll_matched = self.rng.random(1000) + 1 == 1;
            }
            ScreenId::NextDay => {
                assets.set_channel_volume(1, 100);
                assets.set_channel_volume(2, 100);
                assets.play_channel("Clocks_Chimes_Cl_02480702", 1, 100, false);
                self.confetti.clear();
                self.confetti_timer = 0.0;
                self.win_cheered = false;
                self.win_saved = true;
                let _next_after = save.progress.apply_night_win(
                    self.current_night,
                    self.doing_custom,
                    self.all_are_20,
                );
                self.current_night = save.progress.level;
                save.save(save_path);
            }
            ScreenId::Ad => {}
            ScreenId::TheEnd | ScreenId::TheEnd2 | ScreenId::TheEnd3 => {
                assets.set_channel_volume(1, 100);
                assets.play_channel("musicbox2", 1, 100, true);
                save.progress.beatgame = true;
                self.current_night = 5;
                save.save(save_path);
            }
            ScreenId::DemoEnd => {
                assets.play_channel("musicbox2", 1, 100, true);
            }
            ScreenId::Customize => {
                self.current_night = 7;
                self.custom_state = CustomNightState::new();
                self.custom_selected = None;
            }
            ScreenId::RareToyFreddy | ScreenId::RareToyBonnie | ScreenId::RareFoxy => {
                assets.play_channel("popstatic", 1, 100, true);
            }
            ScreenId::Dream => {
                let dream =
                    DreamCutscene::new(self.current_night, save.progress.cine, clock_seed());
                self.activity = ActiveActivity::Dream(dream);
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::ErrorItsMe => {
                self.activity = ActiveActivity::DreamError(DreamErrorScreen::new(false));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::ErrorErr => {
                self.activity = ActiveActivity::DreamError(DreamErrorScreen::new(true));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::MinigameLoad => {
                self.activity = ActiveActivity::MinigameLoad(MinigameLoad::new(
                    save.progress.turn,
                    clock_seed(),
                ));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::MinigameEnd => {
                self.activity = ActiveActivity::MinigameEnd(MinigameEnd::new(clock_seed()));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::MinigameCrash => {
                self.activity = ActiveActivity::MinigameCrash(MinigameCrash::new(clock_seed()));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::Minigame1TakeCake => {
                self.activity = ActiveActivity::TakeCake(TakeCake::new(clock_seed()));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::Minigame2GiveGifts => {
                self.activity = ActiveActivity::GiveGifts(GiveGiftsGiveLife::new(clock_seed()));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::Minigame3FoxyGo => {
                self.activity = ActiveActivity::FoxyGo(FoxyGoGoGo::new(clock_seed()));
                let _ = self.activity.drain_and_apply(assets);
            }
            ScreenId::SaveThem8Bit => {
                self.activity = ActiveActivity::SaveThem(SaveThem::new(clock_seed()));
                let _ = self.activity.drain_and_apply(assets);
            }
        }
    }
}

fn title_options_index(menu: &TitleMenuState) -> usize {
    if menu.sixth_unlocked && menu.custom_unlocked {
        4
    } else if menu.sixth_unlocked {
        3
    } else {
        2
    }
}

fn sync_night_transitions(host: &mut HostState, dt: f64) {
    if host.game.monitor_state != host.prev_monitor_state {
        match host.game.monitor_state {
            MonitorState::Opening => host.monitor_transition.start(true),
            MonitorState::Closing => host.monitor_transition.start(false),
            MonitorState::Open | MonitorState::Closed => host.monitor_transition.cancel(),
        }
        host.prev_monitor_state = host.game.monitor_state;
    }
    host.monitor_transition.tick(dt);

    if host.game.mask_state != host.prev_mask_state {
        match host.game.mask_state {
            SimMaskState::PuttingOn => host.mask_transition.start(true),
            SimMaskState::TakingOff => host.mask_transition.start(false),
            SimMaskState::On => {
                host.mask_transition.state = fnaf2_rust::presentation::MaskState::On;
                host.mask_transition.elapsed = 0.0;
            }
            SimMaskState::Off => {
                host.mask_transition.state = fnaf2_rust::presentation::MaskState::Off;
                host.mask_transition.elapsed = 0.0;
            }
        }
        host.prev_mask_state = host.game.mask_state;
    }
    host.mask_transition.tick(dt);

    if host.game.viewing > 0 && host.game.viewing != host.prev_viewing {
        host.cam_blip_elapsed = Some(0.0);
    }
    if host.game.camera_disruption_ticks > 0 && host.prev_disruption == 0 && host.game.viewing > 0 {
        host.cam_blip_elapsed = Some(0.0);
    }
    host.prev_viewing = host.game.viewing;
    host.prev_disruption = host.game.camera_disruption_ticks;
    if let Some(elapsed) = host.cam_blip_elapsed.as_mut() {
        *elapsed += dt;
        if *elapsed >= 5.0 / 30.0 {
            host.cam_blip_elapsed = None;
        }
    }
}

fn build_hud_view(host: &HostState, assets: &Assets) -> render::HudView {
    let t = host.game.elapsed();
    let mask_off = host.game.mask_state == SimMaskState::Off;
    let battery_flash = host.game.battery_life > 500
        || (host.game.battery_life > 0 && ((t / 0.2) as usize).is_multiple_of(2));
    let danger_level = match host.game.music_warning_fast() {
        Some(true) => 2,
        Some(false) => 1,
        None => 0,
    };
    render::HudView {
        night: host.game.night,
        hour: host.game.display_hour(),
        battery: host.game.battery_life,
        battery_visible: mask_off && battery_flash,
        flashlight_label_visible: mask_off && host.game.battery_life > 0,
        mask_off,
        flip_panel_button_visible: mask_off
            && !host.game.in_danger
            && host.game.jumpscare.is_none(),
        flip_mask_button_visible: host.game.viewing == 0
            && host.game.jumpscare.is_none()
            && host.game.monitor_state == MonitorState::Closed,
        press_ctrl_visible: host.game.night == 1
            && host.game.hour == 0
            && host.game.am_seconds < 15
            && host.game.viewing == 0
            && mask_off,
        danger_office_level: if host.game.viewing == 0 {
            danger_level
        } else {
            0
        },
        danger_monitor_level: if host.game.viewing > 0 {
            danger_level
        } else {
            0
        },
        danger_elapsed: t,
        mute_call_visible: host.game.mute_call_visible
            && !host.game.call_muted
            && assets.channel_playing(21),
    }
}

fn build_office_view(host: &HostState, save: &SaveFile) -> render::OfficeView {
    let t = host.game.elapsed();
    let jumpscare = match host.game.status {
        Status::Jumpscared(killer) if killer != Killer::ShadowBonnie => Some((
            u32::from(killer.animation()),
            f64::from(host.game.jumpscare_ticks) * STEP,
        )),
        _ => None,
    };
    render::OfficeView {
        scene_seq: u32::from(host.game.scene_animation()),
        pan_x: host.game.office_pan_x(),
        t,
        fan_visible: true,
        left_light_on: host.game.vent_lights[0],
        right_light_on: host.game.vent_lights[1],
        halloween: host.game.halloween,
        unlocked_trophies: save.progress.trophy_flags(),
        freddy_under_table: host.game.freddy_under_table_visible(),
        balloon_boy_in_office: host.game.bb_office_visible(),
        mangle_in_office: host.game.mangle_ceiling_visible(),
        paperpal_in_office: host.game.paperpal_office_visible(),
        jj_under_desk: host.game.jj_visible,
        yellowbear_in_office: host.game.yellowbear_visible,
        shadow_bonnie_in_office: host.game.rwqfsfasxc_visible,
        puppet_in_office: false,
        toy_bonnie_slide: host
            .game
            .toy_bonnie_slide_active
            .then(|| toy_bonnie_slide_pos(host.game.toy_bonnie_slide_ticks)),
        chica_look_at_you: None,
        blackout_alpha: host.game.blackout_alpha(),
        mask_image: host.mask_transition.current_image(),
        mask_offset: mask_sway_offset(t, host.mask_transition.is_on()),
        monitor_flip_image: host.monitor_transition.current_image(),
        jumpscare,
    }
}

fn build_camera_view(host: &HostState, mouse: Vec2) -> render::CameraView {
    let t = host.game.elapsed();
    let winding = host.game.viewing == 11
        && is_mouse_button_down(MouseButton::Left)
        && (357.0..=513.0).contains(&mouse.x)
        && (566.0..=631.0).contains(&mouse.y);
    let puppet_static = if host.game.static_puppet_ticks > 0 {
        Some((12, 1.0 - f32::from(host.game.static_puppet_alpha) / 255.0))
    } else {
        None
    };
    render::CameraView {
        camera: host.game.viewing,
        scene_seq: u32::from(host.game.scene_animation()),
        pan_x: host.game.camera_pan_x(),
        t,
        static_alpha: 1.0 - f32::from(host.game.static_alpha) / 255.0,
        puppet_static,
        blip_elapsed: host.cam_blip_elapsed,
        signal_out: host.game.signal_out(),
        mangle_cam_seq: host.game.mangle_cam_seq().map(u32::from),
        music_box: (host.game.viewing == 11).then_some((host.game.music_box, winding)),
        blackout_alpha: host.game.blackout_alpha(),
        monitor_flip_image: host.monitor_transition.current_image(),
    }
}

fn step_night(host: &mut HostState, mouse: Vec2, click: bool, dt: f64) {
    let mouse_left_down = is_mouse_button_down(MouseButton::Left);
    host.game
        .set_pointer(mouse.x, mouse.y, mouse_left_down, click);

    let a_down = is_key_down(KeyCode::A);
    let d_down = is_key_down(KeyCode::D);
    if a_down && (!host.game.bb_in_office_box() || is_key_pressed(KeyCode::A)) {
        host.game.set_vent_light(0, true);
    }
    if d_down && (!host.game.bb_in_office_box() || is_key_pressed(KeyCode::D)) {
        host.game.set_vent_light(1, true);
    }

    host.game
        .set_flashlight(is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl));
    if is_key_pressed(KeyCode::Space) {
        host.game.toggle_monitor();
    }
    if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::S) {
        host.game.toggle_mask();
    }
    for (key, cam) in [
        (KeyCode::Key1, 1),
        (KeyCode::Key2, 2),
        (KeyCode::Key3, 3),
        (KeyCode::Key4, 4),
        (KeyCode::Key5, 5),
        (KeyCode::Key6, 6),
        (KeyCode::Key7, 7),
        (KeyCode::Key8, 8),
        (KeyCode::Key9, 9),
        (KeyCode::Key0, 10),
        (KeyCode::Minus, 11),
        (KeyCode::Equal, 12),
    ] {
        if is_key_pressed(key) {
            host.game.select_camera(cam);
        }
    }
    if is_key_down(KeyCode::C) && is_key_down(KeyCode::D) && is_key_pressed(KeyCode::KpAdd) {
        host.game.cheat_win();
    }

    host.game.tick(dt);
    host.voices = host.game.play_voice;
    sync_night_transitions(host, dt);
}

fn step_title_screen(
    host: &mut HostState,
    save: &mut SaveFile,
    config: &mut ConfigFile,
    paths: &StoragePaths,
    assets: &Assets,
    input: FrameInput,
) -> Option<ScreenId> {
    let FrameInput {
        mouse,
        click,
        enter,
        dt,
    } = input;
    if host.options_open {
        let prev = host.opt_selected;
        if is_key_pressed(KeyCode::Down) {
            host.opt_selected = (host.opt_selected + 1) % 4;
        }
        if is_key_pressed(KeyCode::Up) {
            host.opt_selected = (host.opt_selected + 3) % 4;
        }
        let mut clicked_row = None;
        for (i, &(rx, ry, rw, rh)) in [
            (200.0, 252.0, 640.0, 48.0),
            (200.0, 322.0, 640.0, 48.0),
            (200.0, 392.0, 640.0, 48.0),
            (200.0, 482.0, 240.0, 48.0),
        ]
        .iter()
        .enumerate()
        {
            if inside(mouse, rx, ry, rw, rh) {
                host.opt_selected = i;
                if click {
                    clicked_row = Some(i);
                }
            }
        }
        if host.opt_selected != prev {
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        }
        let lr = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Right);
        if (host.opt_selected == 0 && (lr || enter)) || clicked_row == Some(0) {
            config.dub_ptbr = !config.dub_ptbr;
            config.save(&paths.config);
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        } else if (host.opt_selected == 1 && (lr || enter)) || clicked_row == Some(1) {
            config.subtitles = !config.subtitles;
            config.save(&paths.config);
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        } else if (host.opt_selected == 2 && (lr || enter)) || clicked_row == Some(2) {
            config.stretch_fullscreen = !config.stretch_fullscreen;
            config.save(&paths.config);
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        } else if (host.opt_selected == 3 && enter) || clicked_row == Some(3) {
            host.options_open = false;
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        }
        return None;
    }

    if is_key_down(KeyCode::C) && is_key_down(KeyCode::D) {
        if is_key_pressed(KeyCode::Key1) {
            host.title_menu.apply_cheat_cd1();
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        } else if is_key_pressed(KeyCode::Key2) {
            host.title_menu.apply_cheat_cd2();
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        }
    }

    if host
        .title_menu
        .tick_delete_hold(is_key_down(KeyCode::Delete), dt, &mut save.progress)
    {
        save.save(&paths.save);
        host.voices = [false; 6];
        host.title_selected = 0;
        assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 1, 100, false);
    }

    if host.title_menu.confirm_pending.is_some() {
        host.title_confirm_accum += dt;
        while host.title_confirm_accum + 1e-9 >= STEP {
            host.title_confirm_accum -= STEP;
            if let Some(target) = host.title_menu.tick_confirm() {
                return Some(target);
            }
        }
        return None;
    }

    let options_idx = title_options_index(&host.title_menu);
    let total_count = options_idx + 1;
    let prev = host.title_selected;

    if is_key_pressed(KeyCode::Down) {
        host.title_selected = (host.title_selected + 1) % total_count;
    }
    if is_key_pressed(KeyCode::Up) {
        host.title_selected = (host.title_selected + total_count - 1) % total_count;
    }

    let rects = [
        (86.0, 437.0, 222.0, 31.0),
        (86.0, 507.0, 222.0, 62.0),
        (90.0, 582.0, 252.0, 42.0),
        (89.0, 650.0, 339.0, 42.0),
    ];
    let mut clicked_choice = None;
    for (i, &(rx, ry, rw, rh)) in rects.iter().take(options_idx).enumerate() {
        if inside(mouse, rx, ry, rw, rh) {
            host.title_selected = i;
            if click {
                clicked_choice = Some(i);
            }
        }
    }
    if inside(mouse, 800.0, 650.0, 170.0, 46.0) {
        host.title_selected = options_idx;
        if click {
            clicked_choice = Some(options_idx);
        }
    }

    if host.title_selected != prev {
        assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
    }

    let activated = if enter {
        Some(host.title_selected)
    } else {
        clicked_choice
    };
    if let Some(choice) = activated {
        if choice == options_idx {
            host.options_open = true;
            host.opt_selected = 0;
            assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
        } else if let Some(opt) = TitleOption::from_index(choice as u8) {
            if let Some(night) = host.title_menu.start_confirm(opt, &mut save.progress) {
                host.current_night = night;
                if opt == TitleOption::NewGame {
                    save.save(&paths.save);
                    host.voices = [false; 6];
                }
                host.title_confirm_accum = 0.0;
            }
        }
    }
    None
}

fn step_customize_screen(
    host: &mut HostState,
    assets: &Assets,
    mouse: Vec2,
    click: bool,
    enter: bool,
    dt: f64,
) -> Option<ScreenId> {
    if is_key_pressed(KeyCode::Tab) {
        let next = host.custom_selected.map(|i| (i + 1) % 10).unwrap_or(0);
        host.custom_selected = Some(next);
    }
    if let Some(slot) = host.custom_selected {
        let who = CustomAnimatronic::ALL[slot];
        if is_key_pressed(KeyCode::Left) && host.custom_state.adjust_ai(who, -1) {
            assets.play_channel(CustomNightState::CLICK_SAMPLE, 1, 100, false);
        }
        if is_key_pressed(KeyCode::Right) && host.custom_state.adjust_ai(who, 1) {
            assets.play_channel(CustomNightState::CLICK_SAMPLE, 1, 100, false);
        }
    }

    let left_arrows: [(f32, f32); 10] = [
        (62.0, 262.0),
        (247.0, 262.0),
        (432.0, 263.0),
        (625.0, 262.0),
        (817.0, 263.0),
        (67.0, 552.0),
        (251.0, 552.0),
        (433.0, 552.0),
        (619.0, 552.0),
        (811.0, 552.0),
    ];
    let right_arrows: [(f32, f32); 10] = [
        (192.0, 262.0),
        (375.0, 262.0),
        (559.0, 263.0),
        (751.0, 262.0),
        (943.0, 263.0),
        (193.0, 552.0),
        (377.0, 552.0),
        (559.0, 552.0),
        (745.0, 552.0),
        (937.0, 552.0),
    ];

    let held_left = is_mouse_button_down(MouseButton::Left);
    let mut hovered_arrow: Option<(CustomAnimatronic, i8)> = None;
    for i in 0..10 {
        let who = CustomAnimatronic::ALL[i];
        if inside(mouse, left_arrows[i].0 - 5.0, left_arrows[i].1, 34.0, 52.0) {
            if held_left {
                hovered_arrow = Some((who, -1));
            }
            if click {
                host.custom_selected = Some(i);
                if host.custom_state.adjust_ai(who, -1) {
                    assets.play_channel(CustomNightState::CLICK_SAMPLE, 1, 100, false);
                }
            }
        }
        if inside(
            mouse,
            right_arrows[i].0 - 28.0,
            right_arrows[i].1,
            34.0,
            52.0,
        ) {
            if held_left {
                hovered_arrow = Some((who, 1));
            }
            if click {
                host.custom_selected = Some(i);
                if host.custom_state.adjust_ai(who, 1) {
                    assets.play_channel(CustomNightState::CLICK_SAMPLE, 1, 100, false);
                }
            }
        }
    }

    if let Some((who, delta)) = hovered_arrow {
        if host.custom_hold_target != Some((who, delta)) {
            host.custom_hold_target = Some((who, delta));
            let _ = host.custom_state.tick_hold_arrow(who, delta, false, 0.0);
        }
        if host.custom_state.tick_hold_arrow(who, delta, true, dt) {
            assets.play_channel(CustomNightState::CLICK_SAMPLE, 1, 100, false);
        }
    } else if host.custom_hold_target.is_some() {
        let (who, delta) = host.custom_hold_target.unwrap();
        let _ = host.custom_state.tick_hold_arrow(who, delta, false, 0.0);
        host.custom_hold_target = None;
    }

    if click && inside(mouse, 159.0, 700.0, 34.0, 52.0) {
        host.custom_state.prev_preset();
        assets.play_channel(CustomNightState::CLICK_SAMPLE, 1, 100, false);
    } else if click && inside(mouse, 696.0, 700.0, 34.0, 52.0) {
        host.custom_state.next_preset();
        assets.play_channel(CustomNightState::CLICK_SAMPLE, 1, 100, false);
    }

    if enter || (click && inside(mouse, 823.0, 696.0, 186.0, 58.0)) {
        host.current_night = 7;
        host.custom_ai = host.custom_state.ai;
        host.doing_custom = host.custom_state.doing_custom;
        host.all_are_20 = host.custom_state.is_all_20();
        return Some(ScreenId::WhatDay);
    }
    None
}

fn step_next_day(
    host: &mut HostState,
    save: &SaveFile,
    assets: &Assets,
    dt: f64,
) -> Option<ScreenId> {
    if !host.win_cheered && host.phase >= 18.0 / 6.0 {
        host.win_cheered = true;
        assets.play_channel("CROWD_SMALL_CHIL_EC049202", 2, 100, false);
    }

    host.confetti_timer += dt;
    while host.confetti_timer + 1e-9 >= 0.05 {
        host.confetti_timer -= 0.05;
        if host.confetti.len() < 20 && host.rng.random(5) == 1 {
            let emitter = host.rng.random(10) as usize;
            let ex = 64.0 + emitter as f32 * 98.0;
            let ey = 9.0 + (emitter % 3) as f32 * 2.5;
            let speed = (5 + host.rng.random(15)) as f32 * 10.0;
            let angle = 0.35 + (host.rng.random(24) as f32 / 24.0) * 2.44;
            host.confetti.push(ConfettiParticle {
                x: ex,
                y: ey,
                vx: angle.cos() * speed,
                vy: angle.sin().abs().max(0.35) * speed,
                elapsed: 0.0,
            });
        }
    }

    for p in &mut host.confetti {
        p.x += p.vx * dt as f32;
        p.y += p.vy * dt as f32;
        p.elapsed += dt;
    }
    host.confetti
        .retain(|p| (-40.0..=1064.0).contains(&p.x) && (-40.0..=800.0).contains(&p.y));

    if host.phase >= 3.0 + 301.0 / 60.0 {
        return Some(match save.progress.level {
            2 => ScreenId::WhatDay,
            3..=5 => ScreenId::Dream,
            6 => ScreenId::TheEnd,
            7 => ScreenId::TheEnd2,
            8 => ScreenId::TheEnd3,
            _ => ScreenId::Title,
        });
    }
    None
}

fn step_active_activity(
    host: &mut HostState,
    save: &mut SaveFile,
    save_path: &Path,
    assets: &Assets,
    mouse: Vec2,
    dt: f64,
) -> (Option<ScreenId>, bool) {
    let input = InputState {
        up: is_key_down(KeyCode::W) || is_key_down(KeyCode::Up),
        down: is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
        left: is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
        right: is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
        escape: false,
    };
    let cursor_x = Some(mouse.x);
    match &mut host.activity {
        ActiveActivity::None => return (None, false),
        ActiveActivity::Dream(dream) => dream.step(dt, cursor_x, false),
        ActiveActivity::DreamError(err) => {
            if err.step(dt) {
                save.progress.cine = save.progress.cine.saturating_add(1);
                save.save(save_path);
            }
        }
        ActiveActivity::MinigameLoad(load) => {
            let prev_updated = load.updated_turn;
            let _ = load.step(dt);
            if !prev_updated && load.updated_turn {
                save.progress.turn = load.turn;
                save.save(save_path);
            }
        }
        ActiveActivity::MinigameEnd(end) => {
            let _ = end.step(dt);
        }
        ActiveActivity::MinigameCrash(crash) => {
            let _ = crash.step(dt);
        }
        ActiveActivity::TakeCake(mg) => mg.step(dt, input),
        ActiveActivity::GiveGifts(mg) => mg.step(dt, input),
        ActiveActivity::FoxyGo(mg) => mg.step(dt, input),
        ActiveActivity::SaveThem(mg) => mg.step(dt, input),
    }
    host.activity.drain_and_apply(assets)
}

fn render_current_screen(
    host: &HostState,
    save: &SaveFile,
    config: &ConfigFile,
    assets: &mut Assets,
    ctx: &RenderContext<'_>,
    scratch: &mut RenderScratch,
) {
    set_camera(&camera(Some(ctx.target.clone())));
    clear_background(if host.screen.white_background() {
        WHITE
    } else {
        BLACK
    });

    match host.screen {
        ScreenId::Warning => render::draw_warning(assets),
        ScreenId::Title => {
            if host.options_open {
                let view = render::OptionsView {
                    noise_alpha: host.title_visual.noise_alpha,
                    band_visible: host.title_visual.band_visible,
                    band_alpha: host.title_visual.band_alpha,
                    static_elapsed: host.title_visual.static_elapsed,
                    blip_elapsed: host.title_visual.blip_elapsed,
                    selected: host.opt_selected,
                    dub_ptbr: config.dub_ptbr,
                    subtitles: config.subtitles,
                    stretch_fullscreen: config.stretch_fullscreen,
                };
                render::draw_options(assets, &view, ctx.ui_font);
            } else {
                let view = render::TitleView {
                    background: host.title_visual.background,
                    background_alpha: host.title_visual.background_alpha,
                    noise_alpha: host.title_visual.noise_alpha,
                    band_visible: host.title_visual.band_visible,
                    band_alpha: host.title_visual.band_alpha,
                    static_elapsed: host.title_visual.static_elapsed,
                    blip_elapsed: host.title_visual.blip_elapsed,
                    selected: host.title_selected,
                    continue_night: host.title_menu.continue_night,
                    show_continue_night: host.title_selected == 1,
                    sixth_unlocked: host.title_menu.sixth_unlocked,
                    custom_unlocked: host.title_menu.custom_unlocked,
                    stars: host.title_menu.stars,
                    is_demo: false,
                };
                render::draw_title(assets, &view, ctx.ui_font);
            }
        }
        ScreenId::WhatDay => {
            render::draw_what_day(
                assets,
                host.current_night,
                (!ctx.smoke).then_some(host.phase),
            );
        }
        ScreenId::Wait => render::draw_wait(assets),
        ScreenId::Ad => render::draw_ad(assets),
        ScreenId::Static => render::draw_static_screen(assets, host.phase),
        ScreenId::GameOver => render::draw_gameover(assets, host.phase),
        ScreenId::NextDay => {
            scratch.confetti.clear();
            scratch
                .confetti
                .extend(host.confetti.iter().map(|p| (p.x, p.y, p.elapsed)));
            let view = render::NextDayView {
                elapsed: host.phase,
                confetti: scratch.confetti.as_slice(),
            };
            render::draw_next_day(assets, &view);
        }
        ScreenId::TheEnd => render::draw_ending(assets, render::EndingKind::Night5Check),
        ScreenId::TheEnd2 => render::draw_ending(assets, render::EndingKind::Night6Overtime),
        ScreenId::TheEnd3 => render::draw_ending(assets, render::EndingKind::Night7PinkSlip),
        ScreenId::DemoEnd => render::draw_ending(assets, render::EndingKind::DemoEnd),
        ScreenId::RareToyFreddy => {
            render::draw_rare_screen(assets, render::RareScreenKind::ToyFreddy);
        }
        ScreenId::RareToyBonnie => {
            render::draw_rare_screen(assets, render::RareScreenKind::ToyBonnie);
        }
        ScreenId::RareFoxy => {
            render::draw_rare_screen(assets, render::RareScreenKind::Foxy);
        }
        ScreenId::Customize => {
            let view = render::CustomNightView {
                ai: host.custom_state.ai,
                mode_name: host.custom_state.current_preset().name(),
                doing_custom: host.custom_state.doing_custom.is_some(),
                challenge_completed: host.custom_state.preset_completed(&save.progress),
                selected_slot: host.custom_selected,
            };
            render::draw_custom(assets, &view, ctx.ui_font);
        }
        ScreenId::Night => {
            let hud = build_hud_view(host, assets);
            set_camera(&camera(Some(ctx.scene_target.clone())));
            clear_background(BLACK);
            if host.game.viewing > 0 {
                let cam_view = build_camera_view(host, ctx.mouse);
                render::draw_camera_scene(assets, &cam_view);
                set_camera(&camera(Some(ctx.target.clone())));
                render::draw_perspective(
                    ctx.perspective_material,
                    &ctx.scene_target.texture,
                    render::PerspectiveParams::NIGHT,
                );
                render::draw_camera_overlay(assets, &cam_view, &hud);
            } else {
                let office_view = build_office_view(host, save);
                render::draw_office_scene(assets, &office_view);
                set_camera(&camera(Some(ctx.target.clone())));
                render::draw_perspective(
                    ctx.perspective_material,
                    &ctx.scene_target.texture,
                    render::PerspectiveParams::NIGHT,
                );
                render::draw_office_overlay(assets, &office_view, &hud);
            }
            if !ctx.smoke
                && config.subtitles
                && !host.game.call_muted
                && assets.channel_playing(21)
                && host.game.status == Status::Playing
            {
                if let Some(cue) = subtitles::cue_at(host.game.night, host.phone_elapsed) {
                    render::draw_subtitles(cue, host.game.viewing > 0, ctx.ui_font);
                }
            }
        }
        ScreenId::Dream => {
            if let ActiveActivity::Dream(dream) = &host.activity {
                let sprites = dream.render_sprites();
                to_render_sprites(&sprites, &mut scratch.sprites);
                let state = render::MinigameRenderState {
                    camera_x: dream.perspective_pan_x() as f32,
                    sprites: scratch.sprites.as_slice(),
                    score_digits: None,
                };
                set_camera(&camera(Some(ctx.scene_target.clone())));
                clear_background(BLACK);
                render::draw_dream_scene(assets, &state);
                set_camera(&camera(Some(ctx.target.clone())));
                render::draw_perspective(
                    ctx.perspective_material,
                    &ctx.scene_target.texture,
                    render::PerspectiveParams::DREAM,
                );
                render::draw_dream_overlay(assets, &state);
            }
        }
        ScreenId::ErrorItsMe
        | ScreenId::ErrorErr
        | ScreenId::MinigameLoad
        | ScreenId::MinigameEnd
        | ScreenId::MinigameCrash
        | ScreenId::Minigame1TakeCake
        | ScreenId::Minigame2GiveGifts
        | ScreenId::Minigame3FoxyGo
        | ScreenId::SaveThem8Bit => {
            let (camera_x, score_digits, raw_sprites) = match &host.activity {
                ActiveActivity::DreamError(s) => (0.0, None, s.render_sprites()),
                ActiveActivity::MinigameLoad(s) => (0.0, None, s.render_sprites()),
                ActiveActivity::MinigameEnd(s) => (0.0, None, s.render_sprites()),
                ActiveActivity::MinigameCrash(s) => (0.0, None, s.render_sprites()),
                ActiveActivity::TakeCake(s) => (0.0, None, s.render_sprites()),
                ActiveActivity::GiveGifts(s) => (0.0, Some(s.score_digits), s.render_sprites()),
                ActiveActivity::FoxyGo(s) => (s.camera_x as f32, None, s.render_sprites()),
                ActiveActivity::SaveThem(s) => (0.0, None, s.render_sprites()),
                _ => (0.0, None, Vec::new()),
            };
            to_render_sprites(&raw_sprites, &mut scratch.sprites);
            let state = render::MinigameRenderState {
                camera_x,
                sprites: scratch.sprites.as_slice(),
                score_digits,
            };
            render::draw_minigame(assets, &state);
        }
    }
}

fn configure_smoke_frame(
    host: &mut HostState,
    save: &mut SaveFile,
    config: &ConfigFile,
    save_path: &Path,
    assets: &Assets,
    shot_index: u32,
) {
    match shot_index {
        0 => {
            if host.screen != ScreenId::Title || host.options_open {
                host.enter_screen(
                    ScreenId::Title,
                    save,
                    config.dub_ptbr,
                    save_path,
                    assets,
                    true,
                );
                host.options_open = false;
            }
        }
        1 => {
            if host.screen != ScreenId::Title || !host.options_open {
                host.enter_screen(
                    ScreenId::Title,
                    save,
                    config.dub_ptbr,
                    save_path,
                    assets,
                    true,
                );
                host.options_open = true;
            }
        }
        2 => {
            if host.screen != ScreenId::Night
                || host.game.viewing != 0
                || host.game.mask_state != SimMaskState::Off
            {
                host.current_night = 1;
                host.enter_screen(
                    ScreenId::Night,
                    save,
                    config.dub_ptbr,
                    save_path,
                    assets,
                    true,
                );
                host.game.viewing = 0;
                host.game.mask_state = SimMaskState::Off;
                host.mask_transition.cancel();
            }
        }
        3 => {
            if host.screen != ScreenId::Night || host.game.viewing != 11 {
                host.current_night = 1;
                host.enter_screen(
                    ScreenId::Night,
                    save,
                    config.dub_ptbr,
                    save_path,
                    assets,
                    true,
                );
                host.game.monitor_state = MonitorState::Open;
                host.game.viewing = 11;
                host.game.your_view_cam = 11;
                host.monitor_transition.cancel();
            }
        }
        4 => {
            if host.screen != ScreenId::Night || host.game.mask_state != SimMaskState::On {
                host.current_night = 1;
                host.enter_screen(
                    ScreenId::Night,
                    save,
                    config.dub_ptbr,
                    save_path,
                    assets,
                    true,
                );
                host.game.viewing = 0;
                host.game.mask_state = SimMaskState::On;
                host.mask_transition.state = fnaf2_rust::presentation::MaskState::On;
            }
        }
        5 => {
            if host.screen != ScreenId::Customize {
                host.enter_screen(
                    ScreenId::Customize,
                    save,
                    config.dub_ptbr,
                    save_path,
                    assets,
                    true,
                );
            }
        }
        _ => {
            if host.screen != ScreenId::SaveThem8Bit {
                host.enter_screen(
                    ScreenId::SaveThem8Bit,
                    save,
                    config.dub_ptbr,
                    save_path,
                    assets,
                    true,
                );
            }
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let smoke = args.iter().any(|a| a == "--smoke-test");
    let muted = args.iter().any(|a| a == "--mute");
    let golden_test = args.iter().any(|a| a == "--golden-exit-test");
    if args.iter().any(|a| a == "--licenses") {
        let folder = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_default();
        let _ = std::fs::write(
            folder.join("THIRD_PARTY_NOTICES.md"),
            include_str!("../THIRD_PARTY_NOTICES.md"),
        );
        return;
    }

    let root = asset_root();
    let mut assets = match Assets::open_with_override(&root) {
        Ok(a) => a,
        Err(err) => loop {
            clear_background(BLACK);
            draw_text("Missing game assets", 30., 70., 36., WHITE);
            draw_text(&err, 30., 120., 18., WHITE);
            draw_text(
                "Run build.ps1 or tools/prepare_game.py, then start again. ESC closes.",
                30.,
                170.,
                22.,
                WHITE,
            );
            if is_key_pressed(KeyCode::Escape) {
                return;
            }
            next_frame().await;
        },
    };

    if muted {
        assets.toggle_audio();
    } else {
        assets.load_audio().await;
        if smoke && assets.loaded_audio_count() != assets.manifest.sounds.len() {
            std::process::exit(2);
        }
    }

    let test_mode = smoke || golden_test;
    let paths = resolve_storage_paths(test_mode);
    let mut save = SaveFile::load(&paths.save);
    let mut config = ConfigFile::load(&paths.config);
    let halloween = is_halloween();
    let mut host = HostState::new(&save, halloween);

    if golden_test {
        host.current_night = 7;
        host.enter_screen(
            ScreenId::Night,
            &mut save,
            config.dub_ptbr,
            &paths.save,
            &assets,
            false,
        );
        host.game.rwqfsfasxc_visible = true;
    }

    let target = render_target(1024, 768);
    target.texture.set_filter(FilterMode::Linear);
    let scene_target = render_target(1024, 768);
    scene_target.texture.set_filter(FilterMode::Linear);
    let perspective_material = render::create_perspective_material();
    let ui_font = load_ui_font();
    let frame_timer = frame_pace::HighResTimer::new();
    let frame_budget = std::time::Duration::from_nanos(16_666_667);
    let mut next_frame_at = std::time::Instant::now() + frame_budget;

    let mut paused = false;
    let mut fullscreen = !test_mode;
    let mut show_help = false;
    let mut toast: Option<(&'static str, f64)> = None;
    let mut frames = 0u32;
    let mut scratch = RenderScratch {
        sprites: Vec::new(),
        confetti: Vec::new(),
    };

    let smoke_names = [
        "title", "options", "office", "monitor", "mask", "custom", "minigame",
    ];
    let smoke_dir = root
        .parent()
        .unwrap_or(Path::new("."))
        .join("analysis/screenshots");
    if smoke {
        let _ = std::fs::create_dir_all(&smoke_dir);
    }

    loop {
        let dt = if smoke {
            STEP
        } else {
            f64::from(get_frame_time()).min(0.1)
        };

        if !paused && !show_help {
            assets.update_audio(dt);
        }
        assets.begin_frame();

        let (mx, my) = mouse_position();
        let mouse = map_mouse_to_game(
            mx,
            my,
            screen_width(),
            screen_height(),
            config.stretch_fullscreen,
        );
        let click = is_mouse_button_pressed(MouseButton::Left);
        let enter = is_key_pressed(KeyCode::Enter);

        let mut next: Option<ScreenId> = None;
        if let Some((destination, elapsed)) = host.pending_fade.as_mut() {
            *elapsed += dt;
            if *elapsed >= fade_out_secs(host.screen) {
                next = Some(*destination);
            }
        }

        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::F1) {
            show_help = !show_help;
        }
        if is_key_pressed(KeyCode::M) {
            assets.toggle_audio();
        }
        if !smoke && is_key_pressed(KeyCode::L) {
            config.subtitles = !config.subtitles;
            config.save(&paths.config);
            toast = Some((
                if config.subtitles {
                    "PT-BR Subtitles: ON"
                } else {
                    "PT-BR Subtitles: OFF"
                },
                2.0,
            ));
        }
        if !smoke && is_key_pressed(KeyCode::P) {
            config.dub_ptbr = !config.dub_ptbr;
            config.save(&paths.config);
            if host.screen == ScreenId::Night && !host.game.call_muted && assets.channel_playing(21)
            {
                let _ = assets.reload_dub_track(21, config.dub_ptbr);
            }
            toast = Some((
                if config.dub_ptbr {
                    "PT-BR Phone Voice: ON"
                } else {
                    "PT-BR Phone Voice: OFF"
                },
                2.0,
            ));
        }
        if let Some((_, remaining)) = toast.as_mut() {
            *remaining -= dt;
            if *remaining <= 0.0 {
                toast = None;
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            if host.screen == ScreenId::Title && host.options_open {
                host.options_open = false;
                assets.play_channel(TitleVisual::AUDIO_SELECT_SAMPLE, 3, 100, false);
            } else if matches!(host.screen, ScreenId::Title | ScreenId::Warning) {
                break;
            } else if host.screen == ScreenId::Night {
                paused = !paused;
            } else if host.screen == ScreenId::Ad {
                next = Some(ScreenId::WhatDay);
            } else if host.screen != ScreenId::MinigameCrash {
                next = Some(ScreenId::Title);
            }
        }
        assets.set_paused(paused || show_help);

        let fade_in_dur = fade_in_secs(host.screen);
        let fade_in_done = smoke || host.fade_in_elapsed >= fade_in_dur;
        if !paused && !show_help {
            if host.screen == ScreenId::Title {
                host.title_visual.tick(dt);
            }
            if !fade_in_done {
                host.fade_in_elapsed += dt;
            } else {
                host.phase += dt;
            }
        }

        if smoke {
            if frames.is_multiple_of(8) {
                configure_smoke_frame(
                    &mut host,
                    &mut save,
                    &config,
                    &paths.save,
                    &assets,
                    frames / 8,
                );
            }
        } else if !paused && !show_help && host.pending_fade.is_none() && fade_in_done {
            match host.screen {
                ScreenId::Warning => {
                    if host.phase >= 2.0 || enter || click {
                        next = Some(if save.progress.cine == 0 {
                            host.current_night = 1;
                            ScreenId::Dream
                        } else if host.rare_roll_matched {
                            ScreenId::RareToyFreddy
                        } else {
                            ScreenId::Title
                        });
                    }
                }
                ScreenId::Title => {
                    let frame_input = FrameInput {
                        mouse,
                        click,
                        enter,
                        dt,
                    };
                    if let Some(target) = step_title_screen(
                        &mut host,
                        &mut save,
                        &mut config,
                        &paths,
                        &assets,
                        frame_input,
                    ) {
                        next = Some(target);
                    }
                }
                ScreenId::Ad => {
                    if host.phase >= 9.0 || enter || click {
                        next = Some(ScreenId::WhatDay);
                    }
                }
                ScreenId::WhatDay => {
                    if host.phase > 130.0 / 60.0 {
                        next = Some(if host.rare_roll_matched {
                            ScreenId::RareFoxy
                        } else {
                            ScreenId::Wait
                        });
                    }
                }
                ScreenId::Wait => {
                    if host.phase >= 0.10 {
                        next = Some(ScreenId::Night);
                    }
                }
                ScreenId::Night => {
                    step_night(&mut host, mouse, click, dt);
                    if !host.game.call_muted && assets.channel_playing(21) {
                        host.phone_elapsed += dt;
                    }
                    let (ev_next, exit_app) = host.apply_sim_events(&assets, config.dub_ptbr);
                    if exit_app || host.game.status == Status::CrashExit {
                        assets.stop_all();
                        return;
                    }
                    if let Some(target) = ev_next {
                        next = Some(target);
                    } else if host.game.status == Status::Won {
                        next = Some(ScreenId::NextDay);
                    } else if host.game.jumpscare_finished {
                        next = Some(ScreenId::Static);
                    }
                }
                ScreenId::Static => {
                    if host.phase >= 5.0 {
                        next = Some(if host.static_minigame_roll {
                            ScreenId::MinigameLoad
                        } else {
                            ScreenId::GameOver
                        });
                    }
                }
                ScreenId::GameOver => {
                    if host.phase >= 10.0 || click {
                        next = Some(if host.rare_roll_matched {
                            ScreenId::RareToyBonnie
                        } else {
                            ScreenId::Title
                        });
                    }
                }
                ScreenId::NextDay => {
                    if let Some(target) = step_next_day(&mut host, &save, &assets, dt) {
                        next = Some(target);
                    }
                }
                ScreenId::TheEnd | ScreenId::TheEnd2 => {
                    if host.phase >= 15.0 {
                        next = Some(ScreenId::Title);
                    }
                }
                ScreenId::TheEnd3 => {
                    if host.phase >= 15.0 || click {
                        next = Some(ScreenId::Title);
                    }
                }
                ScreenId::DemoEnd => {
                    if host.phase >= 10.0 || click {
                        next = Some(ScreenId::Title);
                    }
                }
                ScreenId::RareToyFreddy | ScreenId::RareToyBonnie => {
                    if host.phase >= 10.0 {
                        next = Some(ScreenId::Title);
                    }
                }
                ScreenId::RareFoxy => {
                    if host.phase >= 10.0 {
                        next = Some(ScreenId::WhatDay);
                    }
                }
                ScreenId::Customize => {
                    if let Some(target) =
                        step_customize_screen(&mut host, &assets, mouse, click, enter, dt)
                    {
                        next = Some(target);
                    }
                }
                ScreenId::Dream
                | ScreenId::ErrorItsMe
                | ScreenId::ErrorErr
                | ScreenId::MinigameLoad
                | ScreenId::MinigameEnd
                | ScreenId::MinigameCrash
                | ScreenId::Minigame1TakeCake
                | ScreenId::Minigame2GiveGifts
                | ScreenId::Minigame3FoxyGo
                | ScreenId::SaveThem8Bit => {
                    let (act_next, exit_app) =
                        step_active_activity(&mut host, &mut save, &paths.save, &assets, mouse, dt);
                    if exit_app {
                        assets.stop_all();
                        return;
                    }
                    if let Some(target) = act_next {
                        next = Some(target);
                    }
                }
            }
        }

        if let Some(destination) = next {
            let fade_out_dur = fade_out_secs(host.screen);
            if !smoke && host.pending_fade.is_none() && fade_out_dur > 0.0 {
                host.pending_fade = Some((destination, 0.0));
            } else {
                paused = false;
                host.enter_screen(
                    destination,
                    &mut save,
                    config.dub_ptbr,
                    &paths.save,
                    &assets,
                    smoke,
                );
            }
        }

        let render_ctx = RenderContext {
            target: &target,
            scene_target: &scene_target,
            perspective_material: perspective_material.as_ref(),
            ui_font: ui_font.as_ref(),
            mouse,
            smoke,
        };
        render_current_screen(
            &host,
            &save,
            &config,
            &mut assets,
            &render_ctx,
            &mut scratch,
        );

        if !smoke {
            let alpha_in = if fade_in_dur > 0.0 {
                (1.0 - host.fade_in_elapsed / fade_in_dur).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let fade_out_dur = fade_out_secs(host.screen);
            let alpha_out = host
                .pending_fade
                .map(|(_, elapsed)| {
                    if fade_out_dur > 0.0 {
                        (elapsed / fade_out_dur).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                })
                .unwrap_or(0.0);
            let fade_alpha = alpha_in.max(alpha_out) as f32;
            if fade_alpha > 0.0 {
                draw_rectangle(
                    0.0,
                    0.0,
                    render::SCREEN_W,
                    render::SCREEN_H,
                    Color::new(0.0, 0.0, 0.0, fade_alpha),
                );
            }
        }

        if paused {
            render::draw_pause_overlay(ui_font.as_ref());
            if enter {
                paused = false;
                assets.set_paused(show_help);
                host.enter_screen(
                    ScreenId::Title,
                    &mut save,
                    config.dub_ptbr,
                    &paths.save,
                    &assets,
                    smoke,
                );
            }
        }
        if show_help {
            render::draw_help_overlay(ui_font.as_ref());
        }
        if let Some((msg, _)) = toast {
            render::draw_toast(msg, ui_font.as_ref());
        }

        let (disp_offset, disp_size) =
            display_viewport(screen_width(), screen_height(), config.stretch_fullscreen);
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &target.texture,
            disp_offset.x,
            disp_offset.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(disp_size),
                flip_y: true,
                ..Default::default()
            },
        );

        if smoke && frames % 8 == 7 {
            let index = (frames / 8) as usize;
            let file = smoke_dir.join(format!("{}.png", smoke_names[index]));
            get_screen_data().export_png(file.to_string_lossy().as_ref());
        }
        frames += 1;
        if smoke && frames >= smoke_names.len() as u32 * 8 {
            break;
        }

        next_frame().await;
        if !smoke {
            let now = std::time::Instant::now();
            if now + std::time::Duration::from_millis(1) < next_frame_at {
                frame_timer.sleep(next_frame_at - now);
                next_frame_at += frame_budget;
            } else {
                next_frame_at = now + frame_budget;
            }
        }
    }

    assets.stop_all();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_and_save_defaults_and_atomic_roundtrip() {
        let cfg = ConfigFile::default();
        assert!(cfg.subtitles);
        assert!(!cfg.dub_ptbr);
        assert!(cfg.stretch_fullscreen);

        let parsed_cfg: ConfigFile = serde_json::from_str(r#"{"dub_ptbr":true}"#).unwrap();
        assert!(parsed_cfg.subtitles);
        assert!(parsed_cfg.dub_ptbr);
        assert!(parsed_cfg.stretch_fullscreen);

        let s = SaveFile::default();
        assert_eq!(s.progress.level, 1);
        assert!(!s.progress.beatgame);

        let parsed_save: SaveFile = serde_json::from_str(r#"{"level":3,"beatgame":true}"#).unwrap();
        assert_eq!(parsed_save.progress.level, 3);
        assert!(parsed_save.progress.beatgame);

        let dir = std::env::temp_dir().join("fnaf2_save_test");
        let _ = std::fs::remove_dir_all(&dir);
        let save_path = dir.join("nested").join("save.json");
        let config_path = dir.join("nested").join("config.json");
        let mut s = SaveFile::default();
        s.progress.level = 5;
        s.progress.beatgame = true;
        s.progress.challenges[0] = true;
        s.save(&save_path);

        let c = ConfigFile {
            subtitles: false,
            dub_ptbr: true,
            stretch_fullscreen: false,
        };
        c.save(&config_path);

        assert_eq!(SaveFile::load(&save_path), s);
        assert_eq!(ConfigFile::load(&config_path), c);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_storage_paths_uses_localappdata_fnafs_rust_fnaf2_and_isolates_tests() {
        use std::ffi::OsStr;

        let temp = Path::new(r"C:\Temp");
        let exe = Path::new(r"C:\Games\FNAF2");
        assert_eq!(
            resolve_storage_paths_from(
                false,
                Some(OsStr::new(r"C:\Users\Test\AppData\Local")),
                Some(OsStr::new(r"C:\Users\Test")),
                Some(exe),
                temp,
            ),
            StoragePaths {
                save: PathBuf::from(r"C:\Users\Test\AppData\Local\fnafs-rust\fnaf2\save.json"),
                config: PathBuf::from(r"C:\Users\Test\AppData\Local\fnafs-rust\fnaf2\config.json"),
            }
        );
        assert_eq!(
            resolve_storage_paths_from(
                false,
                Some(OsStr::new("")),
                Some(OsStr::new(r"C:\Users\Test")),
                Some(exe),
                temp,
            ),
            StoragePaths {
                save: PathBuf::from(r"C:\Users\Test\AppData\Local\fnafs-rust\fnaf2\save.json"),
                config: PathBuf::from(r"C:\Users\Test\AppData\Local\fnafs-rust\fnaf2\config.json"),
            }
        );
        assert_eq!(
            resolve_storage_paths_from(false, None, None, Some(exe), temp),
            StoragePaths {
                save: PathBuf::from(r"C:\Games\FNAF2\save.json"),
                config: PathBuf::from(r"C:\Games\FNAF2\config.json"),
            }
        );
        assert_eq!(
            resolve_storage_paths_from(
                true,
                Some(OsStr::new(r"C:\Users\Test\AppData\Local")),
                Some(OsStr::new(r"C:\Users\Test")),
                Some(exe),
                temp,
            ),
            StoragePaths {
                save: PathBuf::from(r"C:\Temp\fnaf2-rust-test-save.json"),
                config: PathBuf::from(r"C:\Temp\fnaf2-rust-test-config.json"),
            }
        );
    }

    #[test]
    fn display_viewport_and_mouse_support_stretched_and_original_4_3() {
        let (stretch_off, stretch_size) = display_viewport(1920.0, 1080.0, true);
        assert_eq!(stretch_off, Vec2::ZERO);
        assert_eq!(stretch_size, vec2(1920.0, 1080.0));

        let center_stretch = map_mouse_to_game(960.0, 540.0, 1920.0, 1080.0, true);
        assert!((center_stretch.x - 512.0).abs() < 1e-4);
        assert!((center_stretch.y - 384.0).abs() < 1e-4);

        let (orig_off, orig_size) = display_viewport(1920.0, 1080.0, false);
        assert!((orig_size.x - 1440.0).abs() < 1e-4);
        assert!((orig_size.y - 1080.0).abs() < 1e-4);
        assert!((orig_off.x - 240.0).abs() < 1e-4);
        assert!(orig_off.y.abs() < 1e-4);

        let orig_left = map_mouse_to_game(240.0, 0.0, 1920.0, 1080.0, false);
        assert!(orig_left.x.abs() < 1e-4);
        assert!(orig_left.y.abs() < 1e-4);

        let orig_center = map_mouse_to_game(960.0, 540.0, 1920.0, 1080.0, false);
        assert!((orig_center.x - 512.0).abs() < 1e-4);
        assert!((orig_center.y - 384.0).abs() < 1e-4);

        let zero_stretch = map_mouse_to_game(10.0, 20.0, 0.0, 0.0, true);
        let zero_orig = map_mouse_to_game(10.0, 20.0, 0.0, 0.0, false);
        assert!(zero_stretch.x.is_finite() && zero_stretch.y.is_finite());
        assert!(zero_orig.x.is_finite() && zero_orig.y.is_finite());
    }
}
