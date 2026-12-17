# Test: M402G Graphic Equalizer

## Automated

DSP, in [`rust/`](rust): `cargo test --release`.

| Test | Holds |
|---|---|
| `all_faders_up_is_flat_twelve` | the issue's first known answer: every fader at +12 dB gives **+12 ± 0.5 dB** (the issue asks ± 1) at every 1/48 octave from 25 Hz to 16 kHz, the analogue sum and the running design, at 48 and 96 kHz |
| `one_fader_down_reads_its_centre` | the issue's second known answer: each band alone at −12 dB reads **−12 ± 0.5 dB** at its centre (all 31 in turn), every other centre 0 ± 0.5 |
| `centres_read_their_faders` | rough curves (alternate ±12, a jagged tilt): each centre reads its fader, ± 0.05 dB analogue, ± 0.5 running |
| `audio_through_reads_the_fader` | a 1 kHz sine with the 1 kHz fader at +6 comes out +6 ± 0.1 dB |
| `every_bell_is_stable` | every bell the design can make (±36 dB, up to 20 kHz at 44.1 kHz) has its poles inside the unit circle, and its gain at its centre |
| `settings_round_trip_and_are_checked` | saved settings load back the same; a fader out of range or an unknown control changes nothing; FLAT zeros them |

The insert, in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core): `cargo test -p wbs-inserts`
(M402G listed) and the golden file `inserts/tests/golden/M402G.json`.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs Graphic-EQ.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM headless on MONITORING →
LOUDSPEAKERS (M402G shown), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM, MONITORING → LOUDSPEAKERS, the GEQ bucket.

1. On an M402G pick a zone's flow on the RECEIVER (the screw below the module); `<source>.Equalized` appears.
2. Raise one fader: the curve rises at its centre only, to the fader's reading.
3. Raise them all: the curve is flat at their level. FLAT: back to 0. IN off: straight through.
