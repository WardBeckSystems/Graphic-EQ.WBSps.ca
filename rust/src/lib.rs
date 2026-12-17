// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M402G Graphic Equalizer: 31 faders on the ISO third-octave centres, 20 Hz … 20 kHz, ±12 dB each.
//!
//! Each fader is a constant-Q bell (the M462 family's, Ward-Beck-Plugin-Core `filter-design` `rbj.rs`, magnitude-matched to its
//! analogue prototype up to Nyquist). Neighbouring bells overlap, so a fader alone does not give its reading: the
//! gains the bells run at are **solved** so that the response at every band's centre is that band's fader. The
//! solve: B·x = g with B the bells' dB at the centres per dB of gain, then Newton steps on the exact response
//! (the bells are not quite linear in dB), and again on the running digital response. Q is 2.5: with it the faders all
//! at +12 give +12 ± 0.5 dB from 25 Hz to 16 kHz between the centres too (DSP audit 2026-12-13, issue #126).
//!
//! Why: a loudspeaker or a PA zone is tuned by its curve; the curve should be what the faders draw.
//!
//! Build with it: 1 kHz up 6 dB on one channel.
//!
//! ```
//! use serde_json::json;
//! use wbs_graphic_eq::M402G;
//!
//! let mut eq = M402G::new();
//! eq.set(json!({"g18": 6.0}).as_object().unwrap()).unwrap(); // g1 … g31: 20 Hz … 20 kHz
//! let mut audio: Vec<f32> = (0..480).map(|i| (i as f32 * 0.1309).sin() * 0.1).collect();
//! eq.process(48000, &mut [&mut audio]);
//! assert!((eq.response_db(1000.0) - 6.0).abs() < 0.5);
//! assert_eq!(eq.settings()["g18"], 6.0);
//! ```

use serde_json::{json, Map, Value};
use wbs_filter_design::biquad::{Cascade, Coef};
use wbs_filter_design::rbj::{self, Shape};
pub use wbs_filter_design::THIRD_OCTAVES as CENTRES;

/// The bands: 31 third octaves.
pub const BANDS: usize = 31;
/// The Q of every bell. Why: the widest that still solves cleanly; narrower (4.3, the third octave's) dips 2.5 dB
/// between the centres when all faders are up.
pub const Q: f64 = 2.5;
/// A fader's travel, dB.
pub const RANGE: f64 = 12.0;
/// The most a bell is driven to by the solve, dB. Why: alternate faders at ±12 ask about ±31.
const X_MAX: f64 = 36.0;
/// The reference gain the interaction matrix is taken at, dB.
const REF: f64 = 12.0;

/// Gives the solution of a·x = b (Gaussian elimination, partial pivoting). Why: 31 equations once a change.
fn solve(a: &[[f64; BANDS]; BANDS], b: &[f64; BANDS]) -> [f64; BANDS] {
    let mut m = *a;
    let mut x = *b;
    for c in 0..BANDS {
        let p = (c..BANDS).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs())).unwrap_or(c);
        m.swap(c, p);
        x.swap(c, p);
        for r in c + 1..BANDS {
            let k = m[r][c] / m[c][c];
            for j in c..BANDS {
                m[r][j] -= k * m[c][j];
            }
            x[r] -= k * x[c];
        }
    }
    for c in (0..BANDS).rev() {
        let s = x[c] - (c + 1..BANDS).map(|j| m[c][j] * x[j]).sum::<f64>();
        x[c] = s / m[c][c];
    }
    x
}

/// Gives the bells' summed analogue response at `hz` with the bells at gains `x`, dB. Why: the solve and the test.
pub fn bells_db(x: &[f64; BANDS], hz: f64) -> f64 {
    (0..BANDS).filter(|&i| x[i].abs() > 1e-9).map(|i| rbj::analogue_db(Shape::Bell, hz / CENTRES[i], Q, x[i])).sum()
}

/// Gives the interaction matrix at gains `x`: the dB of bell i at centre j per dB of its gain (its secant from 0 dB at
/// its own gain, or at 12 dB while it is flat). Why: a bell's shape changes with its gain (a deep one is narrower at
/// the skirts); the matrix at the gains in hand makes each Newton step land.
fn interaction(x: &[f64; BANDS]) -> [[f64; BANDS]; BANDS] {
    let mut b = [[0.0; BANDS]; BANDS];
    for (j, row) in b.iter_mut().enumerate() {
        for (i, v) in row.iter_mut().enumerate() {
            let g = if x[i].abs() < 0.5 { REF } else { x[i] };
            *v = rbj::analogue_db(Shape::Bell, CENTRES[j] / CENTRES[i], Q, g) / g;
        }
    }
    b
}

/// Moves the gains `x` by Newton steps until `resp(x)` (the response at the 31 centres) is `g` (8 steps).
/// Why: the analogue solve and the running one (the digital sections) are the same iteration on a different response.
fn newton(g: &[f64; BANDS], x: &mut [f64; BANDS], mut resp: impl FnMut(&[f64; BANDS]) -> [f64; BANDS]) {
    for _ in 0..8 {
        let now = resp(x);
        let r: [f64; BANDS] = std::array::from_fn(|j| g[j] - now[j]);
        if r.iter().all(|v| v.abs() < 1e-4) {
            break;
        }
        let d = solve(&interaction(x), &r);
        for i in 0..BANDS {
            x[i] = (x[i] + d[i]).clamp(-X_MAX, X_MAX);
        }
    }
}

/// Gives the gains to run the analogue bells at so that the response at each centre is `g` (the faders), dB.
/// Why: the faders read true even where their bells overlap; the face's curve is drawn from these.
pub fn solve_gains(g: &[f64; BANDS]) -> [f64; BANDS] {
    let mut x = [0.0; BANDS];
    if g.iter().any(|v| v.abs() > 1e-9) {
        newton(g, &mut x, |x| std::array::from_fn(|j| bells_db(x, CENTRES[j])));
    }
    x
}

/// Gives the bell at `hz` with gain `g`: a boost magnitude-matched (rbj.rs), a cut the boost of −g turned upside
/// down (the prototype's cut is exactly the inverse of its boost; the boost's zeros are inside the unit circle, so
/// the inverse is stable). Why: the matched fit of a deep cut near Nyquist is narrow by several dB (a −17.6 dB bell
/// at 16 kHz read −3.3 dB at 12.5 kHz for the prototype's −7.3), and the solve then rings between neighbours.
fn bell(hz: f64, g: f64, rate: f64) -> Coef {
    if g >= 0.0 {
        return rbj::section_matched(Shape::Bell, hz, Q, g, rate);
    }
    let up = rbj::section_matched(Shape::Bell, hz, Q, -g, rate);
    let b0 = up.b[0];
    Coef { b: [1.0 / b0, up.a[0] / b0, up.a[1] / b0], a: [up.b[1] / b0, up.b[2] / b0] }
}

/// Writes the bells for gains `x` at `rate` into `out`, giving how many. Why: the design and the digital solve.
fn bells(x: &[f64; BANDS], rate: f64, out: &mut [Coef; BANDS]) -> usize {
    let mut n = 0;
    for (i, &g) in x.iter().enumerate() {
        if g.abs() > 1e-9 && CENTRES[i] < 0.49 * rate {
            out[n] = bell(CENTRES[i], g, rate);
            n += 1;
        }
    }
    n
}

/// The M402G insert.
pub struct M402G {
    /// IN: false passes the audio straight through
    pub on: bool,
    /// the faders, dB
    pub faders: [f64; BANDS],
    /// the gains of the analogue bells that give the faders at the centres, dB
    gains: [f64; BANDS],
    /// the gains the running (digital) bells are at: `gains` moved on until the digital response at the centres is
    /// the faders too, dB
    run: [f64; BANDS],
    rate: u32,
    cascade: Cascade,
    scratch: [Coef; BANDS],
}

impl Default for M402G {
    fn default() -> Self {
        M402G::new()
    }
}

impl M402G {
    /// Makes the insert IN, every fader at 0 dB. Why: put on a flow it changes nothing until a fader moves.
    pub fn new() -> M402G {
        M402G { on: true, faders: [0.0; BANDS], gains: [0.0; BANDS], run: [0.0; BANDS], rate: 0, cascade: Cascade::new(BANDS), scratch: [Coef::UNITY; BANDS] }
    }

    /// Solves the running gains at the known rate and designs the bells into the cascade (no allocation). Why: after
    /// a change or a new rate; the matched sections are within a few tenths of their prototypes near Nyquist, and 31
    /// of them add up, so the faders are met again on the digital response.
    fn design(&mut self) {
        if self.rate == 0 {
            return;
        }
        let rate = self.rate as f64;
        let mut x = self.gains;
        if x.iter().any(|v| v.abs() > 1e-9) {
            let mut c = [Coef::UNITY; BANDS];
            let top = CENTRES.iter().filter(|f| **f < 0.49 * rate).count();
            let g: [f64; BANDS] = std::array::from_fn(|j| self.faders[j]);
            newton(&g, &mut x, |x| {
                let n = bells(x, rate, &mut c);
                std::array::from_fn(|j| if j < top { wbs_filter_design::biquad::db(&c[..n], CENTRES[j], rate) } else { g[j] })
            });
        }
        self.run = x;
        let n = bells(&self.run, rate, &mut self.scratch);
        self.cascade.set(&self.scratch[..n]);
    }

    /// Runs planar audio in place (nothing while out). Why: the Dsp trait's process.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate != self.rate && sample_rate > 0 {
            self.rate = sample_rate;
            self.cascade.reset();
            self.design();
        }
        if self.on {
            self.cascade.process(chans);
        }
    }

    /// Gives the magnitude of the running design at `hz`, dB. Why: the known-answer test.
    pub fn response_db(&self, hz: f64) -> f64 {
        if self.rate == 0 {
            return 0.0;
        }
        wbs_filter_design::biquad::db(self.cascade.coefs(), hz, self.rate as f64)
    }

    /// Gives the settings: IN, the 31 faders as `g1` … `g31` (dB), and `gains`, what the bells are solved to (read
    /// only, dB). Why: each fader of the face is one key; the face draws its curve from the gains.
    pub fn settings(&self) -> Value {
        let mut m = Map::new();
        m.insert("insert".into(), json!(self.on));
        m.insert("gains".into(), json!(self.gains.iter().map(|g| (g * 1000.0).round() / 1000.0).collect::<Vec<_>>()));
        for (i, g) in self.faders.iter().enumerate() {
            m.insert(format!("g{}", i + 1), json!(g));
        }
        Value::Object(m)
    }

    /// Changes controls (`insert`, `g1` … `g31` in ±12 dB, `flat`: true sets every fader to 0; `gains` is ignored);
    /// nothing changes when one is wrong. Why: racks.json gives back what `settings` gave; a face moves one fader at a time.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut faders = self.faders;
        let mut on = self.on;
        for (k, v) in c {
            if k == "insert" {
                on = v.as_bool().ok_or("insert must be true or false")?;
            } else if k == "gains" {
                // read only: given back by a saved setting
            } else if k == "flat" {
                if v.as_bool() == Some(true) {
                    faders = [0.0; BANDS];
                }
            } else if let Some(n) = k.strip_prefix('g').and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=BANDS).contains(n)) {
                let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))?;
                if !(-RANGE..=RANGE).contains(&x) {
                    return Err(format!("{k} must be -12 … 12"));
                }
                faders[n - 1] = x;
            } else {
                return Err(format!("M402G has no control '{k}'"));
            }
        }
        if faders != self.faders {
            self.gains = solve_gains(&faders);
        }
        self.faders = faders;
        self.on = on;
        self.design();
        Ok(())
    }

    /// Gives the meters: `lamp` (IN). Why: the IN lamp.
    pub fn meters(&self) -> Value {
        json!({"lamp": self.on})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sets the faders `g` on a new M402G running at `rate`.
    fn geq(g: [f64; BANDS], rate: u32) -> M402G {
        let mut m = M402G::new();
        let mut c = Map::new();
        for (i, v) in g.iter().enumerate() {
            c.insert(format!("g{}", i + 1), json!(v));
        }
        m.set(&c).unwrap();
        m.process(rate, &mut []);
        m
    }

    /// The issue's first known answer: every fader at +12 gives +12 ± 1 dB from 25 Hz to 16 kHz (every 1/48 octave),
    /// the analytic sum and the running design both. It holds to ± 0.5.
    #[test]
    fn all_faders_up_is_flat_twelve() {
        for rate in [48000, 96000] {
            let m = geq([12.0; BANDS], rate);
            let n = (48.0 * (16000.0f64 / 25.0).log2()).ceil() as usize;
            for k in 0..=n {
                let f = 25.0 * (16000.0f64 / 25.0).powf(k as f64 / n as f64);
                let (a, d) = (bells_db(&m.gains, f), m.response_db(f));
                assert!((a - 12.0).abs() <= 0.5, "analytic {a:.2} dB at {f:.0} Hz");
                assert!((d - 12.0).abs() <= 0.5, "{rate}: running {d:.2} dB at {f:.0} Hz");
            }
        }
    }

    /// The issue's second known answer: one band at −12 reads −12 ± 0.5 dB at its centre (every band in turn), and
    /// the others' centres stay at 0 ± 0.5.
    #[test]
    fn one_fader_down_reads_its_centre() {
        for b in 0..BANDS {
            let mut g = [0.0; BANDS];
            g[b] = -12.0;
            let m = geq(g, 48000);
            for (j, &f) in CENTRES.iter().enumerate() {
                let want = if j == b { -12.0 } else { 0.0 };
                assert!((m.response_db(f) - want).abs() <= 0.5, "band {} at {f} Hz: {:.2}", b + 1, m.response_db(f));
            }
        }
    }

    /// Every centre reads its fader for a rough curve (alternate ±12, then a random-ish tilt), 48 kHz, ± 0.5 dB
    /// (16 kHz and up: the running design near Nyquist, ± 0.5 too).
    #[test]
    fn centres_read_their_faders() {
        let shapes: [[f64; BANDS]; 2] = [
            std::array::from_fn(|i| if i % 2 == 0 { 12.0 } else { -12.0 }),
            std::array::from_fn(|i| ((i * 7 % 11) as f64 - 5.0) * 2.0),
        ];
        for g in shapes {
            let m = geq(g, 48000);
            for (j, &f) in CENTRES.iter().enumerate() {
                assert!((bells_db(&m.gains, f) - g[j]).abs() <= 0.05, "analytic band {}: {:.3}", j + 1, bells_db(&m.gains, f));
                assert!((m.response_db(f) - g[j]).abs() <= 0.5, "band {} at {f} Hz: {:.2} want {}", j + 1, m.response_db(f), g[j]);
            }
        }
    }

    /// A 1 kHz sine through the running insert with the 1 kHz fader at +6 comes out 6 dB up (RMS), ± 0.1.
    #[test]
    fn audio_through_reads_the_fader() {
        let mut g = [0.0; BANDS];
        g[17] = 6.0;
        let mut m = geq(g, 48000);
        let n = 48000;
        let mut x: Vec<f32> = (0..n).map(|i| (2.0 * std::f64::consts::PI * 1000.0 * i as f64 / 48000.0).sin() as f32 * 0.1).collect();
        m.process(48000, &mut [&mut x[..]]);
        let rms = |s: &[f32]| (s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt();
        let db = 20.0 * (rms(&x[n / 2..]) / (0.1 / 2f64.sqrt())).log10();
        assert!((db - 6.0).abs() < 0.1, "{db:.3} dB");
    }

    /// Every bell the design can make is stable (its poles inside the unit circle), cuts included, up to 20 kHz at
    /// 44.1 kHz. Why: a cut is a boost turned upside down; its poles are the boost's zeros.
    #[test]
    fn every_bell_is_stable() {
        for rate in [44100.0, 48000.0, 96000.0] {
            for &hz in CENTRES.iter().filter(|f| **f < 0.49 * rate) {
                for g in [-36.0, -12.0, -1.0, 1.0, 12.0, 36.0] {
                    let c = bell(hz, g, rate);
                    let (a1, a2) = (c.a[0], c.a[1]);
                    assert!(a2.abs() < 1.0 && a1.abs() < 1.0 + a2, "{hz} Hz {g} dB at {rate}: a1 {a1} a2 {a2}");
                    let want = rbj::analogue_db(Shape::Bell, 1.0, Q, g);
                    assert!((c.db(hz, rate) - want).abs() < 0.01, "{hz} Hz {g} dB at {rate}: centre {:.3}", c.db(hz, rate));
                }
            }
        }
    }

    /// Settings round-trip; a fader out of range, or an unknown control, changes nothing; `flat` zeros them.
    #[test]
    fn settings_round_trip_and_are_checked() {
        let m = geq(std::array::from_fn(|i| (i as f64 - 15.0) / 2.0), 48000);
        let mut n = M402G::new();
        n.set(m.settings().as_object().unwrap()).unwrap();
        assert_eq!(n.settings(), m.settings());
        let before = n.settings();
        assert!(n.set(json!({"g3": 13.0}).as_object().unwrap()).is_err());
        assert!(n.set(json!({"g32": 1.0}).as_object().unwrap()).is_err());
        assert_eq!(n.settings(), before);
        n.set(json!({"flat": true}).as_object().unwrap()).unwrap();
        assert!(n.faders.iter().all(|g| *g == 0.0));
    }
}
