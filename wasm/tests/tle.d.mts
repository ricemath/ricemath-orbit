import type { Tle } from '../js/orbit.js';
/** Replay the independent text reference rows, malformed inputs and documented examples. */
export function replayTle(checksum: (line: string) => number,
  parse: (line1: string, line2: string) => Tle): void;
