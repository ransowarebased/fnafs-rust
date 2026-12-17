//! Fusion build 284's 16-bit generator, recovered from the supplied executable.
//!
//! REA/IDA sub_42C540 (0x42c540) and sub_42C500 implement the same recurrence:
//! WORD state = WORD(state * 31415 + 1), result = (WORD(range) * state) >> 16.
//! Evidence ev_1af5d7da3e51b9d9baed228bdca487cf71c3c19b88d9fb2a8ddece5e25ae8d3c.
//! sub_4449E0 initializes from the frame's WORD seed; 0xffff selects timeGetTime.
//! Evidence ev_900e181d883b2303bc9ab8ed9fe0bba439d84c610b41a2d2c21d7eb09a8a8c1d.
//! Matching this generator does not by itself match the original event engine's
//! order/count of random calls or frame-entry uptime. It is not C rand().

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FusionRng {
    state: u16,
}

/// Native default seed source observed in sub_4449E0.
pub fn clock_seed() -> u16 {
    #[cfg(windows)]
    {
        #[link(name = "winmm")]
        extern "system" {
            fn timeGetTime() -> u32;
        }
        unsafe { timeGetTime() as u16 }
    }
    #[cfg(not(windows))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u16
    }
}

impl FusionRng {
    /// Zero is a valid seed in the native runtime; do not replace it.
    pub const fn new(seed: u16) -> Self {
        Self { state: seed }
    }

    /// Frame seed 0xffff uses the low WORD of multimedia uptime milliseconds.
    pub const fn from_frame_seed(frame_seed: u16, uptime_ms: u32) -> Self {
        Self::new(if frame_seed == u16::MAX {
            uptime_ms as u16
        } else {
            frame_seed
        })
    }

    pub const fn state(&self) -> u16 {
        self.state
    }

    /// Implements the native unsigned-WORD range contract, including truncation
    /// for values above 65535 and advancement even for an effective range of 0.
    pub fn random(&mut self, upper: u32) -> u32 {
        self.state = self.state.wrapping_mul(31415).wrapping_add(1);
        (u32::from(upper as u16) * u32::from(self.state)) >> 16
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_word_arithmetic_vectors() {
        let mut rng = FusionRng::new(1);
        for (state, result) in [
            (31416, 9),
            (27017, 8),
            (47856, 14),
            (401, 0),
            (14504, 4),
            (36889, 11),
            (60384, 18),
            (23841, 7),
            (19608, 5),
            (12457, 3),
        ] {
            assert_eq!(rng.random(20), result);
            assert_eq!(rng.state(), state);
        }
    }
    #[test]
    fn zero_seed_and_zero_range_are_not_special_cased() {
        let mut rng = FusionRng::new(0);
        assert_eq!(rng.random(0), 0);
        assert_eq!(rng.state(), 1);
        assert_eq!(rng.random(20), 9);
        assert_eq!(rng.state(), 31416);
    }
    #[test]
    fn range_is_an_unsigned_word() {
        let mut a = FusionRng::new(4321);
        let mut b = a;
        assert_eq!(a.random(100_000), b.random(100_000u32 as u16 as u32));
        assert!(a.random(100_000) < 34464);
        assert_eq!(a.random(65536), 0);
    }
    #[test]
    fn frame_seed_overrides_clock_except_for_ffff() {
        assert_eq!(FusionRng::from_frame_seed(0, 123456).state(), 0);
        assert_eq!(FusionRng::from_frame_seed(42, 123456).state(), 42);
        assert_eq!(
            FusionRng::from_frame_seed(65535, 123456).state(),
            123456u32 as u16
        );
    }
}
