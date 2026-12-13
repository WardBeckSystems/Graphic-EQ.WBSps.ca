/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M402G Graphic Equalizer's face (M402G.ts) and its rack in MONITORING → LOUDSPEAKERS: three M402G, nine modules
 * wide, under the PA zones' racks. Each takes a zone's flow (`wbs-<place>-zone-<n>`) or any flow on its RECEIVER and
 * writes `<source>.Equalized`, which the loudspeakers' output takes (DSP audit 2026-12-13, issue #126: "MONITORING
 * (loudspeakers view) and a PA-zone slot").
 *
 * Why its own repo: every module its own repo, face and DSP together (user, 2026-12-13: "each deserves its own repo").
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { m402g } from './M402G';

export { m402g, CENTRES } from './M402G';

/** The GEQ rack: three M402G (3 × 3 wide), a rack of its own after the zones. */
export const GEQ_FACES: InsertFace[] = [1, 2, 3].map((k) => ({ ...m402g(k === 1 ? 'M402G' : `M402G.${k}`), rackBreak: k === 1 }));

/** The GEQ rack under the LOUDSPEAKERS. Why: src/app.ts mounts it beside the zones' view in the same unit. */
export class GeqRackView {
  constructor(private el: HTMLElement) {}

  /** Draws the rack and starts its loop. */
  build(): this {
    new InsertRack(this.el, GEQ_FACES, 'GEQ').build();
    return this;
  }
}
