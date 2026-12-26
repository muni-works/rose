// The sums behind SIZE.md. Nothing here is measured. Run: node --experimental-strip-types size.ts
// mm, kg, N.m, rad/s. "sim" = the mini's walking simulation (../mini/walk), scaled by weight, height and gravity.
const g = 9.81, D = Math.PI / 180
export const H = 1820, KG = 70, SIDE = { A: 130, B: 95 } // hip-roll axis from the middle, wide and narrow
const MINI = { h: 1094, kg: 27.15, floor: -570 }, S = H / MINI.h, up = (z: number) => (z - MINI.floor) * S // the mini's heights count from its waist
const f0 = (x: number) => x.toFixed(0), f1 = (x: number) => x.toFixed(1), row = (...a: (string | number)[]) => console.log('| ' + a.join(' | ') + ' |')

console.log(`scale ${S.toFixed(3)}`)
const Z = { top: 524, neck: 347, shoulder: 258.6, waist: 46, hipPitch: -41, hipRoll: -130, knee: -316, ankle: -534 }
for (const [n, z] of Object.entries(Z)) row(n, f0(up(z)))
const thigh = up(Z.hipPitch) - up(Z.knee), shin = up(Z.knee) - up(Z.ankle), upper = 175 * S, fore = 143.8 * S
row('thigh', f0(thigh)); row('shin', f0(shin)); row('upper arm', f0(upper)); row('forearm to the lock', f0(fore))

// ---- motors, maker's sheets. TN: torque it still gives at a speed (rpm), read off the curve
type Mot = { pk: number, rated: number, hold: number, kg: number, k: number, free: number }
const k = (ohm: number, kt: number) => 1.5 * ohm / kt ** 2 * 1.3 // W of heat per N.m2, hot winding
export const M: Record<string, Mot> = {
  RS04: { pk: 120, rated: 40, hold: 28.5, kg: 1.42, k: k(.16, 2.1), free: 200 }, RS03: { pk: 60, rated: 20, hold: 13, kg: .88, k: k(.39, 2.36), free: 200 },
  RS06: { pk: 36, rated: 11, hold: 8, kg: .621, k: k(.23, 1.09), free: 480 }, RS00: { pk: 14, rated: 5, hold: 3.6, kg: .31, k: k(1.5, 1.48), free: 315 } }
const TN = [[0, 120], [95, 120], [110, 110], [130, 95], [150, 78], [160, 60], [170, 52], [185, 38], [190, 10], [200, 0]]
const at = (rpm: number) => { for (let i = 1; i < TN.length; i++) if (rpm <= TN[i][0]) return TN[i - 1][1] + (TN[i][1] - TN[i - 1][1]) * (rpm - TN[i - 1][0]) / (TN[i][0] - TN[i - 1][0]); return 0 }
const speed = (T: number) => { for (let r = 200; r >= 0; r--) if (at(r) >= T) return r * Math.PI / 30; return 0 } // fastest at this torque, RS04

// ---- one-leg squat: hip straight over the ankle, everything above the knee carried by it
const lever = (a: number) => thigh * shin * Math.sin(a) / Math.hypot(thigh + shin * Math.cos(a), shin * Math.sin(a)) / 1000, above = KG - 4.6
const squat = (deg: number) => above * g * lever(deg * D)
console.log('\nknee in a one-leg squat'); for (const a of [30, 45, 60, 75, 90, 108]) row(a, f0(squat(a)))
let lim = 0; while (squat(lim) < 120) lim++; console.log(`one RS04 direct: down to ${lim - 1} deg at its peak; old rule (322 mm links at 1.70 m, whole weight): ${f0(KG * g * .322 * H / 1700 * Math.SQRT1_2)}`)

// ---- rod linkage: motor in the thigh, crank a on it, lever b on the shin, rod c, axes d apart. Best torque over the squat, knee 0 to 108
const link = (a: number, b: number, c: number, d: number, p0: number, sg: number, elbow: number) => { const R: number[] = []; let prev = NaN
  for (let q = 0; q <= 108; q += 4) { const p = (p0 + sg * q) * D, x = d + b * Math.cos(p), y = b * Math.sin(p), r = Math.hypot(x, y), u = (r * r + a * a - c * c) / (2 * a * r); if (Math.abs(u) > .985) return null
    const th = Math.atan2(y, x) + elbow * Math.acos(u), ax = a * Math.cos(th), ay = a * Math.sin(th), rx = (x - ax) / c, ry = (y - ay) / c
    const la = Math.abs(ax * ry - ay * rx), lb = Math.abs((x - d) * ry - y * rx); if (la < 6 || lb < 12) return null
    if (!isNaN(prev) && Math.abs(Math.atan2(Math.sin(th - prev), Math.cos(th - prev))) > .6) return null; prev = th; R.push(lb / la) }
  return R }
let seed = 7; const rnd = (a: number, b: number) => { seed = (seed * 16807) % 2147483647; return a + (b - a) * seed / 2147483647 }
let best: any = null, flat = 0; for (let i = 0; i < 1.5e6; i++) { const v = [rnd(25, 48), rnd(30, 66), rnd(60, 190), rnd(105, 135), rnd(0, 360), 1, rnd(0, 1) < .5 ? -1 : 1] as const, R = link(...v); if (!R) continue; flat = Math.max(flat, Math.min(...R.slice(1)))
  const s = Math.min(...R.map((r, j) => r * .95 * 120 / Math.max(squat(j * 4), 60))); if (!best || s > best.s) best = { s, v, R } }
const ratio = (q: number) => best.R[Math.round(q / 4)]
console.log(`\nbest rods found: crank ${f0(best.v[0])}, lever ${f0(best.v[1])}, rod ${f0(best.v[2])}, axes ${f0(best.v[3])} apart; ratio at 0/20/40/60/80/90/108 deg: ${[0, 20, 40, 60, 80, 90, 108].map(q => ratio(q).toFixed(2)).join(' ')}; worst torque share of the squat ${best.s.toFixed(2)}`)
console.log(`highest ratio any rods found keep everywhere from 4 to 108 deg: ${flat.toFixed(2)}`)
const rodF = Math.max(...[60, 90, 108].map(q => squat(q) / (best.v[1] / 1000)))
console.log(`rod force in the squat, at least ${f1(rodF / 1000)} kN`)

// ---- knee and hip-pitch options. extra: metal beyond one motor on the joint, guess
const T90 = squat(90), OPT = [
  ['one RS04', 1, () => 1, 0, 1], ['a: RS04, 2:1 rods as asked', 1, () => 2, .8, .95], ['a: RS04, best rods found', 1, ratio, .8, .95], ['b: two RS04', 2, () => 1, .15, 1], ['c: RS04, 2:1 belt', 1, () => 2, 1.3, .95]] as [string, number, (q: number) => number, number, number][]
console.log(`\noption, peak at 90 deg, all the time, share of ${f0(T90)}, fastest unloaded / at 60 N.m on the joint near 40 deg, kg, heat at 38 N.m W`)
for (const [n, m, r, x, e] of OPT) row(n, f0(m * 120 * r(90) * e), f0(m * 28.5 * r(40) * e) + '-' + f0(m * 40 * r(40) * e), f0(100 * m * 120 * r(90) * e / T90) + ' %', f1(200 * Math.PI / 30 / r(40)) + ' / ' + f1(speed(60 / m / r(40) / e) / r(40)), f1(m * 1.42 + x), f0(m * M.RS04.k * (38 / m / r(40) / e) ** 2))

// ---- needed torque: sim figures, N.m on the mini, [slow walk rms, quicker walk rms, quicker walk 99 %, with shoves 99 %]
const t = KG * H / (MINI.kg * MINI.h), w = Math.sqrt(MINI.h / H)
const SIM: Record<string, number[]> = { 'hip pitch': [5.9, 10.8, 22.5, 28], 'hip roll': [7.2, 8.6, 18.4, 24.4], 'hip turn': [3.7, 5.8, 14.2, 17], knee: [8.8, 12.4, 28, 28], 'ankle pitch': [NaN, 3.6, 12.3, 20.2], 'ankle roll': [NaN, 3.1, 8.3, 10.4] }
const WMAX: Record<string, number> = { 'hip pitch': 6.4, 'hip roll': 4.9, 'hip turn': 2.9, knee: 10.1, 'ankle pitch': 10.4, 'ankle roll': 5.5 }
console.log(`\ntorque x ${t.toFixed(2)}, speed x ${w.toFixed(3)}: slow rms, quicker rms, 99 %, 99 % with shoves, fastest rad/s`); for (const [n, v] of Object.entries(SIM)) row(n, ...v.map(x => f0(x * t)), f1(WMAX[n] * w))
for (const [n, y] of Object.entries(SIDE)) console.log(`hip roll standing on one leg, ${n}: ${f0((KG - 10) * g * y / 1000)}`)
console.log(`ankle, whole weight on the foot's front edge: ${f0(KG * g * .112 * S)}`)
const UP = 38, hc = .30; for (const a of [20, 30, 45]) console.log(`waist, ${UP} kg leaning ${a} deg: ${f0(UP * g * hc * Math.sin(a * D))}`)
// arm straight out: [kg, m from the shoulder]; load in the hand at the lock + 90 mm
const ARM: [number, number][] = [[1.6, .10], [1.5, .27], [1.0, .40], [.9, .50], [.7, .62]], L = 3, hand = (upper + fore) / 1000 + .09
const sh = ARM.reduce((s, [m, x]) => s + m * g * x, 0), el = ARM.filter(([, x]) => x * 1000 > upper).reduce((s, [m, x]) => s + m * g * (x - upper / 1000), 0)
console.log(`arm level: shoulder ${f0(sh)}, with ${L} kg ${f0(sh + L * g * hand)}; elbow ${f1(el)}, with ${L} kg ${f0(el + L * g * (hand - upper / 1000))}; wrist with ${L} kg ${f1((L * .09 + .7 * .09) * g + .3)}`)

// ---- battery
const heat = (T: number, m = 'RS04', n = 1) => n * M[m].k * (T / n) ** 2
const legs = 2 * (heat(38, 'RS04', 2) + heat(31) + heat(26) + heat(16)) + 40, motion = 22 * KG / 24.5 / w, P = legs + motion + 100 + 100, WH = 96 * 18
console.log(`\nslow walking: leg heat ${f0(legs)}, motion ${f0(motion)}, computer and idle motors 100, arms and waist 100: ${f0(P)} W. Pack ${WH} Wh, 85 % usable: ${(WH * .85 / P).toFixed(1)} h; 30 % more power ${(WH * .85 / P / 1.3).toFixed(1)} h; at the torques of the recordings (1,200 W at 60 kg): ${(WH * .85 / (1200 * 70 / 60 * 1.07)).toFixed(1)} h`)

// ---- weight: name, number, kg, low, high, where from
const W: [string, number, number, number, number, string][] = [
  ['RS04: hips 6, knees 4, waist lean 2', 12, 1.42, 1.4, 1.44, 'maker'], ['RS03: waist turn, shoulders 4', 5, .88, .86, .9, 'maker'], ['RS06: ankles 4, upper arm turn 2, elbows 2', 8, .621, .609, .633, 'maker'], ['RS00: forearm turn and wrists', 6, .31, .304, .316, 'maker'],
  ['Frame: legs, pelvis, chest, waist joint', 1, 12, 7.5, 17, 'estimate'], ['Frame: both arms', 1, 3.6, 2, 5.5, 'estimate'], ['Screws, rod ends, bearings', 1, 1.5, 1, 2.2, 'guess'],
  ['Battery, 96 cells with case', 1, 7.8, 7.3, 8.6, 'estimate'], ['Head with neck motors', 1, 2.15, 1.7, 2.6, 'estimate'], ['Neck lock and bracket', 1, .4, .2, .8, 'guess'],
  ['Hands', 2, .7, .5, 1, 'given'], ['Locks at the wrists', 2, .15, .1, .25, 'guess'], ['Covers, 2.5 mm: body and legs', 1, 4.8, 3.8, 5.8, 'scaled'], ['Covers: arms', 1, 1.6, 1.1, 2.2, 'guess'], ['Cover screws and inserts', 1, .6, .3, .9, 'guess'],
  ['Soles', 2, .3, .2, .4, 'scaled'], ['Power board, converters, brake resistors, sensors', 1, 1.45, .9, 2.2, 'guess'], ['Wiring', 1, 1.6, 1, 2.5, 'guess']]
console.log(''); let s = 0, lo = 0, hi = 0, v = 0; for (const [n, q, m, a, b, src] of W) { s += q * m; lo += q * a; hi += q * b; v += (q * (b - a) / 2) ** 2; row(q > 1 ? `${n} (${q})` : n, (q * m).toFixed(1), `${(q * a).toFixed(1)} to ${(q * b).toFixed(1)}`, src) }
console.log(`total ${f1(s)}, every line low/high ${f1(lo)} / ${f1(hi)}, likely +-${f1(Math.sqrt(v))}; frame may weigh ${f1(KG - s + 15.6)} for ${KG}`)
