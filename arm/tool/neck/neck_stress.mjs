// Stress in the chuk's fixed half under a side knock. Linear, no contact: see NECK-LAYOUT.md for what that leaves out.
//   VCAD=.. STRESS=.. node neck_stress.mjs [pitch mm] [motor 0|1] [directions, e.g. 0,1,2, or 'plate' for the head plate]
// Lists the holes by hand from README.md, so a hole missing from the mesh stops the run.
import { treeSum } from './tree_sum.mjs'
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
const { VCAD, STRESS } = process.env, here = dirname(fileURLToPath(import.meta.url)), root = join(here, '../../..')
if (!VCAD || !STRESS) throw Error('set VCAD and STRESS')
const [pitch = '0.5', motor = '0', only = '0,1,2,3,4,5'] = process.argv.slice(2), h = +pitch, tmp = mkdtempSync(join(tmpdir(), 'neckstress-'))
const run = (c, a) => new Promise((ok, no) => execFile(c, a, { maxBuffer: 1e8, env: { ...process.env, VCAD_LOON_PATH: root } }, (e, o, r) => e ? no(Error(o + r)) : ok(o)))
const at = (r, a) => [r * Math.cos(a * Math.PI / 180), r * Math.sin(a * Math.PI / 180)]
const hole = (r, a, d, z) => ({ at: at(r, a), r: [0, d], z })
const src = readFileSync(join(here, 'neck_pins.loon'), 'utf8'), loon = src.replace('[let MOTOR 0.0]', `[let MOTOR ${motor}.0]`)
if (motor === '1' && loon === src) throw Error('MOTOR line not found')
writeFileSync(join(tmp, 'c.loon'), loon); await run(VCAD, ['export', join(tmp, 'c.loon'), join(tmp, 'c.vcad')])
console.log(`design tree sha256 ${treeSum(join(tmp, 'c.vcad'))}, one export for all directions`)
const open = { spigot: { at: [0, 0], r: [0, 8.02], z: [-6, -4.5] }, 'head recess': { at: [0, 0], r: [0, 27.6], z: [-9.3, -6] }, latch: hole(21.5, 20, 1.55, [-6, -1]) }
for (const a of [70, 84]) open[`GND ${a}`] = hole(18.5, a, 2.2, [-6, 0])
for (const a of [140, 154]) open[`48V ${a}`] = hole(18.5, a, 2.2, [-6, 0])
for (const [r, a] of [[21.5, 90], [18.5, 210], [21.5, 210], [18.5, 270], [21.5, 270], [18.5, 330], [21.5, 330], [21.5, 300]]) open[`signal r ${r} ${a}`] = hole(r, a, 1.2, [-6, -3.2])
if (motor === '1') for (const a of [67, 157, 247, 337]) open[`motor ${a}`] = hole(12, a, 2.2, [-6, 0])
// Head turned to its lock, so lugs sit on the claws at 0..40, 120..160, 240..280. Lug lands: 4 deg at each end of a claw.
const claw = i => [0, 36].map(d => ({ at: [0, 0], r: [24.2, 26.9], z: [-10, -9.9], a: [i * 120 + d, i * 120 + d + 4] }))
const edge = a => ({ at: [0, 0], r: [20, 23.3], z: [-6, -6], a: [a - 25, a + 25] })
// 4x M3 at r 27.5 into rose's tabs (22 + 90k), held over a 3 mm radius on the back face
const SCREW = [22, 112, 202, 292], fix = SCREW.map(a => ({ at: at(27.5, a), r: [0, 3], z: [0, 0] })), near = SCREW.map(a => ({ at: at(27.5, a), r: [0, 4.5], z: [-2, 0] }))
const ALL = { at: [0, 0], r: [0, 24.4], z: [-6, 0] }, M = 10000 // N mm; scale from 10 N m
const cases = [[0, [0]], [1, [1]], [2, [2]], [3, [0, 1]], [4, [1, 2]], [5, [2, 0]]].filter(([i]) => only.split(',').includes(String(i)))
if (only === 'plate') {
  // Head plate: held at the lugs' undersides, tipped by the bearing housing on its rim (r 27 to 29.5), 10 N m, one lug pulling
  const file = join(tmp, 'plate.json'), rim = a => ({ at: [0, 0], r: [27, 29.5], z: [-16, -16], a: [a - 60, a + 60] }), F = M / (2 * 28.2 * 0.827)
  writeFileSync(file, JSON.stringify({ lo: [-30, -30, -16], hi: [30, 30, -4], fix: [...[0, 36].map(d => ({ at: [0, 0], r: [24.2, 26.9], z: [-9.3, -9.1], a: [d, d + 4] })), { at: [0, 0], r: [18, 23.3], z: [-6, -6], a: [175, 225] }],
    loads: [{ on: [rim(20)], force: [0, 0, -F] }, { on: [rim(200)], force: [0, 0, F] }],
    zones: { rim: { in: [{ at: [0, 0], r: [22.5, 29.5], z: [-16, -13] }] }, lugs: { in: [{ at: [0, 0], r: [22.8, 27.4], z: [-10.5, -6] }], not: [{ at: [0, 0], r: [0, 23.3], z: [-6.6, -6], a: [170, 230] }] } } }))
  console.log('head plate, 10 N m\n' + await run(STRESS, [join(tmp, 'c.vcad'), 'head_plate', String(h), file])); process.exit()
}
const out = await Promise.all(cases.map(async ([i, cl]) => {
  const mid = cl.length === 1 ? cl[0] * 120 + 20 : cl[0] * 120 + 80, arm = (cl.length === 1 ? 25.6 : 25.6 / 2) + 21.7, F = M / arm
  const file = join(tmp, `${i}.json`)
  writeFileSync(file, JSON.stringify({ lo: [-30, -30, -13], hi: [30, 30, 0], open, fix,
    loads: [...cl.map(c => ({ on: claw(c), force: [0, 0, -F / cl.length] })), { on: [edge(mid + 180)], force: [0, 0, F] }],
    zones: { disc: { in: [ALL], not: near }, claws: { in: [{ at: [0, 0], r: [23.9, 27.5], z: [-13, -9.4] }] }, wall: { in: [{ at: [0, 0], r: [27.6, 30], z: [-13, -5] }] } } }))
  return `claw${cl.length > 1 ? 's' : ''} ${cl.map(c => c * 120 + 20).join('+')} pulling, 10 N m = ${F.toFixed(0)} N\n` + await run(STRESS, [join(tmp, 'c.vcad'), 'fixed_half', String(h), file])
}))
console.log(out.join(''))
