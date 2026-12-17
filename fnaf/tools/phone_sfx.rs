// Procedural telephone effects. Output mono signed 16-bit little-endian PCM.
use std::{
    f64::consts::TAU,
    io::{self, Write},
};
const SR: f64 = 22050.;
fn wave(cycles: f64) -> f64 {
    (TAU * cycles).sin()
}
fn event(buf: &mut [f64], start: f64, len: f64, mut f: impl FnMut(f64) -> f64) {
    for (i, x) in buf
        .iter_mut()
        .skip((start * SR).round() as usize)
        .take((len * SR).round() as usize)
        .enumerate()
    {
        let t = i as f64 / SR;
        *x += f(t) * (t * 900.).min(1.) * ((len - t) * 90.).min(1.);
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let n = args.next().unwrap().parse::<usize>().unwrap() - 1;
    let mut b = vec![0.; args.next().unwrap().parse().unwrap()];
    // Preserve the original synthetic handset and line noise across bell revisions.
    let mut seed: u32 = [462633271, 911593424, 2000780691, 2955491214, 1981191413][n];
    let mut noise = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        2. * seed as f64 / u32::MAX as f64 - 1.
    };
    let (first, full, last, pickup, end) = [
        (3.35, 2.15, 1.40, 18.5, 203.85),
        (3.60, 2.15, 1.40, 18.30, 100.05),
        (5.25, 2.10, 1.40, 19.30, 72.55),
        (3.35, 2.10, 1.35, 17.30, 60.88),
        (3.90, 2.05, 1.15, 17.08, 36.02),
    ][n];
    // Two slightly asymmetric metal cups. Each strike excites multiple modes.
    for k in 0..3 {
        let duration = if k == 2 { last } else { full };
        let mut offset = 0.0;
        let mut j = 0;
        while offset < duration - 0.13 {
            let a = j as f64 + 7.0 * k as f64;
            let left = j % 2 == 0;
            let hz = if left { 636.5 } else { 792.0 };
            let force = if left { 2910.0 } else { 1790.0 };
            let gain = force * (1.0 + 0.09 * wave(a * 0.237));
            let start = first + 6.0 * k as f64 + offset;
            let tail = (duration - offset + 0.020_f64).min(0.43);
            event(&mut b, start, tail, |t| {
                let phase = hz * t + 0.015 * (1.0 - (-215.0 * t).exp());
                let body = (-10.8 * t).exp() * (wave(phase) + 0.32 * wave(phase + 4.2 * t));
                let metal = (-21.0 * t).exp()
                    * (0.44 * wave(4.12 * phase)
                        + 0.37 * wave(4.98 * phase)
                        + 0.28 * wave(6.45 * phase));
                let contact = (-165.0 * t).exp() * wave(3220.0 * t + 0.48 * wave(1437.0 * t));
                gain * (body + metal + 0.55 * contact)
            });
            offset += 0.0305 + 0.0014 * wave(0.31 * a) + 0.002 * (-0.36 * a).exp();
            j += 1;
        }
    }
    for at in [pickup - 0.025, end] {
        for d in [0., 0.048] {
            event(&mut b, at + d, 0.09, |t| {
                (-56. * t).exp() * (4100. * noise() + 3100. * wave(490. * t))
            });
        }
    }
    event(&mut b, pickup, end - pickup, |_| noise() * 36.);
    if n == 3 {
        for at in [27.35, 27.58, 27.97, 54.55, 55.34, 56.05, 56.77] {
            let hz = if at < 30. { 172. } else { 79. };
            event(&mut b, at, 0.31, |t| {
                4200. * (-16. * t).exp() * (wave(hz * t) + 0.47 * wave(2.13 * hz * t))
                    + 2800. * noise() * (-82. * t).exp()
            });
        }
        for (i, hz) in [784., 932.33, 587.33, 880., 659.25].iter().enumerate() {
            event(&mut b, 52.35 + 0.34 * i as f64, 0.74, |t| {
                1500. * (-6. * t).exp() * (wave(hz * t) + 0.42 * wave(2.02 * hz * t))
            });
        }
        event(&mut b, 54.55, 2.55, |t| {
            let p = 115. * t - 6. * t * t + 0.14 * wave(4. * t);
            wave(t / 5.1) * (1600. * wave(p) + 850. * wave(4. * p) + 460. * noise())
        });
        event(&mut b, 58.20, 2.68, |t| {
            let p = 540. * t + 270. * t * t - 78. * t * t * t + 0.74 * wave(11. * t);
            wave(t / 5.36).sqrt()
                * (2500. * wave(p)
                    + 1600. * wave(1.07 * p)
                    + 1150. * wave(2.8 * p)
                    + 1300. * noise())
        });
    }
    let pcm: Vec<u8> = b
        .into_iter()
        .flat_map(|x| (x.round() as i16).to_le_bytes())
        .collect();
    io::stdout().write_all(&pcm).unwrap();
}
