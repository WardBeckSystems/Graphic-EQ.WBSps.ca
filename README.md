# M402G-Graphic-EQ.WBSps.ca

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M402G Graphic Equalizer** | 31 BANDS OF EQUALIZER | [#loudspeakers-2](https://xtm.wbsps.ca/#loudspeakers-2) | new; from [M402](https://github.com/WardBeckSystems/MODULES.FILTERS.M402-Equalizer) | [wbs-graphic-eq](https://github.com/WardBeckSystems/M402G-Graphic-EQ.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M402G Graphic Equalizer** of the Ward-Beck XTM (MONITORING → LOUDSPEAKERS, the GEQ bucket under the PA zones, after the M417 Ambient Compensator;
three modules wide): 31 faders on the ISO third-octave centres, 20 Hz … 20 kHz, ±12 dB each. An insert on any flow
(1 … 64 channels), run by the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the
DSP Modules Audit of 2026-12-13 (2026\|59), issue
[XTM.WBSps.ca#126](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/126) (was GEQ-31).

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M402G Graphic Equalizer" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LOUDSPEAKERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M402G for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#loudspeakers-2](https://xtm.wbsps.ca/#loudspeakers-2). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH GEQ until its lamp lights.
5. PUSH FLAT to set all faders to 0.
6. SET a fader to change its band.
7. WATCH the curve follow the faders.
<!-- /made:use -->

Put it on the feed of a loudspeaker (or on any flow) at its RECEIVER, then send `<source>.Equalized` on in place of the
source. Each fader reads true at its own frequency, also when its neighbours are up. With GEQ out, the sound passes
unchanged.

## Controls

| Control | |
|---|---|
| curve | what the 31 bells sum to, ±15 dB, white on clear glass |
| faders | 31, 20 · 25 · 31.5 … 16k · 20k Hz, ±12 dB; each centre reads its fader |
| FLAT | every fader to 0 |
| IN (the key marked GEQ) | in / out (out: straight through) |

Out flow `<source>.Equalized`. In LOUDSPEAKERS a GEQ takes a PA zone's flow (`wbs-<place>-zone-<n>`) on its RECEIVER
(the screw below it); the loudspeakers' output takes the GEQ's.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M402G | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M402G | out | `wbs-rack-m402g`, named `<source>.Equalized` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m402g/g1` is `GetRacksM402gG1` and `SetRacksM402gG1`; by OSC, the address `/racks/m402g/g1`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M402G.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M402G",
  "module": "M402G",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "gains": [0, 0, "… 29 more"],
    "g1": 0,
    "g2": 0,
    "g3": 0,
    "g4": 0,
    "g5": 0,
    "g6": 0,
    "…": "29 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M402G","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M402G","settings":{"g1":0}}'
curl -s localhost:8467/api/racks -d '{"id":"M402G","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m402g/on` | M402G · IN | bool | true, false | – | – | get, set |
| `racks/m402g/insert` | M402G · INSERT | bool | true, false | – | – | get, set |
| `racks/m402g/g1` | M402G · G1 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g2` | M402G · G2 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g3` | M402G · G3 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g4` | M402G · G4 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g5` | M402G · G5 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g6` | M402G · G6 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g7` | M402G · G7 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g8` | M402G · G8 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g9` | M402G · G9 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g10` | M402G · G10 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g11` | M402G · G11 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g12` | M402G · G12 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g13` | M402G · G13 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g14` | M402G · G14 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g15` | M402G · G15 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g16` | M402G · G16 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g17` | M402G · G17 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g18` | M402G · G18 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g19` | M402G · G19 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g20` | M402G · G20 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g21` | M402G · G21 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g22` | M402G · G22 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g23` | M402G · G23 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g24` | M402G · G24 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g25` | M402G · G25 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g26` | M402G · G26 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g27` | M402G · G27 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g28` | M402G · G28 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g29` | M402G · G29 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g30` | M402G · G30 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/g31` | M402G · G31 | number | −12 … 12 | – | – | get, set |
| `racks/m402g/pre_gain_db` | M402G · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m402g/pre_drive` | M402G · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m402g/out_drive` | M402G · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m402g/out_db` | M402G · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-graphic-eq`](https://github.com/WardBeckSystems/M402G-Graphic-EQ.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const BANDS: usize = 31` | The bands: 31 third octaves. |
| `const Q: f64 = 2.5` | The Q of every bell. |
| `const RANGE: f64 = 12.0` | A fader's travel, dB. |
| `fn bells_db(x: &[f64; BANDS], hz: f64) -> f64` | Gives the bells' summed analogue response at `hz` with the bells at gains `x`, dB. |
| `fn solve_gains(g: &[f64; BANDS]) -> [f64; BANDS]` | Gives the gains to run the analogue bells at so that the response at each centre is `g` (the faders), dB. |
| `struct M402G` | The M402G insert. |
| `fn new() -> M402G` (`M402G`) | Makes the insert IN, every fader at 0 dB. |
| `fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]])` (`M402G`) | Runs planar audio in place (nothing while out). |
| `fn response_db(&self, hz: f64) -> f64` (`M402G`) | Gives the magnitude of the running design at `hz`, dB. |
| `fn settings(&self) -> Value` (`M402G`) | Gives the settings: IN, the 31 faders as `g1` … `g31` (dB), and `gains`, what the bells are solved to (read only, dB). |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`M402G`) | Changes controls (`insert`, `g1` … `g31` in ±12 dB, `flat`: true sets every fader to 0; `gains` is ignored); nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`M402G`) | Gives the meters: `lamp` (IN). |

Insert id: `M402G`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `const CENTRES` | [web/M402G.ts](web/M402G.ts) | The 31 centres, Hz. |
| `m402g(id)` | [web/M402G.ts](web/M402G.ts) | Makes an M402G face with id `id`. |
| `const GEQ_FACES` | [web/index.ts](web/index.ts) | The three M402G (3 wide each). |
| `class GeqRackView` | [web/index.ts](web/index.ts) | The GEQ bucket under the LOUDSPEAKERS, a tab of its own: in APK.audio a tab holds two buckets, and the zones' bay takes its whole height. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `g1`, `g2`, `g3`, `g4`, `g5`, `g6`, `g7`, `g8`, `g9`, `g10`, `g11`, `g12`, `g13`, `g14`, `g15`, `g16`, `g17`, `g18`, `g19`, `g20`, `g21`, `g22`, `g23`, `g24`, `g25`, `g26`, `g27`, `g28`, `g29`, `g30`, `g31`, `flat`, `insert`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-graphic-eq = { git = "https://github.com/WardBeckSystems/M402G-Graphic-EQ.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-graphic-eq` depends on no host. Add the Cargo line above to any Rust program.
- **As a plugin**: `M402G` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `Graphic-EQ.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder.
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **In a Rust program:** `M402G` in the crate `wbs-graphic-eq`: `new`, `set`, `process` on planar audio, 1 … 64 channels. It
  stands alone, with no Tap. See [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **As an insert:** the id `M402G`, in the Tap and in the XTM's WebAssembly.
- **In a page:** `m402g(id)` gives the face for any `InsertRack`.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Graphic-EQ.WBSps.ca
```
<!-- /made:test -->

## How it works

**DSP** ([`rust/`](rust/Cargo.toml), crate `wbs-graphic-eq`): each fader is a constant-Q bell (Q 2.5), the M462 family's
section from [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `filter-design` `rbj.rs`,
magnitude-matched to its analogue prototype (a cut is its boost turned upside down, exact and stable). Neighbouring
bells overlap, so the gains they run at are **solved**: Newton steps on B·x = g (B: each bell's dB at every centre per
dB of its gain, at the gains in hand), first on the analogue response, then on the running digital one, so each
centre reads its fader at the running rate. Q 2.5 is the widest that solves cleanly; the third octave's own Q (4.3)
dips 2.5 dB between the centres with every fader up. Settings: `insert`, `g1` … `g31` (dB), `flat`, and `gains` (what
the bells run at; read only, the face draws its curve from them). Ward-Beck-Plugin-Core `inserts`
(`repo_modules.rs`) lists it as the insert `M402G`.

**Face** ([`web/M402G.ts`](web/M402G.ts), [`web/index.ts`](web/index.ts)): drawn and driven by the XTM's
`src/modules/insert-rack.ts` (`units: 3`, the panel kit's faders); its curve is the XTM shell's `src/modules/eq-curve.ts`.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
