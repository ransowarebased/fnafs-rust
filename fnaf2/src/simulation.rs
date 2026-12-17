//! Deterministic 60 Hz FNAF 2 game simulation, independent of rendering/audio.
//!
//! Reconstructed 1:1 from extracted Clickteam Fusion Frame 3 ("Frame 1", 751
//! event groups) and Frame 4 ("static") dumps. RNG is isolated via
//! [`crate::rng::FusionRng`] and every group reference (`G1`..`G751`) maps
//! directly to the verified Fusion event dump.

use crate::rng::FusionRng;

/// Fixed 60 Hz simulation step duration in seconds.
pub const STEP: f64 = 1.0 / 60.0;

/// Virtual viewport width (`1024x768`) inside the `1600x768` office frame.
pub const VIEWPORT_WIDTH: f32 = 1024.0;
pub const FRAME_WIDTH: f32 = 1600.0;
pub const MAX_PAN_X: f32 = FRAME_WIDTH - VIEWPORT_WIDTH;

/// Number of camera feeds (`CAM 01` through `CAM 12`).
pub const CAMERA_COUNT: u8 = 12;

/// Total ticks in a 6-hour night (`6 * 70s * 60Hz = 25200` ticks = 420s).
pub const NIGHT_TICKS: u64 = 6 * 70 * 60;

const FLIP_UP_TICKS: u8 = 13; // 11 frames @ speed 90 (54 fps)
const FLIP_DOWN_TICKS: u8 = 22; // 11 frames @ speed 50 (30 fps)
const MASK_DOWN_TICKS: u8 = 12; // 9 frames @ speed 75 (45 fps)
const MASK_UP_TICKS: u8 = 15; // 11 frames @ speed 75 (45 fps)

/// High-level simulation status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Jumpscared(Killer),
    CrashExit,
}

/// All 10 jumpscare killers plus Shadow Bonnie's crash exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Killer {
    WitheredFreddy,
    WitheredBonnie,
    WitheredChica,
    WitheredFoxy,
    ToyBonnie,
    ToyChica,
    ToyFreddy,
    Mangle,
    Puppet,
    GoldenFreddy,
    ShadowBonnie,
}

impl Killer {
    /// Fusion `"being attacked by"` counter value (`0` for Shadow Bonnie crash).
    pub const fn id(self) -> u8 {
        match self {
            Self::WitheredFreddy => 1,
            Self::WitheredBonnie => 2,
            Self::WitheredChica => 3,
            Self::WitheredFoxy => 4,
            Self::ToyBonnie => 5,
            Self::ToyChica => 6,
            Self::ToyFreddy => 7,
            Self::Mangle => 8,
            Self::Puppet => 9,
            Self::GoldenFreddy => 12,
            Self::ShadowBonnie => 0,
        }
    }

    /// Fusion `"attack animation"` sequence ID (`G440`..`G449`).
    pub const fn animation(self) -> u16 {
        match self {
            Self::WitheredFreddy => 12,
            Self::WitheredBonnie => 13,
            Self::WitheredChica => 14,
            Self::WitheredFoxy => 15,
            Self::ToyBonnie => 16,
            Self::ToyChica => 17,
            Self::ToyFreddy => 18,
            Self::Mangle => 19,
            Self::Puppet => 20,
            Self::GoldenFreddy => 21,
            Self::ShadowBonnie => 0,
        }
    }

    /// Exact number of 60 Hz ticks before jumpscare completion (`G451`..`G458`).
    pub const fn duration_ticks(self) -> u32 {
        match self {
            // Looping animations terminate at attack_animation.alt[0] >= 40 (G451).
            Self::WitheredFreddy | Self::WitheredChica | Self::ToyFreddy => 40,
            // One-shot animations terminate on animation finish (G452..G458).
            Self::WitheredBonnie => 32, // 16f @ 30 fps (speed 50)
            Self::WitheredFoxy => 24,   // 14f @ 36 fps (speed 60)
            Self::ToyBonnie => 26,      // 13f @ 30 fps (speed 50)
            Self::ToyChica => 33,       // 13f @ 24 fps (speed 40)
            Self::Mangle => 32,         // 16f @ 30 fps (speed 50)
            Self::Puppet => 30,         // 15f @ 30 fps (speed 50)
            Self::GoldenFreddy => 33,   // 13f @ 24 fps (speed 40)
            Self::ShadowBonnie => 0,
        }
    }

    /// Duration in seconds.
    pub const fn duration(self) -> f64 {
        self.duration_ticks() as f64 * STEP
    }

    /// Converts a Fusion `"being attacked by"` counter ID into a [`Killer`].
    pub const fn from_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(Self::WitheredFreddy),
            2 => Some(Self::WitheredBonnie),
            3 => Some(Self::WitheredChica),
            4 => Some(Self::WitheredFoxy),
            5 => Some(Self::ToyBonnie),
            6 => Some(Self::ToyChica),
            7 => Some(Self::ToyFreddy),
            8 => Some(Self::Mangle),
            9 => Some(Self::Puppet),
            12 => Some(Self::GoldenFreddy),
            _ => None,
        }
    }
}

/// Freddy mask state (`mask.alt[0]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskState {
    Off = 0,
    PuttingOn = 1,
    On = 2,
    TakingOff = 3,
}

/// Camera monitor state (`flip panel button.alt[0]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonitorState {
    Closed = 0,
    Opening = 1,
    Open = 2,
    Closing = 3,
}

/// Spatial zones in Frame 3 (`cam 01`..`cam 12`, hallway, office, attack box).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Cam(u8),
    HallStage1,
    HallStage2,
    InOffice,
    GotYouBox,
}

impl Zone {
    fn in_hear_footsteps(self, actor: Actor) -> bool {
        match self {
            Self::Cam(1..=4) | Self::HallStage1 | Self::HallStage2 => true,
            Self::InOffice => matches!(
                actor,
                Actor::WitheredBonnie
                    | Actor::WitheredFoxy
                    | Actor::ToyBonnie
                    | Actor::Mangle
                    | Actor::BalloonBoy
                    | Actor::Puppet
            ),
            _ => false,
        }
    }

    fn in_close_by(self) -> bool {
        matches!(
            self,
            Self::Cam(1 | 2 | 5 | 6) | Self::HallStage2 | Self::InOffice | Self::GotYouBox
        )
    }

    fn in_hall_movement(self) -> bool {
        matches!(self, Self::HallStage1 | Self::HallStage2)
    }
}

/// All tracked moving entities in Frame 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    WitheredFreddy = 0,
    WitheredBonnie = 1,
    WitheredChica = 2,
    WitheredFoxy = 3,
    ToyFreddy = 4,
    ToyBonnie = 5,
    ToyChica = 6,
    Mangle = 7,
    BalloonBoy = 8,
    Puppet = 9,
    PaperPals = 10,
}

const ACTOR_COUNT: usize = 11;

/// Per-animatronic movement state matching Fusion alterable values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActorState {
    pub zone: Zone,
    /// `alt[0]`: `0` idle, `1` opportunity rolled, `2` ready to step.
    pub move_flag: u8,
    /// `alt[1]`: camera-flash / retreat cooldown ticks.
    pub cooldown: u32,
    /// `alt[2]`: 10-tick post-activation disruption window.
    pub moved_ticks: u8,
}

/// Events emitted by the simulation for the audio/presentation host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Sample(&'static str),
    StopAll,
    PlayChannel {
        sample: &'static str,
        channel: u8,
        volume: u8,
        looped: bool,
    },
    ChannelVolume {
        channel: u8,
        volume: u8,
    },
    StopChannel {
        channel: u8,
    },
    ExitApplication,
    Win,
    JumpscareFinished,
}

/// Custom Night AI tuple in Fusion counter order (`objInfo 181..190`):
/// `[Freddy, Bonnie, Chica, Foxy, BB, ToyFreddy, ToyBonnie, ToyChica, Mangle, GoldenFreddy]`.
pub type CustomAi = [u8; 10];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AudioCache {
    ch2_buzzlight: u8,
    ch3_static: u8,
    ch6_fan: u8,
    ch8_breaths: u8,
    ch9_stare: u8,
    ch13_music_box: u8,
    ch16_garble: u8,
    ch30_popstatic: u8,
    ch31_with_s2: u8,
}

#[derive(Clone, Copy, Debug, Default)]
struct OneShots {
    night_init: bool,
    hour_applied: [bool; 7],
    danger_init: bool,
    blackout_done: bool,
    freddy_under_table: bool,
    jumpscare_started: bool,
    won: bool,
    bb_office_hi: bool,
    puppet_left_cam11: bool,
    cam_disruption_blip: bool,
    hall_movement: [bool; 6],
    footsteps: [bool; 9],
    vent_enter: [bool; 6],
    close_by: bool,
}

/// Complete deterministic 60 Hz FNAF 2 night simulation.
#[derive(Clone, Debug)]
pub struct Game {
    pub night: u8,
    pub status: Status,
    /// `0` = 12 AM, `1..=5` = 1..5 AM, `6` = 6 AM.
    pub hour: u8,
    pub am_seconds: u32,
    pub battery_life: i32,
    pub battery_max: i32,
    pub ticks: u64,
    pub jumpscare: Option<Killer>,
    pub jumpscare_ticks: u32,
    pub jumpscare_finished: bool,
    pub puppet_kill: bool,

    /// Active AI levels (post-clamping: `<=15`, W.Foxy `<=17`, GF `<=10`).
    pub ai: [u8; 12],
    pub actors: [ActorState; ACTOR_COUNT],

    /// `0` = office, `1..=12` = CAM 01..12.
    pub viewing: u8,
    pub last_viewed: u8,
    /// Last camera `"your view"` was positioned on (`1..=12`).
    pub your_view_cam: u8,
    pub monitor_state: MonitorState,
    pub mask_state: MaskState,
    pub flip_locked: bool,
    pub drop_everything: bool,
    pub camera_disruption_ticks: u32,
    pub blip_triggered: bool,

    /// Office horizontal camera center (`500.0..=1100.0`).
    pub office_camera_x: f32,
    /// Panning camera X for CAM 07..12 (`392.0..=1205.0`).
    pub cam_follow_x: f32,
    cam_follow_dir: f32,

    pub lit: bool,
    pub viewing_hall_light: bool,
    pub vent_lights: [bool; 2],
    pub hall_movement_ticks: u32,
    pub office_occupied: bool,
    pub decide_path: u8,

    /// Music Box (`0..=2000`, initial `2000`).
    pub music_box: i32,
    pub music_pause: u32,
    pub puppet_stage: u8,
    pub puppet_dir: u8,

    /// Withered Foxy hallway counters.
    pub foxy_pressure: i32,
    pub foxy_flash_ticks: u32,

    /// Blackout sequence state.
    pub in_danger: bool,
    pub time_allowed: i32,
    pub time_left: i32,
    pub got_you_stage: u8,
    pub check_and_move: bool,
    pub blackout_ticks: u32,
    pub blackout_alpha_roll: u32,
    pub blackout_fade_ticks: u32,
    pub toy_bonnie_slide_active: bool,
    pub toy_bonnie_slide_ticks: u32,

    /// Office / vent / Mangle / BB timers.
    pub wfreddy_office_cam_secs: u32,
    pub tbonnie_office_saw_open: bool,
    pub tchica_office_secs: u32,
    pub mangle_deferred: u8,
    pub mangle_ready_kill: bool,
    pub bb_deferred: u8,
    pub mask_patience: [u32; 3], // [ToyChica, Mangle, BalloonBoy]

    /// Golden Freddy & Yellowbear.
    pub golden_hall_active: bool,
    pub golden_hall_ticks: u32,
    pub golden_in_box: bool,
    pub yellowbear_visible: bool,
    pub yellowbear_dismissed: bool,

    /// Easter eggs & cosmetic/persistent flags.
    pub random_image: u32,
    pub blackout_easter_timer: u32,
    pub jj_visible: bool,
    pub rwqfsfasxc_visible: bool,
    pub static_alpha: u8,
    pub static_band_offset: u8,
    pub static_visible_roll: u8,
    pub static_puppet_ticks: u32,
    pub static_puppet_armed: bool,
    pub static_puppet_alpha: u8,
    pub play_voice: [bool; 6],
    pub mute_call_visible: bool,
    pub call_muted: bool,
    pub plushies: [bool; 10],
    pub halloween: bool,
    pub demo_mode: u8,

    // Internal simulation state.
    rng: FusionRng,
    accumulator: f64,
    flip_anim_ticks: u8,
    mask_anim_ticks: u8,
    flip_down_rolled_shadow: bool,
    jumpscare_shake_ticks: u32,
    flashlight_held: bool,
    flashlight_just_pressed: bool,
    vent_light_held: [bool; 2],
    vent_light_just_pressed: [bool; 2],
    winding_held: bool,
    cursor_x: f32,
    cursor_y: f32,
    timer_490ms: f64,
    timer_110ms: f64,
    cam_sfx_vent: u8,
    cam_sfx_walk: u8,
    cam_sfx_metal: u8,
    cam_sfx_bb: u8,
    puppet_music_played: bool,
    close_by_flag: bool,
    audio: AudioCache,
    oneshots: OneShots,
    events: Vec<Event>,
}

impl Game {
    /// Creates a new deterministic night simulation.
    ///
    /// `night` is clamped to `>= 1` (`1..=6` standard nights, `7` Custom Night).
    /// `custom_ai` maps `[Freddy, Bonnie, Chica, Foxy, BB, ToyFreddy, ToyBonnie, ToyChica, Mangle, GoldenFreddy]`.
    pub fn new(night: u8, seed: u64, custom_ai: CustomAi) -> Self {
        let night = night.max(1);
        let battery_max = match night {
            1 => 7000,
            2 => 6000,
            3 => 5000,
            4 => 4000,
            _ => 3000,
        };
        let time_allowed = match night {
            1 => 100,
            2 => 80,
            3 => 60,
            4 => 55,
            5 | 6 => 50,
            _ => 45,
        };
        let default_cam = if night == 7 { 10 } else { 9 };
        let mut g = Self {
            night,
            status: Status::Playing,
            hour: 0,
            am_seconds: 0,
            battery_life: battery_max,
            battery_max,
            ticks: 0,
            jumpscare: None,
            jumpscare_ticks: 0,
            jumpscare_finished: false,
            puppet_kill: false,
            ai: [0; 12],
            actors: [
                ActorState {
                    zone: Zone::Cam(8),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(8),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(8),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(8),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(9),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(9),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(9),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(12),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(10),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(11),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
                ActorState {
                    zone: Zone::Cam(4),
                    move_flag: 0,
                    cooldown: 0,
                    moved_ticks: 0,
                },
            ],
            viewing: 0,
            last_viewed: 0,
            your_view_cam: default_cam,
            monitor_state: MonitorState::Closed,
            mask_state: MaskState::Off,
            flip_locked: true,
            drop_everything: false,
            camera_disruption_ticks: 0,
            blip_triggered: false,
            office_camera_x: 500.0,
            cam_follow_x: 392.0,
            cam_follow_dir: 1.0,
            lit: false,
            viewing_hall_light: false,
            vent_lights: [false; 2],
            hall_movement_ticks: 0,
            office_occupied: false,
            decide_path: 1,
            music_box: 2000,
            music_pause: 0,
            puppet_stage: 0,
            puppet_dir: 1,
            foxy_pressure: 0,
            foxy_flash_ticks: 0,
            in_danger: false,
            time_allowed,
            time_left: 0,
            got_you_stage: 0,
            check_and_move: false,
            blackout_ticks: 0,
            blackout_alpha_roll: 0,
            blackout_fade_ticks: 0,
            toy_bonnie_slide_active: false,
            toy_bonnie_slide_ticks: 0,
            wfreddy_office_cam_secs: 0,
            tbonnie_office_saw_open: false,
            tchica_office_secs: 0,
            mangle_deferred: 0,
            mangle_ready_kill: false,
            bb_deferred: 0,
            mask_patience: [0; 3],
            golden_hall_active: false,
            golden_hall_ticks: 0,
            golden_in_box: false,
            yellowbear_visible: false,
            yellowbear_dismissed: false,
            random_image: 0,
            blackout_easter_timer: 0,
            jj_visible: false,
            rwqfsfasxc_visible: false,
            static_alpha: 125,
            static_band_offset: 0,
            static_visible_roll: 0,
            static_puppet_ticks: 0,
            static_puppet_armed: false,
            static_puppet_alpha: 0,
            play_voice: [false; 6],
            mute_call_visible: false,
            call_muted: false,
            plushies: [false; 10],
            halloween: false,
            demo_mode: 0,
            rng: FusionRng::new(seed as u16),
            accumulator: 0.0,
            flip_anim_ticks: 0,
            mask_anim_ticks: 0,
            flip_down_rolled_shadow: false,
            jumpscare_shake_ticks: 0,
            flashlight_held: false,
            flashlight_just_pressed: false,
            vent_light_held: [false; 2],
            vent_light_just_pressed: [false; 2],
            winding_held: false,
            cursor_x: 512.0,
            cursor_y: 384.0,
            timer_490ms: 0.0,
            timer_110ms: 0.0,
            cam_sfx_vent: 0,
            cam_sfx_walk: 0,
            cam_sfx_metal: 0,
            cam_sfx_bb: 0,
            puppet_music_played: false,
            close_by_flag: false,
            audio: AudioCache {
                ch2_buzzlight: 0,
                ch3_static: 0,
                ch6_fan: 40,
                ch8_breaths: 0,
                ch9_stare: 0,
                ch13_music_box: 0,
                ch16_garble: 0,
                ch30_popstatic: 0,
                ch31_with_s2: 0,
            },
            oneshots: OneShots::default(),
            events: Vec::new(),
        };

        // G31, G576, G704: startup ambient channels and initial volumes.
        g.play_channel("In_The_Depths_C", 1, 50, true);
        g.play_channel("buzzlight", 2, 0, true);
        g.play_channel("CMPTR_Low_Tech_Stat", 3, 0, true);
        g.play_channel("fansound", 6, 40, true);
        g.play_channel("deepbreaths", 8, 0, true);
        g.play_channel("stare", 9, 0, true);
        g.play_channel("Music_Box_Melody_Playful", 13, 0, true);
        g.play_channel("elec garble", 16, 0, true);
        g.play_channel("popstatic", 30, 0, true);
        g.play_channel("With_S2", 31, 0, true);
        for (ch, vol) in [(21, 60), (7, 50), (4, 50), (19, 50), (15, 50), (14, 50)] {
            g.channel_volume(ch, vol);
        }

        // G644: Paperpals AI = (Random(100) + 1) / 100.
        g.ai[Actor::PaperPals as usize] = ((g.random(100) + 1) / 100) as u8;
        // G637..643: Sockpuppet AI.
        g.ai[Actor::Puppet as usize] = match night {
            1 => 1,
            2 => 5,
            3 => 8,
            4 => 9,
            5 => 10,
            _ => 15,
        };
        g.apply_initial_ai(custom_ai);
        g.random_image = g.random(1000);
        g.oneshots.night_init = true;
        g.oneshots.hour_applied[0] = true;
        g
    }

    fn apply_initial_ai(&mut self, custom_ai: CustomAi) {
        if self.night == 7 {
            self.ai[Actor::WitheredFreddy as usize] = custom_ai[0];
            self.ai[Actor::WitheredBonnie as usize] = custom_ai[1];
            self.ai[Actor::WitheredChica as usize] = custom_ai[2];
            self.ai[Actor::WitheredFoxy as usize] = custom_ai[3];
            self.ai[Actor::BalloonBoy as usize] = custom_ai[4];
            self.ai[Actor::ToyFreddy as usize] = custom_ai[5];
            self.ai[Actor::ToyBonnie as usize] = custom_ai[6];
            self.ai[Actor::ToyChica as usize] = custom_ai[7];
            self.ai[Actor::Mangle as usize] = custom_ai[8];
            self.ai[11] = custom_ai[9]; // Golden Freddy
        } else {
            match self.night {
                3 => {
                    self.ai[Actor::WitheredBonnie as usize] = 1;
                    self.ai[Actor::BalloonBoy as usize] = 1;
                    self.ai[Actor::WitheredChica as usize] = 1;
                    self.ai[Actor::WitheredFoxy as usize] = 2;
                    let _ = self.random(1000); // G521 (clamped to 0 by G626)
                }
                4 => {
                    self.ai[Actor::Mangle as usize] = 5;
                    self.ai[Actor::BalloonBoy as usize] = 3;
                    self.ai[Actor::WitheredFoxy as usize] = 7;
                    self.ai[Actor::WitheredBonnie as usize] = 1;
                    let _ = self.random(100); // G523 (clamped to 0 by G626)
                }
                5 => {
                    self.ai[Actor::ToyFreddy as usize] = 5;
                    self.ai[Actor::WitheredFreddy as usize] = 2;
                    self.ai[Actor::WitheredBonnie as usize] = 2;
                    self.ai[Actor::WitheredChica as usize] = 2;
                    self.ai[Actor::Mangle as usize] = 1;
                    self.ai[Actor::BalloonBoy as usize] = 5;
                    self.ai[Actor::WitheredFoxy as usize] = 5;
                    let _ = self.random(100); // G525 (clamped to 0 by G626)
                    self.ai[Actor::ToyBonnie as usize] = 2;
                    self.ai[Actor::ToyChica as usize] = 2;
                }
                6 => {
                    self.ai[Actor::WitheredFreddy as usize] = 5;
                    self.ai[Actor::WitheredBonnie as usize] = 5;
                    self.ai[Actor::WitheredChica as usize] = 5;
                    self.ai[Actor::Mangle as usize] = 3;
                    self.ai[Actor::BalloonBoy as usize] = 5;
                    self.ai[Actor::WitheredFoxy as usize] = 10;
                    self.ai[11] = ((self.random(10) + 1) / 10) as u8;
                }
                _ => {}
            }
        }
        self.clamp_ais();
    }

    fn clamp_ais(&mut self) {
        // G626: Golden Freddy AI forced to 0 before Night 6.
        if self.night < 6 {
            self.ai[11] = 0;
        }
        // G651..652, G678..685: per-tick AI ceiling clamps.
        for idx in [
            Actor::WitheredFreddy as usize,
            Actor::WitheredBonnie as usize,
            Actor::WitheredChica as usize,
            Actor::ToyFreddy as usize,
            Actor::ToyBonnie as usize,
            Actor::ToyChica as usize,
            Actor::Mangle as usize,
            Actor::BalloonBoy as usize,
        ] {
            self.ai[idx] = self.ai[idx].min(15);
        }
        self.ai[Actor::WitheredFoxy as usize] = self.ai[Actor::WitheredFoxy as usize].min(17);
        self.ai[11] = self.ai[11].min(10);
    }

    fn random(&mut self, upper: u32) -> u32 {
        self.rng.random(upper)
    }

    /// Returns and clears all queued audio/frame events since the previous drain.
    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn play_channel(&mut self, sample: &'static str, channel: u8, volume: u8, looped: bool) {
        self.events.push(Event::PlayChannel {
            sample,
            channel,
            volume,
            looped,
        });
    }

    fn channel_volume(&mut self, channel: u8, volume: u8) {
        self.events.push(Event::ChannelVolume { channel, volume });
    }

    /// Elapsed simulation time in seconds.
    pub fn elapsed(&self) -> f64 {
        self.ticks as f64 * STEP
    }

    /// Display clock hour (`12` at midnight, `1..=6` thereafter).
    pub fn display_hour(&self) -> u8 {
        if self.hour == 0 {
            12
        } else {
            self.hour
        }
    }

    /// Office horizontal scroll offset (`0.0..=576.0`) inside the `1600x768` frame.
    pub fn office_pan_x(&self) -> f32 {
        let shake = if matches!(self.status, Status::Jumpscared(_)) {
            // G480: camera follow 2 path #1 ([+9, -20, +10] @ spd 100 = 12.5 px/tick).
            match self.jumpscare_shake_ticks % 4 {
                0 => 9.0,
                1 => -11.0,
                2 => -1.0,
                _ => 0.0,
            }
        } else {
            0.0
        };
        (self.office_camera_x + shake - VIEWPORT_WIDTH * 0.5).clamp(0.0, MAX_PAN_X)
    }

    /// Camera view horizontal scroll offset (`0.0..=576.0`, `0.0` on Cams 1..6).
    pub fn camera_pan_x(&self) -> f32 {
        if self.viewing <= 6 {
            0.0
        } else {
            (self.cam_follow_x - VIEWPORT_WIDTH * 0.5).clamp(0.0, MAX_PAN_X)
        }
    }

    /// Whether Balloon Boy is inside the office (`got you box`), jamming lights.
    pub fn bb_in_office_box(&self) -> bool {
        self.actors[Actor::BalloonBoy as usize].zone == Zone::GotYouBox
    }

    /// Whether the monitor signal-out overlay should be shown (`G467..469`).
    pub fn signal_out(&self) -> bool {
        self.viewing > 0 && self.camera_disruption_ticks > 0
    }

    /// Whether Puppet's warning triangle is visible (`G507..514`, `G608`), returning
    /// `None` if hidden, `Some(false)` for slow (<=400), `Some(true)` for fast (<=200).
    pub fn music_warning_fast(&self) -> Option<bool> {
        if self.actors[Actor::Puppet as usize].zone != Zone::Cam(11) || self.music_box > 400 {
            return None;
        }
        Some(self.music_box <= 200)
    }

    /// Updates cursor coordinates in `1024x768` screen space and pointer state.
    pub fn set_pointer(&mut self, x: f32, y: f32, left_down: bool, left_clicked: bool) {
        self.cursor_x = x;
        self.cursor_y = y;
        if self.status != Status::Playing {
            return;
        }

        // G154: "button reset" (15..1013, 415..667) clears flip panel lockout.
        if (15.0..=1013.0).contains(&x) && (415.0..=667.0).contains(&y) {
            self.flip_locked = false;
        }

        // Hover zones for monitor & mask (G147, G162, G477, G478).
        if (496.0..=1040.0).contains(&x) && (691.0..=765.0).contains(&y) {
            self.try_open_monitor_from_hover();
        }
        if (-54.0..=490.0).contains(&x) && (693.0..=767.0).contains(&y) {
            self.try_put_on_mask_from_hover();
        }
        if (-48.0..=1038.0).contains(&x) && (695.0..=769.0).contains(&y) {
            self.try_drop_from_hover();
        }

        // World-space click/hold zones (left/right vent lights, nose honk).
        let world_x = x + self.office_pan_x();
        let in_left = (105.0..=197.0).contains(&world_x) && (361.0..=502.0).contains(&y);
        let in_right = (1395.0..=1487.0).contains(&world_x) && (359.0..=500.0).contains(&y);
        self.set_vent_light(0, left_down && in_left);
        self.set_vent_light(1, left_down && in_right);
        if left_clicked {
            if in_left
                && self.viewing == 0
                && self.mask_state == MaskState::Off
                && self.bb_in_office_box()
            {
                self.vent_light_just_pressed[0] = true;
            }
            if in_right
                && self.viewing == 0
                && self.mask_state == MaskState::Off
                && self.bb_in_office_box()
            {
                self.vent_light_just_pressed[1] = true;
            }
            if self.viewing == 0
                && (148.0..=159.0).contains(&world_x)
                && (162.0..=173.0).contains(&y)
            {
                self.honk();
            }
            if self.mute_call_visible && (172.0..=293.0).contains(&x) && (42.0..=73.0).contains(&y)
            {
                self.mute_call();
            }
            if self.viewing > 0 {
                for (idx, (bx0, bx1, by0, by1)) in CAMERA_BUTTON_BOXES.iter().enumerate() {
                    if (*bx0..=*bx1).contains(&x) && (*by0..=*by1).contains(&y) {
                        self.select_camera((idx + 1) as u8);
                        break;
                    }
                }
            }
        }

        let in_music =
            self.viewing == 11 && (357.0..=513.0).contains(&x) && (566.0..=631.0).contains(&y);
        self.set_winding(left_down && in_music);
    }

    fn try_open_monitor_from_hover(&mut self) {
        if self.monitor_state == MonitorState::Closed
            && !self.flip_locked
            && self.mask_state == MaskState::Off
            && !self.in_danger
            && self.jumpscare.is_none()
        {
            self.begin_open_monitor();
        }
    }

    fn try_put_on_mask_from_hover(&mut self) {
        if self.mask_state == MaskState::Off
            && !self.flip_locked
            && self.viewing == 0
            && self.jumpscare.is_none()
        {
            self.begin_put_on_mask();
        }
    }

    fn try_drop_from_hover(&mut self) {
        if !self.flip_locked
            && self.mask_state == MaskState::Off
            && self.monitor_state == MonitorState::Open
        {
            self.drop_everything = true;
            self.apply_drop_everything();
        }
        if !self.flip_locked
            && self.mask_state == MaskState::On
            && self.viewing == 0
            && !self.in_danger
        {
            self.drop_everything = true;
            self.apply_drop_everything();
        }
    }

    /// Semantic monitor toggle (ignores hover debounce `flip_locked` for keyboard/test control).
    pub fn toggle_monitor(&mut self) {
        if self.status != Status::Playing || self.jumpscare.is_some() {
            return;
        }
        if self.monitor_state == MonitorState::Closed
            && self.mask_state == MaskState::Off
            && !self.in_danger
        {
            self.begin_open_monitor();
        } else if self.monitor_state == MonitorState::Open && self.mask_state == MaskState::Off {
            self.drop_everything = true;
            self.apply_drop_everything();
        }
    }

    /// Semantic Freddy mask toggle (ignores hover debounce `flip_locked` for keyboard/test control).
    pub fn toggle_mask(&mut self) {
        if self.status != Status::Playing || self.jumpscare.is_some() {
            return;
        }
        if self.mask_state == MaskState::Off
            && self.viewing == 0
            && self.monitor_state == MonitorState::Closed
        {
            self.begin_put_on_mask();
        } else if self.mask_state == MaskState::On && self.viewing == 0 && !self.in_danger {
            self.drop_everything = true;
            self.apply_drop_everything();
        }
    }

    fn begin_open_monitor(&mut self) {
        self.monitor_state = MonitorState::Opening;
        self.flip_anim_ticks = FLIP_UP_TICKS;
        self.flip_locked = true;
        self.play_channel("STEREO_CASSETTE__90097704", 7, 50, false);
    }

    fn begin_put_on_mask(&mut self) {
        self.mask_state = MaskState::PuttingOn;
        self.mask_anim_ticks = MASK_DOWN_TICKS;
        self.flip_locked = true;
        self.play_channel("FENCING_43_GEN-HDF10954", 7, 50, false);
    }

    fn apply_drop_everything(&mut self) {
        if !self.drop_everything {
            return;
        }
        if self.monitor_state == MonitorState::Open {
            self.monitor_state = MonitorState::Closing;
            self.flip_anim_ticks = FLIP_DOWN_TICKS;
            self.flip_down_rolled_shadow = false;
            self.flip_locked = true;
            self.viewing = 0;
            self.play_channel("STEREO_CASSETTE__90097701", 7, 50, false);
        }
        if self.mask_state == MaskState::On {
            self.mask_state = MaskState::TakingOff;
            self.mask_anim_ticks = MASK_UP_TICKS;
            self.flip_locked = true;
            self.play_channel("FENCING_42_GEN-HDF10953", 7, 50, false);
        }
        self.drop_everything = false;
    }

    /// Selects camera `1..=12` when the monitor is open (`G4..G15`).
    pub fn select_camera(&mut self, cam: u8) {
        if self.status != Status::Playing || self.viewing == 0 || !(1..=CAMERA_COUNT).contains(&cam)
        {
            return;
        }
        self.viewing = cam;
        self.your_view_cam = cam;
        self.blip_triggered = true;
        self.emit_blip();
        self.sync_audio_volumes();
    }

    fn emit_blip(&mut self) {
        if self.blip_triggered {
            self.play_channel("COMPUTER_DIGITAL_L2076605", 4, 50, false);
            self.blip_triggered = false;
        }
    }

    /// Sets whether the Ctrl flashlight key is held (`G35..G43`).
    pub fn set_flashlight(&mut self, held: bool) {
        if held && !self.flashlight_held {
            self.flashlight_just_pressed = true;
        }
        self.flashlight_held = held;
    }

    /// Sets whether a vent blindspot light (`0` = left, `1` = right) is held (`G187..G190`).
    pub fn set_vent_light(&mut self, side: usize, held: bool) {
        if side >= 2 {
            return;
        }
        if held && !self.vent_light_held[side] {
            self.vent_light_just_pressed[side] = true;
        }
        self.vent_light_held[side] = held;
    }

    /// Sets whether the Music Box wind button on CAM 11 is held (`G491..G492`).
    pub fn set_winding(&mut self, held: bool) {
        self.winding_held = held;
    }

    /// Clicks the Mute Call button (`G604..G605`).
    pub fn mute_call(&mut self) {
        if self.status != Status::Playing || !self.mute_call_visible {
            return;
        }
        self.mute_call_visible = false;
        self.call_muted = true;
        self.channel_volume(21, 0);
    }

    /// Clicks Freddy's nose on the office poster (`G635`).
    pub fn honk(&mut self) {
        if self.status == Status::Playing && self.viewing == 0 {
            self.play_channel("PartyFavorraspyPart_AC01__3", 15, 50, false);
        }
    }

    /// Original `honk + C + D + NumPlus` immediate win cheat (`G516`).
    pub fn cheat_win(&mut self) {
        if self.status == Status::Playing {
            self.win_night();
        }
    }

    /// Advances the simulation at fixed 60 Hz steps; non-finite or non-positive `dt` is ignored.
    pub fn tick(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.accumulator += dt;
        while self.accumulator + 1e-10 >= STEP {
            self.accumulator -= STEP;
            self.step();
        }
    }

    fn step(&mut self) {
        if matches!(self.status, Status::Won | Status::CrashExit) {
            return;
        }
        if let Status::Jumpscared(killer) = self.status {
            self.jumpscare_ticks += 1;
            self.jumpscare_shake_ticks += 1;
            if !self.jumpscare_finished && self.jumpscare_ticks >= killer.duration_ticks() {
                self.jumpscare_finished = true;
                self.events.push(Event::StopAll);
                self.events.push(Event::JumpscareFinished);
            }
            return;
        }

        self.ticks += 1;
        let tick_490ms = {
            self.timer_490ms += STEP;
            if self.timer_490ms + 1e-9 >= 0.49 {
                self.timer_490ms -= 0.49;
                true
            } else {
                false
            }
        };
        let tick_110ms = {
            self.timer_110ms += STEP;
            if self.timer_110ms + 1e-9 >= 0.11 {
                self.timer_110ms -= 0.11;
                true
            } else {
                false
            }
        };

        // G29, G30, G117: static transparency & band rolls.
        if self.ticks.is_multiple_of(6) {
            self.static_alpha = (self.random(50) + 125) as u8;
            self.static_band_offset = ((self.random(31) / 30) * 50) as u8;
        }
        if tick_490ms {
            self.static_visible_roll = (self.random(5) * 10) as u8;
        }

        // G34: Camera pan for Cams 7..12 (`camera follow`).
        if self.viewing > 4 && self.viewing != 5 && self.viewing != 6 {
            self.cam_follow_x += self.cam_follow_dir * 1.25;
            if self.cam_follow_x >= 1205.0 {
                self.cam_follow_x = 1205.0;
                self.cam_follow_dir = -1.0;
            } else if self.cam_follow_x <= 392.0 {
                self.cam_follow_x = 392.0;
                self.cam_follow_dir = 1.0;
            }
        }

        // G140..145: Office panning via hover zones.
        if self.viewing == 0 && self.jumpscare.is_none() {
            let mut dx = 0.0f32;
            if self.office_camera_x > 500.0 {
                if (-9.0..=367.0).contains(&self.cursor_x)
                    && (27.0..=683.0).contains(&self.cursor_y)
                {
                    dx -= 5.0;
                }
                if (-11.0..=299.0).contains(&self.cursor_x)
                    && (27.0..=683.0).contains(&self.cursor_y)
                {
                    dx -= 5.0;
                }
                if (-11.0..=229.0).contains(&self.cursor_x)
                    && (31.0..=687.0).contains(&self.cursor_y)
                {
                    dx -= 5.0;
                }
            }
            if self.office_camera_x < 1100.0 {
                if (649.0..=1027.0).contains(&self.cursor_x)
                    && (27.0..=683.0).contains(&self.cursor_y)
                {
                    dx += 5.0;
                }
                if (723.0..=1033.0).contains(&self.cursor_x)
                    && (25.0..=681.0).contains(&self.cursor_y)
                {
                    dx += 5.0;
                }
                if (805.0..=1035.0).contains(&self.cursor_x)
                    && (19.0..=675.0).contains(&self.cursor_y)
                {
                    dx += 5.0;
                }
            }
            self.office_camera_x = (self.office_camera_x + dx).clamp(500.0, 1100.0);
        }

        // G35..G43: Flashlight state & BB jam error SFX.
        self.update_flashlight();

        // G186..G190: Vent lights (`0.20s` reset + re-hold, or BB error SFX).
        if self.ticks.is_multiple_of(12) {
            self.vent_lights = [false; 2];
        }
        for side in 0..2 {
            if self.vent_light_just_pressed[side] {
                self.vent_light_just_pressed[side] = false;
                if self.viewing == 0 && self.mask_state == MaskState::Off && self.bb_in_office_box()
                {
                    self.play_channel("error", 12, 50, false);
                }
            }
            if self.vent_light_held[side]
                && self.viewing == 0
                && self.mask_state == MaskState::Off
                && !self.bb_in_office_box()
            {
                self.vent_lights[side] = true;
            }
        }

        // G149..153, G164..166: Monitor & Mask animation progressions.
        self.step_flip_and_mask();

        // G155: Every 0.20s save last_viewed when viewing > 0.
        if self.viewing > 0 && self.ticks.is_multiple_of(12) {
            self.last_viewed = self.viewing;
        }

        // G170: Battery drain (only Ctrl flashlight drains battery).
        if self.lit {
            self.battery_life = (self.battery_life - 1).max(0);
            if self.battery_life <= 0 {
                self.lit = false;
            }
        }

        // G176..177, G267..268: BB and Mangle office -> got you box deferral on flip_animation.
        if self.actors[Actor::BalloonBoy as usize].zone == Zone::InOffice
            && self.monitor_state == MonitorState::Opening
        {
            self.bb_deferred = 1;
        }
        if self.bb_deferred == 1 && self.monitor_state != MonitorState::Opening {
            self.actors[Actor::BalloonBoy as usize].zone = Zone::GotYouBox;
            self.bb_deferred = 2;
        }
        if self.actors[Actor::Mangle as usize].zone == Zone::InOffice
            && self.monitor_state == MonitorState::Opening
        {
            self.mangle_deferred = 1;
        }
        if self.mangle_deferred == 1 && self.monitor_state != MonitorState::Opening {
            self.actors[Actor::Mangle as usize].zone = Zone::GotYouBox;
            self.mangle_deferred = 2;
        }

        // G178..180, G265..266, G304..305: Mask retreats for BB, Mangle, Toy Chica.
        if self.mask_state != MaskState::On {
            self.mask_patience = [0; 3];
        }
        self.step_mask_retreats();

        // G198..208: 5.00s movement opportunity rolls.
        if self.ticks.is_multiple_of(300) {
            self.roll_opportunities();
        }

        // G209..225: Readiness gate (`alt[0]==1 && alt[1]==0 -> alt[0]=2, alt[2]=10`).
        self.step_readiness();

        // G226..238: Cooldown decrements + G231/G233 pre-move cam disruption for Toy Bonnie & Toy Chica.
        for a in &mut self.actors {
            a.cooldown = a.cooldown.saturating_sub(1);
        }
        if self.viewing > 0 {
            for &idx in &[Actor::ToyBonnie as usize, Actor::ToyChica as usize] {
                if self.actors[idx].move_flag == 2
                    && self.actors[idx].zone == Zone::Cam(self.your_view_cam)
                {
                    self.camera_disruption_ticks = 100 + self.random(50);
                }
            }
        }

        // G239..283: Move Withered Freddy/Bonnie/Chica/Foxy, Mangle, Puppet, PaperPals, BB.
        self.step_moves_batch_one();

        // G284: Pre-move cam disruption for Toy Freddy.
        if self.viewing > 0
            && self.actors[Actor::ToyFreddy as usize].move_flag == 2
            && self.actors[Actor::ToyFreddy as usize].zone == Zone::Cam(self.your_view_cam)
        {
            self.camera_disruption_ticks = 100 + self.random(50);
        }

        // G285..300: Move Toy Freddy, Toy Bonnie, Toy Chica.
        self.step_moves_batch_two();

        // G301..312, G355: Active 19 & in_danger triggers.
        self.step_danger_triggers();

        // G315..322: Camera flashlight stun (`alt[1] = 400`, PaperPals `400 - night*50`).
        if self.viewing > 0 && self.lit {
            let cam = self.your_view_cam;
            if cam != 8 {
                for &idx in &[
                    Actor::WitheredFreddy as usize,
                    Actor::WitheredBonnie as usize,
                    Actor::WitheredChica as usize,
                ] {
                    if self.actors[idx].zone == Zone::Cam(cam) {
                        self.actors[idx].cooldown = 400;
                    }
                }
            }
            if cam != 9 {
                for &idx in &[
                    Actor::ToyFreddy as usize,
                    Actor::ToyBonnie as usize,
                    Actor::ToyChica as usize,
                ] {
                    if self.actors[idx].zone == Zone::Cam(cam) {
                        self.actors[idx].cooldown = 400;
                    }
                }
            }
            if cam != 11 && self.actors[Actor::Mangle as usize].zone == Zone::Cam(cam) {
                self.actors[Actor::Mangle as usize].cooldown = 400;
            }
            if self.actors[Actor::PaperPals as usize].zone == Zone::Cam(cam) {
                self.actors[Actor::PaperPals as usize].cooldown =
                    (400i32 - i32::from(self.night) * 50).max(0) as u32;
            }
        }

        // G323..348: moved_ticks (`alt[2]`) countdown, post-move disruption, your_view.alt[1] countdown.
        for a in &mut self.actors {
            a.moved_ticks = a.moved_ticks.saturating_sub(1);
        }
        if self.viewing > 0 {
            for idx in 0..=Actor::PaperPals as usize {
                if self.actors[idx].moved_ticks > 0
                    && self.actors[idx].zone == Zone::Cam(self.your_view_cam)
                {
                    self.camera_disruption_ticks = 100 + self.random(20);
                }
            }
        }
        self.camera_disruption_ticks = self.camera_disruption_ticks.saturating_sub(1);
        let cam_disrupted = self.camera_disruption_ticks > 0 && self.viewing > 0;
        if cam_disrupted && !self.oneshots.cam_disruption_blip {
            self.blip_triggered = true;
            self.emit_blip();
        }
        self.oneshots.cam_disruption_blip = cam_disrupted;

        // G353..354: viewing_hall_light.
        if self.ticks.is_multiple_of(60) {
            self.viewing_hall_light = false;
        }
        if self.viewing == 0 && self.battery_life > 0 && self.lit {
            self.viewing_hall_light = true;
        }

        // G358..371, G608..609, G648: Puppet escape & camera static.
        self.step_puppet_and_static(tick_110ms);

        // G411: Toy Bonnie moves InOffice -> GotYouBox when viewing > 0 and cooldown == 0.
        let tb = Actor::ToyBonnie as usize;
        if self.actors[tb].zone == Zone::InOffice
            && self.viewing > 0
            && self.actors[tb].cooldown == 0
        {
            self.actors[tb].zone = Zone::GotYouBox;
            self.actors[tb].move_flag = 0;
        }

        // G379..420, G667: Blackout sequence.
        self.step_blackout();

        // G421..449, G479: Jumpscare checks.
        self.step_jumpscare_triggers();
        if self.status != Status::Playing {
            return;
        }

        // G470..474: BB audio cues.
        let bb_office = self.actors[Actor::BalloonBoy as usize].zone == Zone::InOffice;
        if bb_office && !self.oneshots.bb_office_hi {
            self.play_channel("echo1", 14, 50, false);
        }
        self.oneshots.bb_office_hi = bb_office;
        self.step_bb_audio();

        // G483..485, G515: Clock (70s/hour, 6 AM win).
        if self.ticks.is_multiple_of(60) {
            self.am_seconds += 1;
            if self.am_seconds >= 70 {
                self.am_seconds = 0;
                self.hour += 1;
                if self.hour >= 6 {
                    self.win_night();
                    return;
                }
            }
        }

        // G491..506, G556, G606..607, G645: Music box wind/unwind.
        self.step_music_box();

        // G517..528: Hourly AI updates & G626/G651/G678 clamps.
        self.step_hourly_ai();

        // G529..555, G584..588: Vent walks, footsteps, Mangle ceiling glitches.
        self.step_footsteps_and_vents();

        // G557..566, G574..575, G589..595: Office occupied, 10s view drops, Mangle kill, decide_path, mask rescue.
        self.step_office_timers(tick_490ms);
        if self.status != Status::Playing {
            return;
        }

        // G596..605: Phone calls at 2.00s and mute auto-hide at 29.00s.
        if self.ticks == 120 && (1..=6).contains(&self.night) {
            let idx = (self.night - 1) as usize;
            if !self.play_voice[idx] {
                self.play_voice[idx] = true;
                self.mute_call_visible = true;
                let sample = match self.night {
                    1 => "call 1b",
                    2 => "call 2b",
                    3 => "call 3b",
                    4 => "call 4b",
                    5 => "call 5b",
                    _ => "call 6b",
                };
                self.play_channel(sample, 21, 60, false);
            }
        }
        if self.ticks == 1740 {
            self.mute_call_visible = false;
        }

        // G610..616: Golden Freddy hallway & yellowbear office.
        self.step_golden_freddy();

        // G617..621, G646..647, G668, G670..677, G686, G694..696: W.Freddy cam timer, Foxy pressure/stun/retreat, hall flash pause.
        self.step_foxy_and_hall_stuns();

        // G627..636: RWQFSFASXC crash / dismiss, random_image roll, blackout_easter_timer, BB laugh.
        self.step_easter_eggs_and_bb_laugh();
        if self.status != Status::Playing {
            return;
        }

        // G649..650: Night 7 Cam 8 & Cam 9 static.
        if self.night == 7 && matches!(self.viewing, 8 | 9) {
            self.camera_disruption_ticks = 5;
        }

        // G664..666: blackout_timer clamp/reset at end of tick.
        if self.blackout_ticks > 0 || self.blackout_fade_ticks > 0 {
            self.blackout_easter_timer = 1;
        } else {
            self.blackout_easter_timer = 0;
        }

        // G697..703: hall_movement cooldown.
        self.step_hall_movement();

        // G705: JJ under desk.
        if self.viewing == 0 && self.random_image == 9 && !self.in_danger {
            self.jj_visible = true;
        } else if self.viewing > 0 || self.in_danger {
            self.jj_visible = false;
        }

        // G720..735: close_by With_S2 ambiance.
        self.step_close_by();

        // G736..743: Toy Bonnie/Toy Chica office timers, BB cam laugh, mask patience.
        self.step_late_timers();

        // G747: Mask forces viewing = 0.
        if self.mask_state == MaskState::On && self.viewing > 0 {
            self.viewing = 0;
        }

        // Apply any queued drop_everything if triggered late (e.g. G562..565).
        self.apply_drop_everything();
        self.emit_blip();
        self.sync_audio_volumes();
    }

    fn update_flashlight(&mut self) {
        if self.flashlight_just_pressed {
            self.flashlight_just_pressed = false;
            if self.battery_life > 0 && !self.in_danger && self.bb_in_office_box() {
                self.play_channel("error", 12, 50, false);
            }
        }
        let allowed = self.flashlight_held
            && self.battery_life > 0
            && !self.in_danger
            && ((self.viewing == 0
                && self.mask_state == MaskState::Off
                && !self.bb_in_office_box())
                || (self.viewing > 0 && self.viewing != 10 && !self.bb_in_office_box())
                || self.viewing == 10);
        if self.battery_life <= 0
            || self.in_danger
            || !self.flashlight_held
            || self.mask_state == MaskState::On
            || (self.bb_in_office_box() && self.viewing != 10)
        {
            self.lit = false;
        } else if allowed {
            self.lit = true;
        }
    }

    fn step_flip_and_mask(&mut self) {
        if self.monitor_state == MonitorState::Opening && self.flip_anim_ticks > 0 {
            self.flip_anim_ticks -= 1;
            if self.flip_anim_ticks == 0 {
                self.monitor_state = MonitorState::Open;
                self.blip_triggered = true;
                if self.last_viewed > 0 {
                    self.viewing = self.last_viewed;
                } else if self.night < 7 {
                    self.viewing = 9;
                    self.your_view_cam = 9;
                } else {
                    self.viewing = 7;
                    self.your_view_cam = 7;
                }
            }
        } else if self.monitor_state == MonitorState::Closing && self.flip_anim_ticks > 0 {
            // G629..630: Shadow Bonnie roll once per flip down (1000000 & 0xffff == 16960).
            if !self.flip_down_rolled_shadow {
                self.flip_down_rolled_shadow = true;
                if self.random(1_000_000) == 1 {
                    self.rwqfsfasxc_visible = true;
                }
            }
            self.flip_anim_ticks -= 1;
            if self.flip_anim_ticks == 0 && self.jumpscare.is_none() {
                self.monitor_state = MonitorState::Closed;
            }
        }

        if self.mask_state == MaskState::PuttingOn && self.mask_anim_ticks > 0 {
            self.mask_anim_ticks -= 1;
            if self.mask_anim_ticks == 0 {
                self.mask_state = MaskState::On;
                self.mask_patience = [0; 3];
            }
        } else if self.mask_state == MaskState::TakingOff && self.mask_anim_ticks > 0 {
            self.mask_anim_ticks -= 1;
            if self.mask_anim_ticks == 0 && self.jumpscare.is_none() {
                self.mask_state = MaskState::Off;
            }
        }
    }

    fn step_mask_retreats(&mut self) {
        if self.mask_state != MaskState::On {
            return;
        }
        // G178, G180: Balloon Boy at InOffice.
        if self.actors[Actor::BalloonBoy as usize].zone == Zone::InOffice {
            let retreat_roll = self.ticks.is_multiple_of(60) && self.random(10) == 1;
            if retreat_roll || self.mask_patience[2] >= 5 {
                self.actors[Actor::BalloonBoy as usize].zone = Zone::Cam(10);
                self.cam_sfx_vent = (self.random(4) + 1) as u8;
                if self.mask_patience[2] >= 5 {
                    self.mask_patience[2] = 0;
                }
            }
        }
        // G265, G266: Mangle at InOffice.
        if self.actors[Actor::Mangle as usize].zone == Zone::InOffice {
            let retreat_roll = self.ticks.is_multiple_of(60) && self.random(10) == 1;
            if retreat_roll || self.mask_patience[1] >= 5 {
                self.actors[Actor::Mangle as usize].move_flag = 0;
                self.actors[Actor::Mangle as usize].zone = Zone::Cam(7);
                self.cam_sfx_vent = (self.random(4) + 1) as u8;
                if self.mask_patience[1] >= 5 {
                    self.mask_patience[1] = 0;
                }
            }
        }
        // G304, G305: Toy Chica at InOffice.
        if self.actors[Actor::ToyChica as usize].zone == Zone::InOffice {
            let retreat_roll = self.ticks.is_multiple_of(60) && self.random(10) == 1;
            if retreat_roll || self.mask_patience[0] >= 5 {
                self.actors[Actor::ToyChica as usize].zone = Zone::Cam(7);
                self.cam_sfx_vent = (self.random(4) + 1) as u8;
                self.tchica_office_secs = 0;
                if self.mask_patience[0] >= 5 {
                    self.mask_patience[0] = 0;
                }
            }
        }
    }

    fn roll_opportunities(&mut self) {
        // G198..200: W.Freddy, W.Bonnie, W.Chica (`Random(20) + 1 <= AI`).
        for idx in [
            Actor::WitheredFreddy as usize,
            Actor::WitheredBonnie as usize,
            Actor::WitheredChica as usize,
        ] {
            if self.random(20) < u32::from(self.ai[idx]) {
                self.actors[idx].move_flag = 1;
            }
        }
        // G201: Golden Freddy (`Random(20) < AI`).
        if self.random(20) < u32::from(self.ai[11])
            && self.viewing > 0
            && !self.yellowbear_visible
            && self.monitor_state != MonitorState::Opening
        {
            self.yellowbear_visible = true;
            self.yellowbear_dismissed = false;
        }
        // G202: W.Foxy (`(Random(21) + Random(5)) - foxy_pressure <= AI`).
        let r21 = self.random(21) as i32;
        let r5 = self.random(5) as i32;
        if (r21 + r5) - self.foxy_pressure <= i32::from(self.ai[Actor::WitheredFoxy as usize]) {
            self.actors[Actor::WitheredFoxy as usize].move_flag = 1;
            self.foxy_pressure = 0;
        }
        // G203..205: Toy Freddy, Toy Bonnie, Toy Chica (`Random(20) + 1 <= AI`).
        for idx in [
            Actor::ToyFreddy as usize,
            Actor::ToyBonnie as usize,
            Actor::ToyChica as usize,
        ] {
            if self.random(20) < u32::from(self.ai[idx]) {
                self.actors[idx].move_flag = 1;
            }
        }
        // G206..207: Mangle, BB (`Random(20) < AI`).
        for idx in [Actor::Mangle as usize, Actor::BalloonBoy as usize] {
            if self.random(20) < u32::from(self.ai[idx]) {
                self.actors[idx].move_flag = 1;
            }
        }
        // G208: PaperPals (`Random(20) + 1 <= AI`).
        let pp = Actor::PaperPals as usize;
        if self.random(20) < u32::from(self.ai[pp]) {
            self.actors[pp].move_flag = 1;
        }
    }

    fn viewed_actor(&self, idx: usize) -> bool {
        self.actors[idx].zone == Zone::Cam(self.your_view_cam)
    }

    fn step_readiness(&mut self) {
        let wf = Actor::WitheredFreddy as usize;
        let wb = Actor::WitheredBonnie as usize;
        let wc = Actor::WitheredChica as usize;
        let wfx = Actor::WitheredFoxy as usize;
        let tf = Actor::ToyFreddy as usize;
        let tb = Actor::ToyBonnie as usize;
        let tc = Actor::ToyChica as usize;
        let mn = Actor::Mangle as usize;
        let bb = Actor::BalloonBoy as usize;
        let pp = Actor::PaperPals as usize;

        // G209..210: Withered Freddy.
        if self.actors[wf].move_flag == 1
            && self.actors[wf].cooldown == 0
            && !self.viewed_actor(wf)
            && (self.night == 7
                || (self.actors[wc].zone != Zone::Cam(8) && self.actors[wb].zone != Zone::Cam(8)))
        {
            self.actors[wf].move_flag = 2;
            self.actors[wf].moved_ticks = 10;
        }
        // G211: Withered Bonnie.
        if self.actors[wb].move_flag == 1 && self.actors[wb].cooldown == 0 && !self.viewed_actor(wb)
        {
            self.actors[wb].move_flag = 2;
            self.actors[wb].moved_ticks = 10;
        }
        // G212..213: Withered Chica.
        if self.actors[wc].move_flag == 1
            && self.actors[wc].cooldown == 0
            && !self.viewed_actor(wc)
            && (self.night == 7 || self.actors[wb].zone != Zone::Cam(8))
        {
            self.actors[wc].move_flag = 2;
            self.actors[wc].moved_ticks = 10;
        }
        // G214: Withered Foxy.
        if self.actors[wfx].move_flag == 1 && self.actors[wfx].cooldown == 0 {
            self.actors[wfx].move_flag = 2;
            self.actors[wfx].moved_ticks = 10;
        }
        // G215..217: Toy Freddy.
        if self.actors[tf].move_flag == 1 && self.actors[tf].cooldown == 0 {
            if self.night == 7 || self.actors[tc].zone != Zone::Cam(9) {
                self.actors[tf].move_flag = 2;
                self.actors[tf].moved_ticks = 10;
            } else {
                self.actors[tf].move_flag = 0;
            }
        }
        // G218: Toy Bonnie.
        if self.actors[tb].move_flag == 1 && self.actors[tb].cooldown == 0 {
            self.actors[tb].move_flag = 2;
            self.actors[tb].moved_ticks = 10;
        }
        // G219..221: Toy Chica.
        if self.actors[tc].move_flag == 1 && self.actors[tc].cooldown == 0 {
            if self.night == 7 || self.actors[tb].zone != Zone::Cam(9) {
                self.actors[tc].move_flag = 2;
                self.actors[tc].moved_ticks = 10;
            } else {
                self.actors[tc].move_flag = 0;
            }
        }
        // G222..223: Mangle.
        if self.actors[mn].move_flag == 1
            && self.actors[mn].cooldown == 0
            && ((self.viewing > 0 && !self.viewed_actor(mn))
                || (self.viewing == 0 && !self.viewing_hall_light))
        {
            self.actors[mn].move_flag = 2;
            self.actors[mn].moved_ticks = 10;
        }
        // G224: Balloon Boy.
        if self.actors[bb].move_flag == 1 && self.actors[bb].cooldown == 0 {
            self.actors[bb].move_flag = 2;
            self.actors[bb].moved_ticks = 10;
        }
        // G225: PaperPals.
        if self.actors[pp].move_flag == 1 && self.actors[pp].cooldown == 0 && !self.viewed_actor(pp)
        {
            self.actors[pp].move_flag = 2;
            self.actors[pp].moved_ticks = 10;
        }
    }

    fn step_moves_batch_one(&mut self) {
        let wf = Actor::WitheredFreddy as usize;
        let wb = Actor::WitheredBonnie as usize;
        let wc = Actor::WitheredChica as usize;
        let wfx = Actor::WitheredFoxy as usize;
        let mn = Actor::Mangle as usize;
        let sp = Actor::Puppet as usize;
        let pp = Actor::PaperPals as usize;
        let bb = Actor::BalloonBoy as usize;

        // G239..244: Withered Freddy.
        if self.actors[wf].move_flag == 2 {
            match self.actors[wf].zone {
                Zone::Cam(8) => {
                    self.actors[wf].move_flag = 0;
                    self.actors[wf].zone = Zone::Cam(7);
                }
                Zone::Cam(7) => {
                    self.actors[wf].move_flag = 0;
                    self.actors[wf].zone = Zone::Cam(3);
                }
                Zone::Cam(3) if !self.viewing_hall_light => {
                    self.actors[wf].move_flag = 0;
                    self.actors[wf].zone = if self.decide_path == 1 {
                        Zone::HallStage2
                    } else {
                        Zone::Cam(7)
                    };
                }
                Zone::HallStage2
                    if self.mask_state == MaskState::On && !self.viewing_hall_light =>
                {
                    self.actors[wf].move_flag = 0;
                    self.actors[wf].zone = Zone::Cam(3);
                    let r = self.random(u32::from(self.night));
                    self.actors[wf].cooldown = 5000u32.saturating_sub(r * 500);
                }
                Zone::HallStage2 if self.viewing > 0 && !self.office_occupied => {
                    self.actors[wf].move_flag = 0;
                    self.actors[wf].zone = Zone::InOffice;
                    self.office_occupied = true;
                }
                _ => {}
            }
        }

        // G245..249: Withered Bonnie.
        if self.actors[wb].move_flag == 2 {
            match self.actors[wb].zone {
                Zone::Cam(8) => {
                    self.actors[wb].move_flag = 0;
                    self.actors[wb].zone = Zone::Cam(7);
                    self.actors[wf].move_flag = 0;
                    self.actors[wc].move_flag = 0;
                }
                Zone::Cam(7) if !self.viewing_hall_light => {
                    self.actors[wb].move_flag = 0;
                    self.actors[wb].zone = Zone::HallStage1;
                }
                Zone::HallStage1 if !self.viewing_hall_light => {
                    self.actors[wb].move_flag = 0;
                    self.actors[wb].zone = Zone::Cam(1);
                }
                Zone::Cam(1) => {
                    self.actors[wb].move_flag = 0;
                    self.actors[wb].zone = Zone::Cam(5);
                }
                Zone::Cam(5) if self.viewing > 0 && !self.in_danger && !self.office_occupied => {
                    self.actors[wb].move_flag = 0;
                    self.actors[wb].zone = Zone::InOffice;
                    self.office_occupied = true;
                }
                _ => {}
            }
        }

        // G250..253: Withered Chica.
        if self.actors[wc].move_flag == 2 {
            match self.actors[wc].zone {
                Zone::Cam(8) => {
                    self.actors[wc].move_flag = 0;
                    self.actors[wc].zone = Zone::Cam(4);
                    self.actors[wf].move_flag = 0;
                }
                Zone::Cam(4) => {
                    self.actors[wc].move_flag = 0;
                    self.actors[wc].zone = Zone::Cam(2);
                }
                Zone::Cam(2) => {
                    self.actors[wc].move_flag = 0;
                    self.actors[wc].zone = Zone::Cam(6);
                    self.cam_sfx_vent = (self.random(4) + 1) as u8;
                }
                Zone::Cam(6) if self.viewing > 0 && !self.in_danger && !self.office_occupied => {
                    self.actors[wc].move_flag = 0;
                    self.actors[wc].zone = Zone::InOffice;
                    self.office_occupied = true;
                }
                _ => {}
            }
        }

        // G254..255: Withered Foxy.
        if self.actors[wfx].move_flag == 2 && !self.viewing_hall_light {
            match self.actors[wfx].zone {
                Zone::Cam(8) => {
                    self.actors[wfx].move_flag = 0;
                    self.actors[wfx].zone = Zone::HallStage1;
                    self.actors[wfx].moved_ticks = 10;
                    self.foxy_pressure = 0;
                }
                Zone::HallStage1 => {
                    self.actors[wfx].move_flag = 0;
                    self.actors[wfx].zone = Zone::GotYouBox;
                }
                _ => {}
            }
        }

        // G256..264: Mangle.
        if self.actors[mn].move_flag == 2 {
            match self.actors[mn].zone {
                Zone::Cam(12) => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = Zone::Cam(11);
                }
                Zone::Cam(11) => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = Zone::Cam(10);
                }
                Zone::Cam(10) => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = Zone::Cam(7);
                }
                Zone::Cam(7) if !self.viewing_hall_light => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = Zone::HallStage1;
                }
                Zone::HallStage1 if !self.viewing_hall_light => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = Zone::Cam(2);
                }
                Zone::Cam(2) => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = if self.decide_path == 1 {
                        Zone::Cam(6)
                    } else {
                        Zone::Cam(1)
                    };
                }
                Zone::Cam(6) if self.viewing > 0 && self.monitor_state != MonitorState::Opening => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = Zone::InOffice;
                }
                Zone::Cam(1) if !self.viewing_hall_light => {
                    self.actors[mn].move_flag = 0;
                    self.actors[mn].zone = Zone::Cam(2);
                }
                _ => {}
            }
        }

        // G269..276: Puppet.
        if self.actors[sp].move_flag == 2 {
            self.actors[sp].move_flag = 0;
            self.actors[sp].zone = match self.actors[sp].zone {
                Zone::Cam(11) => Zone::Cam(10),
                Zone::Cam(10) => Zone::Cam(7),
                Zone::Cam(7) => {
                    if self.puppet_dir == 1 {
                        Zone::Cam(3)
                    } else {
                        Zone::Cam(4)
                    }
                }
                Zone::Cam(3) => Zone::Cam(1),
                Zone::Cam(1) => Zone::InOffice,
                Zone::Cam(4) => Zone::Cam(2),
                Zone::Cam(2) => Zone::InOffice,
                other => other,
            };
        }

        // G277: PaperPals.
        if self.actors[pp].move_flag == 2
            && self.actors[pp].zone == Zone::Cam(4)
            && self.viewing > 0
            && self.your_view_cam != 4
        {
            self.actors[pp].move_flag = 0;
            self.actors[pp].zone = Zone::InOffice;
        }

        // G278..283: Balloon Boy.
        if self.actors[bb].move_flag == 2 {
            match self.actors[bb].zone {
                Zone::Cam(10) => {
                    self.actors[bb].move_flag = 0;
                    self.actors[bb].zone = Zone::Cam(7);
                }
                Zone::Cam(7) => {
                    self.actors[bb].move_flag = 0;
                    self.actors[bb].zone = Zone::Cam(3);
                    self.cam_sfx_bb = (self.random(4) + 1) as u8;
                    self.channel_volume(14, 25);
                }
                Zone::Cam(3) => {
                    self.actors[bb].move_flag = 0;
                    self.actors[bb].zone = Zone::Cam(1);
                    self.cam_sfx_bb = (self.random(4) + 1) as u8;
                    self.channel_volume(14, 25);
                }
                Zone::Cam(1) => {
                    self.actors[bb].move_flag = 0;
                    self.actors[bb].zone = Zone::Cam(5);
                    self.cam_sfx_bb = (self.random(4) + 1) as u8;
                    self.channel_volume(14, 25);
                    self.cam_sfx_vent = (self.random(4) + 1) as u8;
                }
                Zone::Cam(5) if self.viewing > 0 && self.monitor_state != MonitorState::Opening => {
                    self.actors[bb].move_flag = 0;
                    self.actors[bb].zone = Zone::InOffice;
                    self.cam_sfx_vent = (self.random(4) + 1) as u8;
                }
                Zone::Cam(2) => {
                    self.actors[bb].move_flag = 0;
                    self.actors[bb].zone = Zone::Cam(1);
                }
                _ => {}
            }
        }
    }

    fn step_moves_batch_two(&mut self) {
        let tf = Actor::ToyFreddy as usize;
        let tb = Actor::ToyBonnie as usize;
        let tc = Actor::ToyChica as usize;

        // G285..288: Toy Freddy.
        if self.actors[tf].move_flag == 2 {
            match self.actors[tf].zone {
                Zone::Cam(9) => {
                    self.actors[tf].move_flag = 0;
                    self.actors[tf].zone = Zone::Cam(10);
                }
                Zone::Cam(10) if !self.viewing_hall_light => {
                    self.actors[tf].move_flag = 0;
                    self.actors[tf].zone = Zone::HallStage1;
                }
                Zone::HallStage1 if !self.viewing_hall_light => {
                    self.actors[tf].move_flag = 0;
                    self.actors[tf].zone = Zone::HallStage2;
                }
                Zone::HallStage2 if self.viewing > 0 && !self.office_occupied => {
                    self.actors[tf].move_flag = 0;
                    self.actors[tf].zone = Zone::InOffice;
                    self.office_occupied = true;
                }
                _ => {}
            }
        }

        // G289..293: Toy Bonnie.
        if self.actors[tb].move_flag == 2 {
            match self.actors[tb].zone {
                Zone::Cam(9) => {
                    self.actors[tb].move_flag = 0;
                    self.actors[tb].zone = Zone::Cam(3);
                }
                Zone::Cam(3) => {
                    self.actors[tb].move_flag = 0;
                    self.actors[tb].zone = Zone::Cam(4);
                }
                Zone::Cam(4) => {
                    self.actors[tb].move_flag = 0;
                    self.actors[tb].zone = Zone::Cam(2);
                }
                Zone::Cam(2) => {
                    self.actors[tb].move_flag = 0;
                    self.actors[tb].zone = Zone::Cam(6);
                    self.actors[tb].cooldown = 500;
                }
                Zone::Cam(6) if !self.vent_lights[1] && self.viewing == 0 => {
                    self.actors[tb].move_flag = 0;
                    self.actors[tb].zone = Zone::InOffice;
                    let r = self.random(u32::from(self.night));
                    self.actors[tb].cooldown = 1000u32.saturating_sub(r * 100);
                }
                _ => {}
            }
        }

        // G294..300: Toy Chica.
        if self.actors[tc].move_flag == 2 {
            match self.actors[tc].zone {
                Zone::Cam(9) if self.night == 7 || self.actors[tb].zone != Zone::Cam(9) => {
                    self.actors[tc].move_flag = 0;
                    self.actors[tc].zone = Zone::Cam(7);
                }
                Zone::Cam(7) if !self.viewing_hall_light => {
                    self.actors[tc].move_flag = 0;
                    self.actors[tc].zone = Zone::HallStage1;
                }
                Zone::HallStage1 if !self.viewing_hall_light => {
                    self.actors[tc].move_flag = 0;
                    self.actors[tc].zone = Zone::Cam(1);
                }
                Zone::Cam(1) => {
                    self.actors[tc].move_flag = 0;
                    self.actors[tc].zone = Zone::Cam(5);
                }
                Zone::Cam(4) if !self.viewing_hall_light => {
                    self.actors[tc].move_flag = 0;
                    self.actors[tc].zone = Zone::HallStage1;
                }
                Zone::Cam(5) => {
                    self.actors[tc].move_flag = 0;
                    self.actors[tc].zone = Zone::InOffice;
                }
                _ => {}
            }
        }
    }

    fn step_danger_triggers(&mut self) {
        // G301..302: Toy Bonnie blackout slide (`Active 19`) when wearing mask.
        let tb = Actor::ToyBonnie as usize;
        if self.actors[tb].zone == Zone::InOffice && self.mask_state == MaskState::On {
            if !self.in_danger
                && self.blackout_ticks == 0
                && !self.toy_bonnie_slide_active
                && self.ticks.is_multiple_of(30)
                && self.random(2) == 1
            {
                self.toy_bonnie_slide_active = true;
                self.toy_bonnie_slide_ticks = 0;
            } else if self.in_danger
                && !self.toy_bonnie_slide_active
                && self.ticks.is_multiple_of(60)
                && self.random(3) == 1
            {
                self.actors[tb].move_flag = 0;
                self.actors[tb].zone = Zone::Cam(3);
            }
        }
        if self.toy_bonnie_slide_active {
            self.toy_bonnie_slide_ticks += 1;
            self.in_danger = true; // G308
        }

        // G310..312: W.Bonnie, W.Chica, W.Freddy at InOffice when viewing == 0.
        if self.viewing == 0 && !self.in_danger {
            for idx in [
                Actor::WitheredBonnie as usize,
                Actor::WitheredChica as usize,
                Actor::WitheredFreddy as usize,
            ] {
                if self.actors[idx].zone == Zone::InOffice {
                    self.in_danger = true;
                }
            }
        }

        // G355: Toy Freddy at InOffice when viewing == 0 (OneShot).
        let tf_office = self.viewing == 0
            && !self.in_danger
            && self.actors[Actor::ToyFreddy as usize].zone == Zone::InOffice;
        if tf_office && !self.oneshots.freddy_under_table {
            self.in_danger = true;
        }
        self.oneshots.freddy_under_table = tf_office;
    }

    fn step_puppet_and_static(&mut self, tick_110ms: bool) {
        let sp = Actor::Puppet as usize;
        // G648: Leaving Cam 11 triggers jackinthebox on ch18.
        let left_cam11 = self.actors[sp].zone != Zone::Cam(11);
        if left_cam11 && !self.oneshots.puppet_left_cam11 && !self.puppet_music_played {
            self.puppet_music_played = true;
            self.play_channel("jackinthebox", 18, 75, true);
        }
        self.oneshots.puppet_left_cam11 = left_cam11;

        // G359..362: Every 1.00s Puppet escape rolls & path direction.
        if self.ticks.is_multiple_of(60) {
            if self.music_box <= 0
                && self.puppet_stage < 3
                && (self.viewing != 11 || !self.lit)
                && self.random(20) <= u32::from(self.ai[sp])
            {
                self.puppet_stage += 1;
            }
            if self.puppet_stage >= 3
                && self.actors[sp].cooldown == 0
                && self.random(20) <= u32::from(self.ai[sp])
            {
                self.actors[sp].move_flag = 2;
            }
            self.puppet_dir = (self.random(2) + 1) as u8;
        }

        // G609: Shining camera flashlight on Puppet off Cam 11 freezes it for 10 ticks & arms static.
        if self.viewing > 0
            && self.lit
            && self.actors[sp].zone != Zone::Cam(11)
            && self.actors[sp].zone == Zone::Cam(self.your_view_cam)
        {
            self.static_puppet_armed = true;
            self.actors[sp].cooldown = 10;
        }

        // G363: static_band roll while viewing Puppet.
        if self.ticks.is_multiple_of(12) && self.actors[sp].zone == Zone::Cam(self.your_view_cam) {
            let _ = self.random(100);
        }

        // G365..368: Puppet off Cam 11 dark-cam hallucinations (`static.alt[4..5]`).
        if self.viewing > 0
            && self.static_puppet_armed
            && !self.lit
            && self.actors[sp].zone != Zone::Cam(11)
            && self.actors[sp].zone == Zone::Cam(self.your_view_cam)
        {
            for _ in 0..3 {
                if self.random(50) == 1 {
                    self.static_puppet_ticks = 1;
                }
            }
            if self.ticks.is_multiple_of(60) && self.random(50) == 1 {
                self.static_puppet_ticks = 1;
            }
        }
        if self.static_puppet_ticks > 0 {
            self.static_puppet_ticks -= 1;
            self.static_puppet_alpha = (100 + self.random(150)) as u8;
        } else {
            self.static_puppet_alpha = 0;
        }
        if tick_110ms {
            self.static_puppet_armed = false;
        }
    }

    fn step_blackout(&mut self) {
        // G667: Viewing monitor during fade-out jumps fade straight to 250.
        if self.viewing > 0 && self.blackout_fade_ticks > 0 {
            self.blackout_fade_ticks = 250;
        }

        if self.in_danger {
            self.blackout_ticks += 1; // G379
        }
        if (21..100).contains(&self.blackout_ticks) {
            self.blackout_alpha_roll = self.random(50);
        } else if (100..200).contains(&self.blackout_ticks) {
            self.blackout_alpha_roll = self.random(50) + 20;
        } else if self.blackout_ticks >= 200 {
            self.blackout_alpha_roll = 100;
        }

        if self.in_danger && !self.oneshots.danger_init {
            self.time_left = self.time_allowed;
            self.got_you_stage = 1;
            self.blackout_fade_ticks = 1;
        }
        self.oneshots.danger_init = self.in_danger;

        if self.time_left > 0 {
            self.time_left -= 1; // G396
        }
        if self.time_left <= 0 && self.got_you_stage == 1 {
            self.got_you_stage = 2; // G397
        }
        if self.got_you_stage == 1 && self.mask_state == MaskState::On {
            self.got_you_stage = 0; // G398
        }

        if self.blackout_ticks >= 300 {
            self.blackout_fade_ticks += 1; // G400
            if !self.oneshots.blackout_done {
                self.check_and_move = true; // G402
            }
            self.oneshots.blackout_done = true;
        } else {
            self.oneshots.blackout_done = false;
        }

        if self.blackout_fade_ticks >= 250 {
            self.blackout_alpha_roll = 0;
            self.blackout_fade_ticks = 0;
            self.blackout_ticks = 0;
        }

        if self.check_and_move {
            self.resolve_blackout_outcome();
        }
    }

    fn resolve_blackout_outcome(&mut self) {
        // G403..420: Resolve first matching threat and clear check_and_move / in_danger.
        let stage = self.got_you_stage;
        if stage != 0 && stage != 2 {
            return;
        }
        let night = u32::from(self.night);
        let retreat_or_box = |g: &mut Self, idx: usize, retreat_zone: Zone| {
            g.check_and_move = false;
            g.in_danger = false;
            g.actors[idx].zone = if stage == 0 {
                retreat_zone
            } else {
                Zone::GotYouBox
            };
            g.actors[idx].move_flag = 0;
            g.actors[idx].cooldown = g.random(500) / night;
        };

        if stage == 0 {
            if self.actors[Actor::WitheredFreddy as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::WitheredFreddy as usize, Zone::Cam(8));
            } else if self.actors[Actor::WitheredBonnie as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::WitheredBonnie as usize, Zone::Cam(7));
            } else if self.actors[Actor::WitheredChica as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::WitheredChica as usize, Zone::Cam(4));
            } else if self.actors[Actor::ToyFreddy as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::ToyFreddy as usize, Zone::Cam(9));
            } else if self.toy_bonnie_slide_active {
                self.toy_bonnie_slide_active = false;
                retreat_or_box(self, Actor::ToyBonnie as usize, Zone::Cam(3));
            } else if self.actors[Actor::ToyChica as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::ToyChica as usize, Zone::Cam(7));
            }
        } else {
            if self.actors[Actor::WitheredFreddy as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::WitheredFreddy as usize, Zone::Cam(8));
            } else if self.actors[Actor::WitheredBonnie as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::WitheredBonnie as usize, Zone::Cam(7));
            } else if self.actors[Actor::WitheredChica as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::WitheredChica as usize, Zone::Cam(4));
            } else if self.toy_bonnie_slide_active {
                self.toy_bonnie_slide_active = false;
                retreat_or_box(self, Actor::ToyBonnie as usize, Zone::Cam(3));
            } else if self.actors[Actor::ToyFreddy as usize].zone == Zone::InOffice {
                retreat_or_box(self, Actor::ToyFreddy as usize, Zone::Cam(9));
            }
        }
    }

    fn step_jumpscare_triggers(&mut self) {
        // G479: Puppet InOffice -> GotYouBox (1/10 per 1.00s).
        let sp = Actor::Puppet as usize;
        if self.actors[sp].zone == Zone::InOffice
            && self.ticks.is_multiple_of(60)
            && self.random(10) == 1
        {
            self.actors[sp].zone = Zone::GotYouBox;
        }

        if self.jumpscare.is_some() {
            return;
        }

        let closing = self.monitor_state == MonitorState::Closing;
        let unmasking = self.mask_state == MaskState::TakingOff;
        let masked_1s = self.mask_state == MaskState::On && self.ticks.is_multiple_of(60);

        // G421..434: Boxed office animatronics.
        let checks = [
            (Actor::WitheredFreddy, Killer::WitheredFreddy, true),
            (Actor::WitheredBonnie, Killer::WitheredBonnie, true),
            (Actor::WitheredChica, Killer::WitheredChica, true),
            (Actor::ToyFreddy, Killer::ToyFreddy, true),
            (Actor::ToyBonnie, Killer::ToyBonnie, false),
            (Actor::ToyChica, Killer::ToyChica, false),
        ];
        for (actor, killer, mask_can_trigger) in checks {
            if self.actors[actor as usize].zone != Zone::GotYouBox {
                continue;
            }
            if closing
                || (mask_can_trigger && unmasking)
                || (mask_can_trigger && masked_1s && self.random(2) == 1)
            {
                self.trigger_jumpscare(killer);
                return;
            }
        }

        // G435: Golden Freddy at GotYouBox kills on 1.00s timer.
        if self.golden_in_box && self.ticks.is_multiple_of(60) {
            self.trigger_jumpscare(Killer::GoldenFreddy);
            return;
        }

        // G436..438: Withered Foxy at GotYouBox kills on hall light or 10.00s timer.
        if self.actors[Actor::WitheredFoxy as usize].zone == Zone::GotYouBox && !self.in_danger {
            let timer_10s = self.ticks.is_multiple_of(600);
            if timer_10s || (self.viewing == 0 && self.viewing_hall_light) {
                self.trigger_jumpscare(Killer::WitheredFoxy);
                return;
            }
        }

        // G439: Puppet at GotYouBox triggers immediately.
        if self.actors[sp].zone == Zone::GotYouBox {
            self.drop_everything = true;
            self.trigger_jumpscare(Killer::Puppet);
        }
    }

    fn trigger_jumpscare(&mut self, killer: Killer) {
        if self.jumpscare.is_some() {
            return;
        }
        self.jumpscare = Some(killer);
        self.status = Status::Jumpscared(killer);
        self.jumpscare_ticks = 0;
        self.jumpscare_finished = false;
        if killer == Killer::Puppet {
            self.puppet_kill = true;
        }
        self.drop_everything = true;
        self.apply_drop_everything();
        self.play_channel("Xscream3", 12, 50, false);
        self.oneshots.jumpscare_started = true;
    }

    fn step_bb_audio(&mut self) {
        match self.cam_sfx_bb {
            1 => {
                self.play_channel("echo1", 14, 50, false);
                self.cam_sfx_bb = 0;
            }
            2 => {
                self.play_channel("echo4b", 14, 50, false);
                self.cam_sfx_bb = 0;
            }
            3 => {
                self.play_channel("echo3b", 14, 50, false);
                self.cam_sfx_bb = 0;
            }
            4 => {
                self.cam_sfx_bb = (self.random(3) + 1) as u8;
            }
            _ => {}
        }
    }

    fn step_music_box(&mut self) {
        // G491..492, G506: Winding on Cam 11.
        if self.viewing == 11 && self.winding_held {
            if self.ticks.is_multiple_of(30) {
                self.play_channel("windup2", 12, 50, false);
            }
            self.music_box += 5;
            self.music_pause = 10;
            if self.music_box < 300 {
                self.music_box = 300;
            }
        }
        // G494..501: Unwinding every 0.05s (`ticks % 3 == 0`).
        if self.music_pause == 0 && self.music_box > 0 && self.ticks.is_multiple_of(3) {
            let drain = match self.night {
                1 => {
                    if self.hour >= 2 {
                        2
                    } else {
                        0
                    }
                }
                2 => 2,
                3 => {
                    if self.demo_mode > 0 {
                        4
                    } else {
                        3
                    }
                }
                4 => 4,
                5 => 5,
                _ => 6,
            };
            self.music_box -= drain;
        }
        self.music_pause = self.music_pause.saturating_sub(1);
        // G606..607: Night 1 at 12 AM & 1 AM pins music box to 2000.
        if self.night == 1 && self.hour <= 1 {
            self.music_box = 2000;
        }
        // G556, G645: Clamp 0..=2000.
        self.music_box = self.music_box.clamp(0, 2000);
    }

    fn step_hourly_ai(&mut self) {
        let h = usize::from(self.hour.min(6));
        if !self.oneshots.hour_applied[h] {
            self.oneshots.hour_applied[h] = true;
            match (self.night, self.hour) {
                (1, 2) => {
                    self.ai[Actor::ToyBonnie as usize] = 2;
                    self.ai[Actor::ToyChica as usize] = 2;
                }
                (1, 3) => {
                    self.ai[Actor::ToyBonnie as usize] = 3;
                    self.ai[Actor::ToyFreddy as usize] = 2;
                }
                (2, 1) => {
                    self.ai[Actor::ToyFreddy as usize] = 2;
                    self.ai[Actor::ToyBonnie as usize] = 3;
                    self.ai[Actor::WitheredFoxy as usize] = 1;
                    let _ = self.random(1000); // G520 GF roll (clamped to 0 by G626)
                    self.ai[Actor::BalloonBoy as usize] = 3;
                    self.ai[Actor::Mangle as usize] = 3;
                    self.ai[Actor::ToyChica as usize] = 3;
                }
                (3, 1) => {
                    self.ai[Actor::WitheredFreddy as usize] = 2;
                    self.ai[Actor::WitheredChica as usize] = 2;
                    self.ai[Actor::WitheredFoxy as usize] = 3;
                    self.ai[Actor::ToyBonnie as usize] = 1;
                    self.ai[Actor::WitheredBonnie as usize] = 3;
                    self.ai[Actor::BalloonBoy as usize] = 2;
                    self.ai[Actor::ToyChica as usize] = 1;
                }
                (4, 2) => {
                    self.ai[Actor::WitheredChica as usize] = 4;
                    self.ai[Actor::WitheredFreddy as usize] = 3;
                    self.ai[Actor::WitheredBonnie as usize] = 4;
                    self.ai[Actor::ToyBonnie as usize] = 1;
                }
                (5, 1) => {
                    self.ai[Actor::WitheredFreddy as usize] = 5;
                    self.ai[Actor::WitheredBonnie as usize] = 5;
                    self.ai[Actor::WitheredChica as usize] = 5;
                    self.ai[Actor::WitheredFoxy as usize] = 7;
                    self.ai[Actor::Mangle as usize] = 10;
                    self.ai[Actor::ToyFreddy as usize] = 1;
                }
                (6, 2) => {
                    self.ai[Actor::WitheredFreddy as usize] = 10;
                    self.ai[Actor::WitheredBonnie as usize] = 10;
                    self.ai[Actor::WitheredChica as usize] = 10;
                    self.ai[Actor::ToyBonnie as usize] = 5;
                    self.ai[Actor::ToyChica as usize] = 5;
                    self.ai[Actor::BalloonBoy as usize] = 9;
                    self.ai[Actor::Mangle as usize] = 10;
                    self.ai[Actor::ToyFreddy as usize] = 5;
                    self.ai[11] = 3;
                    self.ai[Actor::WitheredFoxy as usize] = 15;
                }
                _ => {}
            }
        }
        self.clamp_ais();
    }

    fn step_footsteps_and_vents(&mut self) {
        // G529..534: Vent crawl sound triggers.
        let vent_conditions = [
            self.actors[Actor::ToyChica as usize].zone == Zone::Cam(5),
            self.actors[Actor::WitheredBonnie as usize].zone == Zone::Cam(5),
            self.actors[Actor::ToyBonnie as usize].zone == Zone::Cam(6),
            self.actors[Actor::WitheredChica as usize].zone == Zone::Cam(6),
            self.actors[Actor::Mangle as usize].zone == Zone::Cam(6),
            self.actors[Actor::Puppet as usize].zone == Zone::Cam(6),
        ];
        for (i, &cond) in vent_conditions.iter().enumerate() {
            if cond && !self.oneshots.vent_enter[i] {
                self.cam_sfx_vent = (self.random(4) + 1) as u8;
            }
            self.oneshots.vent_enter[i] = cond;
        }
        if (1..=4).contains(&self.cam_sfx_vent) {
            self.cam_sfx_vent = 0;
            self.play_channel("ventwalk1", 15, 50, false);
        }

        // G539..547: Footstep SFX when moved_ticks > 0 inside hear footsteps.
        let foot_actors = [
            Actor::WitheredFreddy,
            Actor::WitheredBonnie,
            Actor::WitheredChica,
            Actor::WitheredFoxy,
            Actor::ToyFreddy,
            Actor::ToyBonnie,
            Actor::ToyChica,
            Actor::BalloonBoy,
            Actor::Mangle,
        ];
        for (i, &actor) in foot_actors.iter().enumerate() {
            let state = self.actors[actor as usize];
            let cond = state.moved_ticks > 0 && state.zone.in_hear_footsteps(actor);
            if cond && !self.oneshots.footsteps[i] {
                if actor == Actor::Mangle {
                    self.cam_sfx_metal = (self.random(3) + 1) as u8;
                } else {
                    self.cam_sfx_walk = (self.random(5) + 1) as u8;
                }
            }
            self.oneshots.footsteps[i] = cond;
        }

        if let Some(sample) = match self.cam_sfx_walk {
            1 => Some("walk1"),
            2 => Some("walk2"),
            3 => Some("walk3"),
            4 => Some("walk4"),
            5 => Some("walk5"),
            _ => None,
        } {
            self.cam_sfx_walk = 0;
            self.play_channel(sample, 15, 50, false);
        }

        if let Some(sample) = match self.cam_sfx_metal {
            1 => Some("metalwalk2"),
            2 => Some("metalwalk1"),
            3 => Some("metalwalk3"),
            _ => None,
        } {
            self.cam_sfx_metal = 0;
            self.play_channel(sample, 19, 50, false);
        }

        // G584..588: Mangle ceiling audio glitches every 1.00s.
        if self.actors[Actor::Mangle as usize].zone == Zone::GotYouBox
            && self.ticks.is_multiple_of(60)
        {
            if self.random(20) == 1 {
                self.cam_sfx_vent = (self.random(3) + 1) as u8;
            }
            if self.random(20) == 1 {
                self.cam_sfx_walk = (self.random(3) + 1) as u8;
            }
            if self.random(20) == 1 {
                self.cam_sfx_metal = (self.random(3) + 1) as u8;
            }
            if self.random(20) == 1 {
                self.play_channel("error", 15, 50, false);
            }
            if self.random(20) == 1 {
                self.play_channel("echo4b", 15, 50, false);
            }
        }
    }

    fn step_office_timers(&mut self, tick_490ms: bool) {
        // G557..561: office_occupied.
        if tick_490ms {
            self.office_occupied = false;
        }
        for idx in [
            Actor::WitheredFreddy as usize,
            Actor::WitheredBonnie as usize,
            Actor::WitheredChica as usize,
            Actor::ToyFreddy as usize,
        ] {
            if self.actors[idx].zone == Zone::InOffice {
                self.office_occupied = true;
            }
        }

        // G562..565: 10.00s forced monitor drop when an office animatronic waits.
        if self.viewing > 0 && self.ticks.is_multiple_of(600) {
            for idx in [
                Actor::WitheredFreddy as usize,
                Actor::WitheredBonnie as usize,
                Actor::WitheredChica as usize,
                Actor::ToyFreddy as usize,
            ] {
                if self.actors[idx].zone == Zone::InOffice {
                    self.drop_everything = true;
                }
            }
        }

        // G566: Toy Bonnie at GotYouBox while viewing > 0 kills on 10.00s timer.
        if self.actors[Actor::ToyBonnie as usize].zone == Zone::GotYouBox
            && self.viewing > 0
            && self.ticks.is_multiple_of(600)
        {
            self.trigger_jumpscare(Killer::ToyBonnie);
            return;
        }

        // G574..575: Mangle ceiling kill roll (1/20 per 1.00s on cams, kills on office return).
        let mn = Actor::Mangle as usize;
        if self.actors[mn].zone == Zone::GotYouBox {
            if self.viewing > 0 && self.ticks.is_multiple_of(60) && self.random(20) == 1 {
                self.mangle_ready_kill = true;
            }
            if self.mangle_ready_kill && self.viewing == 0 {
                self.trigger_jumpscare(Killer::Mangle);
                return;
            }
        }

        // G589: decide_path every 1.00s.
        if self.ticks.is_multiple_of(60) {
            self.decide_path = (self.random(2) + 1) as u8;
        }

        // G592..595: 1/10 per 1.00s mask rescue from GotYouBox.
        if self.mask_state == MaskState::On && self.ticks.is_multiple_of(60) {
            let pairs = [
                (Actor::WitheredFreddy as usize, Zone::Cam(7), false),
                (Actor::WitheredBonnie as usize, Zone::Cam(7), true),
                (Actor::WitheredChica as usize, Zone::Cam(4), true),
                (Actor::ToyFreddy as usize, Zone::Cam(9), false),
            ];
            for (idx, zone, vent_sfx) in pairs {
                if self.actors[idx].zone == Zone::GotYouBox && self.random(10) == 1 {
                    self.got_you_stage = 0;
                    self.actors[idx].zone = zone;
                    self.actors[idx].cooldown = 500;
                    if vent_sfx {
                        self.cam_sfx_vent = (self.random(4) + 1) as u8;
                    }
                }
            }
        }
    }

    fn step_golden_freddy(&mut self) {
        // G611..613: Yellowbear in office.
        if self.yellowbear_visible {
            if self.mask_state == MaskState::On {
                self.yellowbear_dismissed = true;
                self.yellowbear_visible = false;
            } else if !self.yellowbear_dismissed
                && (self.monitor_state == MonitorState::Opening || self.viewing_hall_light)
            {
                self.yellowbear_visible = false;
                self.golden_in_box = true;
            }
        }

        // G614..616, G687: Hallway Golden Freddy head.
        let hall_empty = self.hall_movement_ticks == 0
            && self.actors[Actor::ToyChica as usize].zone != Zone::HallStage1
            && self.actors[Actor::ToyFreddy as usize].zone != Zone::HallStage1
            && self.actors[Actor::ToyFreddy as usize].zone != Zone::HallStage2
            && self.actors[Actor::Mangle as usize].zone != Zone::HallStage1
            && self.actors[Actor::WitheredBonnie as usize].zone != Zone::HallStage1
            && self.actors[Actor::WitheredFreddy as usize].zone != Zone::HallStage2
            && self.actors[Actor::WitheredFoxy as usize].zone != Zone::HallStage1;
        if self.golden_hall_active && self.viewing_hall_light && hall_empty {
            self.golden_hall_ticks += 1;
        }
        if self.golden_hall_ticks > 100 {
            self.golden_in_box = true;
        }
        if self.ai[11] > 0 && !self.viewing_hall_light && self.ticks.is_multiple_of(60) {
            self.golden_hall_active = self.random(10) == 1;
        }
        if !self.golden_hall_active {
            self.golden_hall_ticks = 0;
        }
    }

    fn step_foxy_and_hall_stuns(&mut self) {
        let wf = Actor::WitheredFreddy as usize;
        let wfx = Actor::WitheredFoxy as usize;

        // G617..619, G694..696: W.Foxy pressure pin on Night 1 (all night) & Night 2 (12-1 AM).
        if self.night == 1 && self.hour <= 2 {
            self.foxy_pressure = 0;
        }
        if self.ticks.is_multiple_of(60) {
            if self.night == 1 || (self.night == 2 && self.hour <= 1) {
                self.foxy_pressure = 0;
            }
            // G646..647: W.Foxy hallway pressure accumulation.
            if !self.in_danger {
                self.foxy_pressure += 1;
                if self.mask_state == MaskState::On
                    && self.actors[Actor::BalloonBoy as usize].zone != Zone::InOffice
                    && self.actors[Actor::ToyChica as usize].zone != Zone::InOffice
                    && self.actors[Actor::ToyBonnie as usize].zone != Zone::InOffice
                    && self.actors[Actor::Mangle as usize].zone != Zone::InOffice
                {
                    self.foxy_pressure += 1;
                }
            }
        }
        // G686: Looking at Cam 8 with hall light decrements foxy_pressure every 0.50s.
        if self.ticks.is_multiple_of(30)
            && self.actors[wfx].zone == Zone::Cam(8)
            && self.viewing_hall_light
            && self.foxy_pressure > 0
        {
            self.foxy_pressure -= 1;
        }

        // G620..621 & G407..410: W.Freddy camera view escalation timer.
        if self.viewing == 0 {
            self.wfreddy_office_cam_secs = 0;
        } else if self.ticks.is_multiple_of(60) {
            self.wfreddy_office_cam_secs += 1;
        }
        let threshold = 20u32.saturating_sub(u32::from(self.night) * 2);
        if self.viewing > 0 && self.wfreddy_office_cam_secs >= threshold {
            let night = u32::from(self.night);
            for idx in [
                Actor::WitheredFreddy as usize,
                Actor::WitheredBonnie as usize,
                Actor::WitheredChica as usize,
                Actor::ToyFreddy as usize,
            ] {
                if self.actors[idx].zone == Zone::InOffice {
                    self.actors[idx].zone = Zone::GotYouBox;
                    self.actors[idx].move_flag = 0;
                    self.actors[idx].cooldown = self.random(500) / night;
                }
            }
        }

        // G590, G670..677: Hallway flashlight pause & W.Foxy flash accumulation.
        if self.viewing_hall_light {
            if self.actors[wfx].zone == Zone::HallStage1 {
                self.foxy_pressure = 0;
                self.foxy_flash_ticks += 1;
                self.actors[wfx].cooldown = 50;
            }
            for idx in [
                wf,
                Actor::WitheredBonnie as usize,
                Actor::ToyChica as usize,
                Actor::ToyFreddy as usize,
                Actor::Mangle as usize,
            ] {
                if matches!(self.actors[idx].zone, Zone::HallStage1 | Zone::HallStage2) {
                    self.actors[idx].cooldown = 40;
                }
            }
        }

        // G668: W.Foxy stun retreat when flash threshold exceeded & hall dark.
        if self.foxy_flash_ticks > 100 * u32::from(self.night)
            && !self.lit
            && !self.viewing_hall_light
            && self.actors[wfx].cooldown == 0
        {
            self.foxy_flash_ticks = 0;
            self.actors[wfx].zone = Zone::Cam(8);
            self.actors[wfx].moved_ticks = 0;
            self.actors[wfx].move_flag = 0;
            self.foxy_pressure = 0;
            self.hall_movement_ticks = 300;
            self.actors[wfx].cooldown = 500 + self.random(500);
        }
    }

    fn step_easter_eggs_and_bb_laugh(&mut self) {
        // G628, G631: RWQFSFASXC dismiss or crash at 4.00s.
        if self.rwqfsfasxc_visible {
            if self.lit {
                self.rwqfsfasxc_visible = false;
            } else if self.ticks.is_multiple_of(240) {
                self.status = Status::CrashExit;
                self.jumpscare = Some(Killer::ShadowBonnie);
                self.events.push(Event::ExitApplication);
                return;
            }
        }

        // G632: random_image rolled once when entering office (`viewing == 0`).
        let in_office_view = self.viewing == 0;
        if in_office_view && !self.oneshots.night_init {
            self.random_image = self.random(1000);
        }
        self.oneshots.night_init = in_office_view;

        // G633: Dead-unless-30 blackout_easter_timer.
        if self.blackout_easter_timer >= 30 {
            self.camera_disruption_ticks = 200;
            self.blackout_easter_timer = 0;
            self.random_image = 0;
            self.play_channel("metalrun", 15, 50, false);
        }

        // G636: BB periodic laugh in office every 2.00s.
        if self.bb_in_office_box() && self.ticks.is_multiple_of(120) {
            self.play_channel("echo4b", 17, 50, false);
        }
    }

    fn step_hall_movement(&mut self) {
        // G697..702: OneShot when an actor enters hall stage 1 or 2 -> 300 ticks.
        let hall_actors = [
            Actor::WitheredFreddy,
            Actor::WitheredBonnie,
            Actor::ToyFreddy,
            Actor::ToyChica,
            Actor::Mangle,
            Actor::WitheredFoxy,
        ];
        for (i, &actor) in hall_actors.iter().enumerate() {
            let cond = self.actors[actor as usize].zone.in_hall_movement();
            if cond && !self.oneshots.hall_movement[i] {
                self.hall_movement_ticks = 300;
            }
            self.oneshots.hall_movement[i] = cond;
        }
        // G703: Decrement by 1 per tick.
        self.hall_movement_ticks = self.hall_movement_ticks.saturating_sub(1);
    }

    fn step_close_by(&mut self) {
        // G720..735: Reset every 1.00s; OneShot per zone entry triggers close_by_flag.
        if self.ticks.is_multiple_of(60) {
            self.close_by_flag = false;
        }
        let any_close = self.actors.iter().take(10).enumerate().any(|(i, a)| {
            a.zone.in_close_by() || (a.zone == Zone::HallStage1 && matches!(i, 0 | 3 | 4 | 7))
        });
        if any_close && !self.oneshots.close_by {
            self.close_by_flag = true;
        }
        self.oneshots.close_by = any_close;
    }

    fn step_late_timers(&mut self) {
        // G736..737: Toy Bonnie saw_open at InOffice.
        let tb = Actor::ToyBonnie as usize;
        if self.actors[tb].zone == Zone::InOffice {
            self.tbonnie_office_saw_open = self.viewing == 0;
        }
        // G738..740: Toy Chica InOffice timer (>5s on cam -> GotYouBox).
        let tc = Actor::ToyChica as usize;
        if self.actors[tc].zone != Zone::InOffice {
            self.tchica_office_secs = 0;
        } else if self.ticks.is_multiple_of(60) {
            self.tchica_office_secs += 1;
        }
        if self.tchica_office_secs > 5 && self.viewing > 0 {
            self.actors[tc].zone = Zone::GotYouBox;
        }
        // G741: BB viewed on cameras every 5.00s (`1/20`).
        let bb = Actor::BalloonBoy as usize;
        if self.viewing > 0
            && self.actors[bb].zone == Zone::Cam(self.your_view_cam)
            && self.ticks.is_multiple_of(300)
            && self.random(20) == 1
        {
            self.cam_sfx_bb = (self.random(4) + 1) as u8;
            self.channel_volume(14, 60);
        }
        // G743: Mask patience increments every 1.00s while mask == 2.
        if self.mask_state == MaskState::On && self.ticks.is_multiple_of(60) {
            for p in &mut self.mask_patience {
                *p += 1;
            }
        }
    }

    fn win_night(&mut self) {
        self.status = Status::Won;
        self.events.push(Event::StopAll);
        self.events.push(Event::Win);
        self.oneshots.won = true;
    }

    /// Synchronizes all looping ambient channel volumes with current game state.
    pub fn sync_audio_volumes(&mut self) {
        let ch2 = if self.vent_lights[0] || self.vent_lights[1] {
            75
        } else if self.lit {
            60
        } else {
            0
        };
        if ch2 != self.audio.ch2_buzzlight {
            self.audio.ch2_buzzlight = ch2;
            self.channel_volume(2, ch2);
        }

        let (ch3, ch6) = if self.viewing > 0 { (70, 25) } else { (0, 40) };
        if ch3 != self.audio.ch3_static {
            self.audio.ch3_static = ch3;
            self.channel_volume(3, ch3);
        }
        if ch6 != self.audio.ch6_fan {
            self.audio.ch6_fan = ch6;
            self.channel_volume(6, ch6);
        }

        let ch8 = if self.mask_state == MaskState::On {
            60
        } else {
            0
        };
        if ch8 != self.audio.ch8_breaths {
            self.audio.ch8_breaths = ch8;
            self.channel_volume(8, ch8);
        }

        let ch9 = if self.in_danger || self.camera_disruption_ticks > 0 {
            60
        } else {
            0
        };
        if ch9 != self.audio.ch9_stare {
            self.audio.ch9_stare = ch9;
            self.channel_volume(9, ch9);
        }

        let ch13 = if self.viewing == 0 || self.music_box <= 0 {
            0
        } else {
            match self.your_view_cam {
                11 => 40,
                10 | 12 => 15,
                9 => 5,
                _ => 0,
            }
        };
        if ch13 != self.audio.ch13_music_box {
            self.audio.ch13_music_box = ch13;
            self.channel_volume(13, ch13);
        }

        let mn_zone = self.actors[Actor::Mangle as usize].zone;
        let ch16 = if mn_zone == Zone::GotYouBox {
            if self.viewing == 0 {
                60
            } else {
                40
            }
        } else if mn_zone == Zone::InOffice {
            if self.viewing == 0 {
                40
            } else {
                25
            }
        } else if self.viewing > 0 && mn_zone == Zone::Cam(self.your_view_cam) {
            25
        } else {
            0
        };
        if ch16 != self.audio.ch16_garble {
            self.audio.ch16_garble = ch16;
            self.channel_volume(16, ch16);
        }

        let ch30 = if self.viewing == 0 && self.lit && self.hall_movement_ticks > 0 {
            60
        } else {
            0
        };
        if ch30 != self.audio.ch30_popstatic {
            self.audio.ch30_popstatic = ch30;
            self.channel_volume(30, ch30);
        }

        let ch31 = if self.close_by_flag { 50 } else { 0 };
        if ch31 != self.audio.ch31_with_s2 {
            self.audio.ch31_with_s2 = ch31;
            self.channel_volume(31, ch31);
        }
    }

    /// Computes the exact Fusion `"Active 16"` animation sequence ID for the office or active camera (`G44..G139`, `G173..G183`).
    pub fn scene_animation(&self) -> u16 {
        let z = |a: Actor| self.actors[a as usize].zone;
        let lit = self.lit;
        if self.viewing == 0 {
            let mut seq = if !lit {
                35
            } else if self.hall_movement_ticks > 0 {
                99
            } else {
                let mut s = if self.golden_hall_active { 93 } else { 36 };
                if z(Actor::Mangle) == Zone::HallStage1
                    && z(Actor::WitheredFoxy) != Zone::HallStage1
                {
                    s = 84;
                }
                if z(Actor::WitheredFoxy) == Zone::HallStage1
                    && z(Actor::Mangle) != Zone::HallStage1
                {
                    s = 76;
                }
                if z(Actor::WitheredFoxy) == Zone::HallStage1
                    && z(Actor::Mangle) == Zone::HallStage1
                {
                    s = 98;
                }
                if z(Actor::ToyChica) == Zone::HallStage1
                    && z(Actor::ToyFreddy) != Zone::HallStage1
                    && z(Actor::ToyFreddy) != Zone::HallStage2
                {
                    s = 50;
                }
                if z(Actor::ToyFreddy) == Zone::HallStage1 {
                    s = 55;
                }
                if z(Actor::WitheredBonnie) == Zone::HallStage1 {
                    s = 58;
                }
                if z(Actor::WitheredBonnie) == Zone::HallStage1
                    && z(Actor::WitheredFoxy) == Zone::HallStage1
                {
                    s = 97;
                }
                if z(Actor::ToyFreddy) == Zone::HallStage2 {
                    s = 56;
                }
                if z(Actor::WitheredFreddy) == Zone::HallStage2 {
                    s = 73;
                }
                s
            };
            if z(Actor::WitheredBonnie) == Zone::InOffice {
                seq = 61;
            }
            if z(Actor::WitheredChica) == Zone::InOffice {
                seq = 69;
            }
            if z(Actor::WitheredFreddy) == Zone::InOffice {
                seq = 74;
            }
            if self.vent_lights[0] {
                if z(Actor::ToyChica) != Zone::InOffice && z(Actor::BalloonBoy) != Zone::GotYouBox {
                    seq = 37;
                }
                if z(Actor::ToyChica) == Zone::InOffice {
                    seq = 53;
                }
                if z(Actor::BalloonBoy) == Zone::InOffice {
                    seq = 82;
                }
            }
            if self.vent_lights[1] {
                if z(Actor::ToyBonnie) != Zone::InOffice && z(Actor::Mangle) != Zone::InOffice {
                    seq = 38;
                }
                if z(Actor::ToyBonnie) == Zone::InOffice {
                    seq = 47;
                }
                if z(Actor::Mangle) == Zone::InOffice {
                    seq = 83;
                }
            }
            return seq;
        }

        match self.viewing {
            1 => {
                if !lit {
                    27
                } else if z(Actor::WitheredBonnie) == Zone::Cam(1) {
                    59
                } else if z(Actor::ToyChica) == Zone::Cam(1) {
                    51
                } else {
                    28
                }
            }
            2 => {
                if !lit {
                    if z(Actor::WitheredChica) == Zone::Cam(2) {
                        65
                    } else {
                        33
                    }
                } else if z(Actor::WitheredChica) == Zone::Cam(2) {
                    66
                } else if z(Actor::ToyBonnie) == Zone::Cam(2) {
                    44
                } else {
                    34
                }
            }
            3 => {
                if !lit {
                    if z(Actor::WitheredFreddy) == Zone::Cam(3) {
                        71
                    } else {
                        29
                    }
                } else if z(Actor::WitheredFreddy) == Zone::Cam(3) {
                    72
                } else if z(Actor::ToyBonnie) == Zone::Cam(3) {
                    43
                } else {
                    30
                }
            }
            4 => {
                if !lit {
                    if z(Actor::ToyBonnie) == Zone::Cam(4) {
                        90
                    } else {
                        31
                    }
                } else if z(Actor::ToyBonnie) == Zone::Cam(4) {
                    91
                } else if z(Actor::ToyChica) == Zone::Cam(4) {
                    92
                } else if z(Actor::WitheredChica) == Zone::Cam(4) {
                    67
                } else if z(Actor::PaperPals) == Zone::Cam(4) {
                    32
                } else {
                    88
                }
            }
            5 => {
                if !lit {
                    13
                } else if z(Actor::BalloonBoy) == Zone::Cam(5) {
                    100
                } else if z(Actor::WitheredBonnie) == Zone::Cam(5) {
                    60
                } else if z(Actor::ToyChica) == Zone::Cam(5) {
                    52
                } else if self.random_image == 3 {
                    96 // Endo-02 Easter egg
                } else {
                    14
                }
            }
            6 => {
                if !lit {
                    15
                } else if z(Actor::Mangle) == Zone::Cam(6) {
                    81
                } else if z(Actor::WitheredChica) == Zone::Cam(6) {
                    68
                } else if z(Actor::ToyBonnie) == Zone::Cam(6) {
                    45
                } else {
                    16
                }
            }
            7 => {
                if !lit {
                    if z(Actor::ToyChica) == Zone::Cam(7)
                        && z(Actor::WitheredBonnie) != Zone::Cam(7)
                    {
                        48
                    } else {
                        21
                    }
                } else if z(Actor::WitheredFreddy) == Zone::Cam(7)
                    && z(Actor::ToyChica) != Zone::Cam(7)
                {
                    70
                } else if z(Actor::WitheredBonnie) == Zone::Cam(7) {
                    57
                } else if z(Actor::ToyChica) == Zone::Cam(7) {
                    49
                } else {
                    22
                }
            }
            8 => {
                if !lit {
                    23
                } else if z(Actor::WitheredFreddy) != Zone::Cam(8)
                    && z(Actor::WitheredFoxy) != Zone::Cam(8)
                {
                    if self.random_image <= 100 {
                        94 // Shadow Freddy Easter egg
                    } else {
                        64
                    }
                } else if z(Actor::WitheredFreddy) != Zone::Cam(8)
                    && z(Actor::WitheredFoxy) == Zone::Cam(8)
                {
                    75
                } else if z(Actor::WitheredBonnie) != Zone::Cam(8)
                    && z(Actor::WitheredChica) != Zone::Cam(8)
                {
                    63
                } else if z(Actor::WitheredBonnie) != Zone::Cam(8) {
                    62
                } else {
                    24
                }
            }
            9 => {
                let tb9 = z(Actor::ToyBonnie) == Zone::Cam(9);
                let tc9 = z(Actor::ToyChica) == Zone::Cam(9);
                let tf9 = z(Actor::ToyFreddy) == Zone::Cam(9);
                if !lit {
                    if tb9 && tc9 {
                        46
                    } else if !tb9 && tc9 {
                        39
                    } else if !tb9 && !tc9 && tf9 {
                        41
                    } else {
                        89
                    }
                } else if tb9 && tc9 {
                    12
                } else if !tb9 && tc9 {
                    40
                } else if !tb9 && !tc9 && tf9 {
                    42
                } else {
                    89
                }
            }
            10 => {
                let bb10 = z(Actor::BalloonBoy) == Zone::Cam(10);
                let tf10 = z(Actor::ToyFreddy) == Zone::Cam(10);
                if !lit {
                    if bb10 {
                        17
                    } else {
                        85
                    }
                } else if tf10 {
                    if bb10 {
                        54
                    } else {
                        86
                    }
                } else if bb10 {
                    18
                } else {
                    87
                }
            }
            11 => {
                if !lit {
                    25
                } else {
                    match self.puppet_stage {
                        0 => 26,
                        1 => 77,
                        2 => 78,
                        _ if self.random_image <= 100 => 95, // Endo-02 Easter egg
                        _ => 79,
                    }
                }
            }
            12 => {
                if !lit {
                    19
                } else if z(Actor::Mangle) == Zone::Cam(12) {
                    20
                } else {
                    80
                }
            }
            _ => 35,
        }
    }

    /// Whether Toy Freddy appears under the desk (`G355..G357`).
    pub fn freddy_under_table_visible(&self) -> bool {
        self.viewing == 0 && self.actors[Actor::ToyFreddy as usize].zone == Zone::InOffice
    }

    /// Whether Balloon Boy appears standing in the office (`G464..G466`).
    pub fn bb_office_visible(&self) -> bool {
        self.viewing == 0 && !self.in_danger && self.bb_in_office_box()
    }

    /// Whether the Paperpals Easter egg appears on the office wall (`G481..G482`, `G591`).
    pub fn paperpal_office_visible(&self) -> bool {
        self.viewing == 0
            && !self.in_danger
            && self.actors[Actor::PaperPals as usize].zone == Zone::InOffice
    }

    /// Whether Mangle appears hanging from the office ceiling (`G572..G573`).
    pub fn mangle_ceiling_visible(&self) -> bool {
        self.viewing == 0
            && !self.in_danger
            && !self.mangle_ready_kill
            && self.actors[Actor::Mangle as usize].zone == Zone::GotYouBox
    }

    /// Mangle overlay animation sequence (`Active 20`) when visible on the active camera (`G373..G378`).
    pub fn mangle_cam_seq(&self) -> Option<u16> {
        if self.viewing == 0 || self.camera_disruption_ticks > 0 {
            return None;
        }
        if self.actors[Actor::Mangle as usize].zone != Zone::Cam(self.viewing) {
            return None;
        }
        match self.viewing {
            11 => Some(0),
            10 => Some(12),
            1 | 7 => Some(14),
            2 => Some(13),
            _ => None,
        }
    }

    /// Blackout overlay opacity (`0.0` hidden .. `1.0` solid black, `G382..G401`).
    pub fn blackout_alpha(&self) -> f32 {
        if (self.blackout_ticks == 0 && self.blackout_fade_ticks == 0)
            || self.blackout_alpha_roll < 25
        {
            return 0.0;
        }
        (1.0 - (self.blackout_fade_ticks as f32 / 250.0)).clamp(0.0, 1.0)
    }
}

/// Camera button screen rectangles (`[x0, x1, y0, y1]`) matching `cam 01..12` in Frame 3.
const CAMERA_BUTTON_BOXES: [(f32, f32, f32, f32); 12] = [
    (572.0, 632.0, 537.0, 577.0), // cam 01
    (704.0, 764.0, 538.0, 578.0), // cam 2
    (572.0, 632.0, 471.0, 511.0), // cam 3
    (707.0, 767.0, 471.0, 511.0), // cam 4
    (578.0, 638.0, 631.0, 671.0), // cam 5
    (693.0, 753.0, 631.0, 671.0), // cam 6
    (728.0, 788.0, 411.0, 451.0), // cam 7
    (573.0, 633.0, 400.0, 440.0), // cam 8
    (885.0, 945.0, 370.0, 410.0), // cam 9
    (817.0, 877.0, 489.0, 529.0), // cam 10
    (920.0, 980.0, 445.0, 485.0), // cam 11
    (903.0, 963.0, 538.0, 578.0), // cam 12
];

#[cfg(test)]
mod tests {
    use super::*;

    fn play_night_1_to_6am(g: &mut Game) {
        // Basic Night 1 player loop: wind Cam 11, flash W.Foxy, and mask for office/vent threats.
        while g.status == Status::Playing {
            let foxy_needs_flash = g.actors[Actor::WitheredFoxy as usize].zone == Zone::HallStage1
                && g.foxy_flash_ticks <= 110;
            let vent_office_threat = [
                Actor::ToyBonnie,
                Actor::ToyChica,
                Actor::Mangle,
                Actor::BalloonBoy,
            ]
            .iter()
            .any(|&a| g.actors[a as usize].zone == Zone::InOffice);
            let need_mask = g.in_danger || (g.viewing == 0 && vent_office_threat);

            if need_mask {
                if g.viewing > 0 && g.monitor_state == MonitorState::Open {
                    g.toggle_monitor();
                } else if g.mask_state == MaskState::Off && g.monitor_state == MonitorState::Closed
                {
                    g.toggle_mask();
                }
                g.set_flashlight(false);
                g.set_winding(false);
            } else if g.mask_state == MaskState::On {
                g.toggle_mask();
            } else if foxy_needs_flash {
                g.set_winding(false);
                if g.monitor_state == MonitorState::Open {
                    g.toggle_monitor();
                } else if g.monitor_state == MonitorState::Closed && g.mask_state == MaskState::Off
                {
                    g.set_flashlight(true);
                }
            } else if g.viewing == 11 {
                g.set_flashlight(false);
                g.set_winding(g.music_box < 1800);
            } else if g.monitor_state == MonitorState::Open {
                g.set_flashlight(false);
                g.select_camera(11);
            } else if g.monitor_state == MonitorState::Closed && g.mask_state == MaskState::Off {
                g.set_flashlight(false);
                g.toggle_monitor();
            }
            g.tick(STEP);
        }
    }

    #[test]
    fn night_1_multi_seed_completion_and_exact_420s_clock() {
        for seed in [1u64, 7, 42, 1337, 9999] {
            let mut g = Game::new(1, seed, [0; 10]);
            assert_eq!(g.battery_life, 7000);
            assert_eq!(g.display_hour(), 12);
            play_night_1_to_6am(&mut g);
            assert_eq!(g.status, Status::Won, "seed {seed} should win Night 1");
            assert_eq!(g.hour, 6);
            assert_eq!(g.ticks, NIGHT_TICKS);
            assert!((g.elapsed() - 420.0).abs() < 1e-6);
            let evs = g.drain_events();
            assert!(evs.contains(&Event::Win));
            assert!(evs.contains(&Event::StopAll));
        }
    }

    #[test]
    fn rendering_frame_rate_does_not_change_simulation() {
        let mut a = Game::new(5, 12345, [0; 10]);
        let mut b = a.clone();
        a.tick(25.0);
        for _ in 0..3000 {
            b.tick(1.0 / 120.0);
        }
        assert_eq!(
            (a.ticks, a.music_box, a.battery_life, a.actors, a.rng),
            (b.ticks, b.music_box, b.battery_life, b.actors, b.rng)
        );
    }

    #[test]
    fn night_schedules_battery_and_ai_clamps() {
        assert_eq!(Game::new(1, 1, [0; 10]).battery_life, 7000);
        assert_eq!(Game::new(2, 1, [0; 10]).battery_life, 6000);
        assert_eq!(Game::new(3, 1, [0; 10]).battery_life, 5000);
        assert_eq!(Game::new(4, 1, [0; 10]).battery_life, 4000);
        assert_eq!(Game::new(5, 1, [0; 10]).battery_life, 3000);
        assert_eq!(Game::new(7, 1, [0; 10]).battery_life, 3000);

        // 10/20 Custom Night clamps: 15 (normal), 17 (W.Foxy), 10 (Golden Freddy).
        let g = Game::new(7, 1, [20; 10]);
        assert_eq!(g.ai[Actor::WitheredFreddy as usize], 15);
        assert_eq!(g.ai[Actor::WitheredBonnie as usize], 15);
        assert_eq!(g.ai[Actor::WitheredChica as usize], 15);
        assert_eq!(g.ai[Actor::WitheredFoxy as usize], 17);
        assert_eq!(g.ai[Actor::ToyFreddy as usize], 15);
        assert_eq!(g.ai[Actor::ToyBonnie as usize], 15);
        assert_eq!(g.ai[Actor::ToyChica as usize], 15);
        assert_eq!(g.ai[Actor::Mangle as usize], 15);
        assert_eq!(g.ai[Actor::BalloonBoy as usize], 15);
        assert_eq!(g.ai[11], 10);
        assert_eq!(g.ai[Actor::Puppet as usize], 15);
    }

    #[test]
    fn mask_blackout_defense_saves_or_kills_based_on_reaction_window() {
        // Putting mask on before time_left expires saves against W.Bonnie blackout.
        let mut saved = Game::new(3, 1, [0; 10]);
        saved.actors[Actor::WitheredBonnie as usize].zone = Zone::InOffice;
        saved.tick(STEP);
        assert!(saved.in_danger);
        assert_eq!(saved.time_allowed, 60);
        assert_eq!(saved.got_you_stage, 1);

        saved.toggle_mask();
        assert_eq!(saved.mask_state, MaskState::PuttingOn);
        saved.tick(MASK_DOWN_TICKS as f64 * STEP);
        assert_eq!(saved.mask_state, MaskState::On);
        assert_eq!(saved.got_you_stage, 0);

        // Blackout finishes after 300 ticks, retreating W.Bonnie to Cam 7.
        saved.tick(305.0 * STEP);
        assert!(!saved.in_danger);
        assert_eq!(
            saved.actors[Actor::WitheredBonnie as usize].zone,
            Zone::Cam(7)
        );
        assert_eq!(saved.status, Status::Playing);

        // Failing to mask within time_allowed results in GotYouBox and death on mask up.
        let mut doomed = Game::new(3, 1, [0; 10]);
        doomed.actors[Actor::WitheredBonnie as usize].zone = Zone::InOffice;
        doomed.tick(302.0 * STEP);
        assert_eq!(doomed.got_you_stage, 2);
        assert_eq!(
            doomed.actors[Actor::WitheredBonnie as usize].zone,
            Zone::GotYouBox
        );
        doomed.toggle_monitor();
        doomed.tick(FLIP_UP_TICKS as f64 * STEP);
        doomed.toggle_monitor();
        doomed.tick(STEP);
        assert_eq!(doomed.status, Status::Jumpscared(Killer::WitheredBonnie));
        doomed.tick(Killer::WitheredBonnie.duration());
        assert!(doomed.jumpscare_finished);
        assert!(doomed.drain_events().contains(&Event::JumpscareFinished));
    }

    #[test]
    fn withered_foxy_hall_flash_stun_and_retreat() {
        let mut g = Game::new(2, 10, [0; 10]);
        g.actors[Actor::WitheredFoxy as usize].zone = Zone::HallStage1;
        g.set_flashlight(true);
        // Night 2 threshold is > 200 flash ticks; tick 205 frames with Ctrl held.
        g.tick(205.0 * STEP);
        assert!(g.foxy_flash_ticks > 200);
        assert_eq!(
            g.actors[Actor::WitheredFoxy as usize].zone,
            Zone::HallStage1
        );
        assert!(g.battery_life < g.battery_max);

        // Release Ctrl and wait 1.00s for viewing_hall_light to expire + 50-tick cooldown.
        g.set_flashlight(false);
        g.tick(120.0 * STEP);
        assert_eq!(g.actors[Actor::WitheredFoxy as usize].zone, Zone::Cam(8));
        assert_eq!(g.foxy_flash_ticks, 0);
        assert!(g.hall_movement_ticks > 0);
    }

    #[test]
    fn music_box_wind_unwind_and_puppet_escape_kill() {
        let mut g = Game::new(6, 5, [0; 10]);
        g.drain_events();
        // Night 6 drains 6 per 0.05s (120/s): 2000 -> 0 in ~16.7s.
        g.tick(17.0);
        assert_eq!(g.music_box, 0);
        assert!(g.music_warning_fast() == Some(true));

        // Wind on Cam 11 snaps < 300 to 300 and adds +5/tick.
        g.toggle_monitor();
        g.tick(FLIP_UP_TICKS as f64 * STEP);
        g.select_camera(11);
        g.set_winding(true);
        g.tick(STEP);
        assert_eq!(g.music_box, 300);
        g.set_winding(false);

        // Let box drain completely and wait for Puppet to escape and kill (unblockable by mask).
        // Isolate Puppet from W.Foxy/other Night 6 threats for this deterministic unit test.
        g.ai = [0; 12];
        g.ai[Actor::Puppet as usize] = 15;
        g.foxy_pressure = -10_000;
        g.actors[Actor::WitheredFoxy as usize].zone = Zone::Cam(8);
        for (i, a) in g.actors.iter_mut().enumerate() {
            if i != Actor::Puppet as usize {
                a.move_flag = 0;
                a.cooldown = 999_999;
            }
        }
        g.toggle_monitor();
        g.tick(FLIP_DOWN_TICKS as f64 * STEP);
        g.toggle_mask();
        g.tick(MASK_DOWN_TICKS as f64 * STEP);
        assert_eq!(g.mask_state, MaskState::On);

        let mut saw_puppet_kill = false;
        for _ in 0..3600 {
            g.tick(STEP);
            if g.status == Status::Jumpscared(Killer::Puppet) {
                saw_puppet_kill = true;
                break;
            }
        }
        assert!(
            saw_puppet_kill,
            "Puppet should escape and kill through mask (status={:?})",
            g.status
        );
        assert!(g.puppet_kill);
    }

    #[test]
    fn bb_flashlight_jam_allows_cam10_and_blocks_office_and_vents() {
        let mut g = Game::new(3, 1, [0; 10]);
        g.actors[Actor::BalloonBoy as usize].zone = Zone::InOffice;
        // Opening monitor triggers flip animation -> BB moves into GotYouBox on finish.
        g.toggle_monitor();
        g.tick((FLIP_UP_TICKS + 1) as f64 * STEP);
        assert!(g.bb_in_office_box());
        assert_eq!(g.viewing, 9);

        // Cam 9 flashlight is jammed by BB, Cam 10 still works!
        g.set_flashlight(true);
        g.tick(STEP);
        assert!(!g.lit);
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "error",
            channel: 12,
            volume: 50,
            looped: false,
        }));

        g.select_camera(10);
        g.tick(STEP);
        assert!(g.lit);

        // Closing monitor: office flashlight & vent lights are jammed and play error SFX.
        g.set_flashlight(false);
        g.toggle_monitor();
        g.tick((FLIP_DOWN_TICKS + 1) as f64 * STEP);
        g.drain_events();
        g.set_vent_light(0, true);
        g.tick(STEP);
        assert!(!g.vent_lights[0]);
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "error",
            channel: 12,
            volume: 50,
            looped: false,
        }));
    }

    #[test]
    fn shadow_bonnie_16bit_truncation_quirk_and_crash_or_dismiss() {
        // 1_000_000u32 as u16 == 16960; find a FusionRng state that returns 1 for random(1_000_000).
        let target_seed = (0u16..=u16::MAX)
            .find(|&s| {
                let mut r = FusionRng::new(s);
                r.random(1_000_000) == 1
            })
            .expect("must find 16-bit seed producing 1 for Random(1_000_000)");
        // Verify truncation math matches 16960 explicitly.
        assert_eq!(1_000_000u32 as u16, 16960);

        let mut g = Game::new(1, 0, [0; 10]);
        g.toggle_monitor();
        g.tick(FLIP_UP_TICKS as f64 * STEP);
        g.rng = FusionRng::new(target_seed);
        g.toggle_monitor();
        g.tick(STEP);
        assert!(g.rwqfsfasxc_visible);

        // Dismissing with flashlight saves the player.
        let mut g_dismiss = g.clone();
        g_dismiss.tick(FLIP_DOWN_TICKS as f64 * STEP);
        g_dismiss.set_flashlight(true);
        g_dismiss.tick(STEP);
        assert!(!g_dismiss.rwqfsfasxc_visible);
        assert_eq!(g_dismiss.status, Status::Playing);

        // Not dismissing crashes the application at the next 4.00s boundary.
        g.drain_events();
        g.tick(240.0 * STEP);
        assert_eq!(g.status, Status::CrashExit);
        assert_eq!(g.jumpscare, Some(Killer::ShadowBonnie));
        assert!(g.drain_events().contains(&Event::ExitApplication));
    }

    #[test]
    fn phone_call_at_2s_and_mute_button_behavior() {
        let mut g = Game::new(2, 1, [0; 10]);
        g.drain_events();
        g.tick(119.0 * STEP);
        assert!(!g.mute_call_visible);
        g.tick(STEP);
        assert!(g.mute_call_visible);
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "call 2b",
            channel: 21,
            volume: 60,
            looped: false,
        }));
        g.mute_call();
        assert!(!g.mute_call_visible);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 21,
            volume: 0,
        }));
    }

    #[test]
    fn golden_freddy_hallway_and_yellowbear_office_mechanics() {
        let g5 = Game::new(5, 1, [20; 10]);
        assert_eq!(g5.ai[11], 0);

        let mut g = Game::new(6, 1, [0; 10]);
        g.yellowbear_visible = true;
        g.toggle_mask();
        g.tick(MASK_DOWN_TICKS as f64 * STEP);
        assert!(!g.yellowbear_visible);
        assert!(g.yellowbear_dismissed);
        assert_eq!(g.status, Status::Playing);

        let mut g_kill = Game::new(6, 1, [0; 10]);
        g_kill.yellowbear_visible = true;
        g_kill.set_flashlight(true);
        g_kill.tick(60.0 * STEP);
        assert!(g_kill.golden_in_box);
        assert_eq!(g_kill.status, Status::Jumpscared(Killer::GoldenFreddy));
    }

    #[test]
    fn mangle_ceiling_garble_and_office_return_kill() {
        let mut g = Game::new(5, 1, [0; 10]);
        g.actors[Actor::Mangle as usize].zone = Zone::InOffice;
        g.drain_events();
        g.toggle_monitor();
        g.tick((FLIP_UP_TICKS + 1) as f64 * STEP);
        assert_eq!(g.actors[Actor::Mangle as usize].zone, Zone::GotYouBox);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 16,
            volume: 40,
        }));

        g.toggle_monitor();
        g.tick((FLIP_DOWN_TICKS + 1) as f64 * STEP);
        assert!(g.mangle_ceiling_visible());
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 16,
            volume: 60,
        }));

        g.toggle_monitor();
        g.tick((FLIP_UP_TICKS + 1) as f64 * STEP);
        g.mangle_ready_kill = true;
        g.toggle_monitor();
        g.tick(STEP);
        assert_eq!(g.status, Status::Jumpscared(Killer::Mangle));
    }

    #[test]
    fn audio_sync_volumes_music_box_proximity_and_easter_eggs() {
        let mut g = Game::new(1, 1, [0; 10]);
        let start = g.drain_events();
        assert!(start.contains(&Event::PlayChannel {
            sample: "In_The_Depths_C",
            channel: 1,
            volume: 50,
            looped: true,
        }));
        assert!(start.contains(&Event::PlayChannel {
            sample: "fansound",
            channel: 6,
            volume: 40,
            looped: true,
        }));

        g.toggle_mask();
        g.tick(MASK_DOWN_TICKS as f64 * STEP);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 8,
            volume: 60,
        }));
        g.toggle_mask();
        g.tick(MASK_UP_TICKS as f64 * STEP);

        g.toggle_monitor();
        g.tick(FLIP_UP_TICKS as f64 * STEP);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 13,
            volume: 5,
        }));
        g.select_camera(10);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 13,
            volume: 15,
        }));
        g.select_camera(11);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 13,
            volume: 40,
        }));
        g.select_camera(1);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 13,
            volume: 0,
        }));

        g.random_image = 3;
        g.select_camera(5);
        g.set_flashlight(true);
        g.tick(STEP);
        assert_eq!(g.scene_animation(), 96);

        g.actors[Actor::WitheredFreddy as usize].zone = Zone::Cam(7);
        g.actors[Actor::WitheredFoxy as usize].zone = Zone::HallStage1;
        g.select_camera(8);
        g.tick(STEP);
        assert_eq!(g.scene_animation(), 94);

        g.set_flashlight(false);
        g.toggle_monitor();
        g.tick(FLIP_DOWN_TICKS as f64 * STEP);
        g.random_image = 9;
        g.tick(STEP);
        assert!(g.jj_visible);
        g.drain_events();
        g.honk();
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "PartyFavorraspyPart_AC01__3",
            channel: 15,
            volume: 50,
            looped: false,
        }));
    }
}
