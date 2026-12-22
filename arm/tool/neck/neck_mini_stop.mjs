// Does the mini's turn stop fit, move freely, block where it should? Moves mini_stop.loon and checks for clashes, then the hand numbers.
//   VCAD=.. CLASH=.. taskset -c 0-5 node neck_mini_stop.mjs [step 0.1] [part, e.g. 1/3]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.1', dir = mkdtempSync(join(tmpdir(), 'ministop-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'mini_stop.loon'), 'utf8')
const N = ['post', 'yaw_motor', 'screws', 'keeper', 'guard', 'strip', 'slip_ring', 'dog', 'pad_a', 'pad_b']
const asm = `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n.replace('_', '-')} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "post" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "post"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const set = (s, k, v) => { const a = `[let ${k} 0.0]`; if (!s.includes(a)) throw Error('no ' + a); return s.replace(a, `[let ${k} ${v.toFixed(2)}]`) }
// [yaw, ring slipped, + pad squeezed, - pad squeezed, what must touch]
const pad = 'pad_a/slip_ring', padB = 'pad_b/slip_ring', solid = 'post/slip_ring'
const poses = [[0, 0, 0, 0], [50.4, 0, 0, 0], [-50.4, 0, 0, 0], [57.4, 0, 7, 0], [-57.4, 0, 0, 7], [62, 4.6, 7, 0], [66.4, 9, 7, 0], [-66.4, -9, 0, 7], [0, 9, 0, 0], [0, -9, 0, 0],
  [51.5, 0, 0, 0, pad], [-51.5, 0, 0, 0, padB], [67.3, 9.9, 7, 0, solid], [-67.3, -9.9, 0, 7, solid]]
if (process.argv[3]) { const [k, n] = process.argv[3].split('/').map(Number); poses.splice(0, 99, ...poses.filter((_, i) => i % n === k - 1)) }
let bad = 0
const check = async ([y, l, a, b, want]) => {
  const f = join(dir, `y${y}_${l}_${a}_${b}`); writeFileSync(f + '.loon', [['YAW', y], ['SLIP', l], ['SQ-A', a], ['SQ-B', b]].reduce((s, [k, v]) => set(s, k, v), src) + asm)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '42', '--cell', '0.5', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0), got = c.map(c => [c.a, c.b].sort().join('/'))
  const ok = want ? got.length === 1 && got[0] === want : !c.length; if (!ok) bad++
  console.log(`${ok ? 'ok   ' : 'WRONG'} yaw ${y}, ring slipped ${l}, pads squeezed ${a} and ${b}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('; ') : 'no clashes'}${want ? ` (must touch: ${want})` : ''}  ${treeSum(f + '.vcad')}`)
}
await Promise.all([0, 1, 2].map(async () => { while (poses.length) await check(poses.shift()) }))
// Energy: pad 7 deg up to the torque where the ring slips (0.55 of a full rectangle, guess for hard polyurethane), then the ring over 9 deg
const rad = Math.PI / 180, need = { 'motor ignores both limits': .35, 'nerv hangs, motor ignores its speed limit': .42, 'limp head, robot falls on its side': .28 }
for (const M of [3, 4, 5]) { const p = .55 * M * 7 * rad, k = M * 9 * rad
  console.log(`ring slips at ${M} N·m: pad ${p.toFixed(2)} J + ring ${k.toFixed(2)} = ${(p + k).toFixed(2)} J; ${Object.entries(need).map(([n, e]) => `${n} ${e} J: slips ${Math.max(0, (e - p) / M / rad).toFixed(1)}°, ${(Math.max(0, e) / M / rad).toFixed(1)}° with a pad gone hard`).join('; ')}`) }
// Pad: 3.8 x 2.45 mm face at r 21.3. Tolerance ring: friction 0.15 at r 17
{ const F = 3e3 / 21.3, A = 3.8 * 2.45; console.log(`pad: ${F.toFixed(0)} N at 3 N·m, ${(F / A).toFixed(0)} MPa, squeezed ${(7 * rad * 21.3 / (17 * rad * 21.3) * 100).toFixed(0)} %, ${(.55 * F * 7 * rad * 21.3 / (A * 17 * rad * 21.3)).toFixed(1)} J/cm3`) }
{ const N = 4e3 / 17 / .15, area = 2 * 152 * rad * 17 * 1.85; console.log(`strip: ${N.toFixed(0)} N pressing in all for 4 N·m, ${(N / area).toFixed(1)} MPa on average`) }
{ const M = 30, F = M * 1e3 / 15.5 / 2; console.log(`solid end, two teeth, at ${M} N·m: ${F.toFixed(0)} N each, ${(F / (8 * rad * 15.5 * 1.85)).toFixed(0)} MPa shear in the steel tooth, ${(F / (1.8 * 1.85)).toFixed(0)} MPa on the 7075 post`) }
{ for (const M of [3, 5]) console.log(`tips the foot at 38 deg down: ${(M * Math.sin(38 * rad)).toFixed(1)} N·m at ${M}, the bolt breaks from 5.7`) }
// Torque the head needs, against the 1.0 N·m limit
{ const lean = 1.65 * 9.81 * .014 * Math.SQRT1_2, acc = .14, fric = .94 * .14, parts = c => [lean, acc, fric * c, c > 1 ? .05 : .02]
  for (const [n, c] of [['warm', 1], ['cold, motor friction 2.5 times (guess)', 2.5]]) { const p = parts(c), t = p.reduce((a, b) => a + b); console.log(`needed ${n}: lean 45 deg ${p[0].toFixed(2)} + speeding up ${p[1]} + motor friction ${p[2].toFixed(2)} + coil ${p[3]} = ${t.toFixed(2)} N·m, ${(1 / t).toFixed(1)} times covered by 1.0`) } }
console.log(bad ? `${bad} POSITIONS WRONG` : 'all positions as wanted'); process.exit(bad ? 1 : 0)
