/// Fusion panel object68 commits viewing only after its11 cells at30FPS.
/// Drop clears viewing immediately (office g322) and animates object73.
#[derive(Default, Clone, Copy, Debug)]
pub struct MonitorTransition {
    pub raising: bool,
    pub elapsed: f64,
    active: bool,
}

/// Title frame groups1,4,5: independent90/80/300ms random event timers.
pub struct TitleVisual {
    pub background: u32,
    pub background_alpha: f32,
    pub noise_alpha: f32,
    pub band_alpha: f32,
    pub band_visible: bool,
    pub rare_start: bool,
    rng: crate::rng::FusionRng,
    timers: [f64; 3],
}
impl TitleVisual {
    pub fn new(seed: u16) -> Self {
        let mut rng = crate::rng::FusionRng::new(seed);
        let rare_start = rng.random(1000) == 1;
        Self {
            background: 431,
            background_alpha: 1.,
            noise_alpha: 155. / 255.,
            band_alpha: 1.,
            band_visible: false,
            rare_start,
            rng,
            timers: [0.; 3],
        }
    }
    pub fn random(&mut self, upper: u32) -> u32 {
        self.rng.random(upper)
    }
    pub fn tick(&mut self, dt: f64) {
        for (index, interval) in [0.09, 0.08, 0.3].iter().enumerate() {
            self.timers[index] += dt;
            while self.timers[index] + 1e-9 >= *interval {
                self.timers[index] -= interval;
                match index {
                    0 => self.noise_alpha = 1. - (50 + self.rng.random(100)) as f32 / 255.,
                    1 => {
                        self.background = match self.rng.random(100) {
                            99 => 442,
                            98 => 441,
                            97 => 440,
                            _ => 431,
                        };
                        self.band_alpha = 1. - (100 + self.rng.random(100)) as f32 / 255.;
                    }
                    _ => {
                        self.background_alpha = 1. - self.rng.random(250) as f32 / 255.;
                        self.band_visible = self.rng.random(3) == 1;
                    }
                }
            }
        }
    }
}
impl MonitorTransition {
    pub const DURATION: f64 = 11.0 / 30.0;
    pub fn busy(&self) -> bool {
        self.active
    }
    pub fn start(&mut self, raising: bool) {
        self.raising = raising;
        self.elapsed = 0.;
        self.active = true;
    }
    pub fn tick(&mut self, dt: f64) -> bool {
        if !self.active {
            return false;
        }
        self.elapsed += dt.max(0.);
        if self.elapsed + 1e-9 >= Self::DURATION {
            self.active = false;
            return self.raising;
        }
        false
    }
    pub fn cancel(&mut self) {
        self.active = false;
        self.elapsed = Self::DURATION;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monitor_raise_commits_only_after_eleven_cells() {
        let mut m = MonitorTransition::default();
        m.start(true);
        for _ in 0..21 {
            assert!(!m.tick(1. / 60.));
        }
        assert!(m.busy());
        assert!(m.tick(1. / 60.));
        assert!(!m.busy());
        assert!(!m.tick(1.));
    }
    #[test]
    fn lowering_does_not_commit_a_camera() {
        let mut m = MonitorTransition::default();
        m.start(false);
        assert!(!m.tick(1.));
        assert!(!m.busy());
    }
}
