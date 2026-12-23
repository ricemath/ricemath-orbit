export function replaySgp4(p: {
  tleChecksum: (line: string) => number;
  sgp4Init: (a: string, b: string, gravity?: number) => unknown;
  sgp4Propagate: (model: never, minutes: number) => { r: readonly number[]; v: readonly number[] };
  sgp4Free: (model: never) => void;
}): void;
export function invalidSgp4(p: unknown): void;
