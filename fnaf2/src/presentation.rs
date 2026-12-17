//! Non-simulation screen state, animation timers, Custom Night configuration,
//! and INI-compatible progression matching Clickteam Fusion FNAF 2 (`1024x768`).

use crate::rng::FusionRng;
use serde::{Deserialize, Serialize};

pub const SCREEN_WIDTH: u16 = 1024;
pub const SCREEN_HEIGHT: u16 = 768;

/// Mapping from Fusion `Jump to frame` handle (`0..27`) to 0-based frame index.
///
/// Verified against `FiveNightsatFreddys2.exe` (`GameData::frameHandles`).
pub const FRAME_HANDLES: [usize; 27] = [
    3,  // h=0  -> f=3  "Frame 1"
    1,  // h=1  -> f=1  "title"
    2,  // h=2  -> f=2  "what day"
    4,  // h=3  -> f=4  "static"
    5,  // h=4  -> f=5  "next day"
    6,  // h=5  -> f=6  "gameover"
    7,  // h=6  -> f=7  "wait"
    0,  // h=7  -> f=0  "Frame 17"
    8,  // h=8  -> f=8  "ad"
    9,  // h=9  -> f=9  "the end"
    10, // h=10 -> f=10 "the end 2"
    11, // h=11 -> f=11 "the end 3"
    12, // h=12 -> f=12 "customize"
    13, // h=13 -> f=13 "dream"
    15, // h=14 -> f=15 "error 2"
    14, // h=15 -> f=14 "error"
    16, // h=16 -> f=16 "rare1" (Toy Freddy)
    22, // h=17 -> f=22 "load" (SAVETHEM crash ending)
    18, // h=18 -> f=18 "rare1" (Foxy)
    17, // h=19 -> f=17 "rare1" (Toy Bonnie)
    19, // h=20 -> f=19 "8bit"
    20, // h=21 -> f=20 "end"
    21, // h=22 -> f=21 "load" (minigame dispatcher)
    23, // h=23 -> f=23 "minigame 1"
    24, // h=24 -> f=24 "minigame 2"
    25, // h=25 -> f=25 "minigame 3"
    26, // h=26 -> f=26 "demo end"
];

/// All 27 Clickteam Fusion frames in Five Nights at Freddy's 2, ordered by
/// 0-based frame index (`0..=26`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ScreenId {
    Warning = 0,
    Title = 1,
    WhatDay = 2,
    Night = 3,
    Static = 4,
    NextDay = 5,
    GameOver = 6,
    Wait = 7,
    Ad = 8,
    TheEnd = 9,
    TheEnd2 = 10,
    TheEnd3 = 11,
    Customize = 12,
    Dream = 13,
    ErrorItsMe = 14,
    ErrorErr = 15,
    RareToyFreddy = 16,
    RareToyBonnie = 17,
    RareFoxy = 18,
    SaveThem8Bit = 19,
    MinigameEnd = 20,
    MinigameLoad = 21,
    MinigameCrash = 22,
    Minigame1TakeCake = 23,
    Minigame2GiveGifts = 24,
    Minigame3FoxyGo = 25,
    DemoEnd = 26,
}

impl ScreenId {
    pub const ALL: [Self; 27] = [
        Self::Warning,
        Self::Title,
        Self::WhatDay,
        Self::Night,
        Self::Static,
        Self::NextDay,
        Self::GameOver,
        Self::Wait,
        Self::Ad,
        Self::TheEnd,
        Self::TheEnd2,
        Self::TheEnd3,
        Self::Customize,
        Self::Dream,
        Self::ErrorItsMe,
        Self::ErrorErr,
        Self::RareToyFreddy,
        Self::RareToyBonnie,
        Self::RareFoxy,
        Self::SaveThem8Bit,
        Self::MinigameEnd,
        Self::MinigameLoad,
        Self::MinigameCrash,
        Self::Minigame1TakeCake,
        Self::Minigame2GiveGifts,
        Self::Minigame3FoxyGo,
        Self::DemoEnd,
    ];

    /// Resolves a Fusion `Jump to frame` handle (`0..27`) via `FRAME_HANDLES`.
    pub fn from_frame_handle(handle: usize) -> Option<Self> {
        let index = *FRAME_HANDLES.get(handle)?;
        Self::from_frame_index(index)
    }

    /// Resolves a 0-based Fusion frame index (`0..27`).
    pub fn from_frame_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    pub const fn frame_index(self) -> usize {
        self as usize
    }

    pub const fn frame_handle(self) -> usize {
        match self {
            Self::Night => 0,
            Self::Title => 1,
            Self::WhatDay => 2,
            Self::Static => 3,
            Self::NextDay => 4,
            Self::GameOver => 5,
            Self::Wait => 6,
            Self::Warning => 7,
            Self::Ad => 8,
            Self::TheEnd => 9,
            Self::TheEnd2 => 10,
            Self::TheEnd3 => 11,
            Self::Customize => 12,
            Self::Dream => 13,
            Self::ErrorErr => 14,
            Self::ErrorItsMe => 15,
            Self::RareToyFreddy => 16,
            Self::MinigameCrash => 17,
            Self::RareFoxy => 18,
            Self::RareToyBonnie => 19,
            Self::SaveThem8Bit => 20,
            Self::MinigameEnd => 21,
            Self::MinigameLoad => 22,
            Self::Minigame1TakeCake => 23,
            Self::Minigame2GiveGifts => 24,
            Self::Minigame3FoxyGo => 25,
            Self::DemoEnd => 26,
        }
    }

    pub const fn fusion_name(self) -> &'static str {
        match self {
            Self::Warning => "Frame 17",
            Self::Title => "title",
            Self::WhatDay => "what day",
            Self::Night => "Frame 1",
            Self::Static => "static",
            Self::NextDay => "next day",
            Self::GameOver => "gameover",
            Self::Wait => "wait",
            Self::Ad => "ad",
            Self::TheEnd => "the end",
            Self::TheEnd2 => "the end 2",
            Self::TheEnd3 => "the end 3",
            Self::Customize => "customize",
            Self::Dream => "dream",
            Self::ErrorItsMe => "error",
            Self::ErrorErr => "error 2",
            Self::RareToyFreddy | Self::RareToyBonnie | Self::RareFoxy => "rare1",
            Self::SaveThem8Bit => "8bit",
            Self::MinigameEnd => "end",
            Self::MinigameLoad | Self::MinigameCrash => "load",
            Self::Minigame1TakeCake => "minigame 1",
            Self::Minigame2GiveGifts => "minigame 2",
            Self::Minigame3FoxyGo => "minigame 3",
            Self::DemoEnd => "demo end",
        }
    }

    pub const fn dimensions(self) -> (u16, u16) {
        match self {
            Self::Night => (1600, 768),
            Self::Dream => (2500, 768),
            Self::Minigame3FoxyGo => (2048, 768),
            _ => (SCREEN_WIDTH, SCREEN_HEIGHT),
        }
    }

    /// Fusion `Next frame` (`act #0`): advances 0-based frame index by 1.
    pub const fn next_frame(self) -> Option<Self> {
        let next = (self as usize) + 1;
        if next < Self::ALL.len() {
            Some(Self::ALL[next])
        } else {
            None
        }
    }

    pub const fn fade_in_ms(self) -> Option<u16> {
        match self {
            Self::NextDay => Some(1010),
            Self::Ad | Self::TheEnd | Self::TheEnd2 | Self::TheEnd3 => Some(2000),
            Self::DemoEnd => Some(1010),
            _ => None,
        }
    }

    pub const fn fade_out_ms(self) -> Option<u16> {
        match self {
            Self::Warning | Self::WhatDay => Some(1010),
            Self::NextDay => Some(900),
            Self::Ad | Self::TheEnd | Self::TheEnd2 | Self::TheEnd3 => Some(2000),
            Self::DemoEnd => Some(1010),
            _ => None,
        }
    }

    pub const fn white_background(self) -> bool {
        matches!(self, Self::TheEnd | Self::TheEnd2 | Self::TheEnd3)
    }

    /// Frames that do NOT emit `Speaker act #1` (StopAll) on start of frame,
    /// allowing `SamplesOverFrames` continuity (e.g. `Title -> Customize`).
    pub const fn stops_all_audio_on_enter(self) -> bool {
        !matches!(
            self,
            Self::Warning | Self::Night | Self::Wait | Self::Ad | Self::Customize
        )
    }

    pub const fn rare_image_id(self) -> Option<u32> {
        match self {
            Self::RareToyFreddy => Some(625),
            Self::RareToyBonnie => Some(623),
            Self::RareFoxy => Some(627),
            _ => None,
        }
    }
}

/// Which character appears on the Title background (`Active 2`, `frame_1` Groups 8-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleAnimatronic {
    ToyTrio,
    WitheredBonnie,
    WitheredChica,
    WitheredFreddy,
}

impl TitleAnimatronic {
    pub const fn sequence(self) -> u32 {
        match self {
            Self::ToyTrio => 0,
            Self::WitheredBonnie => 12,
            Self::WitheredChica => 13,
            Self::WitheredFreddy => 14,
        }
    }

    pub const fn image_id(self) -> u32 {
        match self {
            Self::ToyTrio => 321,
            Self::WitheredBonnie => 362,
            Self::WitheredChica => 470,
            Self::WitheredFreddy => 215,
        }
    }
}

/// Title screen visual timers (`frame_1 "title"` Groups 1, 4, 5, 6-11).
pub struct TitleVisual {
    pub background: u32,
    pub animatronic: TitleAnimatronic,
    pub background_alpha: f32,
    pub noise_alpha: f32,
    pub band_alpha: f32,
    pub band_visible: bool,
    pub rare_start: bool,
    pub static_elapsed: f64,
    pub blip_elapsed: f64,
    rng: FusionRng,
    timers: [f64; 3],
}

impl TitleVisual {
    pub const STATIC_FRAMES: [u32; 6] = [332, 334, 328, 329, 330, 331];
    pub const STATIC_FPS: f64 = 59.4;
    pub const BLIP_FRAMES: [u32; 5] = [68, 64, 70, 66, 67];
    pub const BLIP_FPS: f64 = 6.0;
    pub const AUDIO_STATIC_SAMPLE: &'static str = "static2";
    pub const AUDIO_MUSIC_SAMPLE: &'static str = "The_Sand_Temple_Loop_G";
    pub const AUDIO_SELECT_SAMPLE: &'static str = "blip3";

    pub fn new(seed: u16) -> Self {
        let mut rng = FusionRng::new(seed);
        let rare_start = rng.random(1000) == 0;
        Self {
            background: 321,
            animatronic: TitleAnimatronic::ToyTrio,
            background_alpha: 1.0,
            noise_alpha: 1.0,
            band_alpha: 1.0,
            band_visible: false,
            rare_start,
            static_elapsed: 0.0,
            blip_elapsed: 0.0,
            rng,
            timers: [0.0; 3],
        }
    }

    pub fn random(&mut self, upper: u32) -> u32 {
        self.rng.random(upper)
    }

    /// Evaluates a 1/1000 rare screen check (`Random(1000) + 1 == 1`).
    pub fn roll_rare_1_in_1000(&mut self) -> bool {
        self.rng.random(1000) + 1 == 1
    }

    pub fn tick(&mut self, dt: f64) {
        let dt = dt.max(0.0);
        self.static_elapsed += dt;
        self.blip_elapsed += dt;

        for (index, interval) in [0.09, 0.10, 0.30].iter().enumerate() {
            self.timers[index] += dt;
            while self.timers[index] + 1e-9 >= *interval {
                self.timers[index] -= *interval;
                match index {
                    0 => {
                        // Group 1: static transparency = 50 + Random(100)
                        let trans = 50 + self.rng.random(100);
                        self.noise_alpha = 1.0 - trans as f32 / 255.0;
                    }
                    1 => {
                        // Group 4: Active 2 alt[0] = Random(50), blip flash 2 trans = Random(50) + 200
                        let roll = self.rng.random(50);
                        self.animatronic = match roll {
                            0 => TitleAnimatronic::WitheredBonnie,
                            1 => TitleAnimatronic::WitheredChica,
                            2 => TitleAnimatronic::WitheredFreddy,
                            _ => TitleAnimatronic::ToyTrio,
                        };
                        self.background = self.animatronic.image_id();
                        let blip_trans = self.rng.random(50) + 200;
                        self.band_alpha = 1.0 - blip_trans as f32 / 255.0;
                    }
                    _ => {
                        // Group 5: Active 2 trans = Random(250), blip flash 2 alt[0] = Random(3)
                        let bg_trans = self.rng.random(250);
                        self.background_alpha = 1.0 - bg_trans as f32 / 255.0;
                        self.band_visible = self.rng.random(3) == 1;
                    }
                }
            }
        }
    }

    pub fn static_image(&self) -> u32 {
        let idx = ((self.static_elapsed * Self::STATIC_FPS) as usize) % Self::STATIC_FRAMES.len();
        Self::STATIC_FRAMES[idx]
    }

    pub fn blip_image(&self) -> u32 {
        let idx = ((self.blip_elapsed * Self::BLIP_FPS) as usize) % Self::BLIP_FRAMES.len();
        Self::BLIP_FRAMES[idx]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TitleOption {
    NewGame = 0,
    Continue = 1,
    SixthNight = 2,
    CustomNight = 3,
}

impl TitleOption {
    pub const fn from_index(idx: u8) -> Option<Self> {
        match idx {
            0 => Some(Self::NewGame),
            1 => Some(Self::Continue),
            2 => Some(Self::SixthNight),
            3 => Some(Self::CustomNight),
            _ => None,
        }
    }

    pub const fn selector_y(self) -> i32 {
        match self {
            Self::NewGame => 452,
            Self::Continue => 524,
            Self::SixthNight => 603,
            Self::CustomNight => 671,
        }
    }
}

/// Interactive state for `frame_1 "title"` menu selection, cheats, reset hold, and confirm delay.
#[derive(Clone, Debug)]
pub struct TitleMenuState {
    pub option_selected: TitleOption,
    pub sixth_unlocked: bool,
    pub custom_unlocked: bool,
    pub stars: [bool; 3],
    pub continue_night: u8,
    pub confirm_pending: Option<TitleOption>,
    pub confirm_ticks: u32,
    pub delete_hold_secs: f64,
    pub delete_fired: bool,
}

impl TitleMenuState {
    pub const CONFIRM_DELAY_TICKS: u32 = 21;
    pub const DELETE_HOLD_SECS: f64 = 1.0;

    pub fn from_progress(progress: &SaveProgress) -> Self {
        let continue_night = progress.continue_night();
        Self {
            // Groups 43-44: Start of frame selects Continue if night > 1, else New Game.
            option_selected: if continue_night > 1 {
                TitleOption::Continue
            } else {
                TitleOption::NewGame
            },
            sixth_unlocked: progress.sixth_night_unlocked(),
            custom_unlocked: progress.custom_night_unlocked(),
            stars: progress.stars(),
            continue_night,
            confirm_pending: None,
            confirm_ticks: 0,
            delete_hold_secs: 0.0,
            delete_fired: false,
        }
    }

    fn max_option_index(&self) -> u8 {
        if self.sixth_unlocked && self.custom_unlocked {
            3
        } else if self.sixth_unlocked {
            2
        } else {
            1
        }
    }

    pub fn move_up(&mut self) -> bool {
        if self.confirm_pending.is_some() {
            return false;
        }
        let max = self.max_option_index();
        let cur = self.option_selected as u8;
        let next = if cur == 0 { max } else { cur - 1 };
        if let Some(opt) = TitleOption::from_index(next) {
            let changed = opt != self.option_selected;
            self.option_selected = opt;
            return changed;
        }
        false
    }

    pub fn move_down(&mut self) -> bool {
        if self.confirm_pending.is_some() {
            return false;
        }
        let max = self.max_option_index();
        let cur = self.option_selected as u8;
        let next = if cur >= max { 0 } else { cur + 1 };
        if let Some(opt) = TitleOption::from_index(next) {
            let changed = opt != self.option_selected;
            self.option_selected = opt;
            return changed;
        }
        false
    }

    pub fn hover(&mut self, option: TitleOption) -> bool {
        if self.confirm_pending.is_some() {
            return false;
        }
        let allowed = match option {
            TitleOption::NewGame | TitleOption::Continue => true,
            TitleOption::SixthNight => self.sixth_unlocked,
            TitleOption::CustomNight => self.sixth_unlocked && self.custom_unlocked,
        };
        if allowed && self.option_selected != option {
            self.option_selected = option;
            return true;
        }
        false
    }

    /// Cheat `C+D+1` (`frame_1` Group 60): unlocks 6th Night + Star 1 in memory.
    pub fn apply_cheat_cd1(&mut self) {
        self.sixth_unlocked = true;
        self.stars[0] = true;
    }

    /// Cheat `C+D+2` (`frame_1` Group 61): unlocks 6th Night, Custom Night, and Stars 1 & 2 in memory.
    pub fn apply_cheat_cd2(&mut self) {
        self.sixth_unlocked = true;
        self.custom_unlocked = true;
        self.stars[0] = true;
        self.stars[1] = true;
    }

    /// Begins the 20-frame confirm delay (`Active 6.alt[1] > 20`) for `option`.
    /// Returns the selected night number (`1..=7`) if started.
    pub fn start_confirm(
        &mut self,
        option: TitleOption,
        progress: &mut SaveProgress,
    ) -> Option<u8> {
        if self.confirm_pending.is_some() {
            return None;
        }
        let night = match option {
            TitleOption::NewGame => {
                progress.level = 1;
                1
            }
            TitleOption::Continue => progress.continue_night(),
            TitleOption::SixthNight => {
                if !self.sixth_unlocked {
                    return None;
                }
                6
            }
            TitleOption::CustomNight => {
                if !(self.sixth_unlocked && self.custom_unlocked) {
                    return None;
                }
                7
            }
        };
        self.option_selected = option;
        self.confirm_pending = Some(option);
        self.confirm_ticks = 0;
        Some(night)
    }

    /// Advances the confirm delay by one 60 Hz frame; returns target frame once `alt[1] > 20`.
    pub fn tick_confirm(&mut self) -> Option<ScreenId> {
        let pending = self.confirm_pending?;
        self.confirm_ticks += 1;
        if self.confirm_ticks >= Self::CONFIRM_DELAY_TICKS {
            self.confirm_pending = None;
            return Some(match pending {
                TitleOption::NewGame => ScreenId::Ad,
                TitleOption::Continue | TitleOption::SixthNight => ScreenId::WhatDay,
                TitleOption::CustomNight => ScreenId::Customize,
            });
        }
        None
    }

    /// Updates the `Delete` 1.00s hold reset (`frame_1` Group 49). Returns `true` on the tick it fires.
    pub fn tick_delete_hold(&mut self, held: bool, dt: f64, progress: &mut SaveProgress) -> bool {
        if !held {
            self.delete_hold_secs = 0.0;
            self.delete_fired = false;
            return false;
        }
        if self.delete_fired {
            return false;
        }
        self.delete_hold_secs += dt.max(0.0);
        if self.delete_hold_secs + 1e-9 >= Self::DELETE_HOLD_SECS {
            self.delete_fired = true;
            progress.reset_all();
            self.sixth_unlocked = false;
            self.custom_unlocked = false;
            self.stars = [false; 3];
            self.continue_night = 1;
            self.option_selected = TitleOption::NewGame;
            return true;
        }
        false
    }
}

/// FNAF 2 monitor raise (`handle 97`) and lower (`handle 98`) transition.
///
/// Raise (`flip animation`): 11 frames at `54.0 fps` (`speed 90`), commits viewing on finish.
/// Lower (`flip down`): 11 frames at `30.0 fps` (`speed 50`), clears viewing immediately on start.
#[derive(Default, Clone, Copy, Debug)]
pub struct MonitorTransition {
    pub raising: bool,
    pub elapsed: f64,
    active: bool,
}

impl MonitorTransition {
    pub const RAISE_FRAMES: [u32; 11] = [114, 97, 116, 99, 103, 104, 105, 106, 110, 112, 113];
    pub const LOWER_FRAMES: [u32; 11] = [113, 112, 110, 106, 105, 104, 103, 99, 116, 97, 114];
    pub const RAISE_FPS: f64 = 54.0;
    pub const LOWER_FPS: f64 = 30.0;
    pub const RAISE_DURATION: f64 = 11.0 / Self::RAISE_FPS;
    pub const LOWER_DURATION: f64 = 11.0 / Self::LOWER_FPS;
    pub const OPEN_SAMPLE: &'static str = "STEREO_CASSETTE__90097704";
    pub const CLOSE_SAMPLE: &'static str = "STEREO_CASSETTE__90097701";

    pub fn busy(&self) -> bool {
        self.active
    }

    pub const fn duration(&self) -> f64 {
        if self.raising {
            Self::RAISE_DURATION
        } else {
            Self::LOWER_DURATION
        }
    }

    pub fn start(&mut self, raising: bool) {
        self.raising = raising;
        self.elapsed = 0.0;
        self.active = true;
    }

    /// Advances by `dt` seconds. Returns `true` only when a raise animation finishes.
    pub fn tick(&mut self, dt: f64) -> bool {
        if !self.active {
            return false;
        }
        self.elapsed += dt.max(0.0);
        if self.elapsed + 1e-9 >= self.duration() {
            self.active = false;
            return self.raising;
        }
        false
    }

    pub fn cancel(&mut self) {
        self.active = false;
        self.elapsed = self.duration();
    }

    pub fn current_image(&self) -> Option<u32> {
        if !self.active {
            return None;
        }
        let (frames, fps) = if self.raising {
            (&Self::RAISE_FRAMES, Self::RAISE_FPS)
        } else {
            (&Self::LOWER_FRAMES, Self::LOWER_FPS)
        };
        let idx = ((self.elapsed * fps) as usize).min(frames.len() - 1);
        Some(frames[idx])
    }
}

/// Mask state mirroring Fusion `mask.alt[0]` (`0=off, 1=putting on, 2=on, 3=taking off`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MaskState {
    #[default]
    Off = 0,
    PuttingOn = 1,
    On = 2,
    TakingOff = 3,
}

/// FNAF 2 Freddy mask put-on (`handle 106`) and take-off (`handle 105`) transition.
///
/// Both animations run at `45.0 fps` (`speed 75`): 9 frames put-on (`0.20s`), 11 frames take-off (`11/45s`).
#[derive(Default, Clone, Copy, Debug)]
pub struct MaskTransition {
    pub state: MaskState,
    pub elapsed: f64,
}

impl MaskTransition {
    pub const PUT_ON_FRAMES: [u32; 9] = [140, 139, 138, 137, 136, 135, 134, 143, 88];
    pub const TAKE_OFF_FRAMES: [u32; 11] = [88, 143, 134, 135, 136, 137, 138, 139, 140, 133, 133];
    pub const FPS: f64 = 45.0;
    pub const PUT_ON_DURATION: f64 = 9.0 / Self::FPS;
    pub const TAKE_OFF_DURATION: f64 = 11.0 / Self::FPS;
    pub const PUT_ON_SAMPLE: &'static str = "FENCING_43_GEN-HDF10954";
    pub const TAKE_OFF_SAMPLE: &'static str = "FENCING_42_GEN-HDF10953";
    pub const OVERLAY_IMAGE: u32 = 125;

    pub const fn state(&self) -> MaskState {
        self.state
    }

    pub const fn busy(&self) -> bool {
        matches!(self.state, MaskState::PuttingOn | MaskState::TakingOff)
    }

    pub const fn is_on(&self) -> bool {
        matches!(self.state, MaskState::On)
    }

    pub const fn is_off(&self) -> bool {
        matches!(self.state, MaskState::Off)
    }

    pub fn start(&mut self, putting_on: bool) {
        self.state = if putting_on {
            MaskState::PuttingOn
        } else {
            MaskState::TakingOff
        };
        self.elapsed = 0.0;
    }

    /// Advances by `dt` seconds. Returns `Some(new_state)` when a transition completes.
    pub fn tick(&mut self, dt: f64) -> Option<MaskState> {
        let duration = match self.state {
            MaskState::PuttingOn => Self::PUT_ON_DURATION,
            MaskState::TakingOff => Self::TAKE_OFF_DURATION,
            MaskState::Off | MaskState::On => return None,
        };
        self.elapsed += dt.max(0.0);
        if self.elapsed + 1e-9 >= duration {
            self.state = match self.state {
                MaskState::PuttingOn => MaskState::On,
                MaskState::TakingOff => MaskState::Off,
                other => other,
            };
            return Some(self.state);
        }
        None
    }

    pub fn cancel(&mut self) {
        if self.busy() {
            self.state = MaskState::Off;
        }
        self.elapsed = 0.0;
    }

    pub fn current_image(&self) -> Option<u32> {
        match self.state {
            MaskState::PuttingOn => {
                let idx = ((self.elapsed * Self::FPS) as usize).min(Self::PUT_ON_FRAMES.len() - 1);
                Some(Self::PUT_ON_FRAMES[idx])
            }
            MaskState::TakingOff => {
                let idx =
                    ((self.elapsed * Self::FPS) as usize).min(Self::TAKE_OFF_FRAMES.len() - 1);
                Some(Self::TAKE_OFF_FRAMES[idx])
            }
            MaskState::On => Some(Self::OVERLAY_IMAGE),
            MaskState::Off => None,
        }
    }
}

/// The 10 animatronics configurable in `frame_12 "customize"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum CustomAnimatronic {
    Freddy = 0,
    Bonnie = 1,
    Chica = 2,
    Foxy = 3,
    BalloonBoy = 4,
    ToyFreddy = 5,
    ToyBonnie = 6,
    ToyChica = 7,
    Mangle = 8,
    GoldenFreddy = 9,
}

impl CustomAnimatronic {
    pub const ALL: [Self; 10] = [
        Self::Freddy,
        Self::Bonnie,
        Self::Chica,
        Self::Foxy,
        Self::BalloonBoy,
        Self::ToyFreddy,
        Self::ToyBonnie,
        Self::ToyChica,
        Self::Mangle,
        Self::GoldenFreddy,
    ];

    pub const fn icon_image_id(self) -> u32 {
        match self {
            Self::Freddy => 551,
            Self::Bonnie => 339,
            Self::Chica => 338,
            Self::Foxy => 341,
            Self::BalloonBoy => 344,
            Self::ToyFreddy => 352,
            Self::ToyBonnie => 346,
            Self::ToyChica => 576,
            Self::Mangle => 577,
            Self::GoldenFreddy => 578,
        }
    }

    pub const fn icon_pos(self) -> (i32, i32) {
        match self {
            Self::Freddy => (68, 78),
            Self::Bonnie => (252, 78),
            Self::Chica => (436, 78),
            Self::Foxy => (622, 80),
            Self::BalloonBoy => (814, 80),
            Self::ToyFreddy => (64, 342),
            Self::ToyBonnie => (250, 340),
            Self::ToyChica => (432, 342),
            Self::Mangle => (616, 340),
            Self::GoldenFreddy => (806, 340),
        }
    }
}

/// Desk plushies & trophies unlocked by Custom Night challenges `c2..=c10`
/// and displayed in `frame_3 "Frame 1"` Groups 654-663.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeskTrophy {
    ToyBonniePlush,
    BonniePlush,
    BalloonBoyPlush,
    FoxyPlush,
    ChicaPlush,
    FreddyPlush,
    Cupcake,
    Microphone,
    GoldenFreddyPlush,
}

impl DeskTrophy {
    pub const ALL: [Self; 9] = [
        Self::ToyBonniePlush,
        Self::BonniePlush,
        Self::BalloonBoyPlush,
        Self::FoxyPlush,
        Self::ChicaPlush,
        Self::FreddyPlush,
        Self::Cupcake,
        Self::Microphone,
        Self::GoldenFreddyPlush,
    ];

    /// Corresponding `c2..=c10` challenge index (`2..=10`).
    pub const fn challenge_index(self) -> u8 {
        match self {
            Self::ToyBonniePlush => 2,
            Self::BonniePlush => 3,
            Self::BalloonBoyPlush => 4,
            Self::FoxyPlush => 5,
            Self::ChicaPlush => 6,
            Self::FreddyPlush => 7,
            Self::Cupcake => 8,
            Self::Microphone => 9,
            Self::GoldenFreddyPlush => 10,
        }
    }

    pub const fn image_id(self) -> u32 {
        match self {
            Self::ToyBonniePlush => 608,
            Self::BonniePlush => 603,
            Self::BalloonBoyPlush => 610,
            Self::FoxyPlush => 606,
            Self::ChicaPlush => 604,
            Self::FreddyPlush => 601,
            Self::Cupcake => 555,
            Self::Microphone => 612,
            Self::GoldenFreddyPlush => 611,
        }
    }

    pub const fn pos(self) -> (i32, i32) {
        match self {
            Self::ToyBonniePlush => (1096, 562),
            Self::BonniePlush => (812, 558),
            Self::BalloonBoyPlush => (1052, 590),
            Self::FoxyPlush => (876, 592),
            Self::ChicaPlush => (740, 584),
            Self::FreddyPlush => (712, 554),
            Self::Cupcake => (1164, 582),
            Self::Microphone => (988, 656),
            Self::GoldenFreddyPlush => (1282, 600),
        }
    }

    pub const fn hotspot(self) -> (i32, i32) {
        match self {
            Self::ToyBonniePlush => (58, 86),
            Self::BonniePlush => (58, 86),
            Self::BalloonBoyPlush => (61, 73),
            Self::FoxyPlush => (66, 77),
            Self::ChicaPlush => (65, 72),
            Self::FreddyPlush => (56, 74),
            Self::Cupcake => (42, 73),
            Self::Microphone => (118, 43),
            Self::GoldenFreddyPlush => (64, 78),
        }
    }
}

/// All 10 Custom Night presets (`frame_12 "customize"` Groups 46-55).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CustomPreset {
    Twenty202020 = 1,
    NewAndShiny = 2,
    DoubleTrouble = 3,
    NightOfMisfits = 4,
    FoxyFoxy = 5,
    LadiesNight = 6,
    FreddysCircus = 7,
    CupcakeChallenge = 8,
    FazbearFever = 9,
    GoldenFreddy = 10,
}

impl CustomPreset {
    pub const ALL: [Self; 10] = [
        Self::Twenty202020,
        Self::NewAndShiny,
        Self::DoubleTrouble,
        Self::NightOfMisfits,
        Self::FoxyFoxy,
        Self::LadiesNight,
        Self::FreddysCircus,
        Self::CupcakeChallenge,
        Self::FazbearFever,
        Self::GoldenFreddy,
    ];

    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            1 => Some(Self::Twenty202020),
            2 => Some(Self::NewAndShiny),
            3 => Some(Self::DoubleTrouble),
            4 => Some(Self::NightOfMisfits),
            5 => Some(Self::FoxyFoxy),
            6 => Some(Self::LadiesNight),
            7 => Some(Self::FreddysCircus),
            8 => Some(Self::CupcakeChallenge),
            9 => Some(Self::FazbearFever),
            10 => Some(Self::GoldenFreddy),
            _ => None,
        }
    }

    pub const fn index(self) -> u8 {
        self as u8
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Twenty202020 => "20/20/20/20",
            Self::NewAndShiny => "New and Shiny",
            Self::DoubleTrouble => "Double Trouble",
            Self::NightOfMisfits => "Night of Misfits",
            Self::FoxyFoxy => "Foxy Foxy",
            Self::LadiesNight => "Ladies Night",
            Self::FreddysCircus => "Freddy's Circus",
            Self::CupcakeChallenge => "Cupcake Challenge",
            Self::FazbearFever => "Fazbear Fever",
            Self::GoldenFreddy => "Golden Freddy",
        }
    }

    /// AI levels ordered by `CustomAnimatronic` (`0..=20`).
    pub const fn ai_levels(self) -> [u8; 10] {
        match self {
            Self::Twenty202020 => [20, 20, 20, 20, 0, 0, 0, 0, 0, 0],
            Self::NewAndShiny => [0, 0, 0, 0, 10, 10, 10, 10, 10, 0],
            Self::DoubleTrouble => [0, 20, 0, 5, 0, 0, 20, 0, 0, 0],
            Self::NightOfMisfits => [0, 0, 0, 0, 20, 0, 0, 0, 20, 10],
            Self::FoxyFoxy => [0, 0, 0, 20, 0, 0, 0, 0, 20, 0],
            Self::LadiesNight => [0, 0, 20, 0, 0, 0, 0, 20, 20, 0],
            Self::FreddysCircus => [20, 0, 0, 10, 10, 20, 0, 0, 0, 10],
            Self::CupcakeChallenge => [5; 10],
            Self::FazbearFever => [10; 10],
            Self::GoldenFreddy => [20; 10],
        }
    }

    pub const fn trophy(self) -> Option<DeskTrophy> {
        match self {
            Self::Twenty202020 => None, // Unlocks Star 3 on Title instead
            Self::NewAndShiny => Some(DeskTrophy::ToyBonniePlush),
            Self::DoubleTrouble => Some(DeskTrophy::BonniePlush),
            Self::NightOfMisfits => Some(DeskTrophy::BalloonBoyPlush),
            Self::FoxyFoxy => Some(DeskTrophy::FoxyPlush),
            Self::LadiesNight => Some(DeskTrophy::ChicaPlush),
            Self::FreddysCircus => Some(DeskTrophy::FreddyPlush),
            Self::CupcakeChallenge => Some(DeskTrophy::Cupcake),
            Self::FazbearFever => Some(DeskTrophy::Microphone),
            Self::GoldenFreddy => Some(DeskTrophy::GoldenFreddyPlush),
        }
    }
}

/// Custom Night configuration screen state (`frame_12 "customize"`).
#[derive(Clone, Debug, PartialEq)]
pub struct CustomNightState {
    pub ai: [u8; 10],
    pub custom_mode: u8,
    pub doing_custom: Option<u8>,
    hold_timer: f64,
}

impl Default for CustomNightState {
    fn default() -> Self {
        Self::new()
    }
}

impl CustomNightState {
    pub const ARROW_REPEAT_SECS: f64 = 0.10;
    pub const CLICK_SAMPLE: &'static str = "coin";

    /// Starts at `custom_mode = 1` (`"20/20/20/20"`) with `doing_custom = Some(1)`,
    /// matching `frame_12` Groups 43 & 46.
    pub fn new() -> Self {
        let mut state = Self {
            ai: [0; 10],
            custom_mode: 1,
            doing_custom: Some(1),
            hold_timer: 0.0,
        };
        state.apply_preset(1);
        state
    }

    pub fn apply_preset(&mut self, mode: u8) {
        let wrapped = match mode {
            0 => 10,
            11..=u8::MAX => 1,
            m => m,
        };
        self.custom_mode = wrapped;
        self.doing_custom = Some(wrapped);
        if let Some(preset) = CustomPreset::from_index(wrapped) {
            self.ai = preset.ai_levels();
        }
    }

    pub fn next_preset(&mut self) {
        let next = if self.custom_mode >= 10 {
            1
        } else {
            self.custom_mode + 1
        };
        self.apply_preset(next);
    }

    pub fn prev_preset(&mut self) {
        let prev = if self.custom_mode <= 1 {
            10
        } else {
            self.custom_mode - 1
        };
        self.apply_preset(prev);
    }

    /// `SET MAX` button (Group 29): sets all 10 AIs to 20 without clearing `doing_custom`.
    pub fn set_max(&mut self) {
        self.ai = [20; 10];
    }

    /// Adjusts an animatronic's AI by `delta` (`+1` or `-1`, clamped `0..=20`).
    /// Clears `doing_custom` to `None` (Groups 4-23). Returns `true` if changed.
    pub fn adjust_ai(&mut self, who: CustomAnimatronic, delta: i8) -> bool {
        let idx = who as usize;
        let cur = self.ai[idx] as i16;
        let next = (cur + i16::from(delta)).clamp(0, 20) as u8;
        if next == self.ai[idx] {
            return false;
        }
        self.ai[idx] = next;
        self.doing_custom = None;
        true
    }

    pub fn set_ai(&mut self, who: CustomAnimatronic, level: u8) {
        self.ai[who as usize] = level.min(20);
        self.doing_custom = None;
    }

    /// Models held-LButton `0.10s` repeat on `<` / `>` arrows (Groups 4-23).
    pub fn tick_hold_arrow(
        &mut self,
        who: CustomAnimatronic,
        delta: i8,
        held: bool,
        dt: f64,
    ) -> bool {
        if !held {
            self.hold_timer = 0.0;
            return false;
        }
        self.hold_timer += dt.max(0.0);
        let mut changed = false;
        while self.hold_timer + 1e-9 >= Self::ARROW_REPEAT_SECS {
            self.hold_timer -= Self::ARROW_REPEAT_SECS;
            if self.adjust_ai(who, delta) {
                changed = true;
            }
        }
        changed
    }

    pub fn is_all_20(&self) -> bool {
        self.ai.iter().all(|&v| v >= 20)
    }

    /// Easter egg `1987` trigger (Groups 24-28): Freddy=1, Bonnie=9, Chica=8, Foxy=7.
    pub fn is_1987(&self) -> bool {
        self.ai[CustomAnimatronic::Freddy as usize] == 1
            && self.ai[CustomAnimatronic::Bonnie as usize] == 9
            && self.ai[CustomAnimatronic::Chica as usize] == 8
            && self.ai[CustomAnimatronic::Foxy as usize] == 7
    }

    /// Fusion semi-transparency byte (`0` opaque when AI > 0, `225` dimmed when AI == 0).
    pub fn icon_transparency_byte(&self, who: CustomAnimatronic) -> u8 {
        if self.ai[who as usize] > 0 {
            0
        } else {
            225
        }
    }

    pub fn icon_alpha(&self, who: CustomAnimatronic) -> f32 {
        1.0 - f32::from(self.icon_transparency_byte(who)) / 255.0
    }

    pub fn current_preset(&self) -> CustomPreset {
        CustomPreset::from_index(self.custom_mode).unwrap_or(CustomPreset::Twenty202020)
    }

    pub fn preset_completed(&self, progress: &SaveProgress) -> bool {
        let idx = usize::from(self.custom_mode.saturating_sub(1));
        progress.challenges.get(idx).copied().unwrap_or(false)
    }
}

/// Persistent `freddy2` INI-compatible progression state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveProgress {
    pub level: u8,
    pub beatgame: bool,
    pub beat6: bool,
    pub beat7: bool,
    pub challenges: [bool; 10],
    pub cine: u32,
    pub turn: u8,
    pub lives: u8,
}

impl Default for SaveProgress {
    fn default() -> Self {
        Self {
            level: 1,
            beatgame: false,
            beat6: false,
            beat7: false,
            challenges: [false; 10],
            cine: 0,
            turn: 0,
            lives: 0,
        }
    }
}

impl SaveProgress {
    pub const INI_SECTION: &'static str = "freddy2";

    /// Title screen Continue night (`1..=5`, clamping `0 -> 1` and `> 5 -> 5`).
    pub const fn continue_night(&self) -> u8 {
        if self.level < 1 {
            1
        } else if self.level > 5 {
            5
        } else {
            self.level
        }
    }

    /// Title stars: `[beatgame (Star 1), beat6 (Star 2), c1 20/20/20/20 (Star 3)]`.
    pub const fn stars(&self) -> [bool; 3] {
        [self.beatgame, self.beat6, self.challenges[0]]
    }

    pub const fn star_count(&self) -> u8 {
        let s = self.stars();
        (s[0] as u8) + (s[1] as u8) + (s[2] as u8)
    }

    pub const fn sixth_night_unlocked(&self) -> bool {
        self.beatgame
    }

    /// Custom Night requires both `beatgame` (`6th night` alt[0]==1) and `beat6` (`star 2` alt[0]==1).
    pub const fn custom_night_unlocked(&self) -> bool {
        self.beatgame && self.beat6
    }

    pub const fn has_trophy(&self, trophy: DeskTrophy) -> bool {
        let idx = (trophy.challenge_index() - 1) as usize;
        self.challenges[idx]
    }

    pub const fn trophy_flags(&self) -> [bool; 9] {
        [
            self.challenges[1],
            self.challenges[2],
            self.challenges[3],
            self.challenges[4],
            self.challenges[5],
            self.challenges[6],
            self.challenges[7],
            self.challenges[8],
            self.challenges[9],
        ]
    }

    /// Updates save state on reaching `next day` (`frame_5` Groups 1, 14, 15, 19)
    /// and subsequent `the end*` frames (`frame_9..11` Group 3).
    pub fn apply_night_win(
        &mut self,
        completed_night: u8,
        doing_custom: Option<u8>,
        all_are_20: bool,
    ) -> ScreenId {
        let next_night = completed_night.saturating_add(1);
        self.level = next_night;
        self.cine = 1;

        if next_night == 7 {
            self.beat6 = true;
        }
        if next_night == 8 && all_are_20 {
            self.beat7 = true;
        }
        if let Some(c) = doing_custom {
            if (1..=10).contains(&c) {
                self.challenges[(c - 1) as usize] = true;
            }
        }

        match next_night {
            2 => ScreenId::WhatDay,
            3..=5 => ScreenId::Dream,
            6 => {
                self.beatgame = true;
                ScreenId::TheEnd
            }
            7 => {
                self.beatgame = true;
                ScreenId::TheEnd2
            }
            8 => {
                self.beatgame = true;
                ScreenId::TheEnd3
            }
            _ => ScreenId::Title,
        }
    }

    /// `frame_21 "load"` rotation: `if turn >= 5 { turn = 0 } else { turn += 1 }`.
    pub fn advance_minigame_turn(&mut self) -> u8 {
        if self.turn >= 5 {
            self.turn = 0;
        } else {
            self.turn += 1;
        }
        self.turn
    }

    /// `frame_1 "title"` Group 49 (`Delete` held for 1.00s).
    pub fn reset_all(&mut self) {
        self.beatgame = false;
        self.beat6 = false;
        self.beat7 = false;
        self.level = 1;
        self.challenges = [false; 10];
        self.cine = 0;
        self.turn = 0;
    }

    /// Parses Clickteam Fusion `freddy2` INI text (`[freddy2]` section).
    pub fn from_ini_str(input: &str) -> Self {
        let mut out = Self {
            level: 0,
            ..Self::default()
        };
        let mut in_section = true;
        for raw in input.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                let sec = &line[1..line.len() - 1];
                in_section = sec.eq_ignore_ascii_case(Self::INI_SECTION);
                continue;
            }
            if !in_section {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim().parse::<u32>().unwrap_or(0);
            match key {
                "level" => out.level = val.min(u32::from(u8::MAX)) as u8,
                "beatgame" => out.beatgame = val != 0,
                "beat6" => out.beat6 = val != 0,
                "beat7" => out.beat7 = val != 0,
                "cine" => out.cine = val,
                "turn" => out.turn = (val as u8).min(5),
                "lives" => out.lives = val.min(u32::from(u8::MAX)) as u8,
                _ => {
                    if let Some(rest) = key.strip_prefix('c') {
                        if let Ok(idx) = rest.parse::<usize>() {
                            if (1..=10).contains(&idx) {
                                out.challenges[idx - 1] = val != 0;
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Serializes to Clickteam Fusion `freddy2` INI format.
    pub fn to_ini_str(&self) -> String {
        let mut s = String::from("[freddy2]\n");
        s.push_str(&format!("level={}\n", self.level));
        s.push_str(&format!("beatgame={}\n", u8::from(self.beatgame)));
        s.push_str(&format!("beat6={}\n", u8::from(self.beat6)));
        s.push_str(&format!("beat7={}\n", u8::from(self.beat7)));
        for (i, &done) in self.challenges.iter().enumerate() {
            s.push_str(&format!("c{}={}\n", i + 1, u8::from(done)));
        }
        s.push_str(&format!("cine={}\n", self.cine));
        s.push_str(&format!("turn={}\n", self.turn));
        if self.lives > 0 {
            s.push_str(&format!("lives={}\n", self.lives));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_handles_bijection_matches_all_27_frames() {
        let mut seen_indices = [false; 27];
        for (handle, &index) in FRAME_HANDLES.iter().enumerate() {
            assert!(index < 27);
            assert!(!seen_indices[index]);
            seen_indices[index] = true;
            let screen = ScreenId::from_frame_handle(handle).expect("valid handle");
            assert_eq!(screen.frame_index(), index);
            assert_eq!(screen.frame_handle(), handle);
        }
        assert!(seen_indices.iter().all(|&x| x));
        assert_eq!(ScreenId::from_frame_handle(27), None);

        // Critical CTFAK-CPP bug fixes verified in FiveNightsatFreddys2.exe:
        assert_eq!(ScreenId::from_frame_handle(0), Some(ScreenId::Night));
        assert_eq!(ScreenId::from_frame_handle(7), Some(ScreenId::Warning));
        assert_eq!(ScreenId::from_frame_handle(14), Some(ScreenId::ErrorErr));
        assert_eq!(ScreenId::from_frame_handle(15), Some(ScreenId::ErrorItsMe));
        assert_eq!(
            ScreenId::from_frame_handle(17),
            Some(ScreenId::MinigameCrash)
        );
        assert_eq!(
            ScreenId::from_frame_handle(19),
            Some(ScreenId::RareToyBonnie)
        );
        assert_eq!(
            ScreenId::from_frame_handle(20),
            Some(ScreenId::SaveThem8Bit)
        );
        assert_eq!(
            ScreenId::from_frame_handle(22),
            Some(ScreenId::MinigameLoad)
        );
        assert_eq!(ScreenId::Warning.next_frame(), Some(ScreenId::Title));
        assert_eq!(ScreenId::Title.next_frame(), Some(ScreenId::WhatDay));
    }

    #[test]
    fn monitor_raise_uses_54fps_and_lower_uses_30fps() {
        let mut m = MonitorTransition::default();
        m.start(true);
        // 11 frames at 54 fps = 0.2037s -> 12 ticks (0.200s) still busy, 13th commits.
        for _ in 0..12 {
            assert!(!m.tick(1.0 / 60.0));
            assert!(m.busy());
        }
        assert!(m.current_image().is_some());
        assert!(m.tick(1.0 / 60.0));
        assert!(!m.busy());

        // Lowering: 11 frames at 30 fps = 0.3667s -> 22 ticks, never returns true.
        m.start(false);
        for _ in 0..21 {
            assert!(!m.tick(1.0 / 60.0));
            assert!(m.busy());
        }
        assert!(!m.tick(1.0 / 60.0));
        assert!(!m.busy());
    }

    #[test]
    fn mask_transition_put_on_and_take_off_timings() {
        let mut mask = MaskTransition::default();
        assert!(mask.is_off());
        mask.start(true);
        assert_eq!(mask.state(), MaskState::PuttingOn);
        // 9 frames at 45 fps = 0.20s = 12 ticks at 60 Hz.
        for _ in 0..11 {
            assert_eq!(mask.tick(1.0 / 60.0), None);
            assert!(mask.busy());
        }
        assert_eq!(mask.tick(1.0 / 60.0), Some(MaskState::On));
        assert!(mask.is_on());
        assert_eq!(mask.current_image(), Some(125));

        mask.start(false);
        assert_eq!(mask.state(), MaskState::TakingOff);
        // 11 frames at 45 fps = 11/45s -> 14 ticks busy, 15th finishes.
        for _ in 0..14 {
            assert_eq!(mask.tick(1.0 / 60.0), None);
            assert!(mask.busy());
        }
        assert_eq!(mask.tick(1.0 / 60.0), Some(MaskState::Off));
        assert!(mask.is_off());
        assert_eq!(mask.current_image(), None);
    }

    #[test]
    fn title_visual_timers_and_rare_triggers_are_deterministic() {
        let mut a = TitleVisual::new(42);
        let mut b = TitleVisual::new(42);
        for _ in 0..120 {
            a.tick(1.0 / 60.0);
            b.tick(1.0 / 60.0);
            assert_eq!(a.background, b.background);
            assert_eq!(a.background_alpha, b.background_alpha);
            assert_eq!(a.noise_alpha, b.noise_alpha);
            assert_eq!(a.band_alpha, b.band_alpha);
            assert_eq!(a.band_visible, b.band_visible);
            assert_eq!(a.static_image(), b.static_image());
            assert_eq!(a.blip_image(), b.blip_image());
        }
    }

    #[test]
    fn title_menu_navigation_cheats_and_delete_reset() {
        let mut prog = SaveProgress {
            level: 3,
            beatgame: false,
            beat6: false,
            ..SaveProgress::default()
        };
        let mut menu = TitleMenuState::from_progress(&prog);
        assert_eq!(menu.option_selected, TitleOption::Continue);
        assert!(menu.move_down());
        assert_eq!(menu.option_selected, TitleOption::NewGame);

        menu.apply_cheat_cd2();
        assert!(menu.sixth_unlocked);
        assert!(menu.custom_unlocked);
        assert_eq!(menu.stars, [true, true, false]);

        assert!(menu.hover(TitleOption::CustomNight));
        assert_eq!(
            menu.start_confirm(TitleOption::CustomNight, &mut prog),
            Some(7)
        );
        for _ in 0..20 {
            assert_eq!(menu.tick_confirm(), None);
        }
        assert_eq!(menu.tick_confirm(), Some(ScreenId::Customize));

        assert!(!menu.tick_delete_hold(true, 0.5, &mut prog));
        assert!(menu.tick_delete_hold(true, 0.5, &mut prog));
        assert!(!menu.tick_delete_hold(true, 1.0, &mut prog));
        assert_eq!(prog.level, 1);
        assert!(!prog.beatgame);
        assert_eq!(prog.cine, 0);
    }

    #[test]
    fn custom_night_presets_set_max_and_1987() {
        let mut cn = CustomNightState::new();
        assert_eq!(cn.custom_mode, 1);
        assert_eq!(cn.doing_custom, Some(1));
        assert_eq!(cn.ai, [20, 20, 20, 20, 0, 0, 0, 0, 0, 0]);

        cn.apply_preset(10);
        assert!(cn.is_all_20());
        assert_eq!(cn.current_preset().name(), "Golden Freddy");
        assert_eq!(cn.doing_custom, Some(10));

        // Adjusting one AI clears doing_custom, while SET MAX preserves it.
        assert!(cn.adjust_ai(CustomAnimatronic::Freddy, -1));
        assert_eq!(cn.doing_custom, None);
        assert!(!cn.is_all_20());

        cn.apply_preset(2);
        assert_eq!(cn.doing_custom, Some(2));
        cn.set_max();
        assert!(cn.is_all_20());
        assert_eq!(cn.doing_custom, Some(2));

        cn.set_ai(CustomAnimatronic::Freddy, 1);
        cn.set_ai(CustomAnimatronic::Bonnie, 9);
        cn.set_ai(CustomAnimatronic::Chica, 8);
        cn.set_ai(CustomAnimatronic::Foxy, 7);
        assert!(cn.is_1987());
    }

    #[test]
    fn save_progress_ini_roundtrip_stars_and_trophies() {
        let mut prog = SaveProgress::default();
        assert_eq!(prog.apply_night_win(5, None, false), ScreenId::TheEnd);
        assert!(prog.beatgame);
        assert_eq!(prog.continue_night(), 5);
        assert!(prog.sixth_night_unlocked());
        assert!(!prog.custom_night_unlocked());

        assert_eq!(prog.apply_night_win(6, None, false), ScreenId::TheEnd2);
        assert!(prog.beat6);
        assert!(prog.custom_night_unlocked());
        assert_eq!(prog.star_count(), 2);

        assert_eq!(prog.apply_night_win(7, Some(1), false), ScreenId::TheEnd3);
        assert!(!prog.beat7);
        assert_eq!(prog.star_count(), 3);

        assert_eq!(prog.apply_night_win(7, Some(10), true), ScreenId::TheEnd3);
        assert!(prog.beat7);
        assert!(prog.has_trophy(DeskTrophy::GoldenFreddyPlush));
        assert!(!prog.has_trophy(DeskTrophy::Cupcake));

        let ini = prog.to_ini_str();
        let parsed = SaveProgress::from_ini_str(&ini);
        assert_eq!(parsed, prog);

        // Missing keys default level=0 -> continue_night clamps 0..=5 -> 1..=5
        let empty = SaveProgress::from_ini_str("[freddy2]\ncine=1\n");
        assert_eq!(empty.level, 0);
        assert_eq!(empty.continue_night(), 1);
        assert_eq!(empty.cine, 1);
        let high = SaveProgress::from_ini_str("[freddy2]\nlevel=8\n");
        assert_eq!(high.continue_night(), 5);
    }
}
