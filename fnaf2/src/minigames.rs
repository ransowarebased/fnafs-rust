//! Deterministic 60 Hz (`STEP = 1.0 / 60.0`) simulation and render descriptors
//! for FNAF 2 Dream Cutscenes (`f13..f15`) and Death Minigames (`f19..f25`).

use crate::{presentation::ScreenId, rng::FusionRng};

pub const STEP: f64 = 1.0 / 60.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Sample {
        sample: &'static str,
        channel: u8,
        looped: bool,
    },
    StopAll,
    ChannelVolume {
        channel: u8,
        volume: u8,
    },
    FinishToFrame(ScreenId),
    ExitApplication,
}

/// Clickteam Fusion 32-direction cardinal indices (`0/8/16/24`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Direction {
    Right = 0,
    Up = 8,
    Left = 16,
    Down = 24,
}

impl Direction {
    /// Fusion `act #23` (Set direction) bitmask: `1`, `256`, `65536`, `16777216`.
    pub const fn bitmask(self) -> u32 {
        1u32 << (self as u8)
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputState {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub escape: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn from_pos_hot(x: i32, y: i32, w: i32, h: i32, hot_x: i32, hot_y: i32) -> Self {
        Self {
            x: x - hot_x,
            y: y - hot_y,
            w,
            h,
        }
    }

    pub const fn overlaps(self, other: Self) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}

/// Render descriptor emitted by cutscene / minigame simulations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteDraw {
    pub image: u32,
    pub x: i32,
    pub y: i32,
    pub hot_x: i32,
    pub hot_y: i32,
    pub alpha: f32,
    pub layer: u8,
    pub screen_locked: bool,
}

impl SpriteDraw {
    const fn new(image: u32, x: i32, y: i32, hot_x: i32, hot_y: i32, layer: u8) -> Self {
        Self {
            image,
            x,
            y,
            hot_x,
            hot_y,
            alpha: 1.0,
            layer,
            screen_locked: false,
        }
    }

    const fn with_alpha(mut self, alpha: f32) -> Self {
        self.alpha = alpha;
        self
    }

    const fn locked(mut self) -> Self {
        self.screen_locked = true;
        self
    }
}

const BLIP_LOC_Y: [i32; 14] = [
    46, 98, 150, 202, 254, 306, 358, 410, 462, 514, 566, 618, 670, 722,
];

const BLIP_LINE_Y: [i32; 9] = [42, 124, 206, 288, 370, 452, 534, 616, 698];

const BLIP_SPOT_Y: [i32; 19] = [
    39, 81, 123, 165, 207, 249, 291, 333, 375, 417, 459, 501, 543, 585, 627, 669, 711, 753, 795,
];

const SCORE_DIGITS: [u32; 10] = [725, 764, 766, 767, 768, 769, 770, 771, 772, 773];

const PUPPET_JUMPSCARE_FRAMES: [u32; 15] = [
    515, 195, 517, 313, 315, 316, 317, 318, 324, 340, 342, 343, 345, 347, 514,
];
const GOLDEN_JUMPSCARE_FRAMES: [u32; 13] = [
    320, 246, 516, 247, 248, 249, 250, 306, 310, 311, 312, 314, 319,
];
const FOXY_JUMPSCARE_FRAMES: [u32; 14] = [
    401, 385, 386, 388, 389, 390, 391, 392, 393, 394, 395, 396, 397, 398,
];

const BLIP_FLASH_FRAMES: [u32; 5] = [68, 64, 70, 66, 67];

fn trans_to_alpha(trans: u32) -> f32 {
    1.0 - (trans.min(255) as f32) / 255.0
}

// ============================================================================
// Dream Cutscenes (Frame 13 "dream", Frame 14 "error", Frame 15 "error 2")
// ============================================================================

/// Deterministic 60 Hz state machine for `frame_13 "dream"` (`2500x768`).
#[derive(Clone, Debug)]
pub struct DreamCutscene {
    pub night: u8,
    pub cine: u32,
    pub follow_x: i32,
    pub puppet_x: i32,
    pub yellow_visible: bool,
    pub blackout_trans: u8,
    pub static_alpha: f32,
    pub elapsed: f64,
    pub finished: Option<ScreenId>,
    pub blip_active: bool,
    pub blip_elapsed: f64,
    rng: FusionRng,
    accum: f64,
    static_timer: f64,
    blackout_timer: f64,
    robot_played: bool,
    static_end_played: bool,
    pan_vol: u8,
    events: Vec<Event>,
}

impl DreamCutscene {
    pub const WORLD_WIDTH: i32 = 2500;
    pub const PERSPECTIVE_ZOOM: u32 = 200;
    pub const FOLLOW_INIT_X: i32 = 1100;
    pub const FOLLOW_MIN_X: i32 = 528;
    pub const FOLLOW_MAX_X: i32 = 1972;

    pub fn new(night: u8, cine: u32, seed: u16) -> Self {
        let events = vec![
            Event::StopAll,
            Event::ChannelVolume {
                channel: 1,
                volume: 100,
            },
            Event::ChannelVolume {
                channel: 2,
                volume: 100,
            },
            Event::ChannelVolume {
                channel: 3,
                volume: 0,
            },
            Event::ChannelVolume {
                channel: 4,
                volume: 100,
            },
            Event::Sample {
                sample: "Scary_Space_B",
                channel: 1,
                looped: true,
            },
            Event::Sample {
                sample: "ambience2",
                channel: 2,
                looped: true,
            },
            Event::Sample {
                sample: "machineturn2",
                channel: 3,
                looped: true,
            },
        ];
        Self {
            night,
            cine,
            follow_x: Self::FOLLOW_INIT_X,
            puppet_x: 2170,
            yellow_visible: false,
            blackout_trans: 0,
            static_alpha: trans_to_alpha(250),
            elapsed: 0.0,
            finished: None,
            blip_active: false,
            blip_elapsed: 0.0,
            rng: FusionRng::new(seed),
            accum: 0.0,
            static_timer: 0.0,
            blackout_timer: 0.0,
            robot_played: false,
            static_end_played: false,
            pan_vol: 0,
            events,
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Viewport left X (`0..=1476`) centered on `follow_screen`.
    pub fn perspective_pan_x(&self) -> i32 {
        (self.follow_x - 512).clamp(0, Self::WORLD_WIDTH - 1024)
    }

    pub fn blackout_alpha(&self) -> f32 {
        trans_to_alpha(u32::from(self.blackout_trans))
    }

    /// Chica (`Active`) animation sequence: `0` (away), `12` (staring N3), `13` (eyeless N4).
    pub const fn chica_sequence(&self) -> u32 {
        match self.night {
            3 => 12,
            4 => 13,
            _ => 0,
        }
    }

    /// Bonnie (`Active 2`) animation sequence: `0` (away), `12` (staring N3), `13` (eyeless N4).
    pub const fn bonnie_sequence(&self) -> u32 {
        match self.night {
            3 => 12,
            4 => 13,
            _ => 0,
        }
    }

    pub fn chica_image(&self) -> u32 {
        match self.chica_sequence() {
            12 => 615,
            13 => 592,
            _ => 609,
        }
    }

    pub fn bonnie_image(&self) -> u32 {
        match self.bonnie_sequence() {
            12 => 613,
            13 => 617,
            _ => 614,
        }
    }

    pub fn step(&mut self, dt: f64, cursor_x: Option<f32>, escape: bool) {
        if escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.accum += dt.max(0.0);
        while self.accum + 1e-9 >= STEP {
            self.accum -= STEP;
            self.step_tick(cursor_x);
            if self.finished.is_some() {
                break;
            }
        }
    }

    pub fn step_tick(&mut self, cursor_x: Option<f32>) {
        if self.finished.is_some() {
            return;
        }
        self.elapsed += STEP;

        // Groups 3-7: screen-locked pan left [0, 278) and pan right [760, 1024].
        let mut panning = false;
        if let Some(cx) = cursor_x {
            if (0.0..278.0).contains(&cx) && self.follow_x > Self::FOLLOW_MIN_X {
                self.follow_x = (self.follow_x - 4).max(Self::FOLLOW_MIN_X);
                panning = true;
            } else if (760.0..=1026.0).contains(&cx) && self.follow_x < Self::FOLLOW_MAX_X {
                self.follow_x = (self.follow_x + 4).min(Self::FOLLOW_MAX_X);
                panning = true;
            }
        }
        let target_vol = if panning { 50 } else { 0 };
        if target_vol != self.pan_vol {
            self.pan_vol = target_vol;
            self.events.push(Event::ChannelVolume {
                channel: 3,
                volume: target_vol,
            });
        }

        // Group 8-13: Active 3 static flicker every 0.10s
        self.static_timer += STEP;
        while self.static_timer + 1e-9 >= 0.10 {
            self.static_timer -= 0.10;
            let roll = self.rng.random(10) + 1;
            let trans = match roll {
                1..=6 => 250,
                7..=9 => 225 + self.rng.random(50),
                _ => 100 + self.rng.random(100),
            };
            self.static_alpha = trans_to_alpha(trans);
        }

        // Group 17-18: blackout fade-in (+1 trans every 0.11s)
        self.blackout_timer += STEP;
        while self.blackout_timer + 1e-9 >= 0.11 {
            self.blackout_timer -= 0.11;
            self.blackout_trans = self.blackout_trans.saturating_add(1);
        }

        // Group 25: Night 4 Golden Freddy appears when looking left (overlapping pan left 2)
        if self.night == 4 && self.follow_x <= Self::FOLLOW_MIN_X {
            self.yellow_visible = true;
        }

        // Groups 26-28: Night 5 Puppet tracks follow_screen.x by +/-3 px/tick
        if self.night == 5 {
            if self.puppet_x < self.follow_x {
                self.puppet_x += 3;
            } else if self.puppet_x > self.follow_x {
                self.puppet_x -= 3;
            }
        }

        // Groups 19-22: 30s Robot, 32s staticend2 + blip flash 3, 33s jump
        if !self.robot_played && self.elapsed + 1e-9 >= 30.0 {
            self.robot_played = true;
            self.events.push(Event::Sample {
                sample: "Robot",
                channel: 4,
                looped: false,
            });
        }
        if !self.static_end_played && self.elapsed + 1e-9 >= 32.0 {
            self.static_end_played = true;
            self.blip_active = true;
            self.events.push(Event::Sample {
                sample: "staticend2",
                channel: 4,
                looped: false,
            });
        }
        if self.blip_active {
            self.blip_elapsed += STEP;
        }
        if self.elapsed + 1e-9 >= 33.0 {
            let target = if self.cine == 0 {
                // Jump value 14 -> frameHandles[14] = f15 "error 2" ("err")
                ScreenId::ErrorErr
            } else {
                // Jump value 15 -> frameHandles[15] = f14 "error" ("it's me")
                ScreenId::ErrorItsMe
            };
            self.finished = Some(target);
            self.events.push(Event::FinishToFrame(target));
        }
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        let mut out = Vec::with_capacity(8);
        out.push(SpriteDraw::new(616, -2, -2, 0, 0, 0));
        out.push(SpriteDraw::new(self.chica_image(), 243, 402, 359, 403, 0));
        out.push(SpriteDraw::new(self.bonnie_image(), 2348, 396, 680, 397, 0));
        if self.yellow_visible {
            out.push(SpriteDraw::new(624, 1514, 438, 358, 433, 0));
        }
        if self.night == 5 {
            out.push(SpriteDraw::new(626, self.puppet_x, 412, 255, 359, 0));
        }
        // Layer 1: Freddy mask overlay & static
        out.push(SpriteDraw::new(619, -74, -50, 0, 0, 1).locked());
        let static_idx = ((self.elapsed * 30.0) as usize) % 3;
        let static_img = [361, 357, 363][static_idx];
        out.push(
            SpriteDraw::new(static_img, 0, 0, 0, 0, 1)
                .with_alpha(self.static_alpha)
                .locked(),
        );
        // Layer 2: blackout & blip flash 3
        out.push(
            SpriteDraw::new(225, 0, 0, 0, 0, 2)
                .with_alpha(self.blackout_alpha())
                .locked(),
        );
        if self.blip_active {
            let b_idx = ((self.blip_elapsed * 45.0) as usize) % BLIP_FLASH_FRAMES.len();
            out.push(SpriteDraw::new(BLIP_FLASH_FRAMES[b_idx], 0, 0, 0, 0, 2).locked());
        }
        out
    }
}

/// State machine for `frame_14 "error"` (`"it's me"`) and `frame_15 "error 2"` (`"err"`).
#[derive(Clone, Debug)]
pub struct DreamErrorScreen {
    pub is_initial_boot: bool,
    pub elapsed: f64,
    pub sprite_visible: bool,
    pub cine_incremented: bool,
    pub finished: Option<ScreenId>,
    events: Vec<Event>,
}

impl DreamErrorScreen {
    pub fn new(is_initial_boot: bool) -> Self {
        Self {
            is_initial_boot,
            elapsed: 0.0,
            sprite_visible: true,
            cine_incremented: false,
            finished: None,
            events: vec![Event::StopAll],
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Advances `dt` seconds. Returns `true` on the tick `cine` should be incremented (`1.00s`).
    pub fn step(&mut self, dt: f64) -> bool {
        if self.finished.is_some() {
            return false;
        }
        self.elapsed += dt.max(0.0);
        let mut inc_cine = false;
        if !self.cine_incremented && self.elapsed + 1e-9 >= 1.0 {
            self.cine_incremented = true;
            self.sprite_visible = false;
            inc_cine = true;
        }
        if self.elapsed + 1e-9 >= 3.0 {
            let target = if self.is_initial_boot {
                ScreenId::Title
            } else {
                ScreenId::WhatDay
            };
            self.finished = Some(target);
            self.events.push(Event::FinishToFrame(target));
        }
        inc_cine
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        if !self.sprite_visible {
            return Vec::new();
        }
        if self.is_initial_boot {
            vec![SpriteDraw::new(630, 30, 12, -3, -7, 0)]
        } else {
            vec![SpriteDraw::new(628, 20, 16, -4, -1, 0)]
        }
    }
}

// ============================================================================
// Death Minigame Dispatcher & Transitions (`f21 "load"`, `f20 "end"`, `f22 "load"`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MinigameKind {
    SaveThem,
    TakeCake,
    GiveGiftsGiveLife,
    FoxyGoGoGo,
}

impl MinigameKind {
    pub const fn screen_id(self) -> ScreenId {
        match self {
            Self::SaveThem => ScreenId::SaveThem8Bit,
            Self::TakeCake => ScreenId::Minigame1TakeCake,
            Self::GiveGiftsGiveLife => ScreenId::Minigame2GiveGifts,
            Self::FoxyGoGoGo => ScreenId::Minigame3FoxyGo,
        }
    }

    /// Maps `f21 "load"` `what game` (`turn` after increment `0..=5`) to target screen.
    /// Note: `turn <= 1` (`0` or `1`) and `turn == 4` go to `h=20` (`SaveThem8Bit`).
    pub const fn target_screen_for_turn(turn: u8) -> ScreenId {
        match turn {
            0 | 1 | 4 => ScreenId::SaveThem8Bit,
            2 => ScreenId::Minigame1TakeCake,
            3 => ScreenId::Minigame2GiveGifts,
            5 => ScreenId::Minigame3FoxyGo,
            _ => ScreenId::MinigameEnd,
        }
    }

    pub const fn from_turn(turn: u8) -> Self {
        match turn {
            2 => Self::TakeCake,
            3 => Self::GiveGiftsGiveLife,
            5 => Self::FoxyGoGoGo,
            _ => Self::SaveThem,
        }
    }
}

/// `frame_21 "load"` dispatcher (`turn` rotation + 2.00s static loading screen).
#[derive(Clone, Debug)]
pub struct MinigameLoad {
    pub turn: u8,
    pub elapsed: f64,
    pub updated_turn: bool,
    pub finished: Option<ScreenId>,
    pub bar_y: i32,
    pub bar2_y: i32,
    rng: FusionRng,
    bar_timer: f64,
    events: Vec<Event>,
}

impl MinigameLoad {
    pub fn new(turn: u8, seed: u16) -> Self {
        Self {
            turn,
            elapsed: 0.0,
            updated_turn: false,
            finished: None,
            bar_y: 88,
            bar2_y: 212,
            rng: FusionRng::new(seed),
            bar_timer: 0.0,
            events: vec![
                Event::StopAll,
                Event::Sample {
                    sample: "staticend2",
                    channel: 1,
                    looped: false,
                },
            ],
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn step(&mut self, dt: f64) -> Option<ScreenId> {
        if let Some(done) = self.finished {
            return Some(done);
        }
        let dt = dt.max(0.0);
        self.elapsed += dt;
        self.bar_timer += dt;
        while self.bar_timer + 1e-9 >= 0.10 {
            self.bar_timer -= 0.10;
            let i1 = (self.rng.random(BLIP_LOC_Y.len() as u32)) as usize;
            let i2 = (self.rng.random(BLIP_LOC_Y.len() as u32)) as usize;
            self.bar_y = BLIP_LOC_Y[i1];
            self.bar2_y = BLIP_LOC_Y[i2];
        }
        if !self.updated_turn && self.elapsed + 1e-9 >= 1.0 {
            self.updated_turn = true;
            if self.turn >= 5 {
                self.turn = 0;
            } else {
                self.turn += 1;
            }
        }
        if self.elapsed + 1e-9 >= 2.0 {
            let target = MinigameKind::target_screen_for_turn(self.turn);
            self.finished = Some(target);
            self.events.push(Event::FinishToFrame(target));
            return Some(target);
        }
        None
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        vec![
            SpriteDraw::new(678, -17, self.bar_y, 0, 36, 0),
            SpriteDraw::new(680, -17, self.bar2_y, 0, 88, 0),
            SpriteDraw::new(636, 0, 0, 0, 0, 1),
        ]
    }
}

/// `frame_20 "end"` (`2.00s` static -> `title`).
#[derive(Clone, Debug)]
pub struct MinigameEnd {
    pub elapsed: f64,
    pub finished: Option<ScreenId>,
    pub bar_y: i32,
    pub bar2_y: i32,
    rng: FusionRng,
    bar_timer: f64,
    events: Vec<Event>,
}

impl MinigameEnd {
    pub fn new(seed: u16) -> Self {
        Self {
            elapsed: 0.0,
            finished: None,
            bar_y: 88,
            bar2_y: 212,
            rng: FusionRng::new(seed),
            bar_timer: 0.0,
            events: vec![
                Event::StopAll,
                Event::Sample {
                    sample: "staticend2",
                    channel: 1,
                    looped: false,
                },
            ],
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn step(&mut self, dt: f64) -> Option<ScreenId> {
        if let Some(done) = self.finished {
            return Some(done);
        }
        let dt = dt.max(0.0);
        self.elapsed += dt;
        self.bar_timer += dt;
        while self.bar_timer + 1e-9 >= 0.10 {
            self.bar_timer -= 0.10;
            let i1 = (self.rng.random(BLIP_LOC_Y.len() as u32)) as usize;
            let i2 = (self.rng.random(BLIP_LOC_Y.len() as u32)) as usize;
            self.bar_y = BLIP_LOC_Y[i1];
            self.bar2_y = BLIP_LOC_Y[i2];
        }
        if self.elapsed + 1e-9 >= 2.0 {
            self.finished = Some(ScreenId::Title);
            self.events.push(Event::FinishToFrame(ScreenId::Title));
            return Some(ScreenId::Title);
        }
        None
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        vec![
            SpriteDraw::new(678, -17, self.bar_y, 0, 36, 0),
            SpriteDraw::new(680, -17, self.bar2_y, 0, 88, 0),
            SpriteDraw::new(636, 0, 0, 0, 0, 1),
        ]
    }
}

/// `frame_22 "load"` (`"you can't"` SAVETHEM Purple Guy crash ending -> `ExitApplication` at 1.00s).
#[derive(Clone, Debug)]
pub struct MinigameCrash {
    pub elapsed: f64,
    pub you_cant_visible: bool,
    pub exited: bool,
    pub bar_y: i32,
    pub bar2_y: i32,
    rng: FusionRng,
    bar_timer: f64,
    events: Vec<Event>,
}

impl MinigameCrash {
    pub fn new(seed: u16) -> Self {
        Self {
            elapsed: 0.0,
            you_cant_visible: true,
            exited: false,
            bar_y: 88,
            bar2_y: 212,
            rng: FusionRng::new(seed),
            bar_timer: 0.0,
            events: vec![
                Event::StopAll,
                Event::Sample {
                    sample: "staticend2",
                    channel: 1,
                    looped: false,
                },
            ],
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn step(&mut self, dt: f64) -> bool {
        if self.exited {
            return true;
        }
        let dt = dt.max(0.0);
        self.elapsed += dt;
        self.bar_timer += dt;
        while self.bar_timer + 1e-9 >= 0.10 {
            self.bar_timer -= 0.10;
            let i1 = (self.rng.random(BLIP_LOC_Y.len() as u32)) as usize;
            let i2 = (self.rng.random(BLIP_LOC_Y.len() as u32)) as usize;
            self.bar_y = BLIP_LOC_Y[i1];
            self.bar2_y = BLIP_LOC_Y[i2];
        }
        if self.elapsed + 1e-9 >= 0.5 {
            self.you_cant_visible = false;
        }
        if self.elapsed + 1e-9 >= 1.0 {
            self.exited = true;
            self.events.push(Event::ExitApplication);
            return true;
        }
        false
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        let mut out = vec![
            SpriteDraw::new(661, -17, self.bar_y, 0, 36, 0),
            SpriteDraw::new(672, -17, self.bar2_y, 0, 88, 0),
            SpriteDraw::new(636, 0, 0, 0, 0, 1),
        ];
        if self.you_cant_visible {
            out.push(SpriteDraw::new(679, 18, 720, -2, -2, 1));
        }
        out
    }
}

// ============================================================================
// Minigame 1: Take Cake to the Children (`frame_23 "minigame 1"`)
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct TakeCakeKid {
    pub x: i32,
    pub y: i32,
    pub alt0: i32,
}

#[derive(Clone, Debug)]
pub struct TakeCake {
    pub bear_x: i32,
    pub bear_y: i32,
    pub bear_dir: Direction,
    pub bear_alt0: bool,
    pub bear_alt2: bool,
    pub timer: i32,
    pub add_to_timer: i32,
    pub kids: [TakeCakeKid; 6],
    pub car_x: i32,
    pub car_steps: u8,
    pub car_leaving: bool,
    pub man_visible: bool,
    pub man_destroyed: bool,
    pub man_ticks: u8,
    pub outside_kid_dying: bool,
    pub outside_kid_elapsed: f64,
    pub start_fading: bool,
    pub controls_visible: bool,
    pub voice: u8,
    pub voice_count: i32,
    pub ch1_volume: u8,
    pub jumpscare_active: bool,
    pub jumpscare_elapsed: f64,
    pub finished: Option<ScreenId>,
    pub scanline_y: [i32; 5],
    pub scanline_alpha: [f32; 3],
    rng: FusionRng,
    accum: f64,
    elapsed: f64,
    kid_timer: f64,
    car_timer: f64,
    man_timer: f64,
    fading_tick_timer: f64,
    jumpscare_roll_timer: f64,
    scan_300_timer: f64,
    scan_500_timer: f64,
    scan_400_timer: f64,
    scan_240_timer: f64,
    scan4_alt0: u32,
    scan5_alt0: u32,
    scan5_alt1: bool,
    events: Vec<Event>,
}

impl TakeCake {
    const BACKDROPS: [Rect; 6] = [
        Rect::new(162, 202, 32, 414),
        Rect::new(162, 616, 738, 26),
        Rect::new(868, 212, 32, 414),
        Rect::new(162, 170, 186, 40),
        Rect::new(346, 180, 114, 18),
        Rect::new(458, 171, 442, 34),
    ];

    const KID_POSITIONS: [(i32, i32); 6] = [
        (290, 280),
        (290, 416),
        (290, 548),
        (776, 278),
        (770, 410),
        (766, 538),
    ];

    const VOICE_SAMPLES: [&'static str; 7] = ["S2", "A2", "V2", "E2", "H2", "I2", "M2"];

    pub fn new(seed: u16) -> Self {
        let mut rng = FusionRng::new(seed);
        let mut kids = [TakeCakeKid {
            x: 0,
            y: 0,
            alt0: 0,
        }; 6];
        for (i, &(x, y)) in Self::KID_POSITIONS.iter().enumerate() {
            kids[i] = TakeCakeKid {
                x,
                y,
                alt0: rng.random(10) as i32,
            };
        }
        Self {
            bear_x: 533,
            bear_y: 459,
            bear_dir: Direction::Right,
            bear_alt0: false,
            bear_alt2: false,
            timer: 0,
            add_to_timer: 0,
            kids,
            car_x: 1220,
            car_steps: 0,
            car_leaving: false,
            man_visible: false,
            man_destroyed: false,
            man_ticks: 0,
            outside_kid_dying: false,
            outside_kid_elapsed: 0.0,
            start_fading: false,
            controls_visible: true,
            voice: 0,
            voice_count: 0,
            ch1_volume: 50,
            jumpscare_active: false,
            jumpscare_elapsed: 0.0,
            finished: None,
            scanline_y: [-134, -86, -511, -443, -271],
            // Fusion initial inkEffectValue: scanline=100, scanline2=112, Active2=112 (out of 128)
            scanline_alpha: [
                1.0 - 100.0 / 128.0,
                1.0 - 112.0 / 128.0,
                1.0 - 112.0 / 128.0,
            ],
            rng,
            accum: 0.0,
            elapsed: 0.0,
            kid_timer: 0.0,
            car_timer: 0.0,
            man_timer: 0.0,
            fading_tick_timer: 0.0,
            jumpscare_roll_timer: 0.0,
            scan_300_timer: 0.0,
            scan_500_timer: 0.0,
            scan_400_timer: 0.0,
            scan_240_timer: 0.0,
            scan4_alt0: 0,
            scan5_alt0: 0,
            scan5_alt1: false,
            events: vec![
                Event::StopAll,
                Event::ChannelVolume {
                    channel: 1,
                    volume: 50,
                },
                Event::ChannelVolume {
                    channel: 2,
                    volume: 20,
                },
                Event::Sample {
                    sample: "staticend2",
                    channel: 2,
                    looped: true,
                },
                Event::ChannelVolume {
                    channel: 3,
                    volume: 50,
                },
            ],
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn feeler_blocked(&self, dir: Direction) -> bool {
        let feeler = match dir {
            Direction::Left => {
                Rect::from_pos_hot(self.bear_x - 85, self.bear_y + 1, 32, 68, 15, 31)
            }
            Direction::Right => {
                Rect::from_pos_hot(self.bear_x + 79, self.bear_y - 1, 32, 68, 15, 31)
            }
            Direction::Down => {
                Rect::from_pos_hot(self.bear_x - 1, self.bear_y + 77, 90, 32, 42, 15)
            }
            Direction::Up => Rect::from_pos_hot(self.bear_x - 1, self.bear_y - 59, 90, 32, 42, 15),
        };
        Self::BACKDROPS.iter().any(|&b| feeler.overlaps(b))
    }

    pub fn step(&mut self, dt: f64, input: InputState) {
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.accum += dt.max(0.0);
        while self.accum + 1e-9 >= STEP {
            self.accum -= STEP;
            self.step_tick(input);
            if self.finished.is_some() {
                break;
            }
        }
    }

    pub fn step_tick(&mut self, input: InputState) {
        if self.finished.is_some() {
            return;
        }
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.elapsed += STEP;

        // Groups 2-9: movement timer & step
        self.timer += 1;
        let ready = if self.timer >= 10 + self.add_to_timer {
            self.timer = 0;
            self.add_to_timer += 1;
            true
        } else {
            false
        };
        if ready {
            if input.left && !self.feeler_blocked(Direction::Left) {
                self.bear_dir = Direction::Left;
                self.bear_x -= 15;
                self.controls_visible = false;
            }
            if input.right && !self.feeler_blocked(Direction::Right) {
                self.bear_dir = Direction::Right;
                self.bear_x += 15;
                self.bear_y += 1; // Exact Fusion Group 5 offset (+15, +1)
                self.controls_visible = false;
            }
            if input.down && !self.feeler_blocked(Direction::Down) {
                self.bear_y += 15;
                self.controls_visible = false;
            }
            if input.up && !self.feeler_blocked(Direction::Up) {
                self.bear_y -= 15;
                self.controls_visible = false;
            }
        }
        if !self.bear_alt0 {
            self.add_to_timer = 0;
        }

        // Group 10: 20.00s -> bear.alt[0] = 1
        if !self.bear_alt0 && self.elapsed + 1e-9 >= 20.0 {
            self.bear_alt0 = true;
        }

        // Groups 12-16: kids grow impatient every 1.00s; cake resets alt[0]
        self.kid_timer += STEP;
        while self.kid_timer + 1e-9 >= 1.0 {
            self.kid_timer -= 1.0;
            for k in &mut self.kids {
                k.alt0 += 1;
            }
        }
        let bear_rect = Rect::from_pos_hot(self.bear_x, self.bear_y, 124, 124, 61, 62);
        if !self.bear_alt2 {
            for k in &mut self.kids {
                if k.alt0 >= 10 {
                    let kid_rect = Rect::from_pos_hot(k.x, k.y, 118, 118, 59, 59);
                    if bear_rect.overlaps(kid_rect) {
                        k.alt0 = 0;
                        self.events.push(Event::Sample {
                            sample: "cake2",
                            channel: 3,
                            looped: false,
                        });
                    }
                }
            }
        }

        // Groups 17-21: car arrival, Purple Guy murder, car departure
        if self.bear_alt0 {
            self.car_timer += STEP;
            while self.car_timer + 1e-9 >= 0.5 {
                self.car_timer -= 0.5;
                if self.car_steps < 15 {
                    self.car_x -= 50;
                    self.car_steps += 1;
                } else if self.car_leaving {
                    self.car_x -= 50;
                    self.add_to_timer += 25;
                }
            }
            if self.car_steps == 15 && !self.man_visible && !self.man_destroyed {
                self.man_visible = true;
                self.outside_kid_dying = true;
            }
            if self.outside_kid_dying {
                self.outside_kid_elapsed += STEP;
            }
            if self.man_visible {
                self.man_timer += STEP;
                while self.man_timer + 1e-9 >= 1.0 {
                    self.man_timer -= 1.0;
                    self.man_ticks += 1;
                    self.add_to_timer += 10;
                    self.bear_alt2 = true;
                    self.ch1_volume = self.ch1_volume.saturating_sub(2);
                    self.events.push(Event::ChannelVolume {
                        channel: 1,
                        volume: self.ch1_volume,
                    });
                    if self.man_ticks > 17 {
                        self.man_visible = false;
                        self.man_destroyed = true;
                        self.car_leaving = true;
                        self.start_fading = true;
                        break;
                    }
                }
            }
        }

        // Groups 22-29: scanlines
        self.step_scanlines();

        // Groups 30, 32-40: voice S-A-V-E-H-I-M
        self.voice_count += 1;
        if self.voice_count >= 100 + self.add_to_timer {
            self.voice_count = 0;
            self.voice += 1;
            if self.voice == 8 {
                self.voice = 1;
            }
            if (1..=7).contains(&self.voice) {
                self.events.push(Event::Sample {
                    sample: Self::VOICE_SAMPLES[(self.voice - 1) as usize],
                    channel: 1,
                    looped: false,
                });
            }
        }

        // Groups 41-44: Puppet jumpscare trigger & animation
        if self.start_fading && !self.jumpscare_active {
            self.jumpscare_roll_timer += STEP;
            while self.jumpscare_roll_timer + 1e-9 >= 1.0 {
                self.jumpscare_roll_timer -= 1.0;
                if self.rng.random(2) == 1 {
                    self.jumpscare_active = true;
                    self.events.push(Event::ChannelVolume {
                        channel: 1,
                        volume: 100,
                    });
                    self.events.push(Event::Sample {
                        sample: "Xscream2",
                        channel: 1,
                        looped: false,
                    });
                    break;
                }
            }
        }
        if self.jumpscare_active {
            self.jumpscare_elapsed += STEP;
            if self.jumpscare_elapsed + 1e-9 >= (PUPPET_JUMPSCARE_FRAMES.len() as f64) / 30.0 {
                self.finished = Some(ScreenId::MinigameEnd);
                self.events
                    .push(Event::FinishToFrame(ScreenId::MinigameEnd));
            }
        }
    }

    fn step_scanlines(&mut self) {
        self.scan_500_timer += STEP;
        while self.scan_500_timer + 1e-9 >= 0.50 {
            self.scan_500_timer -= 0.50;
            self.scanline_alpha[1] = trans_to_alpha(200 + self.rng.random(70));
            self.scanline_alpha[0] = trans_to_alpha(200 + self.rng.random(70));
            self.scanline_alpha[2] = trans_to_alpha(225 + self.rng.random(70));
            let i = (self.rng.random(BLIP_LINE_Y.len() as u32)) as usize;
            self.scanline_y[1] = BLIP_LINE_Y[i];
            if self.start_fading && !self.scan5_alt1 {
                let j = (self.rng.random(BLIP_LINE_Y.len() as u32)) as usize;
                self.scanline_y[2] = BLIP_LINE_Y[j];
            }
        }
        self.scan_300_timer += STEP;
        while self.scan_300_timer + 1e-9 >= 0.30 {
            self.scan_300_timer -= 0.30;
            let i = (self.rng.random(BLIP_LINE_Y.len() as u32)) as usize;
            self.scanline_y[0] = BLIP_LINE_Y[i];
        }
        if self.start_fading {
            self.fading_tick_timer += STEP;
            while self.fading_tick_timer + 1e-9 >= 1.0 {
                self.fading_tick_timer -= 1.0;
                self.scan4_alt0 += 1;
                self.scan5_alt0 += 1;
                if self.scan5_alt0 > 10 {
                    self.scan5_alt1 = true;
                }
            }
            if self.scan4_alt0 > 5 && !self.scan5_alt1 {
                self.scan_400_timer += STEP;
                while self.scan_400_timer + 1e-9 >= 0.40 {
                    self.scan_400_timer -= 0.40;
                    let i = (self.rng.random(BLIP_LINE_Y.len() as u32)) as usize;
                    self.scanline_y[3] = BLIP_LINE_Y[i];
                }
            }
            if self.scan5_alt0 > 7 && !self.scan5_alt1 {
                self.scan_240_timer += STEP;
                while self.scan_240_timer + 1e-9 >= 0.24 {
                    self.scan_240_timer -= 0.24;
                    let i = (self.rng.random(BLIP_LINE_Y.len() as u32)) as usize;
                    self.scanline_y[4] = BLIP_LINE_Y[i];
                }
            }
        }
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        let mut out = Vec::with_capacity(28);
        for b in Self::BACKDROPS {
            let img = match (b.w, b.h) {
                (32, 414) => 405,
                (738, 26) => 407,
                (186, 40) => 410,
                (114, 18) => 413,
                _ => 400,
            };
            out.push(SpriteDraw::new(img, b.x, b.y, 0, 0, 0));
        }
        out.push(SpriteDraw::new(715, self.car_x, 67, 191, 50, 0));
        let bear_idx = ((self.elapsed * 3.0) as usize) % 2;
        let bear_img = match self.bear_dir {
            Direction::Left => [412, 417][bear_idx],
            _ => [409, 406][bear_idx],
        };
        out.push(SpriteDraw::new(
            bear_img,
            self.bear_x,
            self.bear_y,
            61,
            62,
            0,
        ));
        for k in &self.kids {
            let img = if k.alt0 < 10 {
                [692, 685][((self.elapsed * 3.0) as usize) % 2]
            } else if k.alt0 < 20 {
                [519, 482][((self.elapsed * 6.0) as usize) % 2]
            } else {
                [693, 696][((self.elapsed * 18.0) as usize) % 2]
            };
            out.push(SpriteDraw::new(img, k.x, k.y, 59, 59, 0));
        }
        let outside_img = if self.outside_kid_dying {
            let dying = [683, 713, 716, 717, 718, 701, 720, 719];
            let idx = ((self.outside_kid_elapsed * 0.6) as usize).min(dying.len() - 1);
            dying[idx]
        } else {
            [683, 697][((self.elapsed * 1.8) as usize) % 2]
        };
        out.push(SpriteDraw::new(outside_img, 404, 118, 59, 59, 0));
        if self.man_visible {
            out.push(SpriteDraw::new(699, 467, 84, 38, 77, 0));
        }
        out.push(SpriteDraw::new(698, 77, 659, -3, 0, 0));
        if self.controls_visible {
            out.push(SpriteDraw::new(646, 524, 292, 128, 80, 0));
        }
        out.push(
            SpriteDraw::new(649, -70, self.scanline_y[0], 0, 16, 0)
                .with_alpha(self.scanline_alpha[0]),
        );
        out.push(
            SpriteDraw::new(691, -68, self.scanline_y[1], 0, 39, 0)
                .with_alpha(self.scanline_alpha[1]),
        );
        out.push(SpriteDraw::new(721, 64, self.scanline_y[2], 0, 122, 0));
        out.push(SpriteDraw::new(721, 130, self.scanline_y[3], 0, 122, 0));
        out.push(SpriteDraw::new(721, 250, self.scanline_y[4], 0, 122, 0));
        out.push(SpriteDraw::new(636, 0, 0, 0, 0, 1));
        let border_img = [650, 651][((self.elapsed * 1.2) as usize) % 2];
        out.push(SpriteDraw::new(border_img, 0, 0, 0, 0, 1).with_alpha(self.scanline_alpha[2]));
        if self.jumpscare_active {
            let idx =
                ((self.jumpscare_elapsed * 30.0) as usize).min(PUPPET_JUMPSCARE_FRAMES.len() - 1);
            out.push(SpriteDraw::new(PUPPET_JUMPSCARE_FRAMES[idx], 0, 0, 0, 0, 1));
        }
        out
    }
}

// ============================================================================
// Minigame 2: Give Gifts, Give Life (`frame_24 "minigame 2"`)
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct HeadSlot {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    hot_x: i32,
    hot_y: i32,
    image: u32,
    gift_dx: i32,
    gift_dy: i32,
}

#[derive(Clone, Debug)]
pub struct GiveGiftsGiveLife {
    pub bear_x: i32,
    pub bear_y: i32,
    pub bear_dir: Direction,
    pub phase_give_life: bool,
    pub timer: i32,
    pub add_to_timer: i32,
    pub gifts: [bool; 4],
    pub heads: [bool; 4],
    pub gifts_count: u8,
    pub heads_count: u8,
    pub child5_visible: bool,
    pub child5_touched: bool,
    pub score_digits: [u8; 4],
    pub start_fading: bool,
    pub controls_visible: bool,
    pub voice: u8,
    pub voice_count: i32,
    pub ch1_volume: u8,
    pub jumpscare_active: bool,
    pub jumpscare_elapsed: f64,
    pub finished: Option<ScreenId>,
    pub border_alpha: f32,
    rng: FusionRng,
    accum: f64,
    elapsed: f64,
    border_timer: f64,
    scramble_timer: f64,
    fading_jumpscare_timer: f64,
    jumpscare_arm_from_fading: bool,
    events: Vec<Event>,
}

impl GiveGiftsGiveLife {
    const BACKDROPS: [Rect; 4] = [
        Rect::new(66, 97, 32, 626),
        Rect::new(64, 712, 906, 26),
        Rect::new(936, 98, 32, 626),
        Rect::new(66, 96, 902, 30),
    ];

    const BODIES: [(i32, i32); 4] = [(228, 239), (204, 635), (830, 239), (830, 623)];

    const HEADS: [HeadSlot; 4] = [
        HeadSlot {
            x: 235,
            y: 204,
            w: 128,
            h: 118,
            hot_x: 60,
            hot_y: 55,
            image: 728,
            gift_dx: 141,
            gift_dy: 54,
        },
        HeadSlot {
            x: 200,
            y: 594,
            w: 148,
            h: 136,
            hot_x: 69,
            hot_y: 63,
            image: 763,
            gift_dx: 150,
            gift_dy: 28,
        },
        HeadSlot {
            x: 814,
            y: 190,
            w: 148,
            h: 136,
            hot_x: 69,
            hot_y: 63,
            image: 762,
            gift_dx: -152,
            gift_dy: 44,
        },
        HeadSlot {
            x: 818,
            y: 580,
            w: 148,
            h: 136,
            hot_x: 69,
            hot_y: 63,
            image: 765,
            gift_dx: -162,
            gift_dy: 34,
        },
    ];

    const VOICE_SAMPLES: [&'static str; 8] = ["H2", "E2", "L2", "P2", "T2", "H2", "E2", "M2"];

    pub fn new(seed: u16) -> Self {
        Self {
            bear_x: 519,
            bear_y: 461,
            bear_dir: Direction::Right,
            phase_give_life: false,
            timer: 0,
            add_to_timer: 0,
            gifts: [false; 4],
            heads: [false; 4],
            gifts_count: 0,
            heads_count: 0,
            child5_visible: false,
            child5_touched: false,
            score_digits: [0; 4],
            start_fading: false,
            controls_visible: true,
            voice: 0,
            voice_count: 0,
            ch1_volume: 50,
            jumpscare_active: false,
            jumpscare_elapsed: 0.0,
            finished: None,
            border_alpha: 1.0 - 112.0 / 128.0,
            rng: FusionRng::new(seed),
            accum: 0.0,
            elapsed: 0.0,
            border_timer: 0.0,
            scramble_timer: 0.0,
            fading_jumpscare_timer: 0.0,
            jumpscare_arm_from_fading: false,
            events: vec![
                Event::StopAll,
                Event::ChannelVolume {
                    channel: 1,
                    volume: 50,
                },
                Event::ChannelVolume {
                    channel: 2,
                    volume: 20,
                },
                Event::Sample {
                    sample: "staticend2",
                    channel: 2,
                    looped: true,
                },
                Event::ChannelVolume {
                    channel: 3,
                    volume: 40,
                },
            ],
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn feeler_blocked(&self, dir: Direction) -> bool {
        let feeler = match dir {
            Direction::Left => {
                Rect::from_pos_hot(self.bear_x - 85, self.bear_y + 1, 32, 68, 15, 31)
            }
            Direction::Right => {
                Rect::from_pos_hot(self.bear_x + 79, self.bear_y - 1, 32, 68, 15, 31)
            }
            Direction::Down => {
                Rect::from_pos_hot(self.bear_x - 1, self.bear_y + 77, 90, 32, 42, 15)
            }
            Direction::Up => Rect::from_pos_hot(self.bear_x - 1, self.bear_y - 59, 90, 32, 42, 15),
        };
        Self::BACKDROPS.iter().any(|&b| feeler.overlaps(b))
    }

    fn trigger_jumpscare(&mut self) {
        if !self.jumpscare_active {
            self.jumpscare_active = true;
            self.events.push(Event::ChannelVolume {
                channel: 1,
                volume: 100,
            });
            self.events.push(Event::Sample {
                sample: "Xscream2",
                channel: 1,
                looped: false,
            });
        }
    }

    pub fn step(&mut self, dt: f64, input: InputState) {
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.accum += dt.max(0.0);
        while self.accum + 1e-9 >= STEP {
            self.accum -= STEP;
            self.step_tick(input);
            if self.finished.is_some() {
                break;
            }
        }
    }

    pub fn step_tick(&mut self, input: InputState) {
        if self.finished.is_some() {
            return;
        }
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.elapsed += STEP;

        // Groups 2-8: movement cooldown 10 + add_to_timer, step 15 px
        self.timer += 1;
        let ready = if self.timer >= 10 + self.add_to_timer {
            self.timer = 0;
            true
        } else {
            false
        };
        if ready {
            if input.left && !self.feeler_blocked(Direction::Left) {
                self.bear_dir = Direction::Left;
                self.bear_x -= 15;
                self.controls_visible = false;
            }
            if input.right && !self.feeler_blocked(Direction::Right) {
                self.bear_dir = Direction::Right;
                self.bear_x += 15;
                self.bear_y += 1; // Exact Fusion Group 5 offset (+15, +1)
                self.controls_visible = false;
            }
            if input.down && !self.feeler_blocked(Direction::Down) {
                self.bear_y += 15;
                self.controls_visible = false;
            }
            if input.up && !self.feeler_blocked(Direction::Up) {
                self.bear_y -= 15;
                self.controls_visible = false;
            }
        }

        let bear_rect = Rect::from_pos_hot(self.bear_x, self.bear_y, 118, 189, 58, 94);

        // Groups 47-51: Phase 1 "Give Gifts."
        if !self.phase_give_life {
            for i in 0..4 {
                if !self.gifts[i] {
                    let h = Self::HEADS[i];
                    let head_rect = Rect::from_pos_hot(h.x, h.y, h.w, h.h, h.hot_x, h.hot_y);
                    if bear_rect.overlaps(head_rect) {
                        self.gifts[i] = true;
                        self.gifts_count += 1;
                        self.score_digits[1] = self.score_digits[1].saturating_add(1);
                        self.events.push(Event::Sample {
                            sample: "cake2",
                            channel: 3,
                            looped: false,
                        });
                    }
                }
            }
            if self.gifts_count >= 4 {
                let center_rect = Rect::from_pos_hot(526, 388, 170, 122, 79, 57);
                if bear_rect.overlaps(center_rect) {
                    self.phase_give_life = true;
                }
            }
        } else {
            // Groups 36-45: Phase 2 "Give Life."
            for i in 0..4 {
                if !self.heads[i] {
                    let h = Self::HEADS[i];
                    let head_rect = Rect::from_pos_hot(h.x, h.y, h.w, h.h, h.hot_x, h.hot_y);
                    if bear_rect.overlaps(head_rect) {
                        self.heads[i] = true;
                        self.heads_count += 1;
                        self.add_to_timer += 5;
                        self.score_digits[1] = self.score_digits[1].saturating_add(1);
                        self.events.push(Event::Sample {
                            sample: "effect3",
                            channel: 3,
                            looped: false,
                        });
                        let vol = match self.heads_count {
                            1 => 40,
                            2 => 30,
                            3 | 4 => 15,
                            _ => self.ch1_volume,
                        };
                        if vol != self.ch1_volume {
                            self.ch1_volume = vol;
                            self.events.push(Event::ChannelVolume {
                                channel: 1,
                                volume: vol,
                            });
                        }
                    }
                }
            }
        }

        // Groups 40, 44, 45, 46: 5th child & Golden Freddy jumpscare
        if self.heads_count >= 4 {
            self.child5_visible = true;
            if self.heads_count == 4 && !self.jumpscare_active {
                self.trigger_jumpscare();
            }
            if !self.child5_touched {
                let c5_rect = Rect::from_pos_hot(536, 425, 118, 118, 59, 59);
                if bear_rect.overlaps(c5_rect) {
                    self.child5_touched = true;
                    self.start_fading = true;
                    self.add_to_timer += 50;
                    self.ch1_volume = 15;
                    self.events.push(Event::ChannelVolume {
                        channel: 1,
                        volume: 15,
                    });
                    self.trigger_jumpscare();
                }
            }
            self.scramble_timer += STEP;
            while self.scramble_timer + 1e-9 >= 0.20 {
                self.scramble_timer -= 0.20;
                for d in &mut self.score_digits {
                    *d = (self.rng.random(9) + 1) as u8;
                }
            }
        }

        if self.start_fading && !self.jumpscare_arm_from_fading {
            self.fading_jumpscare_timer += STEP;
            if self.fading_jumpscare_timer + 1e-9 >= 3.0 {
                self.jumpscare_arm_from_fading = true;
                self.trigger_jumpscare();
            }
        }

        // Groups 20, 22-31: voice H-E-L-P-T-H-E-M
        self.voice_count += 1;
        if self.voice_count >= 100 + (self.add_to_timer * 10) {
            self.voice_count = 0;
            self.voice += 1;
            if self.voice == 9 {
                self.voice = 1;
            }
            if (1..=8).contains(&self.voice) {
                self.events.push(Event::Sample {
                    sample: Self::VOICE_SAMPLES[(self.voice - 1) as usize],
                    channel: 1,
                    looped: false,
                });
            }
        }

        if self.heads_count < 4 {
            self.border_timer += STEP;
            while self.border_timer + 1e-9 >= 0.50 {
                self.border_timer -= 0.50;
                self.border_alpha = trans_to_alpha(225 + self.rng.random(70));
            }
        }

        if self.jumpscare_active {
            self.jumpscare_elapsed += STEP;
            if self.jumpscare_elapsed + 1e-9 >= (GOLDEN_JUMPSCARE_FRAMES.len() as f64) / 24.0 {
                self.finished = Some(ScreenId::MinigameEnd);
                self.events
                    .push(Event::FinishToFrame(ScreenId::MinigameEnd));
            }
        }
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        let mut out = Vec::with_capacity(28);
        for b in Self::BACKDROPS {
            let img = match (b.w, b.h) {
                (32, 626) => 724,
                (906, 26) => 730,
                _ => 727,
            };
            out.push(SpriteDraw::new(img, b.x, b.y, 0, 0, 0));
        }
        for &(bx, by) in &Self::BODIES {
            out.push(SpriteDraw::new(761, bx, by, 59, 59, 0));
        }
        if self.child5_visible {
            out.push(SpriteDraw::new(761, 536, 425, 59, 59, 0));
        }
        for (i, &h) in Self::HEADS.iter().enumerate() {
            if !self.phase_give_life && self.gifts[i] {
                out.push(SpriteDraw::new(
                    780,
                    h.x + h.gift_dx,
                    h.y + h.gift_dy,
                    62,
                    62,
                    0,
                ));
            }
            if self.heads[i] {
                out.push(SpriteDraw::new(h.image, h.x, h.y, h.hot_x, h.hot_y, 0));
            }
        }
        let puppet_img = match self.bear_dir {
            Direction::Left => 760,
            _ => 758,
        };
        out.push(SpriteDraw::new(
            puppet_img,
            self.bear_x,
            self.bear_y,
            58,
            94,
            0,
        ));
        for (i, &digit) in self.score_digits.iter().enumerate() {
            let d = usize::from(digit.min(9));
            out.push(SpriteDraw::new(
                SCORE_DIGITS[d],
                128 + (i as i32) * 69,
                96,
                0,
                0,
                0,
            ));
        }
        let header_img = if self.phase_give_life { 782 } else { 723 };
        out.push(SpriteDraw::new(header_img, 391, 8, -5, 0, 0));
        if self.controls_visible {
            out.push(SpriteDraw::new(646, 524, 238, 128, 80, 0));
        }
        out.push(SpriteDraw::new(636, 0, 0, 0, 0, 1));
        let border_img = [650, 651][((self.elapsed * 1.2) as usize) % 2];
        out.push(SpriteDraw::new(border_img, 0, 0, 0, 0, 1).with_alpha(self.border_alpha));
        if self.jumpscare_active {
            let idx =
                ((self.jumpscare_elapsed * 24.0) as usize).min(GOLDEN_JUMPSCARE_FRAMES.len() - 1);
            out.push(SpriteDraw::new(GOLDEN_JUMPSCARE_FRAMES[idx], 0, 0, 0, 0, 1));
        }
        out
    }
}

// ============================================================================
// Minigame 3: Foxy Go! Go! Go! (`frame_25 "minigame 3"`)
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct PopEffect {
    pub x: i32,
    pub y: i32,
    pub elapsed: f64,
}

#[derive(Clone, Debug)]
pub struct FoxyGoGoGo {
    pub bear_x: i32,
    pub bear_y: i32,
    pub bear_dir: Direction,
    pub phase: u8,
    pub cycles: u8,
    pub timer: i32,
    pub add_to_timer: i32,
    pub ready_ticks: u8,
    pub hurray_ticks: u8,
    pub firework_slots: [bool; 9],
    pub active_pops: Vec<PopEffect>,
    pub kids_crying: bool,
    pub man_visible: bool,
    pub arrow_visible: bool,
    pub controls_visible: bool,
    pub camera_x: i32,
    pub jumpscare_active: bool,
    pub jumpscare_elapsed: f64,
    pub finished: Option<ScreenId>,
    pub border_alpha: f32,
    rng: FusionRng,
    accum: f64,
    elapsed: f64,
    border_timer: f64,
    one_sec_timer: f64,
    firework_timer: f64,
    cycle1_audio_done: bool,
    cycle2_audio_done: bool,
    events: Vec<Event>,
}

impl FoxyGoGoGo {
    const BACKDROPS: [Rect; 5] = [
        Rect::new(66, 97, 32, 626),
        Rect::new(64, 712, 1860, 26),
        Rect::new(938, 102, 32, 316),
        Rect::new(68, 96, 1856, 30),
        Rect::new(1892, 102, 32, 626),
    ];

    const FIREWORK_COORDS: [(i32, i32); 9] = [
        (1210, 280),
        (1368, 200),
        (1494, 282),
        (1762, 208),
        (1134, 208),
        (1360, 384),
        (1678, 366),
        (1142, 360),
        (1838, 394),
    ];

    const KIDS_COORDS: [(i32, i32); 5] = [
        (1608, 217),
        (1778, 322),
        (1550, 404),
        (1766, 508),
        (1602, 594),
    ];

    const POP_FRAMES: [u32; 8] = [797, 789, 798, 796, 786, 788, 795, 793];

    pub fn new(seed: u16) -> Self {
        Self {
            bear_x: 530,
            bear_y: 274,
            bear_dir: Direction::Right,
            phase: 0,
            cycles: 0,
            timer: 0,
            add_to_timer: 0,
            ready_ticks: 0,
            hurray_ticks: 0,
            firework_slots: [false; 9],
            active_pops: Vec::new(),
            kids_crying: false,
            man_visible: false,
            arrow_visible: false,
            controls_visible: false,
            camera_x: 0,
            jumpscare_active: false,
            jumpscare_elapsed: 0.0,
            finished: None,
            border_alpha: 1.0 - 112.0 / 128.0,
            rng: FusionRng::new(seed),
            accum: 0.0,
            elapsed: 0.0,
            border_timer: 0.0,
            one_sec_timer: 0.0,
            firework_timer: 0.0,
            cycle1_audio_done: false,
            cycle2_audio_done: false,
            events: vec![
                Event::StopAll,
                Event::ChannelVolume {
                    channel: 1,
                    volume: 50,
                },
                Event::ChannelVolume {
                    channel: 2,
                    volume: 20,
                },
                Event::Sample {
                    sample: "staticend2",
                    channel: 2,
                    looped: true,
                },
                Event::ChannelVolume {
                    channel: 3,
                    volume: 50,
                },
            ],
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn feeler_blocked(&self, dir: Direction) -> bool {
        let feeler = match dir {
            Direction::Left => {
                Rect::from_pos_hot(self.bear_x - 85, self.bear_y + 1, 32, 68, 15, 31)
            }
            Direction::Right => {
                Rect::from_pos_hot(self.bear_x + 79, self.bear_y - 1, 32, 68, 15, 31)
            }
            Direction::Down => {
                Rect::from_pos_hot(self.bear_x - 1, self.bear_y + 77, 90, 32, 42, 15)
            }
            Direction::Up => Rect::from_pos_hot(self.bear_x - 1, self.bear_y - 59, 90, 32, 42, 15),
        };
        Self::BACKDROPS.iter().any(|&b| feeler.overlaps(b))
    }

    pub fn step(&mut self, dt: f64, input: InputState) {
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.accum += dt.max(0.0);
        while self.accum + 1e-9 >= STEP {
            self.accum -= STEP;
            self.step_tick(input);
            if self.finished.is_some() {
                break;
            }
        }
    }

    pub fn step_tick(&mut self, input: InputState) {
        if self.finished.is_some() {
            return;
        }
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.elapsed += STEP;

        // Groups 2-8: movement cooldown 10 + add_to_timer, step 25 px (only phase == 1)
        self.timer += 1;
        let ready = if self.timer >= 10 + self.add_to_timer {
            self.timer = 0;
            true
        } else {
            false
        };
        if ready && self.phase == 1 {
            if input.left && !self.feeler_blocked(Direction::Left) {
                self.bear_dir = Direction::Left;
                self.bear_x -= 25;
                self.controls_visible = false;
            }
            if input.right && !self.feeler_blocked(Direction::Right) {
                self.bear_dir = Direction::Right;
                self.bear_x += 25;
                self.controls_visible = false;
            }
            if input.down && !self.feeler_blocked(Direction::Down) {
                self.bear_y += 25;
                self.controls_visible = false;
            }
            if input.up && !self.feeler_blocked(Direction::Up) {
                self.bear_y -= 25;
                self.controls_visible = false;
            }
        }

        // Groups 44-45: camera centering & controls hide on crossing 1024
        if self.bear_x < 1024 {
            self.camera_x = 0; // center (496, 414) clamped to playfield [0..1024]
        } else {
            self.camera_x = 916; // center (1428, 412) -> 1428 - 512 = 916
            self.controls_visible = false;
        }

        // Groups 46-48, 54-56: 1.00s ticks for phase 0 ("Get Ready!") and phase 2 ("Hurray!")
        self.one_sec_timer += STEP;
        while self.one_sec_timer + 1e-9 >= 1.0 {
            self.one_sec_timer -= 1.0;
            if self.phase == 0 {
                self.ready_ticks += 1;
                if self.ready_ticks >= 5 {
                    self.phase = 1;
                    self.arrow_visible = true;
                    self.controls_visible = true;
                }
            } else if self.phase == 2 {
                self.hurray_ticks += 1;
            }
        }

        let bear_rect = Rect::from_pos_hot(self.bear_x, self.bear_y, 170, 189, 83, 94);

        // Group 49-50: phase 1 -> touch trigger party (1304, 393) when cycles < 2
        if self.phase == 1 && self.cycles < 2 {
            let trig = Rect::from_pos_hot(1304, 393, 140, 612, 65, 286);
            if bear_rect.overlaps(trig) {
                self.phase = 2;
                self.hurray_ticks = 0;
                self.firework_slots = [true; 9];
            }
        }

        // Group 51-52: fireworks every 0.50s during phase 2
        if self.phase == 2 {
            self.firework_timer += STEP;
            while self.firework_timer + 1e-9 >= 0.50 {
                self.firework_timer -= 0.50;
                let remaining: Vec<usize> = self
                    .firework_slots
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &active)| active.then_some(i))
                    .collect();
                if !remaining.is_empty() {
                    let pick = (self.rng.random(remaining.len() as u32)) as usize;
                    let slot = remaining[pick];
                    self.firework_slots[slot] = false;
                    let (fx, fy) = Self::FIREWORK_COORDS[slot];
                    self.active_pops.push(PopEffect {
                        x: fx,
                        y: fy,
                        elapsed: 0.0,
                    });
                    self.events.push(Event::Sample {
                        sample: "pop",
                        channel: 3,
                        looped: false,
                    });
                }
            }
        }

        // Advance active pop animations (8 frames at 6.0 fps -> 8/6s)
        let pop_dur = (Self::POP_FRAMES.len() as f64) / 6.0;
        for pop in &mut self.active_pops {
            pop.elapsed += STEP;
        }
        self.active_pops.retain(|p| p.elapsed + 1e-9 < pop_dur);

        // Group 56: exit phase 2 -> phase 0, cycles += 1
        if self.phase == 2 && self.hurray_ticks > 5 && self.active_pops.is_empty() {
            self.hurray_ticks = 0;
            self.phase = 0;
            self.cycles += 1;
            self.bear_x = 530;
            self.bear_y = 274;
            self.ready_ticks = 0;
            self.arrow_visible = false;
            self.controls_visible = false;
        }

        // Groups 33-34, 57-60: cycles 1 & 2 changes
        if self.cycles == 1 && !self.cycle1_audio_done {
            self.cycle1_audio_done = true;
            self.events.push(Event::ChannelVolume {
                channel: 1,
                volume: 40,
            });
            self.events.push(Event::ChannelVolume {
                channel: 2,
                volume: 40,
            });
        }
        if self.cycles >= 2 {
            if !self.cycle2_audio_done {
                self.cycle2_audio_done = true;
                self.events.push(Event::ChannelVolume {
                    channel: 1,
                    volume: 15,
                });
            }
            self.man_visible = true;
            self.kids_crying = true;
            if self.cycles == 2 {
                self.add_to_timer = if self.bear_x > 1024 { 15 } else { 0 };
                let trig2 = Rect::from_pos_hot(1462, 391, 140, 612, 65, 286);
                if bear_rect.overlaps(trig2) && !self.jumpscare_active {
                    self.jumpscare_active = true;
                    self.events.push(Event::ChannelVolume {
                        channel: 1,
                        volume: 100,
                    });
                    self.events.push(Event::Sample {
                        sample: "Xscream2",
                        channel: 1,
                        looped: false,
                    });
                }
            }
        }

        self.border_timer += STEP;
        while self.border_timer + 1e-9 >= 0.50 {
            self.border_timer -= 0.50;
            self.border_alpha = trans_to_alpha(225 + self.rng.random(70));
        }

        if self.jumpscare_active {
            self.jumpscare_elapsed += STEP;
            if self.jumpscare_elapsed + 1e-9 >= (FOXY_JUMPSCARE_FRAMES.len() as f64) / 36.0 {
                self.finished = Some(ScreenId::MinigameEnd);
                self.events
                    .push(Event::FinishToFrame(ScreenId::MinigameEnd));
            }
        }
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        let mut out = Vec::with_capacity(32);
        for b in Self::BACKDROPS {
            let img = match (b.w, b.h) {
                (32, 626) => 724,
                (1860, 26) => 781,
                (32, 316) => 382,
                _ => 778,
            };
            out.push(SpriteDraw::new(img, b.x, b.y, 0, 0, 0));
        }
        out.push(SpriteDraw::new(784, 273, 268, 106, 147, 0));
        out.push(SpriteDraw::new(784, 784, 268, 106, 147, 0));
        let foxy_idx = ((self.elapsed * 3.0) as usize) % 2;
        let foxy_img = match self.bear_dir {
            Direction::Left => [722, 726][foxy_idx],
            _ => [682, 694][foxy_idx],
        };
        out.push(SpriteDraw::new(
            foxy_img,
            self.bear_x,
            self.bear_y,
            83,
            94,
            0,
        ));
        if self.man_visible {
            out.push(SpriteDraw::new(799, 178, 559, 62, 112, 0));
        }
        let kid_img = if self.kids_crying { 384 } else { 794 };
        for &(kx, ky) in &Self::KIDS_COORDS {
            out.push(SpriteDraw::new(kid_img, kx, ky, 67, 62, 0));
        }
        for pop in &self.active_pops {
            let idx = ((pop.elapsed * 6.0) as usize).min(Self::POP_FRAMES.len() - 1);
            out.push(SpriteDraw::new(
                Self::POP_FRAMES[idx],
                pop.x,
                pop.y,
                90,
                90,
                0,
            ));
        }
        if self.arrow_visible {
            out.push(SpriteDraw::new(787, 819, 566, 78, 56, 0));
        }
        if self.controls_visible {
            out.push(SpriteDraw::new(646, 530, 588, 128, 80, 0));
        }
        let header_img = match self.phase {
            1 => [790, 791][((self.elapsed * 12.0) as usize) % 2],
            2 => 801,
            _ => 783,
        };
        out.push(SpriteDraw::new(header_img, 231, 10, -5, 0, 0).locked());
        out.push(SpriteDraw::new(636, 0, 0, 0, 0, 1).locked());
        let border_img = [650, 651][((self.elapsed * 1.2) as usize) % 2];
        out.push(
            SpriteDraw::new(border_img, 0, 0, 0, 0, 1)
                .with_alpha(self.border_alpha)
                .locked(),
        );
        if self.jumpscare_active {
            let idx =
                ((self.jumpscare_elapsed * 36.0) as usize).min(FOXY_JUMPSCARE_FRAMES.len() - 1);
            out.push(SpriteDraw::new(FOXY_JUMPSCARE_FRAMES[idx], 0, 0, 0, 0, 2).locked());
        }
        out
    }
}

// ============================================================================
// Minigame 4: SAVETHEM (`frame_19 "8bit"`, 5x5 Room Grid)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhantomKind {
    Right,
    Down,
    Up,
}

#[derive(Clone, Debug)]
pub struct SaveThem {
    pub room_v: u8,
    pub room_h: u8,
    pub pupp: u8,
    pub spawn: u8,
    pub hit_x: i32,
    pub hit_y: i32,
    pub dir: Direction,
    pub blocked: [bool; 4], // up, down, right, left
    pub controls_visible: bool,
    pub letter: u8,
    pub man_active: bool,
    pub man_x: i32,
    pub man_y: i32,
    pub gf_corner: Option<u8>,
    pub gf_touched: bool,
    pub gf_ticks: u8,
    pub mangle_x: i32,
    pub mangle_dir_right: bool,
    pub mangle_steps: u8,
    pub phantom: Option<(PhantomKind, i32, i32, u8)>,
    pub finished: Option<ScreenId>,
    pub scanline_y: [i32; 3],
    pub scanline_alpha: [f32; 4],
    rng: FusionRng,
    accum: f64,
    elapsed: f64,
    move_timer: f64,
    barrier_timer: f64,
    letter_timer: f64,
    man_move_timer: f64,
    mangle_timer: f64,
    phantom_timer: f64,
    ending_timer: f64,
    scan250_timer: f64,
    scan100_timer: f64,
    scan500_timer: f64,
    bg_audio_started: bool,
    leave_right_roll: u8,
    events: Vec<Event>,
}

impl SaveThem {
    const OUTER_WALLS: [Rect; 8] = [
        Rect::new(-2, -8, 310, 88),
        Rect::new(-2, 680, 310, 88),
        Rect::new(714, -8, 310, 88),
        Rect::new(716, 682, 310, 88),
        Rect::new(-2, 80, 102, 134),
        Rect::new(-2, 550, 102, 134),
        Rect::new(926, 79, 102, 134),
        Rect::new(926, 550, 102, 134),
    ];

    const BARRIER_UP: Rect = Rect::new(308, -8, 408, 88);
    const BARRIER_DOWN: Rect = Rect::new(308, 684, 408, 88);
    const BARRIER_LEFT: Rect = Rect::new(4, 213, 96, 342);
    const BARRIER_RIGHT: Rect = Rect::new(927, 213, 96, 342);

    const LEAVE_TOP_X: i32 = 499;
    const LEAVE_TOP_Y: i32 = -1;

    const VOICE_SAMPLES: [&'static str; 8] = ["S2", "A2", "V2", "E2", "T2", "H2", "E2", "M2"];

    pub fn new(seed: u16) -> Self {
        let mut rng = FusionRng::new(seed);
        let _gf_unused = rng.random(100) + 1;
        let spawn = rng.random(4) as u8;
        let (room_h, room_v, pupp, hit_x, hit_y) = match spawn {
            1 => (1, 3, 1, 638, 396),
            2 => (3, 4, 2, 388, 396),
            3 => (2, 5, 2, 503, 365),
            _ => (1, 2, 0, 503, 365), // Editor defaults: horizontal=1, vertical=2
        };
        let mut game = Self {
            room_v,
            room_h,
            pupp,
            spawn,
            hit_x,
            hit_y,
            dir: Direction::Right,
            blocked: [false; 4],
            controls_visible: true,
            letter: 0,
            man_active: false,
            man_x: 0,
            man_y: 0,
            gf_corner: None,
            gf_touched: false,
            gf_ticks: 0,
            mangle_x: 447,
            mangle_dir_right: true,
            mangle_steps: 0,
            phantom: None,
            finished: None,
            scanline_y: [-46, -48, -26],
            // Fusion initial inkEffectValue: scanline=75, scanline2=100, scanline3=100, Active2=112 (out of 128)
            scanline_alpha: [
                1.0 - 75.0 / 128.0,
                1.0 - 100.0 / 128.0,
                1.0 - 100.0 / 128.0,
                1.0 - 112.0 / 128.0,
            ],
            rng,
            accum: 0.0,
            elapsed: 0.0,
            move_timer: 0.0,
            barrier_timer: 0.0,
            letter_timer: 0.0,
            man_move_timer: 0.0,
            mangle_timer: 0.0,
            phantom_timer: 0.0,
            ending_timer: 0.0,
            scan250_timer: 0.0,
            scan100_timer: 0.0,
            scan500_timer: 0.0,
            bg_audio_started: false,
            leave_right_roll: 0,
            events: Vec::new(),
        };
        game.enter_room();
        game.start_bg_audio();
        game
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn start_bg_audio(&mut self) {
        if !self.man_active && !self.bg_audio_started {
            self.bg_audio_started = true;
            self.events.push(Event::StopAll);
            self.events.push(Event::Sample {
                sample: "ComputerInteriorLong_EVL02_14",
                channel: 2,
                looped: false,
            });
            self.events.push(Event::ChannelVolume {
                channel: 2,
                volume: 50,
            });
            self.events.push(Event::Sample {
                sample: "ComputerInteriorLong_EVL02_14",
                channel: 2,
                looped: true,
            });
        }
    }

    /// Room barrier visibility `(up, down, left, right)` from Groups 18-31.
    pub const fn room_barriers(v: u8, h: u8) -> (bool, bool, bool, bool) {
        match (v, h) {
            (1, 4) => (true, false, true, true),
            (2, 1) => (true, true, true, false),
            (2, 2) => (true, false, false, false),
            (2, 3) => (true, true, false, false),
            (2, 4) => (false, false, false, true),
            (3, 1) => (true, true, true, false),
            (3, 3) => (true, true, false, true),
            (3, 4) => (false, false, true, false),
            (3, 5) => (true, true, false, true),
            (4, 1) => (true, true, true, false),
            (4, 3) => (true, true, false, true),
            (4, 4) => (false, true, true, true),
            (5, 2) => (false, true, true, true),
            _ => (false, false, false, false),
        }
    }

    fn enter_room(&mut self) {
        self.man_active = false;
        self.bg_audio_started = false;
        self.gf_touched = false;
        self.gf_ticks = 0;

        let maker = (self.rng.random(100) + 1) as u8;
        self.gf_corner = if (1..=4).contains(&maker) {
            Some(maker)
        } else {
            None
        };

        self.phantom = match (self.room_v, self.room_h) {
            (2, 2) | (2, 3) | (3, 4) => Some((
                PhantomKind::Right,
                Self::LEAVE_TOP_X + 231,
                Self::LEAVE_TOP_Y + 377,
                0,
            )),
            (2, 4) => Some((
                PhantomKind::Down,
                Self::LEAVE_TOP_X + 35,
                Self::LEAVE_TOP_Y + 477,
                0,
            )),
            (3, 2) if self.pupp >= 1 => Some((
                PhantomKind::Up,
                Self::LEAVE_TOP_X + 9,
                Self::LEAVE_TOP_Y + 231,
                0,
            )),
            (4, 2) if self.pupp >= 2 => Some((
                PhantomKind::Up,
                Self::LEAVE_TOP_X + 9,
                Self::LEAVE_TOP_Y + 231,
                0,
            )),
            _ => None,
        };
    }

    fn room_obstacle_rects(&self) -> Vec<Rect> {
        let mut rects = Vec::with_capacity(10);
        match (self.room_v, self.room_h) {
            (3, 1) | (4, 1) => {
                for dy in [191, 411] {
                    Self::push_party_table(
                        &mut rects,
                        Self::LEAVE_TOP_X - 181,
                        Self::LEAVE_TOP_Y + dy,
                    );
                }
            }
            (3, 3) | (4, 3) | (2, 4) => {
                for dy in [191, 411] {
                    Self::push_party_table(
                        &mut rects,
                        Self::LEAVE_TOP_X + 223,
                        Self::LEAVE_TOP_Y + dy,
                    );
                }
            }
            (5, 2) => {
                let x = Self::LEAVE_TOP_X + 163 - 193;
                let y = Self::LEAVE_TOP_Y + 505 - 148;
                rects.push(Rect::new(x + 180, y, 125, 120));
                rects.push(Rect::new(x, y + 120, 355, 120));
                rects.push(Rect::new(x + 15, y + 240, 15, 67));
                rects.push(Rect::new(x + 324, y + 240, 15, 67));
            }
            (1, 4) => {
                let x = Self::LEAVE_TOP_X + 25 - 310;
                let y = Self::LEAVE_TOP_Y + 297 - 251;
                rects.push(Rect::new(x + 100, y, 440, 120));
                rects.push(Rect::new(x + 56, y + 120, 562, 120));
                rects.push(Rect::new(x, y + 240, 626, 146));
            }
            (3, 5) => {
                let x = Self::LEAVE_TOP_X + 205 - 212;
                let y = Self::LEAVE_TOP_Y + 401 - 120;
                rects.push(Rect::new(x + 60, y, 306, 48));
                rects.push(Rect::new(x, y + 48, 426, 48));
                rects.push(Rect::new(x + 78, y + 96, 270, 157));
            }
            _ => {}
        }
        rects
    }

    fn push_party_table(rects: &mut Vec<Rect>, cx: i32, cy: i32) {
        let x = cx - 176;
        let y = cy - 89;
        rects.push(Rect::new(x + 29, y, 276, 24));
        rects.push(Rect::new(x, y + 24, 355, 120));
        rects.push(Rect::new(x + 15, y + 144, 15, 76));
        rects.push(Rect::new(x + 325, y + 144, 15, 76));
    }

    fn feeler_rect(&self, dir: Direction) -> Rect {
        match dir {
            Direction::Up => Rect::from_pos_hot(self.hit_x + 1, self.hit_y - 61, 94, 62, 47, 31),
            Direction::Down => Rect::from_pos_hot(self.hit_x - 1, self.hit_y + 63, 94, 62, 47, 31),
            Direction::Right => {
                Rect::from_pos_hot(self.hit_x + 79, self.hit_y - 3, 58, 102, 29, 51)
            }
            Direction::Left => Rect::from_pos_hot(self.hit_x - 83, self.hit_y + 3, 58, 102, 29, 51),
        }
    }

    fn dir_blocked(&self, dir: Direction, obstacles: &[Rect]) -> bool {
        let idx = match dir {
            Direction::Up => 0,
            Direction::Down => 1,
            Direction::Right => 2,
            Direction::Left => 3,
        };
        if self.blocked[idx] {
            return true;
        }
        let feeler = self.feeler_rect(dir);
        Self::OUTER_WALLS.iter().any(|&w| feeler.overlaps(w))
            || obstacles.iter().any(|&o| feeler.overlaps(o))
    }

    fn you_cant_rect(&self) -> Option<(Rect, bool)> {
        match (self.room_v, self.room_h) {
            (4, 1) => Some((
                Rect::from_pos_hot(
                    Self::LEAVE_TOP_X - 1,
                    Self::LEAVE_TOP_Y + 617,
                    81,
                    105,
                    40,
                    52,
                ),
                false,
            )),
            (1, 4) | (4, 4) => Some((
                Rect::from_pos_hot(
                    Self::LEAVE_TOP_X - 305,
                    Self::LEAVE_TOP_Y + 601,
                    81,
                    105,
                    40,
                    52,
                ),
                false,
            )),
            (3, 5) => Some((
                Rect::from_pos_hot(
                    Self::LEAVE_TOP_X - 1,
                    Self::LEAVE_TOP_Y + 617,
                    81,
                    105,
                    40,
                    52,
                ),
                true,
            )),
            (2, 3) => Some((
                Rect::from_pos_hot(
                    Self::LEAVE_TOP_X + 337,
                    Self::LEAVE_TOP_Y + 607,
                    81,
                    105,
                    40,
                    52,
                ),
                true,
            )),
            _ => None,
        }
    }

    fn gf_pos(corner: u8) -> (i32, i32) {
        match corner {
            1 => (Self::LEAVE_TOP_X - 191, Self::LEAVE_TOP_Y + 267),
            2 => (Self::LEAVE_TOP_X + 205, Self::LEAVE_TOP_Y + 257),
            3 => (Self::LEAVE_TOP_X - 227, Self::LEAVE_TOP_Y + 577),
            _ => (Self::LEAVE_TOP_X + 219, Self::LEAVE_TOP_Y + 575),
        }
    }

    pub fn step(&mut self, dt: f64, input: InputState) {
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.accum += dt.max(0.0);
        while self.accum + 1e-9 >= STEP {
            self.accum -= STEP;
            self.step_tick(input);
            if self.finished.is_some() {
                break;
            }
        }
    }

    pub fn step_tick(&mut self, input: InputState) {
        if self.finished.is_some() {
            return;
        }
        if input.escape {
            self.events.push(Event::ExitApplication);
            return;
        }
        self.elapsed += STEP;

        // Groups 1-10: voice S-A-V-E-T-H-E-M every 3.00s
        self.letter_timer += STEP;
        while self.letter_timer + 1e-9 >= 3.0 {
            self.letter_timer -= 3.0;
            self.letter += 1;
            if self.letter == 9 {
                self.letter = 1;
            }
            if (1..=8).contains(&self.letter) {
                self.events.push(Event::Sample {
                    sample: Self::VOICE_SAMPLES[(self.letter - 1) as usize],
                    channel: 1,
                    looped: false,
                });
            }
        }

        // Group 104: controls hide at 5.00s
        if self.elapsed + 1e-9 >= 5.0 {
            self.controls_visible = false;
        }

        // Groups 49-53: barrier overlap flags reset every 0.10s and checked against visible barriers
        self.barrier_timer += STEP;
        while self.barrier_timer + 1e-9 >= 0.10 {
            self.barrier_timer -= 0.10;
            self.blocked = [false; 4];
        }
        let (up_b, down_b, left_b, right_b) = Self::room_barriers(self.room_v, self.room_h);
        if up_b && self.feeler_rect(Direction::Up).overlaps(Self::BARRIER_UP) {
            self.blocked[0] = true;
        }
        if down_b
            && self
                .feeler_rect(Direction::Down)
                .overlaps(Self::BARRIER_DOWN)
        {
            self.blocked[1] = true;
        }
        if right_b
            && self
                .feeler_rect(Direction::Right)
                .overlaps(Self::BARRIER_RIGHT)
        {
            self.blocked[2] = true;
        }
        if left_b
            && self
                .feeler_rect(Direction::Left)
                .overlaps(Self::BARRIER_LEFT)
        {
            self.blocked[3] = true;
        }

        // Groups 13-16: W/S/D/A movement every 0.20s by 20 px
        let obstacles = self.room_obstacle_rects();
        self.move_timer += STEP;
        while self.move_timer + 1e-9 >= 0.20 {
            self.move_timer -= 0.20;
            if input.up && !self.dir_blocked(Direction::Up, &obstacles) {
                self.hit_y -= 20;
                self.dir = Direction::Up;
            }
            if input.down && !self.dir_blocked(Direction::Down, &obstacles) {
                self.hit_y += 20;
                self.dir = Direction::Down;
            }
            if input.right && !self.dir_blocked(Direction::Right, &obstacles) {
                self.hit_x += 20;
                self.dir = Direction::Right;
            }
            if input.left && !self.dir_blocked(Direction::Left, &obstacles) {
                self.hit_x -= 20;
                self.dir = Direction::Left;
            }
        }

        // Groups 32-35: room exits
        let hit_rect = Rect::from_pos_hot(self.hit_x, self.hit_y, 62, 62, 31, 31);
        let leave_right = Rect::from_pos_hot(1023, 377, 70, 330, 35, 165);
        let leave_left = Rect::from_pos_hot(-1, 369, 70, 330, 35, 165);
        let leave_top = Rect::from_pos_hot(499, -1, 466, 78, 233, 39);
        let leave_bottom = Rect::from_pos_hot(525, 771, 466, 78, 233, 39);

        if hit_rect.overlaps(leave_right) {
            self.room_h = self.room_h.saturating_add(1);
            self.hit_x = 142;
            self.hit_y = 377;
            self.controls_visible = false;
            self.leave_right_roll = (self.rng.random(100) + 1) as u8;
            self.enter_room();
            if self.leave_right_roll == 1 {
                self.leave_right_roll = 0;
                self.man_active = true;
                self.man_x = Self::LEAVE_TOP_X + 283;
                self.man_y = Self::LEAVE_TOP_Y + 375;
            }
            self.start_bg_audio();
        } else if hit_rect.overlaps(leave_left) {
            self.room_h = self.room_h.saturating_sub(1);
            self.hit_x = 879;
            self.hit_y = 369;
            self.controls_visible = false;
            self.enter_room();
            self.start_bg_audio();
        } else if hit_rect.overlaps(leave_top) {
            self.room_v = self.room_v.saturating_sub(1);
            self.hit_x = Self::LEAVE_TOP_X;
            self.hit_y = 664;
            self.controls_visible = false;
            self.enter_room();
            self.start_bg_audio();
        } else if hit_rect.overlaps(leave_bottom) {
            self.room_v = self.room_v.saturating_add(1);
            self.hit_x = 525;
            self.hit_y = 122;
            self.controls_visible = false;
            self.enter_room();
            self.start_bg_audio();
        }

        // Groups 67-70: Mangle paces +/-10 px every 0.50s x15 in (4,4)
        self.mangle_timer += STEP;
        while self.mangle_timer + 1e-9 >= 0.50 {
            self.mangle_timer -= 0.50;
            self.mangle_steps += 1;
            self.mangle_x += if self.mangle_dir_right { 10 } else { -10 };
            if self.mangle_steps >= 15 {
                self.mangle_steps = 0;
                self.mangle_dir_right = !self.mangle_dir_right;
            }
        }

        // Groups 90-95: Phantom movement every 0.50s by 50 px, destroyed after >10 steps
        if let Some((kind, px, py, steps)) = &mut self.phantom {
            self.phantom_timer += STEP;
            let mut remove = false;
            while self.phantom_timer + 1e-9 >= 0.50 {
                self.phantom_timer -= 0.50;
                match kind {
                    PhantomKind::Right => *px += 50,
                    PhantomKind::Down => *py += 50,
                    PhantomKind::Up => *py -= 50,
                }
                *steps += 1;
                if *steps > 10 {
                    remove = true;
                    break;
                }
            }
            if remove {
                self.phantom = None;
            }
        }

        // Groups 71-76: Golden Freddy touch & 30-tick disappearance
        if let Some(corner) = self.gf_corner {
            let (gx, gy) = Self::gf_pos(corner);
            let gf_rect = Rect::from_pos_hot(gx, gy, 222, 155, 100, 106);
            if [
                Direction::Up,
                Direction::Down,
                Direction::Right,
                Direction::Left,
            ]
            .into_iter()
            .any(|d| self.feeler_rect(d).overlaps(gf_rect))
            {
                self.gf_touched = true;
            }
            if self.gf_touched {
                self.gf_ticks += 1;
                if self.gf_ticks >= 30 {
                    self.gf_corner = None;
                }
            }
        }

        // Group 106: Purple Guy moves (-20, 0) every 0.10s
        if self.man_active {
            self.man_move_timer += STEP;
            while self.man_move_timer + 1e-9 >= 0.10 {
                self.man_move_timer -= 0.10;
                self.man_x -= 20;
            }
        }

        // Groups 36-38: scanlines
        self.scan500_timer += STEP;
        while self.scan500_timer + 1e-9 >= 0.50 {
            self.scan500_timer -= 0.50;
            let i = (self.rng.random(BLIP_SPOT_Y.len() as u32)) as usize;
            self.scanline_y[2] = BLIP_SPOT_Y[i];
        }
        self.scan250_timer += STEP;
        while self.scan250_timer + 1e-9 >= 0.25 {
            self.scan250_timer -= 0.25;
            self.scanline_alpha[0] = trans_to_alpha(200 + self.rng.random(100));
            self.scanline_alpha[1] = trans_to_alpha(225 + self.rng.random(25));
            self.scanline_alpha[2] = trans_to_alpha(225 + self.rng.random(25));
        }
        self.scan100_timer += STEP;
        while self.scan100_timer + 1e-9 >= 0.10 {
            self.scan100_timer -= 0.10;
            self.scanline_alpha[3] = trans_to_alpha(225 + self.rng.random(50));
        }

        // Groups 103, 107, 108: Endings!
        let active_rect = Rect::from_pos_hot(self.hit_x + 1, self.hit_y + 1, 200, 200, 99, 100);
        if self.man_active {
            let man_rect = Rect::from_pos_hot(self.man_x, self.man_y, 161, 271, 80, 135);
            if active_rect.overlaps(man_rect) {
                self.finished = Some(ScreenId::MinigameCrash);
                self.events
                    .push(Event::FinishToFrame(ScreenId::MinigameCrash));
                return;
            }
        }
        if let Some((yc_rect, _)) = self.you_cant_rect() {
            if active_rect.overlaps(yc_rect) {
                self.finished = Some(ScreenId::MinigameEnd);
                self.events
                    .push(Event::FinishToFrame(ScreenId::MinigameEnd));
                return;
            }
        }
        self.ending_timer += STEP;
        while self.ending_timer + 1e-9 >= 30.0 {
            self.ending_timer -= 30.0;
            if self.rng.random(3) == 1 {
                self.finished = Some(ScreenId::MinigameEnd);
                self.events
                    .push(Event::FinishToFrame(ScreenId::MinigameEnd));
                break;
            }
        }
    }

    pub fn render_sprites(&self) -> Vec<SpriteDraw> {
        let mut out = Vec::with_capacity(32);
        // Layer 0: scanlines, blood, checker, phantoms, you cant, man
        out.push(
            SpriteDraw::new(645, 478, self.scanline_y[0], 517, 15, 0)
                .with_alpha(self.scanline_alpha[0]),
        );
        out.push(
            SpriteDraw::new(647, 500, self.scanline_y[1], 517, 36, 0)
                .with_alpha(self.scanline_alpha[1]),
        );
        out.push(
            SpriteDraw::new(649, -49, self.scanline_y[2], 0, 16, 0)
                .with_alpha(self.scanline_alpha[2]),
        );
        match (self.room_v, self.room_h) {
            (2, 2) | (2, 3) | (3, 5) => out.push(SpriteDraw::new(663, 0, 0, 0, 0, 0)),
            (2, 4) | (3, 2) | (3, 4) | (4, 2) => out.push(SpriteDraw::new(662, 0, 0, 0, 0, 0)),
            _ => {}
        }
        match (self.room_v, self.room_h) {
            (1, 4) => out.push(SpriteDraw::new(380, 316, 468, 197, 80, 0)),
            (3, 3) | (3, 5) => out.push(SpriteDraw::new(380, 711, 468, 197, 80, 0)),
            (3, 4) => {
                out.push(SpriteDraw::new(380, 316, 308, 197, 80, 0));
                out.push(SpriteDraw::new(380, 711, 468, 197, 80, 0));
            }
            (4, 2) => out.push(SpriteDraw::new(380, 316, 308, 197, 80, 0)),
            _ => {}
        }
        if let Some((_, px, py, _)) = self.phantom {
            out.push(SpriteDraw::new(675, px, py, 72, 115, 0));
        }
        if let Some((yc_rect, _)) = self.you_cant_rect() {
            out.push(SpriteDraw::new(
                673,
                yc_rect.x + 40,
                yc_rect.y + 52,
                40,
                52,
                0,
            ));
        }
        if self.man_active {
            out.push(SpriteDraw::new(671, self.man_x, self.man_y, 80, 135, 0));
        }

        // Layer 1: walls, barriers, props, Freddy, controls
        for w in Self::OUTER_WALLS {
            let img = if w.w == 310 { 639 } else { 640 };
            out.push(SpriteDraw::new(img, w.x, w.y, 0, 0, 1));
        }
        let (up_b, down_b, left_b, right_b) = Self::room_barriers(self.room_v, self.room_h);
        if up_b {
            out.push(SpriteDraw::new(641, 308, -8, 0, 0, 1));
        }
        if down_b {
            out.push(SpriteDraw::new(641, 308, 684, 0, 0, 1));
        }
        if left_b {
            out.push(SpriteDraw::new(642, 4, 213, 0, 0, 1));
        }
        if right_b {
            out.push(SpriteDraw::new(642, 927, 213, 0, 0, 1));
        }
        if (self.room_v, self.room_h) == (2, 1) {
            out.push(SpriteDraw::new(656, 184, 524, 67, 77, 1));
            out.push(SpriteDraw::new(657, 280, 288, 69, 103, 1));
            out.push(SpriteDraw::new(658, 832, 190, 110, 104, 1));
        }
        if matches!((self.room_v, self.room_h), (2, 3) | (4, 2) | (2, 4)) {
            out.push(SpriteDraw::new(659, 492, 362, 376, 261, 1));
        }
        match (self.room_v, self.room_h) {
            (3, 1) | (4, 1) => {
                for dy in [191, 411] {
                    out.push(SpriteDraw::new(
                        652,
                        Self::LEAVE_TOP_X - 181,
                        Self::LEAVE_TOP_Y + dy,
                        176,
                        89,
                        1,
                    ));
                }
            }
            (3, 3) | (4, 3) | (2, 4) => {
                for dy in [191, 411] {
                    out.push(SpriteDraw::new(
                        652,
                        Self::LEAVE_TOP_X + 223,
                        Self::LEAVE_TOP_Y + dy,
                        176,
                        89,
                        1,
                    ));
                }
            }
            (5, 2) => out.push(SpriteDraw::new(
                655,
                Self::LEAVE_TOP_X + 163,
                Self::LEAVE_TOP_Y + 505,
                193,
                148,
                1,
            )),
            (1, 4) => out.push(SpriteDraw::new(
                660,
                Self::LEAVE_TOP_X + 25,
                Self::LEAVE_TOP_Y + 297,
                310,
                251,
                1,
            )),
            (3, 5) => out.push(SpriteDraw::new(
                664,
                Self::LEAVE_TOP_X + 205,
                Self::LEAVE_TOP_Y + 401,
                212,
                120,
                1,
            )),
            _ => {}
        }
        if (self.room_v, self.room_h) == (4, 4) {
            let idx = ((self.elapsed * 3.0) as usize) % 2;
            let img = if self.mangle_dir_right {
                [665, 666][idx]
            } else {
                [667, 668][idx]
            };
            out.push(SpriteDraw::new(img, self.mangle_x, 514, 130, 66, 1));
        }
        if let Some(corner) = self.gf_corner {
            let (gx, gy) = Self::gf_pos(corner);
            let img = if self.gf_touched { 670 } else { 669 };
            out.push(SpriteDraw::new(img, gx, gy, 100, 106, 1));
        }
        let freddy_idx = ((self.elapsed * 3.0) as usize) % 2;
        let freddy_img = match self.dir {
            Direction::Right => [245, 597][freddy_idx],
            Direction::Up => [598, 605][freddy_idx],
            Direction::Left => [618, 633][freddy_idx],
            Direction::Down => [634, 635][freddy_idx],
        };
        out.push(SpriteDraw::new(
            freddy_img,
            self.hit_x + 1,
            self.hit_y + 1,
            99,
            100,
            1,
        ));
        if self.controls_visible {
            out.push(SpriteDraw::new(
                646,
                self.hit_x,
                self.hit_y + 63 - 269,
                128,
                80,
                1,
            ));
        }

        // Layer 2: CRT border & flicker
        out.push(SpriteDraw::new(636, 0, 0, 0, 0, 2));
        let border_img = [650, 651][((self.elapsed * 10.0) as usize) % 2];
        out.push(SpriteDraw::new(border_img, 0, 0, 0, 0, 2).with_alpha(self.scanline_alpha[3]));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_bitmasks_match_fusion() {
        assert_eq!(Direction::Right.bitmask(), 1);
        assert_eq!(Direction::Up.bitmask(), 256);
        assert_eq!(Direction::Left.bitmask(), 65_536);
        assert_eq!(Direction::Down.bitmask(), 16_777_216);
    }

    #[test]
    fn dream_cutscene_pan_boot_and_night_variants() {
        // Initial boot (cine == 0) jumps to ErrorErr ("error 2", h=14) at 33s
        let mut boot = DreamCutscene::new(1, 0, 7);
        let init_events = boot.drain_events();
        assert!(init_events.contains(&Event::StopAll));
        assert!(init_events.contains(&Event::Sample {
            sample: "Scary_Space_B",
            channel: 1,
            looped: true,
        }));
        boot.step(33.0, Some(100.0), false);
        assert_eq!(boot.finished, Some(ScreenId::ErrorErr));
        let ev = boot.drain_events();
        assert!(ev.contains(&Event::Sample {
            sample: "Robot",
            channel: 4,
            looped: false,
        }));
        assert!(ev.contains(&Event::Sample {
            sample: "staticend2",
            channel: 4,
            looped: false,
        }));
        assert!(ev.contains(&Event::FinishToFrame(ScreenId::ErrorErr)));

        // Night 4 (cine > 0): looking left reveals Golden Freddy and jumps to ErrorItsMe
        let mut n4 = DreamCutscene::new(4, 1, 7);
        assert_eq!(n4.chica_sequence(), 13);
        assert_eq!(n4.bonnie_sequence(), 13);
        n4.step(5.0, Some(100.0), false);
        assert_eq!(n4.follow_x, DreamCutscene::FOLLOW_MIN_X);
        assert!(n4.yellow_visible);
        n4.step(28.0, None, false);
        assert_eq!(n4.finished, Some(ScreenId::ErrorItsMe));

        // Night 5 Puppet tracks follow_x by +/-3 px/tick
        let mut n5 = DreamCutscene::new(5, 1, 7);
        let start_px = n5.puppet_x;
        n5.step_tick(None);
        assert_eq!(n5.puppet_x, start_px - 3);
    }

    #[test]
    fn minigame_load_rotation_and_crash_screens() {
        let cases = [
            (0, 1, ScreenId::SaveThem8Bit),
            (1, 2, ScreenId::Minigame1TakeCake),
            (2, 3, ScreenId::Minigame2GiveGifts),
            (3, 4, ScreenId::SaveThem8Bit),
            (4, 5, ScreenId::Minigame3FoxyGo),
            (5, 0, ScreenId::SaveThem8Bit),
        ];
        for (start_turn, next_turn, target) in cases {
            let mut loader = MinigameLoad::new(start_turn, 1);
            assert_eq!(loader.step(1.0), None);
            assert_eq!(loader.turn, next_turn);
            assert_eq!(loader.step(1.0), Some(target));
        }

        let mut crash = MinigameCrash::new(1);
        assert!(crash.you_cant_visible);
        assert!(!crash.step(0.5));
        assert!(!crash.you_cant_visible);
        assert!(crash.step(0.5));
        assert!(crash.drain_events().contains(&Event::ExitApplication));
    }

    #[test]
    fn take_cake_movement_voice_and_purple_guy_ending() {
        let mut g = TakeCake::new(123);
        let _ = g.drain_events();
        let right = InputState {
            right: true,
            ..InputState::default()
        };
        // Steps every 10 ticks during first 20s; D moves (+15, +1)
        for _ in 0..10 {
            g.step_tick(right);
        }
        assert_eq!(g.bear_x, 548);
        assert_eq!(g.bear_y, 460);
        assert!(!g.controls_visible);

        // Feeding an impatient kid resets alt0 and plays cake2
        g.kids[0].alt0 = 12;
        g.bear_x = g.kids[0].x;
        g.bear_y = g.kids[0].y;
        g.step_tick(InputState::default());
        assert_eq!(g.kids[0].alt0, 0);
        assert!(g.drain_events().contains(&Event::Sample {
            sample: "cake2",
            channel: 3,
            looped: false,
        }));

        // Run past 20s (car arrives) + 15*0.5s + 18*1s -> start_fading -> Puppet jumpscare
        for _ in 0..(60 * 60) {
            g.step_tick(InputState::default());
            if g.finished.is_some() {
                break;
            }
        }
        let ev = g.drain_events();
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Sample {
                sample: "S2",
                channel: 1,
                looped: false
            }
        )));
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Sample {
                sample: "Xscream2",
                channel: 1,
                looped: false
            }
        )));
        assert_eq!(g.finished, Some(ScreenId::MinigameEnd));
    }

    #[test]
    fn give_gifts_give_life_full_progression() {
        let mut g = GiveGiftsGiveLife::new(9);
        let _ = g.drain_events();
        // Move to each of the 4 heads in Phase 1
        for h in GiveGiftsGiveLife::HEADS {
            g.bear_x = h.x;
            g.bear_y = h.y;
            g.step_tick(InputState::default());
        }
        assert_eq!(g.gifts_count, 4);
        assert!(!g.phase_give_life);
        assert_eq!(g.score_digits[1], 4);

        // Touch center -> phase 2
        g.bear_x = 526;
        g.bear_y = 388;
        g.step_tick(InputState::default());
        assert!(g.phase_give_life);

        // Give life to all 4 -> triggers Golden Freddy jumpscare on 4th
        for h in GiveGiftsGiveLife::HEADS {
            g.bear_x = h.x;
            g.bear_y = h.y;
            g.step_tick(InputState::default());
        }
        assert_eq!(g.heads_count, 4);
        assert!(g.child5_visible);
        assert!(g.jumpscare_active);

        g.step(1.0, InputState::default());
        assert_eq!(g.finished, Some(ScreenId::MinigameEnd));
        let ev = g.drain_events();
        assert!(ev.contains(&Event::Sample {
            sample: "effect3",
            channel: 3,
            looped: false,
        }));
        assert!(ev.contains(&Event::Sample {
            sample: "Xscream2",
            channel: 1,
            looped: false,
        }));
    }

    #[test]
    fn foxy_go_go_go_three_cycles_and_jumpscare() {
        let mut g = FoxyGoGoGo::new(77);
        let _ = g.drain_events();
        assert_eq!(g.phase, 0);
        // 5s Get Ready! -> phase 1
        g.step(5.0, InputState::default());
        assert_eq!(g.phase, 1);

        // Walk right into trigger party (1304, 393) -> phase 2 -> fireworks -> cycle 1
        g.bear_x = 1304;
        g.bear_y = 393;
        g.step_tick(InputState::default());
        assert_eq!(g.phase, 2);
        assert_eq!(g.camera_x, 916);

        g.step(7.0, InputState::default());
        assert_eq!(g.cycles, 1);
        assert_eq!(g.phase, 0);

        // Cycle 1 -> Cycle 2
        g.step(5.0, InputState::default());
        g.bear_x = 1304;
        g.bear_y = 393;
        g.step_tick(InputState::default());
        g.step(7.0, InputState::default());
        assert_eq!(g.cycles, 2);
        assert!(g.man_visible);
        assert!(g.kids_crying);

        // Cycle 2 -> Wait 5s -> trigger party 2 (1462, 391) -> Withered Foxy jumpscare
        g.step(5.0, InputState::default());
        assert_eq!(g.phase, 1);
        g.bear_x = 1462;
        g.bear_y = 391;
        g.step_tick(InputState::default());
        assert!(g.jumpscare_active);
        g.step(0.5, InputState::default());
        assert_eq!(g.finished, Some(ScreenId::MinigameEnd));
    }

    #[test]
    fn save_them_spawns_room_transitions_voice_and_endings() {
        let mut g = SaveThem::new(1);
        let _ = g.drain_events();
        assert!((1..=5).contains(&g.room_v));
        assert!((1..=5).contains(&g.room_h));

        // Force Parts & Service (v=2, h=1): up/down/left barriers block movement, right exit opens to (2, 2)
        g.room_v = 2;
        g.room_h = 1;
        g.enter_room();
        assert_eq!(SaveThem::room_barriers(2, 1), (true, true, true, false));
        g.hit_x = 950;
        g.hit_y = 377;
        g.step(
            0.20,
            InputState {
                right: true,
                ..InputState::default()
            },
        );
        assert_eq!((g.room_v, g.room_h), (2, 2));
        assert_eq!(g.hit_x, 142);

        // Touching you cant triggers MinigameEnd
        let mut g_yc = SaveThem::new(3);
        g_yc.room_v = 1;
        g_yc.room_h = 4;
        g_yc.enter_room();
        g_yc.hit_x = 194;
        g_yc.hit_y = 600;
        g_yc.step_tick(InputState::default());
        assert_eq!(g_yc.finished, Some(ScreenId::MinigameEnd));

        // Golden Freddy touch -> 30 ticks -> disappears
        let mut g_gf = SaveThem::new(4);
        g_gf.gf_corner = Some(1);
        g_gf.gf_touched = false;
        g_gf.gf_ticks = 0;
        g_gf.hit_x = SaveThem::gf_pos(1).0;
        g_gf.hit_y = SaveThem::gf_pos(1).1;
        for _ in 0..30 {
            g_gf.step_tick(InputState::default());
        }
        assert_eq!(g_gf.gf_corner, None);

        // Voice spells S-A-V-E-T-H-E-M over 24 seconds
        let mut g_voice = SaveThem::new(5);
        let _ = g_voice.drain_events();
        g_voice.step(24.0, InputState::default());
        let ev = g_voice.drain_events();
        for letter in ["S2", "A2", "V2", "E2", "T2", "H2", "E2", "M2"] {
            assert!(ev.contains(&Event::Sample {
                sample: letter,
                channel: 1,
                looped: false,
            }));
        }

        // Purple Guy collision triggers MinigameCrash (f22 "load")
        let mut g_crash = SaveThem::new(2);
        g_crash.man_active = true;
        g_crash.man_x = 500;
        g_crash.man_y = 365;
        g_crash.hit_x = 500;
        g_crash.hit_y = 365;
        g_crash.step_tick(InputState::default());
        assert_eq!(g_crash.finished, Some(ScreenId::MinigameCrash));
    }

    #[test]
    fn minigame_initial_crt_scanline_alphas_match_fusion_ink_values() {
        for s in TakeCake::new(1).render_sprites() {
            if matches!(s.image, 649 | 650 | 651 | 691) {
                assert!(
                    s.alpha <= 0.25,
                    "TakeCake img {} alpha={}",
                    s.image,
                    s.alpha
                );
            }
        }
        for s in GiveGiftsGiveLife::new(1).render_sprites() {
            if matches!(s.image, 650 | 651) {
                assert!((s.alpha - 0.125).abs() < 1e-6);
            }
        }
        for s in FoxyGoGoGo::new(1).render_sprites() {
            if matches!(s.image, 650 | 651) {
                assert!((s.alpha - 0.125).abs() < 1e-6);
            }
        }
        for s in SaveThem::new(1).render_sprites() {
            if matches!(s.image, 645 | 647 | 649 | 650 | 651) {
                assert!(
                    s.alpha <= 0.42,
                    "SaveThem img {} alpha={}",
                    s.image,
                    s.alpha
                );
            }
        }
    }
}
