import { readFileSync } from 'node:fs';
import * as o from '../js/orbit.js';
const m = await o.load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm'));
const t = (label, f) => { try { const r = f(); console.log(label, JSON.stringify(r, (k, v) => k === 'gradient' ? undefined : v)); } catch (e) { console.log(label, 'ERR', e.message); } };
t('j2sec', () => m.f64.propagateJ2Secular({p:7000,e:0.1,i:0.5,raan:0,argp:0,nu:{value:3.14159,stdDev:1e-3}}, 0, 398600, 1.08e-3, 6378));
t('j2sec2', () => m.f64.propagateJ2Secular({p:7000,e:0.1,i:0.5,raan:{value:6.283185,stdDev:1e-3},argp:0,nu:1}, 0, 398600, 1.08e-3, 6378));
t('j2sec3', () => m.f64.propagateJ2Secular({p:7000,e:0.1,i:0.5,raan:{value:3.14159,stdDev:1e-3},argp:0,nu:1}, 0, 398600, 1.08e-3, 6378));
