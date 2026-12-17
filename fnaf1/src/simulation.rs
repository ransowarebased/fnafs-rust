//! Deterministic 60 Hz FNAF 1 game simulation, independent of rendering/audio.
//!
//! Reconstructed from extracted Fusion events (group references below), with
//! the MIT FNAF1-Recomp AI_MECHANICS notes used as a navigation aid. This is a
//! game-specific state machine, not a complete Fusion event interpreter. RNG
//! is isolated from graphics; event-group references below identify recovered logic.

pub const STEP: f64 = 1.0 / 60.0;
pub const LEFT_DOOR: u16 = 100;
pub const RIGHT_DOOR: u16 = 101;
pub const OFFICE: u16 = 102;
pub const CAMERAS: [u16; 11] = [1, 2, 99, 3, 22, 33, 4, 42, 5, 6, 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    PowerOut,
    Jumpscare,
    Won,
    Dead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Killer {
    Freddy,
    Bonnie,
    Chica,
    Foxy,
    PowerOut,
    Golden,
}

impl Killer {
    pub fn animation(self) -> u16 {
        match self {
            Self::Bonnie => 35,
            Self::Chica => 44,
            Self::Foxy => 52,
            Self::Freddy => 65,
            Self::PowerOut => 0,
            Self::Golden => 0,
        }
    }
    pub fn duration(self) -> f64 {
        match self {
            Self::Bonnie | Self::Chica => 0.65,
            Self::Foxy => 25.0 / 30.0,
            Self::Freddy => 31.0 / 30.0,
            Self::PowerOut => 12.0,
            Self::Golden => 1.0,
        }
    }
}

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
    PowerOutStatic,
    ExitApplication,
    Win,
    Moved {
        who: usize,
        room: u16,
    },
}

#[derive(Clone, Debug)]
pub struct Game {
    pub night: u8,
    pub status: Status,
    /// Remaining power in tenths of one percent (999 = 99.9%).
    pub power: i32,
    /// Zero is midnight; six is the winning hour.
    pub hour: u8,
    /// Freddy, Bonnie, Chica, Foxy, in that order.
    pub ai: [u8; 4],
    /// Freddy, Bonnie and Chica use the original camera IDs. 100/101 are
    /// exterior door zones; 102 is inside the office.
    pub rooms: [u16; 3],
    pub pose: [u8; 3],
    pub foxy_stage: u8,
    pub monitor: bool,
    pub camera: u16,
    /// Targets; use toggle_door for player input. Animated doors reject clicks.
    pub doors: [bool; 2],
    pub lights: [bool; 2],
    pub jumpscare: Option<Killer>,
    pub state_time: f64,
    /// 0 = dark office, 1 = jingle, 2 = buzz, 3 = complete darkness.
    pub power_phase: u8,
    pub power_face_lit: bool,
    pub ticks: u64,
    pub foxy_bangs: u32,
    pub golden_present: bool,
    /// g348: 1..=100, refreshed when returning to office and frozen on cameras.
    pub random_for_pic: u8,
    /// Golden Freddy g425/g44: 0 inactive, 1 poster armed, 2 poster seen.
    pub golden_state: u8,
    pub hallucination_visible: bool,
    pub hallucination_time: f64,
    pub stare_variant: u8,
    pub light_flicker: bool,
    pub cam2a_lit: bool,
    pub static_alpha_coeff: u8,
    pub static_offset: u8,
    pub camera_disruption: u32,
    hallucination_ticks: u32,
    power_static_started: bool,
    exited: bool,
    last_fan_volume: u8,
    last_ballast_volume: u8,
    last_monitor_sfx_volume: u8,
    last_kitchen_chica_volume: u8,
    last_eerie_volume: u8,
    last_robotvoice_volume: u8,
    last_music_box_volume: u8,
    overlapping_walker: [bool; 2],
    windowscare_armed: [bool; 2],
    walker_move_ticks: [u8; 2],
    walker_disrupted: [bool; 2],
    rng: crate::rng::FusionRng,
    accumulator: f64,
    door_ticks: [u8; 2],
    move_channel: usize,
    branch: [bool; 2],
    opportunities: [f64; 4],
    foxy_cooldown: u32,
    foxy_stage_ticks: u32,
    freddy_pending: bool,
    freddy_ready: bool,
    freddy_delay: u32,
    golden_ticks: u32,
    phase_ticks: u32,
    events: Vec<Event>,
    screamed: bool,
}

impl Game {
    pub fn new(night: u8, seed: u64, custom_ai: [u8; 4]) -> Self {
        let mut g = Self {
            night: night.clamp(1, 7),
            status: Status::Playing,
            power: 999,
            hour: 0,
            ai: [0; 4],
            rooms: [1; 3],
            pose: [1; 3],
            foxy_stage: 0,
            monitor: false,
            camera: 1,
            doors: [false; 2],
            lights: [false; 2],
            jumpscare: None,
            state_time: 0.0,
            power_phase: 0,
            power_face_lit: false,
            ticks: 0,
            foxy_bangs: 0,
            golden_present: false,
            random_for_pic: 1,
            golden_state: 0,
            hallucination_visible: false,
            hallucination_time: 0.0,
            stare_variant: 1,
            light_flicker: true,
            cam2a_lit: false,
            static_alpha_coeff: 100,
            static_offset: 0,
            camera_disruption: 0,
            hallucination_ticks: 0,
            power_static_started: false,
            exited: false,
            last_fan_volume: 25,
            last_ballast_volume: 0,
            last_monitor_sfx_volume: 0,
            last_kitchen_chica_volume: 0,
            last_eerie_volume: 0,
            last_robotvoice_volume: 0,
            last_music_box_volume: 0,
            overlapping_walker: [true, true],
            windowscare_armed: [true, true],
            walker_move_ticks: [0, 0],
            walker_disrupted: [false, false],
            rng: crate::rng::FusionRng::new(seed as u16),
            accumulator: 0.0,
            door_ticks: [0; 2],
            move_channel: 0,
            branch: [false; 2],
            opportunities: [0.0; 4],
            foxy_cooldown: 0,
            foxy_stage_ticks: 0,
            freddy_pending: false,
            freddy_ready: false,
            freddy_delay: 0,
            golden_ticks: 0,
            phase_ticks: 0,
            events: Vec::new(),
            screamed: false,
        };
        g.ai = match g.night {
            1 => [0, 0, 0, 0],
            2 => [0, 3, 1, 1],
            3 => [1, 0, 5, 2],
            4 => [1 + g.random(2) as u8, 2, 4, 6],
            5 => [3, 5, 7, 5],
            6 => [4, 10, 12, 6],
            _ => custom_ai.map(|x| x.min(20)),
        };
        g.random_for_pic = 1 + g.random(100) as u8;
        g.static_offset = g.random(3) as u8;
        // Frame 3 g15/g143/g350: ambient startup channels.
        g.channel("Buzz_Fan_Florescent2", 1, 25, true);
        g.channel("ColdPresc B", 2, 50, true);
        g.channel("BallastHumMedium2", 3, 0, true);
        g.channel("robotvoice", 21, 0, true);
        g.channel("EerieAmbienceLargeSca_MV005", 18, 0, true);
        // Custom-night 1/9/8/7 is the original immediate Golden Freddy trigger.
        if g.night == 7 && g.ai == [1, 9, 8, 7] {
            g.kill(Killer::Golden);
        }
        g
    }

    fn random(&mut self, upper: u32) -> u32 {
        self.rng.random(upper)
    }
    fn channel(&mut self, sample: &'static str, channel: u8, volume: u8, looped: bool) {
        self.events.push(Event::PlayChannel {
            sample,
            channel,
            volume,
            looped,
        });
    }
    fn volume(&mut self, channel: u8, volume: u8) {
        self.events.push(Event::ChannelVolume { channel, volume });
    }
    fn roll(&mut self, who: usize) -> bool {
        self.random(20) < self.ai[who] as u32
    }
    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    pub fn usage(&self) -> u8 {
        1 + self.monitor as u8
            + self.doors.iter().filter(|&&b| b).count() as u8
            + self.lights.iter().filter(|&&b| b).count() as u8
    }
    pub fn elapsed(&self) -> f64 {
        self.ticks as f64 * STEP
    }
    pub fn foxy_elapsed(&self) -> f64 {
        self.foxy_stage_ticks as f64 * STEP
    }
    pub fn door_amount(&self, side: usize) -> f32 {
        if side > 1 {
            return 0.0;
        }
        let progress = self.door_ticks[side] as f32 / 32.0;
        if self.doors[side] {
            1.0 - progress
        } else {
            progress
        }
    }
    pub fn door_jammed(&self, side: usize) -> bool {
        side < 2 && self.rooms[side + 1] == OFFICE
    }
    pub fn toggle_door(&mut self, side: usize) {
        if side > 1 || self.status != Status::Playing || self.monitor {
            return;
        }
        if self.door_jammed(side) {
            self.events.push(Event::Sample("error"));
            return;
        }
        if self.door_ticks[side] != 0 {
            return;
        }
        self.doors[side] = !self.doors[side];
        self.door_ticks[side] = 32;
        self.events.push(Event::Sample("SFXBible_12478"));
    }
    pub fn set_light(&mut self, side: usize, on: bool) {
        if side > 1 || self.status != Status::Playing || self.monitor {
            return;
        }
        if self.door_jammed(side) {
            if on {
                self.events.push(Event::Sample("error"));
            }
            return;
        }
        if on {
            self.lights[1 - side] = false;
        }
        self.lights[side] = on;
    }
    pub fn toggle_monitor(&mut self) {
        if self.status != Status::Playing {
            return;
        }
        self.monitor = !self.monitor;
        self.lights = [false; 2];
        self.events.push(Event::Sample(if self.monitor {
            "CAMERA_VIDEO_LOA_60105303"
        } else {
            "put down"
        }));
        if self.monitor && self.golden_present {
            self.golden_present = false;
            self.golden_ticks = 0;
            self.golden_state = 0;
        }
        if !self.monitor {
            self.random_for_pic = 1 + self.random(100) as u8;
        }
        self.sync_audio_volumes();
        if self.monitor {
            self.check_walker_disruption(true);
        }
    }
    pub fn select_camera(&mut self, id: u16) {
        if self.monitor && CAMERAS.contains(&id) && id != self.camera {
            self.camera = id;
            self.events.push(Event::Sample("blip3"));
            self.sync_audio_volumes();
            self.check_walker_disruption(false);
        }
    }
    /// Advances at a fixed 60 Hz; presentation frame rate never changes AI.
    /// NaN/negative dt is ignored; no wall-clock dependency or frame-time cap.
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
    fn kill(&mut self, killer: Killer) {
        if !matches!(self.status, Status::Playing | Status::PowerOut) {
            return;
        }
        self.status = Status::Jumpscare;
        self.jumpscare = Some(killer);
        self.state_time = 0.0;
        self.monitor = false;
        self.lights = [false; 2];
        if matches!(killer, Killer::PowerOut | Killer::Golden) {
            self.events.push(Event::StopAll);
        } else if self.last_ballast_volume != 0 {
            self.last_ballast_volume = 0;
            self.volume(3, 0);
        }
        self.screamed = false;
        if matches!(killer, Killer::Foxy | Killer::PowerOut | Killer::Golden) {
            self.events.push(Event::Sample(if killer == Killer::Golden {
                "XSCREAM2"
            } else {
                "XSCREAM"
            }));
            self.screamed = true;
        }
    }
    fn step(&mut self) {
        self.state_time += STEP;
        if self.status == Status::Jumpscare {
            let killer = self.jumpscare.unwrap();
            let scream_at = if killer == Killer::Freddy {
                7.0 / 30.0
            } else {
                9.0 / 60.0
            };
            if !self.screamed && self.state_time + 1e-9 >= scream_at {
                self.events.push(Event::Sample("XSCREAM"));
                self.screamed = true;
            }
            if killer == Killer::Golden && self.state_time + 1e-9 >= 1.0 {
                if !self.exited {
                    self.events.push(Event::ExitApplication);
                    self.exited = true;
                }
                return;
            }
            // Frame 5 g3: animation 152 has 21 cells at speed60=36fps.
            if killer == Killer::PowerOut
                && !self.power_static_started
                && self.state_time + 1e-9 >= 21.0 / 36.0
            {
                self.power_static_started = true;
                self.events.push(Event::StopAll);
                self.channel("static", 1, 100, false);
                self.events.push(Event::PowerOutStatic);
            }
            if self.state_time + 1e-9 >= killer.duration() {
                self.status = Status::Dead;
                self.state_time = 0.0;
                self.events.push(Event::StopAll);
                if killer != Killer::PowerOut {
                    self.events.push(Event::Sample("static"));
                }
            }
            return;
        }
        if matches!(self.status, Status::Dead | Status::Won) {
            return;
        }
        self.ticks += 1;
        self.visual_tick();
        for t in &mut self.door_ticks {
            *t = t.saturating_sub(1);
        }
        for t in &mut self.walker_move_ticks {
            *t = t.saturating_sub(1);
        }
        // Local dump g264/265: minute starts at zero, then resets to ONE.
        // First hour is 90 seconds, later hours 89 seconds: 535-second night.
        if self.ticks == (90 + self.hour as u64 * 89) * 60 {
            self.hour += 1;
            if self.hour >= 6 {
                self.status = Status::Won;
                self.state_time = 0.0;
                self.events.push(Event::StopAll);
                self.events.push(Event::Win);
                return;
            }
            if (2..=4).contains(&self.hour) {
                self.ai[1] = self.ai[1].saturating_add(1);
            }
            if (3..=4).contains(&self.hour) {
                self.ai[2] = self.ai[2].saturating_add(1);
                self.ai[3] = self.ai[3].saturating_add(1);
            }
        }
        if self.status == Status::PowerOut {
            self.powerout_tick();
            return;
        }
        if self.ticks.is_multiple_of(60) {
            self.power -= self.usage() as i32;
            self.branch = [self.random(2) == 0, self.random(2) == 0];
        }
        let extra = match self.night {
            1 => 0,
            2 => 360,
            3 => 300,
            4 => 240,
            _ => 180,
        };
        if extra != 0 && self.ticks.is_multiple_of(extra) {
            self.power -= 1;
        }
        if self.power <= 0 {
            self.begin_powerout();
            return;
        }
        if self.monitor && self.ticks.is_multiple_of(6) {
            self.foxy_cooldown = 50 + self.random(1000);
        }
        if !self.monitor {
            self.foxy_cooldown = self.foxy_cooldown.saturating_sub(1);
        }
        // g188/189: Chica overwrites Bonnie when both succeed this tick.
        let mut due = [false; 4];
        for (i, interval) in [3.02, 4.97, 4.98, 5.01].iter().enumerate() {
            self.opportunities[i] += STEP;
            if self.opportunities[i] + 1e-9 >= *interval {
                self.opportunities[i] -= interval;
                due[i] = true;
            }
        }
        for i in [1, 2] {
            if due[i] && self.rooms[i] != OFFICE && self.roll(i) {
                self.move_channel = i;
                self.pose[i] = 1 + self.random(2) as u8;
            }
        }
        if due[0] && !self.monitor && self.rooms[0] != OFFICE && self.roll(0) {
            self.freddy_pending = true;
        }
        if due[3]
            && self.foxy_stage < 3
            && self.foxy_cooldown == 0
            && (!self.monitor || self.camera != 99)
            && self.roll(3)
        {
            self.foxy_stage += 1;
            self.foxy_stage_ticks = 0;
        }
        self.move_walker();
        self.check_walker_disruption(true);
        self.freddy_tick();
        self.foxy_tick();
        for side in 0..2 {
            let door = [LEFT_DOOR, RIGHT_DOOR][side];
            if self.rooms[side + 1] != door {
                self.windowscare_armed[side] = true;
            } else if !self.monitor
                && self.lights[side]
                && self.light_flicker
                && self.windowscare_armed[side]
            {
                self.windowscare_armed[side] = false;
                self.events.push(Event::Sample("windowscare"));
            }
            if self.rooms[side + 1] == OFFICE {
                // g277/279 use the frame-global every30000ms timer, not entry time.
                if !self.monitor || self.ticks.is_multiple_of(1800) {
                    if self.monitor {
                        self.toggle_monitor();
                    }
                    self.kill(if side == 0 {
                        Killer::Bonnie
                    } else {
                        Killer::Chica
                    });
                }
            }
        }
        self.golden_tick();
        if self.status == Status::Playing {
            self.ambient_tick();
            self.sync_audio_volumes();
        }
    }

    fn visual_tick(&mut self) {
        self.hallucination_time = self.ticks as f64 * STEP;
        self.camera_disruption = self.camera_disruption.saturating_sub(1);
        // g122: Active 3 alt2 = 1 + random(10) governs hall light flicker (>1) and CAM 2A (<=3).
        let flicker_roll = 1 + self.random(10) as u8;
        self.light_flicker = flicker_roll > 1;
        self.cam2a_lit = flicker_roll <= 3;
        // g13/g14: transparency coefficient is a tick random plus a one-second offset.
        if self.ticks.is_multiple_of(60) {
            self.static_offset = self.random(3) as u8;
        }
        self.static_alpha_coeff = 150 + self.random(50) as u8 + self.static_offset * 15;
        if self.ticks.is_multiple_of(3) {
            self.stare_variant = 1 + self.random(30) as u8;
        }
        // g413–419: 1/1000 each second arms a 100-tick hallucination; 1/10 flicker.
        if self.ticks.is_multiple_of(60) && self.random(1000) == 1 {
            self.hallucination_ticks = 1;
        }
        if self.hallucination_ticks > 0 {
            self.hallucination_visible = self.random(10) == 1;
            if self.hallucination_visible && self.last_robotvoice_volume != 100 {
                self.last_robotvoice_volume = 100;
                self.volume(21, 100);
            }
            self.hallucination_ticks += 1;
            if self.hallucination_ticks > 100 {
                self.hallucination_ticks = 0;
            }
        } else {
            self.hallucination_visible = false;
        }
    }
    fn trigger_disruption(&mut self, emit_blip: bool) {
        let was_active = self.camera_disruption > 0;
        self.camera_disruption = 300;
        if emit_blip && !was_active {
            self.events.push(Event::Sample("blip3"));
        }
        let sound = ["COMPUTER_DIGITAL_L2076505", "garble1", "garble2", "garble3"]
            [self.random(4) as usize];
        self.channel(sound, 5, 100, false);
    }
    fn check_walker_disruption(&mut self, emit_blip: bool) {
        if !self.monitor || self.status != Status::Playing {
            return;
        }
        for side in 0..2 {
            if self.walker_move_ticks[side] > 0
                && !self.walker_disrupted[side]
                && self.camera == self.rooms[side + 1]
            {
                self.walker_disrupted[side] = true;
                self.trigger_disruption(emit_blip);
            }
        }
    }
    fn sync_audio_volumes(&mut self) {
        let fan = if self.monitor { 10 } else { 25 };
        if fan != self.last_fan_volume {
            self.last_fan_volume = fan;
            self.volume(1, fan);
        }
        let ballast = if !self.monitor && (self.lights[0] || self.lights[1]) && self.light_flicker {
            100
        } else {
            0
        };
        if ballast != self.last_ballast_volume {
            self.last_ballast_volume = ballast;
            self.volume(3, ballast);
        }
        let mon_sfx = if self.monitor { 100 } else { 0 };
        if mon_sfx != self.last_monitor_sfx_volume {
            self.last_monitor_sfx_volume = mon_sfx;
            self.volume(6, mon_sfx);
        }
        let kitchen_chica = if self.rooms[2] != 6 {
            0
        } else if !self.monitor {
            10
        } else if self.camera != 6 {
            20
        } else {
            75
        };
        if kitchen_chica != self.last_kitchen_chica_volume {
            self.last_kitchen_chica_volume = kitchen_chica;
            self.volume(10, kitchen_chica);
        }
        let music_box = if self.rooms[0] != 6 {
            0
        } else if self.monitor && self.camera == 6 {
            50
        } else {
            5
        };
        if music_box != self.last_music_box_volume {
            self.last_music_box_volume = music_box;
            self.volume(22, music_box);
        }
        // g212–213: watching Bonnie or Chica's room mutes deep steps on channel 8.
        for side in 0..2 {
            let now = self.camera == self.rooms[side + 1];
            if now && !self.overlapping_walker[side] {
                self.volume(8, 0);
            }
            self.overlapping_walker[side] = now;
        }
    }
    fn ambient_tick(&mut self) {
        // g269–271, exact timer periods and probabilities.
        if self.ticks.is_multiple_of(240) && self.foxy_stage == 0 && self.random(30) == 0 {
            self.channel(
                "pirate song2",
                13,
                if self.monitor && self.camera == 99 {
                    15
                } else {
                    5
                },
                false,
            );
        }
        // g245–250: Chica kitchen pots & pans on channel 10 every 4s.
        if self.rooms[2] == 6 && self.ticks.is_multiple_of(240) {
            let vol = if !self.monitor {
                10
            } else if self.camera != 6 {
                20
            } else {
                75
            };
            let sample = match self.random(10) {
                0 => Some("OVEN-DRA_1_GEN-HDF18119"),
                1 => Some("OVEN-DRA_2_GEN-HDF18120"),
                2 | 3 => Some("OVEN-DRA_7_GEN-HDF18121"),
                4 => Some("OVEN-DRAWE_GEN-HDF18122"),
                _ => None,
            };
            if let Some(s) = sample {
                self.last_kitchen_chica_volume = vol;
                self.channel(s, 10, vol, false);
            }
        }
        if self.ticks.is_multiple_of(300) {
            if self.random(30) == 0 {
                self.channel("circus", 15, 5, false);
            }
            if self.monitor && self.rooms[1..].contains(&OFFICE) && self.random(3) == 0 {
                let sound = [
                    "Vocals_Breaths_S_35972006",
                    "Vocals_Breaths_S_35972008",
                    "Vocals_Breaths_S_35972012",
                    "Vocals_Breaths_S_35972014",
                ][self.random(4) as usize];
                self.channel(sound, 14, 50, false);
            }
        }
        if self.ticks.is_multiple_of(600) && self.random(50) == 0 {
            let volume = 10 + self.random(40) as u8;
            self.channel("DOOR_POUNDING_ME_D0291401", 20, volume, false);
        }
        if self.rooms[0] == 6 && self.ticks.is_multiple_of(18000) {
            let vol = if self.monitor && self.camera == 6 {
                50
            } else {
                5
            };
            self.last_music_box_volume = vol;
            self.channel("music box", 22, vol, false);
        }
        // g351–359, volume zone g396 translated from actual instance rectangles.
        let near = self.rooms[1..]
            .iter()
            .filter(|&&r| [3, 22, 33, 4, 42, LEFT_DOOR, RIGHT_DOOR].contains(&r))
            .count() as u8;
        let danger = near + (self.foxy_stage >= 2) as u8;
        let eerie = if self.rooms[0] == OFFICE {
            100
        } else {
            [0, 30, 50, 75][danger as usize]
        };
        if eerie != self.last_eerie_volume {
            self.volume(18, eerie);
            self.last_eerie_volume = eerie;
        }
        // g381–385: robotvoice grows near the hall corners on nights4+.
        if self.hallucination_ticks == 0 {
            let corner = (self.rooms[1] == 22) || (self.rooms[2] == 42);
            if !corner {
                if self.last_robotvoice_volume != 0 {
                    self.last_robotvoice_volume = 0;
                    self.volume(21, 0);
                }
            } else if self.night >= 4 && self.ticks.is_multiple_of(6) {
                let scale = if self.monitor
                    && ((self.camera == 22 && self.rooms[1] == 22)
                        || (self.camera == 42 && self.rooms[2] == 42))
                {
                    20
                } else {
                    5
                };
                let volume = 1 + self.random(5) as u8 * scale;
                self.last_robotvoice_volume = volume;
                self.volume(21, volume);
            }
        }
    }
    fn golden_tick(&mut self) {
        // g425 is global: arm the poster on the one-in-100000 per-second roll.
        // It only becomes dangerous after CAM2B is viewed without Bonnie there.
        if self.ticks.is_multiple_of(60) && self.random(100000) == 1 {
            self.golden_state = 1;
        }
        if self.monitor && self.camera == 22 && self.rooms[1] != 22 && self.golden_state == 1 {
            self.golden_state = 2;
            self.events.push(Event::Sample("Laugh_Giggle_Girl_1"));
        }
        if !self.monitor && self.golden_state == 2 {
            self.golden_present = true;
        }
        if self.golden_present {
            if self.monitor {
                self.golden_present = false;
                self.golden_state = 0;
                self.golden_ticks = 0;
            } else {
                if self.golden_ticks == 0 {
                    self.hallucination_ticks = 1;
                } // g424
                self.golden_ticks += 1;
                if self.golden_ticks >= 300 {
                    self.kill(Killer::Golden);
                }
            }
        }
    }

    fn moved(&mut self, who: usize, room: u16) {
        let previous = self.rooms[who];
        self.rooms[who] = room;
        // g192–195/216–217: Bonnie/Chica moving out of or into a watched room interrupts its feed.
        if who > 0 {
            self.walker_move_ticks[who - 1] = 10;
            self.walker_disrupted[who - 1] = false;
            if self.monitor && (self.camera == previous || self.camera == room) {
                self.walker_disrupted[who - 1] = true;
                self.trigger_disruption(true);
            }
        }
        self.events.push(Event::Moved { who, room });
        if who == 0 {
            let sample = [
                "Laugh_Giggle_Girl_1d",
                "Laugh_Giggle_Girl_2d",
                "Laugh_Giggle_Girl_8d",
            ][self.random(3) as usize];
            let (ch16, ch24) = match room {
                2 => (15, 30),
                7 => (20, 35),
                6 => (30, 40),
                4 if previous == 42 => (60, 75),
                4 => (40, 60),
                42 => (60, 75),
                OFFICE => (80, 100),
                _ => (100, 75),
            };
            self.channel(sample, 16, ch16, false);
            self.channel("running fast3", 24, ch24, false);
            if room == OFFICE {
                self.channel("whispering2", 25, 100, false);
            }
            if room == 6 {
                let vol = if self.monitor && self.camera == 6 {
                    50
                } else {
                    5
                };
                self.last_music_box_volume = vol;
                self.channel("music box", 22, vol, false);
            }
        } else if room != OFFICE {
            let volume = match (who, previous, room) {
                (1, 1 | 5, _) => 10,
                (1, 2, _) => 20,
                (1, 3 | 33 | LEFT_DOOR, _) => 30,
                (1, 22, _) => 40,
                (2, 1 | 2, _) => 10,
                (2, 6, 7) => 10,
                (2, 6 | 7, _) => 20,
                (2, 4, _) => 30,
                (2, 42 | RIGHT_DOOR, _) => 40,
                _ => 40,
            };
            self.channel("deep steps", 8, volume, false);
        }
    }
    fn move_walker(&mut self) {
        let i = self.move_channel;
        if i == 0 {
            return;
        }
        let side = i - 1;
        let at_door = self.rooms[i] == [LEFT_DOOR, RIGHT_DOOR][side];
        if at_door && self.door_ticks[side] != 0 {
            return;
        }
        self.move_channel = 0;
        let a = self.branch[side];
        let dest = if i == 1 {
            match self.rooms[1] {
                1 => {
                    if a {
                        5
                    } else {
                        2
                    }
                }
                5 => {
                    if a {
                        2
                    } else {
                        3
                    }
                }
                2 => {
                    if a {
                        5
                    } else {
                        3
                    }
                }
                3 => {
                    if a {
                        33
                    } else {
                        22
                    }
                }
                22 => {
                    if a {
                        33
                    } else {
                        LEFT_DOOR
                    }
                }
                33 => {
                    if a {
                        LEFT_DOOR
                    } else {
                        3
                    }
                }
                LEFT_DOOR => {
                    if self.doors[0] {
                        2
                    } else {
                        OFFICE
                    }
                }
                _ => return,
            }
        } else {
            match self.rooms[2] {
                1 => 2,
                2 => {
                    if a {
                        7
                    } else {
                        6
                    }
                }
                6 => {
                    if a {
                        7
                    } else {
                        4
                    }
                }
                7 => {
                    if a {
                        6
                    } else {
                        4
                    }
                }
                4 => {
                    if a {
                        2
                    } else {
                        42
                    }
                }
                42 => {
                    if a {
                        4
                    } else {
                        RIGHT_DOOR
                    }
                }
                RIGHT_DOOR => {
                    if self.doors[1] {
                        4
                    } else {
                        OFFICE
                    }
                }
                _ => return,
            }
        };
        self.moved(i, dest);
    }
    fn freddy_tick(&mut self) {
        if self.rooms[0] == OFFICE {
            self.lights = [false; 2];
            if !self.monitor
                && self.foxy_stage < 5
                && self.ticks.is_multiple_of(60)
                && self.random(4) == 1
            {
                self.kill(Killer::Freddy);
            }
            return;
        }
        if self.monitor && self.camera == self.rooms[0] {
            self.freddy_delay = 0;
        } else if self.freddy_pending {
            self.freddy_delay += 1;
        }
        if self.freddy_pending
            && !self.monitor
            && self.freddy_delay as i32 >= 1000 - self.ai[0] as i32 * 100
        {
            self.freddy_ready = true;
        }
        if !self.freddy_ready {
            return;
        }
        let dest = match self.rooms[0] {
            1 if self.rooms[1] != 1 && self.rooms[2] != 1 => 2,
            2 => 7,
            7 => 6,
            6 => 4,
            4 if !self.lights[1] => 42,
            42 if self.monitor
                && self.camera != 42
                && !self.doors[1]
                && self.door_ticks[1] == 0 =>
            {
                OFFICE
            }
            42 if self.monitor
                && self.camera != 42
                && self.camera != 4
                && self.doors[1]
                && self.door_ticks[1] == 0 =>
            {
                4
            }
            _ => return,
        };
        self.moved(0, dest);
        self.freddy_ready = false;
        self.freddy_pending = false;
        self.freddy_delay = 0;
    }
    fn foxy_tick(&mut self) {
        if self.foxy_stage >= 3 {
            self.foxy_stage_ticks += 1;
        }
        // g40: CAM 2A, not the Cove, triggers the sprint when Foxy is gone.
        if self.foxy_stage == 3 && self.monitor && self.camera == 3 {
            self.foxy_stage = 4;
            self.foxy_stage_ticks = 1;
            self.events.push(Event::Sample("run"));
        }
        if (self.foxy_stage == 3 && self.foxy_stage_ticks > 1500)
            || (self.foxy_stage == 4 && self.foxy_stage_ticks > 100)
        {
            self.foxy_stage = 5;
        }
        if self.foxy_stage == 5 {
            if self.monitor {
                self.toggle_monitor();
            }
            if self.door_ticks[0] != 0 {
                return;
            }
            if !self.doors[0] {
                self.kill(Killer::Foxy);
            } else {
                self.power -= 10 + 50 * self.foxy_bangs as i32;
                self.foxy_bangs += 1;
                self.foxy_stage = self.random(2) as u8;
                self.foxy_stage_ticks = 0;
                self.events.push(Event::Sample("knock2"));
            }
        }
    }
    fn begin_powerout(&mut self) {
        self.power = 0;
        self.status = Status::PowerOut;
        self.state_time = 0.0;
        self.phase_ticks = 0;
        self.power_phase = 0;
        self.monitor = false;
        let mut any_door_closed = false;
        for side in 0..2 {
            if self.doors[side] {
                self.doors[side] = false;
                self.door_ticks[side] = 32;
                any_door_closed = true;
            }
        }
        self.lights = [false; 2];
        self.events.push(Event::StopAll);
        if any_door_closed {
            self.events.push(Event::Sample("SFXBible_12478"));
        }
        self.channel("powerdown", 1, 100, false);
        self.channel("ambience2", 2, 50, true);
    }
    fn powerout_tick(&mut self) {
        self.phase_ticks += 1;
        let n = self.phase_ticks;
        let advance = match self.power_phase {
            // g272/273/291/292 are frame-global every timers, not phase delays.
            0 | 1 => {
                self.ticks.is_multiple_of(1200)
                    || (self.ticks.is_multiple_of(300) && self.random(5) == 0)
            }
            2 => n > 20,
            _ => {
                self.ticks.is_multiple_of(1200)
                    || (self.ticks.is_multiple_of(120) && self.random(5) == 0)
            }
        };
        if self.power_phase == 1 && self.ticks.is_multiple_of(3) {
            self.power_face_lit = self.random(4) == 0;
        }
        if self.power_phase == 2 {
            self.power_face_lit = self.random(2) == 0;
            self.volume(2, if self.power_face_lit { 50 } else { 0 });
        }
        if advance {
            self.phase_ticks = 0;
            self.power_phase += 1;
            match self.power_phase {
                1 => self.channel("music box", 30, 100, false),
                2 => {
                    self.events.push(Event::StopAll);
                    self.channel("Buzz_Fan_Florescent2", 2, 50, false);
                }
                3 => {
                    self.events.push(Event::StopAll);
                    self.power_face_lit = false;
                }
                _ => self.kill(Killer::PowerOut),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn power_and_clock_use_real_seconds() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.tick(89.0);
        assert_eq!(g.hour, 0);
        assert_eq!(g.power, 910);
        g.tick(1.0);
        assert_eq!(g.hour, 1);
        assert_eq!(g.power, 909);
        g.tick(88.0);
        assert_eq!(g.hour, 1);
        g.tick(1.0);
        assert_eq!(g.hour, 2);
        assert_eq!(g.ai, [0, 1, 0, 0]);
    }
    #[test]
    fn rendering_frame_rate_does_not_change_simulation() {
        let mut a = Game::new(6, 123, [0; 4]);
        let mut b = a.clone();
        a.tick(12.0);
        for _ in 0..1440 {
            b.tick(1.0 / 120.0);
        }
        assert_eq!(
            (a.ticks, a.power, a.rooms, a.foxy_stage, a.rng),
            (b.ticks, b.power, b.rooms, b.foxy_stage, b.rng)
        );
    }
    #[test]
    fn doors_take_32_ticks_and_lights_are_exclusive() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.toggle_door(0);
        g.tick(16.0 * STEP);
        assert_eq!(g.door_amount(0), 0.5);
        g.toggle_door(0);
        assert!(g.doors[0]);
        g.tick(16.0 * STEP);
        assert_eq!(g.door_amount(0), 1.0);
        g.set_light(0, true);
        g.set_light(1, true);
        assert_eq!(g.lights, [false, true]);
    }
    #[test]
    fn walker_cannot_enter_through_a_closed_door() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.rooms[1] = LEFT_DOOR;
        g.toggle_door(0);
        g.move_channel = 1;
        g.tick(31.0 * STEP);
        assert_eq!(g.rooms[1], LEFT_DOOR);
        g.tick(STEP);
        assert_eq!(g.rooms[1], 2);
        assert_eq!(g.status, Status::Playing);
    }
    #[test]
    fn foxy_run_is_triggered_by_west_hall_and_closed_door_drains_power() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.foxy_stage = 3;
        g.toggle_door(0);
        g.tick(32.0 * STEP);
        g.toggle_monitor();
        g.select_camera(3);
        g.tick(STEP);
        assert_eq!(g.foxy_stage, 4);
        g.tick(100.0 * STEP);
        assert_eq!(g.foxy_bangs, 1);
        assert!(g.foxy_stage < 2);
        assert!(!g.monitor);
        assert_eq!(g.status, Status::Playing);
    }
    #[test]
    fn six_am_wins_even_during_powerout() {
        let mut g = Game::new(1, 42, [0; 4]);
        g.ticks = 32099;
        g.hour = 5;
        g.status = Status::PowerOut;
        g.power_phase = 3;
        g.phase_ticks = 1199;
        g.tick(STEP);
        assert_eq!(g.status, Status::Won);
        assert_eq!(g.hour, 6);
    }
    #[test]
    fn foxys_consecutive_bangs_cost_one_then_six_percent() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.doors[0] = true;
        g.foxy_stage = 5;
        g.foxy_tick();
        assert_eq!(g.power, 989);
        g.foxy_stage = 5;
        g.foxy_tick();
        assert_eq!(g.power, 929);
    }
    #[test]
    fn foxy_waits_for_door_to_finish_closing_before_banging() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.toggle_door(0);
        g.foxy_stage = 5;
        g.tick(31.0 * STEP);
        assert_eq!(g.foxy_bangs, 0);
        g.tick(STEP);
        assert_eq!(g.foxy_bangs, 1);
        assert_eq!(g.status, Status::Playing);
    }
    #[test]
    fn looking_at_freddy_resets_his_pending_delay() {
        let mut g = Game::new(3, 1, [0; 4]);
        g.freddy_pending = true;
        g.tick(60.0 * STEP);
        assert_eq!(g.freddy_delay, 60);
        g.toggle_monitor();
        g.select_camera(1);
        g.tick(STEP);
        assert_eq!(g.freddy_delay, 0);
        assert!(!g.freddy_ready);
    }
    #[test]
    fn night_six_and_custom_use_the_extracted_activity_values() {
        assert_eq!(Game::new(6, 1, [20; 4]).ai, [4, 10, 12, 6]);
        assert_eq!(Game::new(7, 1, [23, 8, 7, 6]).ai, [20, 8, 7, 6]);
        assert_eq!(
            Game::new(7, 1, [1, 9, 8, 7]).jumpscare,
            Some(Killer::Golden)
        );
    }
    #[test]
    fn golden_requires_poster_seen_and_camera_can_dismiss_him() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.golden_state = 1;
        g.tick(STEP);
        assert!(!g.golden_present);
        g.toggle_monitor();
        g.select_camera(22);
        g.tick(STEP);
        assert_eq!(g.golden_state, 2);
        assert!(!g.golden_present);
        g.toggle_monitor();
        g.tick(299.0 * STEP);
        assert!(g.golden_present);
        assert_eq!(g.status, Status::Playing);
        g.toggle_monitor();
        g.tick(STEP);
        assert!(!g.golden_present);
        assert_eq!(g.golden_state, 0);
        assert_eq!(g.status, Status::Playing);
    }
    #[test]
    fn golden_kills_after_300_visible_ticks() {
        let mut g = Game::new(1, 2, [0; 4]);
        g.golden_state = 2;
        g.tick(299.0 * STEP);
        assert_eq!(g.status, Status::Playing);
        g.tick(STEP);
        assert_eq!(g.jumpscare, Some(Killer::Golden));
    }
    #[test]
    fn camera_picture_variant_is_stable_until_returning_to_office() {
        let mut g = Game::new(1, 3, [0; 4]);
        g.toggle_monitor();
        let variant = g.random_for_pic;
        g.tick(2.0);
        assert_eq!(g.random_for_pic, variant);
        g.toggle_monitor();
        assert!((1..=100).contains(&g.random_for_pic));
    }
    #[test]
    fn golden_exit_is_emitted_once_after_one_second() {
        let mut g = Game::new(7, 1, [1, 9, 8, 7]);
        g.drain_events();
        g.tick(59. * STEP);
        assert!(!g.drain_events().contains(&Event::ExitApplication));
        g.tick(STEP);
        assert_eq!(
            g.drain_events()
                .iter()
                .filter(|e| **e == Event::ExitApplication)
                .count(),
            1
        );
        g.tick(2.);
        assert!(!g.drain_events().contains(&Event::ExitApplication));
    }
    #[test]
    fn powerout_face_finishes_then_static_holds_until_twelve_seconds() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.kill(Killer::PowerOut);
        g.drain_events();
        g.tick(34. * STEP);
        assert!(!g.drain_events().contains(&Event::PowerOutStatic));
        g.tick(STEP);
        assert!(g.drain_events().contains(&Event::PowerOutStatic));
        g.tick(11.);
        assert_eq!(g.status, Status::Jumpscare);
        g.tick(25. * STEP);
        assert_eq!(g.status, Status::Dead);
    }
    #[test]
    fn startup_and_monitor_ambient_channels_match_fusion() {
        let mut g = Game::new(1, 1, [0; 4]);
        let start = g.drain_events();
        assert!(start.contains(&Event::PlayChannel {
            sample: "Buzz_Fan_Florescent2",
            channel: 1,
            volume: 25,
            looped: true,
        }));
        assert!(start.contains(&Event::PlayChannel {
            sample: "ColdPresc B",
            channel: 2,
            volume: 50,
            looped: true,
        }));
        assert!(start.contains(&Event::PlayChannel {
            sample: "BallastHumMedium2",
            channel: 3,
            volume: 0,
            looped: true,
        }));
        assert!(start.contains(&Event::PlayChannel {
            sample: "robotvoice",
            channel: 21,
            volume: 0,
            looped: true,
        }));
        assert!(start.contains(&Event::PlayChannel {
            sample: "EerieAmbienceLargeSca_MV005",
            channel: 18,
            volume: 0,
            looped: true,
        }));

        g.toggle_monitor();
        let up = g.drain_events();
        assert!(up.contains(&Event::ChannelVolume {
            channel: 1,
            volume: 10
        }));
        assert!(up.contains(&Event::ChannelVolume {
            channel: 6,
            volume: 100
        }));

        g.toggle_monitor();
        let down = g.drain_events();
        assert!(down.contains(&Event::ChannelVolume {
            channel: 1,
            volume: 25
        }));
        assert!(down.contains(&Event::ChannelVolume {
            channel: 6,
            volume: 0
        }));
    }
    #[test]
    fn hall_light_flicker_syncs_ballast_channel_and_cam2a() {
        let mut g = Game::new(1, 7, [0; 4]);
        g.drain_events();
        g.set_light(0, true);
        let mut saw_lit = false;
        let mut saw_dark = false;
        let mut saw_cam2a = false;
        let mut prev_ballast = g.last_ballast_volume;
        for _ in 0..120 {
            g.tick(STEP);
            let evs = g.drain_events();
            if g.light_flicker {
                saw_lit = true;
                assert_eq!(g.last_ballast_volume, 100);
                if prev_ballast != 100 {
                    assert!(evs.contains(&Event::ChannelVolume {
                        channel: 3,
                        volume: 100
                    }));
                }
            } else {
                saw_dark = true;
                assert!(g.cam2a_lit);
                assert_eq!(g.last_ballast_volume, 0);
                if prev_ballast != 0 {
                    assert!(evs.contains(&Event::ChannelVolume {
                        channel: 3,
                        volume: 0
                    }));
                }
            }
            prev_ballast = g.last_ballast_volume;
            if g.cam2a_lit {
                saw_cam2a = true;
            }
        }
        assert!(saw_lit && saw_dark && saw_cam2a);
        g.toggle_monitor();
        g.tick(STEP);
        assert_eq!(g.last_ballast_volume, 0);
        assert_eq!(g.lights, [false, false]);
    }
    #[test]
    fn chica_kitchen_and_freddy_music_box_volumes_track_camera_six() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.rooms[2] = 6;
        g.drain_events();
        g.tick(STEP);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 10,
            volume: 10
        }));
        let mut played_kitchen = false;
        for _ in 0..10 {
            g.tick(240.0 * STEP);
            if g.drain_events().iter().any(|e| {
                matches!(
                    e,
                    Event::PlayChannel {
                        channel: 10,
                        volume: 10,
                        looped: false,
                        ..
                    }
                )
            }) {
                played_kitchen = true;
                break;
            }
        }
        assert!(played_kitchen);

        g.moved(0, 6);
        let entered = g.drain_events();
        assert!(entered.contains(&Event::PlayChannel {
            sample: "music box",
            channel: 22,
            volume: 5,
            looped: false,
        }));
        g.toggle_monitor();
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 10,
            volume: 20
        }));
        g.select_camera(6);
        let cam6 = g.drain_events();
        assert!(cam6.contains(&Event::ChannelVolume {
            channel: 10,
            volume: 75
        }));
        assert!(cam6.contains(&Event::ChannelVolume {
            channel: 22,
            volume: 50
        }));
        g.select_camera(1);
        let cam1 = g.drain_events();
        assert!(cam1.contains(&Event::ChannelVolume {
            channel: 10,
            volume: 20
        }));
        assert!(cam1.contains(&Event::ChannelVolume {
            channel: 22,
            volume: 5
        }));
        g.moved(0, 4);
        let left_kitchen = g.drain_events();
        assert!(left_kitchen.iter().any(|e| matches!(
            e,
            Event::PlayChannel {
                channel: 16,
                volume: 40,
                ..
            }
        )));
        assert!(left_kitchen.contains(&Event::PlayChannel {
            sample: "running fast3",
            channel: 24,
            volume: 60,
            looped: false,
        }));
        g.tick(STEP);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 22,
            volume: 0
        }));
        // g395 retreat 42 -> 4 uses (60, 75), g394 42 -> OFFICE uses (80, 100).
        g.rooms[0] = 42;
        g.drain_events();
        g.moved(0, 4);
        let retreat = g.drain_events();
        assert!(retreat.contains(&Event::PlayChannel {
            sample: "running fast3",
            channel: 24,
            volume: 75,
            looped: false,
        }));
        g.rooms[0] = 42;
        g.drain_events();
        g.moved(0, OFFICE);
        let office = g.drain_events();
        assert!(office.contains(&Event::PlayChannel {
            sample: "running fast3",
            channel: 24,
            volume: 100,
            looped: false,
        }));
        assert!(office.iter().any(|e| matches!(
            e,
            Event::PlayChannel {
                channel: 16,
                volume: 80,
                ..
            }
        )));
    }
    #[test]
    fn deep_steps_volumes_and_camera_overlap_mute() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.rooms[2] = 2;
        g.drain_events();
        g.moved(2, 7);
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "deep steps",
            channel: 8,
            volume: 10,
            looped: false,
        }));
        g.rooms[2] = 6;
        g.drain_events();
        g.moved(2, 7);
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "deep steps",
            channel: 8,
            volume: 10,
            looped: false,
        }));
        g.rooms[2] = 6;
        g.drain_events();
        g.moved(2, 4);
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "deep steps",
            channel: 8,
            volume: 20,
            looped: false,
        }));
        g.rooms[2] = RIGHT_DOOR;
        g.drain_events();
        g.moved(2, 4);
        assert!(g.drain_events().contains(&Event::PlayChannel {
            sample: "deep steps",
            channel: 8,
            volume: 40,
            looped: false,
        }));
        g.toggle_monitor();
        g.drain_events();
        g.select_camera(4);
        assert!(g.drain_events().contains(&Event::ChannelVolume {
            channel: 8,
            volume: 0
        }));
    }
    #[test]
    fn windowscare_plays_once_per_door_visit_and_resets_when_leaving() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.rooms[1] = LEFT_DOOR;
        g.drain_events();
        g.set_light(0, true);
        let mut scares = 0;
        for _ in 0..20 {
            g.tick(STEP);
            scares += g
                .drain_events()
                .iter()
                .filter(|e| **e == Event::Sample("windowscare"))
                .count();
        }
        assert_eq!(scares, 1);
        g.set_light(0, false);
        g.tick(STEP);
        g.set_light(0, true);
        for _ in 0..20 {
            g.tick(STEP);
            scares += g
                .drain_events()
                .iter()
                .filter(|e| **e == Event::Sample("windowscare"))
                .count();
        }
        assert_eq!(scares, 1);
        g.moved(1, 2);
        g.tick(STEP);
        g.moved(1, LEFT_DOOR);
        g.drain_events();
        for _ in 0..20 {
            g.tick(STEP);
            scares += g
                .drain_events()
                .iter()
                .filter(|e| **e == Event::Sample("windowscare"))
                .count();
        }
        assert_eq!(scares, 2);
    }
    #[test]
    fn camera_disruption_on_arrival_and_switch_within_ten_ticks_and_light_blocks_freddy() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.toggle_monitor();
        g.select_camera(5);
        g.drain_events();
        g.moved(1, 5);
        assert_eq!(g.camera_disruption, 300);
        assert!(g
            .drain_events()
            .iter()
            .any(|e| matches!(e, Event::PlayChannel { channel: 5, .. })));

        g.camera_disruption = 0;
        g.moved(2, 7);
        g.tick(4.0 * STEP);
        g.drain_events();
        g.select_camera(7);
        assert_eq!(g.camera_disruption, 300);
        assert!(g
            .drain_events()
            .iter()
            .any(|e| matches!(e, Event::PlayChannel { channel: 5, .. })));

        // After 10 ticks, switching to destination room does not disrupt.
        g.select_camera(1);
        g.camera_disruption = 0;
        g.moved(2, 6);
        g.tick(11.0 * STEP);
        g.drain_events();
        g.select_camera(6);
        assert_eq!(g.camera_disruption, 0);

        // Freddy 4A -> 4B is blocked while right hall light is on (g393).
        let mut f = Game::new(5, 1, [0; 4]);
        f.rooms[0] = 4;
        f.freddy_ready = true;
        f.lights[1] = true;
        f.freddy_tick();
        assert_eq!(f.rooms[0], 4);
        f.lights[1] = false;
        f.freddy_tick();
        assert_eq!(f.rooms[0], 42);
    }
    #[test]
    fn powerout_door_sfx_non_looped_static_and_jumpscare_stop_all() {
        let mut g = Game::new(1, 1, [0; 4]);
        g.doors[0] = true;
        g.drain_events();
        g.begin_powerout();
        let evs = g.drain_events();
        assert!(evs.contains(&Event::Sample("SFXBible_12478")));
        assert_eq!(g.door_amount(0), 1.0);
        assert_eq!(g.door_amount(1), 0.0);

        g.kill(Killer::PowerOut);
        g.drain_events();
        g.tick(35. * STEP);
        let stat = g.drain_events();
        assert!(stat.contains(&Event::PlayChannel {
            sample: "static",
            channel: 1,
            volume: 100,
            looped: false,
        }));
        g.tick(12.0);
        let end = g.drain_events();
        assert_eq!(g.status, Status::Dead);
        assert!(end.contains(&Event::StopAll));
        assert!(!end.contains(&Event::Sample("static")));

        // Regular jumpscares do not StopAll until transitioning to Dead.
        let mut b = Game::new(1, 1, [0; 4]);
        b.drain_events();
        b.kill(Killer::Bonnie);
        assert!(!b.drain_events().contains(&Event::StopAll));
        b.tick(Killer::Bonnie.duration());
        let dead = b.drain_events();
        assert_eq!(b.status, Status::Dead);
        assert!(dead.contains(&Event::StopAll));
        assert!(dead.contains(&Event::Sample("static")));

        // Hallucination lasts a full 100 ticks (g415).
        let mut h = Game::new(1, 1, [0; 4]);
        h.hallucination_ticks = 1;
        for _ in 0..99 {
            h.visual_tick();
            assert!(h.hallucination_ticks > 0);
        }
        h.visual_tick();
        assert_eq!(h.hallucination_ticks, 0);
    }
}
