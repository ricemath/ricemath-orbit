import { readFileSync } from 'node:fs';
import { load, OrbitError } from './orbit.js';

const orbit = await load(readFileSync(process.argv[2]));
const { f64 } = orbit;
console.log('trueFromMean:', f64.trueFromMean(1, 0.5));
console.log('stumpffC2:', f64.stumpffC2(0));
console.log('classicalToState:', JSON.stringify(f64.classicalToState(
  { p: 1, e: 0, i: 0, raan: 0, argp: 0, nu: 0 }, 1)));
console.log('hohmann:', JSON.stringify(f64.hohmann(1, 2, 1)));
console.log('j2Rates:', JSON.stringify(f64.j2Rates(1, 0, 0, 1, 0.001, 1)));
try {
  f64.trueFromMean(1, -1);
  throw new Error('expected an invalid eccentricity error');
} catch (error) {
  if (!(error instanceof OrbitError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
