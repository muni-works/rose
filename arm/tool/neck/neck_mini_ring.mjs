// Does the 0.9 N·m friction ring fit in the mini's ball? Clash check of mini_ring.loon over the tilt range, and the hand numbers for ring, balance spring, bracket.
//   VCAD=.. CLASH=.. node neck_mini_ring.mjs [step 0.2] [round: with a coil of round wires instead of flat strips]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.2', dir = mkdtempSync(join(tmpdir(), 'miniring-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'mini_ring.loon'), 'utf8')
const N = ['motor', 'plug', 'bracket', 'screw_heads', 'bearing', 'linings', 'press_plate', 'wave_spring', 'cap', 'balance_spring', 'spring_pin', 'flex_back', 'flex_front', 'rim', 'chuk', 'ball', 'turn_post', 'head_base', process.argv[3] === 'round' ? 'coil_round' : 'coil_flex']
const asm = `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n.replace('_', '-')} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "motor" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "motor"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const joined = new Set(['screw_heads / bracket', 'bracket / screw_heads']) // the heads lie in the plate
await Promise.all([-20, -10, 0, 10, 20, 30, 38].map(async t => {
  const f = join(dir, `t${t}`); writeFileSync(f + '.loon', src.replace('[let TILT 0.0]', `[let TILT ${t.toFixed(1)}]`) + asm)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '52', '--cell', '0.7', f + '.vcad'], [1])).clashes.filter(c => !joined.has(`${c.a} / ${c.b}`) && c.mm3 > 0)
  console.log(`tilt ${t}, ${step} mm grid, ${treeSum(f + '.vcad')}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('\n   ') : 'no clashes'}`)
}))
// Room inside the ball (r 32.5; 33.0 over the ring) at the outer corner of each part: [radius, distance along the axis, ball inside]
for (const [n, r, y, R] of [['motor', 23, 22, 32.5], ['press plate', 15, 28.4, 33], ['wave spring', 13.6, 29.4, 33], ['cap', 11.8, 30.2, 33], ['balance spring', 18.9, 24.6, 32.5], ['its pin', 22.25, 23.2, 32.5]]) console.log(`${n}: ${(R - Math.hypot(r, y)).toFixed(2)} mm to the ball`)
// Ring: two faces, mean radius 12.5
for (const mu of [.12, .15, .2]) { const F = 900 / (2 * mu * 12.5); console.log(`friction ${mu}: clamp ${F.toFixed(0)} N, ${(F / (Math.PI * 125)).toFixed(2)} MPa on the linings`) }
// Balance spring 1.08 N·m/rad: strip b wide, 0.8 turn at r 18.2; most torque is 0.54 N·m at 38 deg down
const b = 2.2, L = .8 * 2 * Math.PI * 18.2, t = Math.cbrt(1080 * 12 * L / (206e3 * b)); console.log(`balance spring: ${t.toFixed(2)} thick, ${(6 * 540 / (b * t * t)).toFixed(0)} MPa at 38 deg down`)
// Bracket, 7075: plate 29 x 2 mm just under the motor, sideways bending without the gussets (yields near 500 MPa), and its heat resistance from motor to foot
for (const M of [1.5, 5, 10]) console.log(`bracket at ${M} N·m sideways: ${(6e3 * M / (29 * 4)).toFixed(0)} MPa`)
console.log(`bracket heat path: ${(.016 / (130 * 80e-6) + .011 / (130 * 188e-6) + .3).toFixed(1)} K/W (estimate)`)
