// Mini, option B of MINI-TILT.md: EL05 across the neck. Gaps over the whole motion, tilt torque and motor heat. Paper check, no brackets drawn.
//   node neck_mini_tilt.mjs <skul checkout> [axis z] [torso rim z] [front ledge]   ledge: how far forward the chest stays flat, 0 = today, 64 = moved out 25 mm for chest option 2
// Head frame (skul), mm: z up, x forward, neck axis x 4. The head turns about the neck axis, then everything above the tilt axis tilts.
import { execFileSync } from 'node:child_process'
const [skul, AZ = 2.5, RZ = 11, LEDGE = 0] = process.argv.slice(2).map((v, i) => i ? Number(v) : v), rad = Math.PI / 180
const src = execFileSync('git', ['-C', skul, 'show', 'claude/skul-cooling:head/desk/loon/skul-mini-rings.loon']).toString()
const rings = src.slice(src.indexOf('SKUL_MINI_RINGS')).match(/#\[\s*-?[\d.]+\s+#\[[^\]]*\]\]/g).map(r => { const v = r.match(/-?\d+\.?\d*/g).map(Number); return { z: v[0], p: v.slice(1).reduce((a, n, i) => (i % 2 ? a[a.length - 1].push(n) : a.push([n]), a), []) } })
const BASE = 33, i = rings.findIndex(r => r.z > BASE), lo = rings[i - 1], hi = rings[i], t = (BASE - lo.z) / (hi.z - lo.z)
if (lo.p.length !== hi.p.length) throw Error('rings differ in point count')
const cut = { z: BASE, p: lo.p.map(([x, y], k) => [x + t * (hi.p[k][0] - x), y + t * (hi.p[k][1] - y)]) }
const fine = r => r.p.flatMap(([x, y], k) => { const [u, v] = r.p[(k + 1) % r.p.length]; return [0, .25, .5, .75].map(f => [x + f * (u - x), y + f * (v - y), r.z]) })
const head = [cut, ...rings.slice(i).filter(r => r.z < 80)].flatMap(fine)
const RIM = 37, BALL = 34, HOLE = 31.5   // outside of the chest's neck rim, outside of the ball cover, skul's neck hole
// Chest: rim cylinder, shelf, then sloping away. Profile (r, z) in front, shoulders dropping about 30 deg at the sides (estimate from the chest drawing)
const top = r => LEDGE && r > RIM ? RZ - 13 - Math.max(0, r - LEDGE) * 4 : r <= RIM ? RZ : r <= RIM + 3 ? RZ - 12 : r <= 50 ? RZ - 12 - (r - RIM - 3) * .4 : RZ - 16 - (r - 50) * 4
const side = r => r <= RIM ? RZ : r <= RIM + 3 ? RZ - 12 : RZ - 12 - (r - RIM - 3) * .55
const chest = []; for (let a = -180; a < 180; a += 4) for (let r = 0; r <= 76; r += 2) for (const R of [r, ...(r === 36 ? [RIM] : [])]) { const c = Math.cos(a * rad), s = Math.sin(a * rad); chest.push([4 + R * c, R * s, Math.abs(s) > .7 ? side(R) : top(R)]) }
const tilt = (p, d) => { const x = p[0] - 4, z = p[2] - AZ, c = Math.cos(d * rad), s = Math.sin(d * rad); return [4 + x * c + z * s, p[1], AZ - x * s + z * c] }
const yaw = (p, d) => { const x = p[0] - 4, c = Math.cos(d * rad), s = Math.sin(d * rad); return [4 + x * c - p[1] * s, x * s + p[1] * c, p[2]] }
const inside = p => { const r = Math.hypot(p[0] - 4, p[1]), s = Math.abs(p[1]) / (r || 1); return p[2] < (s > .7 ? side(r) : top(r)) }
const near = (pts) => { let m = 1e9; for (const p of pts) { if (inside(p)) return -1; for (const q of chest) { const d = (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 + (p[2] - q[2]) ** 2; if (d < m) m = d } } return Math.sqrt(m) }
const YAWS = [-57, -38, -19, 0, 19, 38, 57]
console.log(`tilt axis z ${AZ}, chest rim z ${RZ}, head base z ${BASE}`)
console.log(`tilt | smallest gap head to chest per yaw (${[-57, -38, -19, 0, 19, 38, 57]})`)
const gap = d => YAWS.map(y => near(head.map(p => tilt(yaw(p, y), d))))
for (const d of [-40, -35, -30, -25, -20, -10, 0, 10, 20, 25, 30, 35, 40, 45]) { const g = gap(d); console.log(String(d).padStart(4), g.map(v => v < 0 ? ' hit' : v.toFixed(1).padStart(4)).join(' '), '| worst', Math.min(...g) < 0 ? 'hit' : Math.min(...g).toFixed(1)) }
for (const min of [5, 8]) { let d = 45, b = 45; while (d > 28 && Math.min(...gap(d)) < min) d--; while (b > 28 && Math.min(...gap(-b)) < min) b--; console.log(`gap kept at ${min} mm or more: ${d} deg down, ${b} deg back`) }

// Inside the neck: the ball cover turns about the tilt axis, so its gaps to the motor and the chest rim don't change with tilt; it doesn't turn in yaw
const mr = 23, corner = Math.hypot(mr, 22), cap = 3
console.log(`motor corner to ball inside (1.5 thick): ${(BALL - 1.5 - corner).toFixed(1)}; ball at the top (z ${BASE - cap}): r ${Math.sqrt(BALL ** 2 - (BASE - cap - AZ) ** 2).toFixed(1)} of ${HOLE}; ball at the rim: r ${Math.sqrt(BALL ** 2 - (RZ - AZ) ** 2).toFixed(1)}`)
const room = 37.9 - (AZ + mr + 1 + 2.5) // turn motor's face z 41.4, hub flange 3.5 with six sunk M3 on r 13.5; coil inside r 29.5 (skul)
console.log(`height for the turning wires, tilt motor + 1 + 2.5 mm plate up to the hub's flange at z 37.9: ${room.toFixed(1)} mm (bundle 8.5 high, 4.4 thick)`)
const a1 = 12 + 1 + 2.2, b1 = 29.5 - 1 - 2.2, mid = 57 * (b1 / a1 + 1) / (b1 / a1 - 1); console.log(`wrap ${mid.toFixed(0)} +-57 deg on a post of r 12, must stay under 360: ${(mid + 57).toFixed(0)}`)
for (const d of [0, 10, 20, 25, 30, 35, 38]) { const h = BASE - cap - AZ, r = 28, z = AZ + h * Math.cos(d * rad) - r * Math.sin(d * rad); process.stdout.write(`bellows front, ${d} deg down: ${(z - RZ).toFixed(1)} mm high; `) }
console.log()

// Tilt torque: skul's 1.4 kg at (-10, 83), and our parts that tilt: 0.12 kg at 28 above the axis (yoke, bearing, screws, ball, wires; estimate)
// Duty: 38 deg down to 20 back at any lean up to LEAN without limit (a deep squat rests at 20, rose), and at 45 deg for 30 s. Spring = k * tilt + preload, best for LEAN.
const LEAN = 25, AIR = 60, g = 9.81e-3, M = [[1.4, -14, 83 - AZ], [.12, 0, 28]], q = f => M.reduce((s, [m, x, z]) => s + m * (x * Math.cos(f * rad) + z * Math.sin(f * rad)), 0) * g
const worst = (k, c, lean) => { let w = 0; for (let d = -20; d <= 38; d += 2) for (let l = -lean; l <= lean; l += 2.5) w = Math.max(w, Math.abs(q(d + l) - k * d * rad - c)); return w }
let best = [9]; for (let k = 0; k < 1.6; k += .02) for (let c = -.3; c <= .1; c += .02) { const w = worst(k, c, LEAN); if (w < best[0]) best = [w, k, c] }
const [, k, c] = best, row = (k, c) => [0, LEAN, 45].map(l => `${worst(k, c, l).toFixed(2)} at ${l} deg lean`).join(', ')
console.log(`N·m needed, with spring (${k.toFixed(2)} N·m/rad, preload ${c.toFixed(2)}): ${row(k, c)}\nN·m needed, spring broken: ${row(0, 0)}`)

// Heat, EL05 held still, AIR degC in the chest (nerv: use 60 until someone measures it). Manual 260713: 1.1 N·m is the stall rating, trip at 135 degC winding, 0.94 N·m/Arms. Its turning test used a
// 70 x 70 mm plate in 25 degC air; the stall table names no plate and the arm's notes use 150 x 150, so both are tried. 2.72 ohm line to line (arm/V10.9.md).
const P = t => 3 * (t / .94) ** 2 * 1.36, Rtot = 110 / (P(1.1) * (1 + .00393 * 110))
const heat = (t, Ri, o) => { const f = .00393 * P(t) * (Ri + o); if (f >= 1) return 'no limit'; const w = 25 + (AIR - 25 + P(t) * (Ri + o)) / (1 - f); return w > 300 ? 'over 300' : `${w.toFixed(0)}/${(w - P(t) * (1 + .00393 * (w - 25)) * Ri).toFixed(0)}` }
for (const [n, plate] of [['150 x 150', 2.2], ['70 x 70', 10]]) for (const o of [7, 15, 23]) console.log(`winding/case degC, ${n} plate, ${o} K/W to the outside: ` + [worst(k, c, LEAN), worst(0, 0, 0), worst(k, c, 45), 1.07].map(t => `${t.toFixed(2)} N·m ${heat(t, Rtot - plate, o)}`).join(', '))
// 45 deg lean for 30 s, straight after steady holding at LEAN; housing 120 J/K (guess), winding counted as following at once
for (const plate of [2.2, 10]) { const Ri = Rtot - plate, cs = Number(heat(worst(k, c, LEAN), Ri, 15).split('/')[1]), at = t => (cs + P(t) * Ri * (1 - .0983) + 30 * P(t) * 1.3 / 120) / (1 - .00393 * P(t) * Ri); const h = worst(k, c, 45); console.log(`30 s at ${h.toFixed(2)} N·m: winding ${at(h).toFixed(0)} degC at most`) }

// Motor cuts out: how the head falls from 12 deg to the 38 deg stop. Motor friction 0.13 N·m (from the no-load current), ring = extra friction on the bearing side
const I = 1.4 * (.0805 ** 2 + .014 ** 2 + .05 ** 2) + .12 * .028 ** 2, B = 3 * (.94 / 3) ** 2 / 1.36, arm = .040 // chin to rim, lever about the axis
const fall = (k, c, lean, b, fr) => { let th = 12, w = 0, t = 0; while (th < 38) { const m = q(th + lean) - k * th * rad - c; if (w === 0 && m <= fr) return 'stays up'; w += (m - fr - b * w) / I * 1e-4; if (w < 0) return 'stops'; th += w / rad * 1e-4; t += 1e-4 } const E = I * w * w / 2; return `${t.toFixed(1)} s, ${(w / rad).toFixed(0)} deg/s, ${Math.sqrt(2 * E * 39e3).toFixed(0)}-${Math.sqrt(2 * E * 150e3).toFixed(0)} N, then ${Math.max(0, (q(38 + lean) - k * 38 * rad - c - fr) / arm).toFixed(0)} N` }
for (const fr of [.13, 1.2]) for (const [n, b] of [['windings shorted', B], ['windings open', 0]]) for (const [s, kk, cc] of [['spring ok', k, c], ['spring broken', 0, 0]]) console.log(`friction ${fr}, ${n}, ${s}: ` + [0, LEAN, 45].map(l => `lean ${l}: ${fall(kk, cc, l, b, fr)}`).join(' | '))
// Finger in the closing gap: the motor may push NET N·m more than ring and load need. Steady, and peak when the head arrives at 20 or 30 deg/s
const peak = (net, w, s) => { const F = net / arm; return F + Math.sqrt(F * F + I * (w * rad) ** 2 * s) }, lost = k * 38 * rad + c
for (const [n, net] of [['0.4 allowed', .4], ['0.4 allowed, spring broken and not noticed yet', .4 + lost]]) console.log(`chin push, ${n}: steady ${(net / arm).toFixed(0)} N, ` + [20, 30].map(w => `at ${w} deg/s ${peak(net, w, 39e3).toFixed(0)}-${peak(net, w, 150e3).toFixed(0)}`).join(', '))
// Moving against the ring heats the motor: share of the time it may move for 100 degC winding, 9 and 15 K/W to the outside, small and large test plate
for (const r of [0, .6, .9, 1.4]) console.log(`ring ${r}: may move ` + [['upright', 0], ['25 deg lean', worst(k, c, 25)]].map(([n, t]) => n + ' ' + [9, 15].map(o => [2.2, 10].map(p => Math.min(100, 100 * (100 - AIR) / (Rtot - p + o) / (P(r + t) * 1.295)).toFixed(0)).join('-') + ` % (${o} K/W)`).join(', ')).join('; '))

// Rings compared, power off. TOTAL friction at the weak end: ring -15 %, plus 0.13 in the motor. Where the head stays, and the worst drop from any other tilt
const S = { 'spring ok': [k, c], 'spring broken': [0, 0] }, net = (d, l, [kk, cc]) => q(d + l) - kk * d * rad - cc
const drop = (d, l, sp, fr) => { let w = 0; while (d < 38) { const m = net(d, l, sp); if (!w && m <= fr) return 0; w += (m - fr) / I * 1e-4; if (w < 0) return 0; d += w / rad * 1e-4 } return w }
for (const r of [.6, .9, 1.4]) for (const [n, sp] of Object.entries(S)) { const fr = r * .85 + .13; console.log(`ring ${r} (${fr.toFixed(2)} in all), ${n}: ` + [0, 25, 30, 45].map(l => {
  const stay = [], v = []; for (let d = -20; d < 38; d++) { const w = drop(d, l, sp, fr); if (w) v.push(w); else stay.push(d) }
  const e = I * Math.max(0, ...v) ** 2 / 2; return `lean ${l}: ` + (v.length ? `stays from ${stay[0]} to ${stay.at(-1)}, else up to ${Math.sqrt(2 * e * 39e3).toFixed(0)}-${Math.sqrt(2 * e * 150e3).toFixed(0)} N, then ${Math.max(0, (net(38, l, sp) - fr) / arm).toFixed(0)}` : 'stays') }).join(' | ')) }
console.log('spring share by tilt: ' + [10, 15, 20, 25, 30, 38].map(d => `${d} deg ${(k * d * rad + c).toFixed(2)}`).join(', '))
