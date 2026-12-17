# Graphic-EQ.WBSps.ca

The **M402G Graphic Equalizer** of the Ward-Beck XTM (MONITORING → LOUDSPEAKERS, the GEQ bucket under the PA zones, after the M417 Ambient Compensator;
three modules wide): 31 faders on the ISO third-octave centres, 20 Hz … 20 kHz, ±12 dB each. An insert on any flow
(1 … 64 channels), run by the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the
DSP Modules Audit of 2026-12-13 (2026\|59), issue
[XTM.WBSps.ca#126](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/126) (was GEQ-31).

## How to use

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

## Reuse it

- **In a Rust program:** `M402G` in the crate `wbs-graphic-eq`: `new`, `set`, `process` on planar audio, 1 … 64 channels. It
  stands alone, with no Tap. See [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **As an insert:** the id `M402G`, in the Tap and in the XTM's WebAssembly.
- **In a page:** `m402g(id)` gives the face for any `InsertRack`.

## How it works

**DSP** ([`rust/`](rust), crate `wbs-graphic-eq`): each fader is a constant-Q bell (Q 2.5), the M462 family's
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

Test procedure and link check: [TEST.md](TEST.md).

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
