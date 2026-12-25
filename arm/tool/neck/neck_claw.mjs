// Close-up of one claw and one head-plate lug, to choose their thickness. 10 N m on the chuk, all of it on this one claw. Trial shapes, not the design.
//   VCAD=.. STRESS=.. node neck_claw.mjs name clawT relief skirtOut fillet lugT cubes [land deg, wall inner r, lug outer r, claw inner r, plate r]
//   as drawn: now 1.4 0.6 30 0 1.65 0.25; new: new 3 0.35 30 0.6 3 0.25 4 27.6 27.3 23.9 23.3
import { treeSum } from './tree_sum.mjs'
import { mkdtempSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
const [n, ct, rel, ro, fi, lt, h, landDeg = 4, wi = 28.4, lo = 28.1, ci = 24.6, pr = 24] = process.argv.slice(2).map((v, i) => i ? +v : v), L = -6.2 - lt - 0.75 // claw face: lug bottom - 0.75
const d = mkdtempSync(join(tmpdir(), 'neckclaw-')) + '/', head = `[material "alu" 0.1 0.1 0.1 0.6 0.4]
[let tube [fn [r0 r1 z0 h] [difference [translate 0 0 [- z0 1.0] [cylinder r0 [+ h 2.0]]] [translate 0 0 z0 [cylinder r1 h]]]]]
[let half-space [fn [a z0 h] [rotate 0 0 a [translate -60 0 [- z0 1.0] [cube 120 60 [+ h 2.0]]]]]]
[let wedge [fn [r0 r1 z0 h a0 a1] [intersection [half-space [- a1 180.0] z0 h] [intersection [half-space a0 z0 h] [tube r0 r1 z0 h]]]]]
`
const zb = L - ct
const fc = fi > 0 ? `[union [wedge ${ci} ${wi + 0.2} ${zb} ${ct} 0.0 40.0] [difference [translate 0 0 ${L + fi} [torus ${wi - fi} ${fi}]] [wedge ${wi - fi} ${wi + 0.2} ${L - 0.1} ${fi + 0.1} 0.0 40.0]]]` : `[wedge ${ci} ${wi + 0.2} ${zb} ${ct} 0.0 40.0]`
const lugZ = -6.2 - lt, fl = fi > 0 ? `[union [wedge ${pr - 0.5} ${lo} ${lugZ} ${lt} 0.0 40.0] [difference [translate 0 0 ${lugZ - 0.5} [torus ${pr + 0.5} 0.5]] [wedge ${pr - 0.5} ${pr + 0.5} ${lugZ - 0.5} 0.6 0.0 40.0]]]` : `[wedge ${pr - 0.5} ${lo} ${lugZ} ${lt} 0.0 40.0]`
writeFileSync(d + n + '.loon', head + `[let claw [difference [wedge ${ci - 0.6} ${wi - 0.4} ${L - rel} 1.0 ${landDeg} ${40 - landDeg}] ${fc}]]
[let ring [union [translate 0 0 -6.0 [cylinder ${ro} 3.0]] [union [tube ${wi} ${ro} ${zb} ${-6 - zb}] claw]]]
[let lug [union [translate 0 0 -14.0 [cylinder ${pr} 8.0]] ${fl}]]
[assembly #[ [part "ring" ring "alu"] [part "lug" lug "alu"]] #[ [instance "ring" "ring" 0 0 0] [instance "lug" "lug" 0 0 0]] #[ [fixed-joint "lug_m" "ring" 0 0 0 "lug" 0 0 0]] "ring"]`)
execFileSync(process.env.VCAD, ['export', d + n + '.loon', d + n + '.vcad'])
const F = 10000 / 48.9, land = [[0, landDeg], [40 - landDeg, 40]], on = (z0, z1) => land.map(a => ({ at: [0, 0], r: [ci + 0.3, lo - 0.4], z: [z0, z1], a }))
const base = { lo: [16, -6, -13], hi: [32, 24, -3] }, q = h * 0.3
const go = (part, c) => { writeFileSync(d + n + part + '.json', JSON.stringify({ ...base, ...c })); return execFileSync(process.env.STRESS, [d + n + '.vcad', part, String(h), d + n + part + '.json']).toString() }
const sec = (r0, r1, z0, z1) => ({ in: [{ at: [0, 0], r: [r0, r1], z: [z0, z1] }] })
console.log(`== ${n}: claw ${ct}, relief ${rel}, skirt to r ${ro}, fillet ${fi}, lug ${lt}, land ${landDeg} deg, cubes ${h}, design tree sha256 ${treeSum(d + n + '.vcad')}\n` + go('ring', { fix: [{ at: [0, 0], r: [0, 31], z: [-3, -3] }], loads: [{ on: on(L - q, L + q), force: [0, 0, -F] }], zones: { 'claw and skirt': sec(ci, 32, -13, -5), 'claw land under the load': sec(ci, wi - 0.9, zb, L) } })
  + go('lug', { fix: [{ at: [0, 0], r: [0, 20], z: [-14, -3] }], loads: [{ on: on(lugZ - q, lugZ + q), force: [0, 0, F] }], zones: { lug: sec(pr - 0.6, lo + 0.1, -14, -6) } }))
