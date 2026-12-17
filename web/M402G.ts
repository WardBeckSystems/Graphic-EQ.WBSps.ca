/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M402G Graphic Equalizer (DSP audit 2026-12-13, issue #126; was GEQ-31), three modules wide:
 *
 *   curve      what the 31 bells sum to, ±15 dB, 20 Hz … 20 kHz (the faders' reading at each centre)
 *   faders     31, on the ISO third-octave centres 20 Hz … 20 kHz, ±12 dB; the centre reads its fader
 *   FLAT       the white key: every fader to 0
 *   IN         the red key: in / out (out: straight through)
 *
 * The DSP is this repo's rust/ (wbs-graphic-eq), the insert "M402G" in Ward-Beck-Plugin-Core/inserts, run by the
 * Audio Tap (/api/racks; and in each PA zone of a place, PLACE.STAGE.WBSps.ca venues zones.rs).
 *
 * Why a separate file: each module face has its own file. Used by: index.ts; the LOUDSPEAKERS view (MONITORING).
 */

import type { InsertFace, Panel, PanelItem, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { curveSvg } from '../../src/modules/eq-curve';
import './M402G.css';

/** The 31 centres, Hz. Why: the bands of rust/src/lib.rs (CENTRES, the ISO third octaves). */
export const CENTRES = [20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000,
  2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500, 16000, 20000];
/** The Q of every bell. Why: rust/src/lib.rs Q (the curve is drawn with it). */
const Q = 2.5;
/** Three module widths, mm. Why: 31 faders (issue #126: "sliders"; WBS-NUMBERS: a GEQ may be 2 … 4 wide). */
const W = 3 * 55.49;
/** The first and last fader's x, mm. */
const X0 = 15, X1 = W - 7;
/** The faders' travel and middle, mm. */
const TRAVEL = 70, MID = 100;

/** Gives the name of a centre as on the panel: 31.5, 1k, 12.5k. */
const hzName = (f: number) => (f >= 1000 ? `${f / 1000}k` : String(f));

/** The 31 faders and their names. Why: the faders are panel items, the first with the scale. */
const faders: PanelItem[] = CENTRES.flatMap((f, i): PanelItem[] => {
  const x = X0 + ((X1 - X0) * i) / (CENTRES.length - 1);
  return [
    { kind: 'knob', key: `g${i + 1}`, label: `${hzName(f)} Hz`, at: [x, MID], d: 3.6, fader: TRAVEL, min: -12, max: 12, step: 0.5, unit: 'dB',
      ticks: i ? 1 : 5, scale: i ? [] : [[-12, '-12'], [-6, '-6'], [0, '0'], [6, '+6'], [12, '+12']] },
    { kind: 'text', at: [x, i % 2 ? 57.5 : 60.5], s: hzName(f), size: 1.7 },
  ];
});

/** The M402G panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'curve', at: [W / 2, 170], w: W - 14 },
    ...faders,
    { kind: 'text', at: [X0 - 8, 54.5], s: 'Hz', size: 1.9 },
    { kind: 'push', key: 'flat', label: 'FLAT (every fader to 0)', at: [W / 2 - 22, 36], d: 8, colour: 'white' },
    { kind: 'text', at: [W / 2 - 22, 29], s: 'FLAT', size: 2.2 },
    { kind: 'led', label: 'IN', at: [W / 2 + 22, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [W / 2 + 22, 46], to: [W / 2 + 22, 36] },
    { kind: 'push', key: 'insert', label: 'IN (lit: equalising)', at: [W / 2 + 22, 36], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('GEQ', [W / 2 + 22, 36]),
  ],
};

/** Makes an M402G face with id `id`. Why: the LOUDSPEAKERS view puts one under each PA zone's rack. */
export function m402g(id: string): InsertFace {
  return {
    id, label: 'GRAPHIC EQUALIZER', groups: [], panel: PANEL, units: 3,
    html: (s: Record<string, Setting>) => {
      const gains = ((s as unknown as { gains?: number[] }).gains ?? []);
      const bands = CENTRES.map((hz, i) => ({ shape: 'bell', hz, q: Q, gain_db: gains[i] ?? 0 }));
      return { curve: `<div class="peq-curve geq-curve">${curveSvg(bands, 15)}</div>` };
    },
  };
}
