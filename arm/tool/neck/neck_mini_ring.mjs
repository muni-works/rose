// Does the 0.9 N·m friction ring fit in the mini's ball? Clash check of mini_ring.loon over the tilt range, and the hand numbers for ring, balance spring, bracket.
//   VCAD=.. CLASH=.. taskset -c 0-5 node neck_mini_ring.mjs [step 0.2] [flex | room | round: which coil] [yaws, e.g. -57,0,57] [part, e.g. 1/4: the first one also does ball and hand numbers]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.2', dir = mkdtempSync(join(tmpdir(), 'miniring-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'mini_ring.loon'), 'utf8')
const N = ['motor', 'plug', 'bracket', 'screw_heads', 'bearing', 'linings', 'press_plate', 'wave_spring', 'cap', 'balance_spring', 'spring_pin', 'flex_back', 'flex_front', 'rim', 'chuk', 'break_bolt', 'low_board', 'wire_room', 'tear_wires', 'top_board', 'rods', 'bands', 'ball', 'hard_ring', 'neck_plate', 'button_rod', 'stop_pin', 'head_base', `coil_${process.argv[3] || 'flex'}`]
const asm = `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n.replace('_', '-')} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "motor" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "motor"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const joined = new Set(['screw_heads / bracket', 'bracket / screw_heads']) // the heads lie in the plate
const yaws = process.argv[4] ? process.argv[4].split(',').map(Number) : [0]
// Two poses at a time. clash takes every core it sees, so start this with `taskset -c 0-5`
const poses = yaws.flatMap(y => [-21, -10, 0, 10, 20, 31].map(t => [t, y]))
const [k, n] = (process.argv[5] || '1/1').split('/').map(Number); poses.splice(0, 99, ...poses.filter((_, i) => i % n === k - 1))
const check = async ([t, y]) => {
  const f = join(dir, `t${t}_${y}`); writeFileSync(f + '.loon', src.replace('[let TILT 0.0]', `[let TILT ${t.toFixed(1)}]`).replace('[let YAW 0.0]', `[let YAW ${y.toFixed(1)}]`) + asm)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '52', '--cell', '0.7', f + '.vcad'], [1])).clashes.filter(c => !joined.has(`${c.a} / ${c.b}`) && c.mm3 > 0)
  console.log(`tilt ${t}, yaw ${y}, ${step} mm grid, ${treeSum(f + '.vcad')}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('\n   ') : 'no clashes'}`)
}
await Promise.all((n > 1 ? [0] : [0, 1]).map(async () => { while (poses.length) await check(poses.shift()) }))
if (k > 1) process.exit(0)
// Is the ball one piece? Fill it from the boss on a 0.4 mm grid; the shell, the disc and the top plate all have to be reached
{ const f = join(dir, 'ball'); writeFileSync(f + '.loon', src.slice(0, src.indexOf('[let head-base')).replace(/;; Above the ball.*/, '') + '\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[root ball "a"]\n'); await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const doc = JSON.parse(readFileSync(f + '.vcad')), g = Math.PI / 180
  const solid = i => { const o = doc.nodes[i].op, L = () => solid(o.left), M = () => solid(o.right), C = () => solid(o.child)
    switch (o.type) {
      case 'Cylinder': return (x, y, z) => z >= 0 && z <= o.height && x * x + y * y <= o.radius ** 2
      case 'Sphere': return (x, y, z) => x * x + y * y + z * z <= o.radius ** 2
      case 'Cube': return (x, y, z) => x >= 0 && y >= 0 && z >= 0 && x <= o.size.x && y <= o.size.y && z <= o.size.z
      case 'Translate': { const c = C(), t = o.offset; return (x, y, z) => c(x - t.x, y - t.y, z - t.z) }
      case 'Rotate': { const c = C(), [a, b, e] = [o.angles.x * g, o.angles.y * g, o.angles.z * g], [ca, sa, cb, sb, ce, se] = [a, b, e].flatMap(v => [Math.cos(v), Math.sin(v)]); return (x, y, z) => { const X = x * ce + y * se, Y = y * ce - x * se, Z = X * sb + z * cb; return c(X * cb - z * sb, Y * ca + Z * sa, Z * ca - Y * sa) } }
      case 'Union': { const a = L(), b = M(); return (x, y, z) => a(x, y, z) || b(x, y, z) }
      case 'Intersection': { const a = L(), b = M(); return (x, y, z) => a(x, y, z) && b(x, y, z) }
      case 'Difference': { const a = L(), b = M(); return (x, y, z) => a(x, y, z) && !b(x, y, z) }
      default: throw Error('unknown shape ' + o.type) } }
  const inBall = solid(doc.roots[0].root), S = .4, n = 180, at = (i, j, k) => inBall((i - 90) * S + .01, (j - 90) * S + .01, (k - 90) * S + .01), seen = new Uint8Array(n ** 3), id = (i, j, k) => (i * n + j) * n + k, cell = p => p.map(v => Math.round(v / S) + 90)
  const todo = [cell([0, -25, 0])]; seen[id(...todo[0])] = 1; let reached = 0
  while (todo.length) { const [i, j, k] = todo.pop(); reached++; for (const [a, b, c] of [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]]) { const q = [i + a, j + b, k + c]; if (Math.min(...q) < 0 || Math.max(...q) >= n || seen[id(...q)] || !at(...q)) continue; seen[id(...q)] = 1; todo.push(q) } }
  let all = 0; for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) for (let k = 0; k < n; k++) all += at(i, j, k)
  console.log(`ball: ${reached} of ${all} cells hang together${reached === all ? ', one piece' : ', NOT ONE PIECE'}; ${(all * S ** 3 * 2.8e-3).toFixed(0)} g in aluminium`) }
// Room inside the ball (r 33.5; 34.0 over the ring) at the outer corner of each part: [radius, distance along the axis, ball inside]
for (const [n, r, y, R] of [['motor', 23, 22, 33.5], ['press plate', 15, 28.4, 34], ['wave spring', 13.6, 29.4, 34], ['cap', 11.8, 30.2, 34], ['balance spring', 18.9, 24.6, 33.5], ['its pin', 22.25, 23.2, 33.5]]) console.log(`${n}: ${(R - Math.hypot(r, y)).toFixed(2)} mm to the ball`)
// Ring: two faces, mean radius 12.5
for (const mu of [.12, .15, .2]) { const F = 900 / (2 * mu * 12.5); console.log(`friction ${mu}: clamp ${F.toFixed(0)} N, ${(F / (Math.PI * 125)).toFixed(2)} MPa on the linings`) }
// Balance spring 1.08 N·m/rad: strip b wide, 0.8 turn at r 18.2; most torque is 0.54 N·m at 38 deg down
const b = 2.2, L = .8 * 2 * Math.PI * 18.2, t = Math.cbrt(1080 * 12 * L / (206e3 * b)); console.log(`balance spring: ${t.toFixed(2)} thick, ${(6 * 540 / (b * t * t)).toFixed(0)} MPa at 38 deg down`)
// Bracket, 7075: plate 29 x 2 mm just under the motor, sideways bending without the gussets (yields near 500 MPa), and its heat resistance from motor to foot
for (const M of [1.5, 5, 10]) console.log(`bracket at ${M} N·m sideways: ${(6e3 * M / (29 * 4)).toFixed(0)} MPa`)
console.log(`bracket heat path: ${(.016 / (130 * 80e-6) + .011 / (130 * 188e-6) + .3).toFixed(1)} K/W (estimate)`)
// Catch: two bands of soft 1.4301, 4 x 0.25 mm, two legs each; about 45 mm of each leg is free to stretch. Yield 210 to 300 MPa, breaks at 520 to 720 (typical sheet, thin strip must be bought soft)
{ const A = 1, L = 45, lo = 4 * A * 210, hi = 4 * A * 720, J = 2 * A * 350 * L * .2 / 1e3, up = v => .5 * 1.65 * v * v
  console.log(`catch: starts to stretch at ${lo} N straight up, tears at ${4 * A * 520} to ${hi}; robot of 18 kg weighs ${(18 * 9.81).toFixed(0)} N, twice that ${(36 * 9.81).toFixed(0)}`)
  console.log(`catch, one side only: ${(2 * A * 210 * .017).toFixed(1)} N·m at first, ${(2 * A * 720 * .017).toFixed(0)} just before it tears; takes up ${J.toFixed(1)} J at 20 % stretch, a 1.65 kg head brings ${up(2).toFixed(1)} J at 2 m/s, ${up(3).toFixed(1)} at 3`) }
// Break bolt: neck of 1.1 mm in the middle of a round pad r 14.5. Brass near 450 MPa (guess, the neck is set by testing the batch). Spread: strength within one batch, neck +-0.01 mm, where exactly the pad's edge carries
{ const F = Math.PI * .55 ** 2 * 450, M = F * .0145, up = [.05, .018, .02], sum = up.reduce((a, b) => a + b)
  console.log(`break bolt: ${F.toFixed(0)} N, ${M.toFixed(1)} N·m from any side, ${(M * (1 - sum)).toFixed(1)} to ${(M * (1 + sum)).toFixed(1)} at worst (wanted 5.0 to 7.6); tightened to ${(.6 * F).toFixed(0)} N the foot stays shut up to ${(.6 * M).toFixed(1)} N·m, ${(.6 * M / 1.7).toFixed(1)} g; bracket then ${(6e3 * .87 * M * (1 + sum) / (29 * 4)).toFixed(0)} MPa`) }
// Ball against the chest's edge (hollowed to r 37.4, ends 8.5 above the ball's middle) at the bolt's highest force, 6.7 N·m. The ball is rigid, so its centre counts, 37 above the foot: sideways and up.
// Bracket from the stress tool (0.27 mm at 6.2 N·m, 1 mm cubes), lock rocking 0.15 to 0.25 mm over 46.6, bolt's 1 mm neck stretching 5 to 15 %
{ const top = 13.3 * Math.PI / 180, use = (dx, dz) => Math.atan2(dz, dx) < top ? Math.hypot(dx, dz) : dx * Math.cos(top) + dz * Math.sin(top), tol = .3 + .5 + .1 + .1
  const at = (seat, e) => use(.269 * 6.7 / 6.2 + seat / 46.6 * 37 + e / 14.5 * 37, seat / 46.6 * 23.3 + e)
  console.log(`ball to chest edge: 2.4 mm; at 6.7 N·m the ball uses ${at(.15, .05).toFixed(2)} to ${at(.25, .15).toFixed(2)}, tolerances ${tol.toFixed(1)} at worst: ${(2.4 - at(.25, .15) - tol).toFixed(2)} left`) }
// Tolerance sum, mm: how much closer motor and ball can come. Guesses for ordinary milling; nobody has measured a motor
const T = { 'ball, milled': .05, 'motor outline (not measured)': .1, 'ball on the output': .05, 'stub on the motor (screws, no dowel)': .1, 'idler bearing play': .02, "play in the motor's output (unknown)": .05, "ball's split": .05, 'heat, 20 K between motor and ball': .01, 'bending in a hard knock, 200 N': .1 }
const v = Object.values(T); console.log(`tolerances: ${v.reduce((a, b) => a + b).toFixed(2)} mm if all are at their worst, ${Math.hypot(...v).toFixed(2)} mm likely`)
// Turning coil: length, tightest bend and smallest gap between neighbouring turns (strips 1.2 thick together)
for (const y of [-57, 0, 57]) { const T = (540 + y) * Math.PI / 180, w = 2 - 3 * (192 / T - 12.9) / 15.6, r = u => 12.9 + 15.6 * (w * u * u + (1 - w) * (2 * u - u * u)); let L = 0, gap = 99, hi = 0
  for (let i = 0; i < 2000; i++) { const u = i / 2000, v = u + 1 / 2000; L += Math.hypot(r(v) - r(u), (r(u) + r(v)) / 2 * T / 2000); hi = Math.max(hi, r(v)); const n = u + 2 * Math.PI / T; if (n <= 1) gap = Math.min(gap, r(n) - r(u) - 1.2) }
  console.log(`coil at yaw ${y}: ${L.toFixed(0)} mm long, largest r ${hi.toFixed(1)}, ${gap.toFixed(1)} mm between turns`) }
for (const t of [-20, 0, 38]) { const l = (f, c) => ((110 - f) * 23.45 + (c - f) * 31.05) * Math.PI / 180; console.log(`tilt ${t}: moving strip behind ${l(72 - .572 * t, 113 - t).toFixed(2)} mm, in front ${l(73 + .572 * t, 95 + t).toFixed(2)} mm (has to stay the same); fold r ${((31.2 - 23.3) / 2 - .15).toFixed(1)}`) }
