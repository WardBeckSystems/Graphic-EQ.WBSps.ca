// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! 1 kHz up 6 dB on one channel. Run: `cargo run --example use_it`.
use serde_json::json;
use wbs_graphic_eq::M402G;

fn main() {
    let mut eq = M402G::new();
    eq.set(json!({"g18": 6.0}).as_object().unwrap()).unwrap(); // g1 … g31: 20 Hz … 20 kHz
    let mut audio: Vec<f32> = (0..480).map(|i| (i as f32 * 0.1309).sin() * 0.1).collect();
    eq.process(48000, &mut [&mut audio]);
    assert!((eq.response_db(1000.0) - 6.0).abs() < 0.5);
    assert_eq!(eq.settings()["g18"], 6.0);
}
