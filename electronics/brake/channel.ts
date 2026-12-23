// Small brake channel on nerv (CHANNEL.md): thresholds, highest voltage, start test, timer, waking up. By hand, nothing simulated with real parts, nothing measured. Run: node channel.ts
const f = (x: number, d = 2) => x.toFixed(d)
// ---- thresholds: divider RT over RB, RF from the output, reference 5 V. Worst corners.
const RT = 200e3, RB = +(process.argv[2] ?? 20700), RF = 10e6, RX = +(process.argv[3] ?? 14e3)
const G = (rb: number, rt = RT) => 1 / rt + 1 / rb + 1 / RF
// H = the comparator's own hysteresis, 14 mV typical, no limits in the sheet: 8 to 20 assumed
const on = (ref: number, rt: number, rb: number, H = .014) => (ref + H / 2) * G(rb, rt) * rt, off = (ref: number, rt: number, rb: number, vo: number, H = .014) => ((ref - H / 2) * G(rb, rt) - vo / RF) * rt
const REF = .001 + .002, R = .001 + .0004 // reference 0.1 % + 50 ppm x 40 K; resistors 0.1 % + 10 ppm x 40 K
const OS = .0065 // comparator offset, V, -40 to 125 C (TI, limit)
const lo = [5 * (1 - REF) - OS, RT * (1 - R), RB * (1 + R)] as const, hi = [5 * (1 + REF) + OS, RT * (1 + R), RB * (1 - R)] as const
console.log(`on ${f(on(...lo, .008))} / ${f(on(5, RT, RB))} / ${f(on(...hi, .02))} V, off ${f(off(...lo, 14.8, .02))} / ${f(off(5, RT, RB, 12.3))} / ${f(off(...hi, 11, .008))} V`)
// ---- start test: Q_B2 opens, RX and CX then lower the threshold slowly from 53.3 V down. The moment the switch comes on shows where the real threshold is.
const tRamp = (bus: number, ref = 5, rb = RB, rx = RX, cx = 4.7e-9, rt = RT) => { let u = 0; for (let t = 0; t < 6e-4; t += 1e-7) { const n = (bus / rt + u / rb) / (1 / rt + 1 / RF + 1 / rb); if (n > ref + .007) return t * 1e6; u += ((n - u) / rb - u / rx) / cx * 1e-7 } return NaN }
console.log(`start test: threshold ends at ${f(on(5, RT, RB + RX), 1)} V. Comes on after (us), for a healthy channel at its corners, and with the reference 5 % too high:`)
for (const bus of [36, 40, 44, 47.5, 50, 51]) { const xs = [-1, 1].flatMap(a => [-1, 1].flatMap(b => [-1, 1].map(d => tRamp(bus, a > 0 ? hi[0] : lo[0], RB * (1 - a * R), RX * (1 + b * .015), 4.7e-9 * (1 + d * .055), RT * (1 + a * R))))); console.log(`  bus ${bus} V: ${f(Math.min(...xs), 0)} to ${f(Math.max(...xs), 0)}, bad one from ${f(Math.min(...[-1, 1].flatMap(b => [-1, 1].map(d => { const x = tRamp(bus, 5 * 1.05, RB, RX * (1 + b * .015), 4.7e-9 * (1 + d * .055)); return isNaN(x) ? 9999 : x }))), 0)}`) }
console.log("room below the lowest switch-off with a pack: " + [["charged full", 50.4], ["hart's first cut-off, 4.25 V a cell", 51], ["hart's second, 4.30 V", 51.6], ["nerv's arming limit", 52.4]].map(([n, v]) => `${n} ${v} V: ${f(off(...lo, 14.8, .02) - +v)} V`).join(", ") + ", port diode not counted")
// ---- switching: bus = cans (Ce, Rc) beside ceramics Cc; filter tau on the divider; comparator + gate = dly; resistor with inductance L, freewheel 2 x 0.9 V
type P = { P: number, Cc: number, Rc: number, L: number, dly: number, tau: number, V0?: number, R?: number }
const run = ({ P, Cc, Rc, L, dly, tau, V0 = 48, R = 6.8 * 1.05 }: P) => { const h = 1e-8, ON = on(...hi, .02), OF = off(...hi, 11, .008); let a = V0, v = V0, s = V0, i = 0, sw = 0, w = 0, at = 0, top = 0, n = 0, late = 0, first = 0
  for (let t = 0; t < 2.5e-3; t += h) { s += (v - s) / tau * h; const q = s > ON ? 1 : s < OF ? 0 : w; if (q !== w) { w = q; at = t + dly } if (t >= at && sw !== w) { sw = w; n++ }
    if (!first && v > ON) first = t; if (first && !late && i > .9 * v / R) late = t - first
    i = Math.max(0, i + ((sw ? v : -1.8) - R * i) / L * h); const m = P / Math.max(v, 30), c = (v - a) / Rc
    v += (m - c - (sw ? i : 0)) / Cc * h; a += c / 53e-6 * h; top = Math.max(top, v) }
  return { mot: top + .75 + P / 53 * .05, top, kHz: n / 2 / 2.5e-3 / 1e3, late } }
const base = { P: 336, Cc: 9e-6, Rc: 1.4, L: 1e-6, dly: .8e-6, tau: 18.8e3 * 1.02 * 27e-12 }
console.log("highest voltage at a motor's connector (limit 57.0), 336 W, cans 1.4 ohm together; filter 0.5 us, comparator and gate 0.8 us")
for (const L of [.3e-6, 1e-6, 2e-6, 4e-6, 10e-6, 20e-6]) console.log(`  resistor and wires ${L * 1e6} uH: ten ceramics ${f(run({ ...base, L }).mot)}, one open ${f(run({ ...base, L, Cc: 8.1e-6 }).mot)}, ${f(run({ ...base, L }).kHz, 0)} kHz, 90 % of the current after ${f(run({ ...base, L }).late * 1e6)} us`)
for (const d of [.5e-6, .8e-6, 1.1e-6, 1.5e-6]) console.log(`  comparator and gate ${f(d * 1e6, 1)} us, 2 uH, one open: ${f(run({ ...base, L: 2e-6, dly: d, Cc: 8.1e-6 }).mot)}`)
console.log(`  no cans at all, 9 uF: ${f(run({ ...base, L: 2e-6, Rc: 1e6 }).mot)}`)
for (const p of [26, 141, 336, 400]) console.log(`  ${p} W, 2 uH: ${f(run({ ...base, P: p, L: 2e-6 }).mot)} V, ${f(run({ ...base, P: p, L: 2e-6 }).kHz, 0)} kHz`)
// ---- timer: divider 998k over 68.1k, then 820k and 1 uF, trips when it falls below 1.2 V
for (const V of [36, 42, 50.4, 54, 58.1]) { const t = (c: number, r: number, th: number) => c * r * Math.log(V * 68.1 / (998 + 68.1) / th); console.log(`timer with the bus at ${V} V before: ${f(t(.8e-6, 812e3, 1.236))} to ${f(t(1.1e-6, 900e3, 1.164))} s, at ${f(V * V / 6.8 / .95, 0)} W at most ${f(t(1.1e-6, 900e3, 1.164) * V * V / 6.8 / .95, 0)} J if the bus holds`) }
// ---- own supply: 4.8k, follower, 220 nF. How long until 10 V, with the bus rising from 0 at constant power into 30 to 60 uF?
for (const [P, C] of [[336, 30e-6], [336, 62e-6], [60, 62e-6]]) for (const Cs of [.22e-6, 1e-6]) { let e = 0, u = 0, t = 0, r = 0; for (; e < 57 * 57 * C / 2; t += 1e-7) { e += P * 1e-7; const b = Math.sqrt(2 * e / C); if (b > u) u += Math.min((b - u) / 4.8e3, .1) / Cs * 1e-7; u = Math.min(u, 12.3); if (!r && u > 10) r = b }
  console.log(`waking from 0 V, ${P} W, ${C * 1e6} uF, supply cap ${Cs * 1e6} uF: own supply at 10 V when the bus is at ${r ? f(r, 0) : "over 57"} V; bus reaches 57 V after ${f(t * 1e3)} ms`) }
// ---- worst power from 20 to 400 W, cans from good to missing
const worst = (q: Partial<P>) => { let m = 0, at = 0; for (let p = 20; p <= 400; p += 20) { const x = run({ ...base, L: 2e-6, ...q, P: p }).mot; if (x > m) { m = x; at = p } } return `${f(m)} (${at} W)` }
for (const Rc of [.35, 1.4, 3, 6, 1e6]) console.log(`cans ${Rc > 1e5 ? "missing" : Rc + " ohm"}: ` + [9, 8.1, 6, 4].map(c => `${c} uF ${worst({ Rc, Cc: c * 1e-6 })}`).join(", ") + `; slow comparator and gate 1.1 us, 8.1 uF ${worst({ Rc, Cc: 8.1e-6, dly: 1.1e-6 })}; 1.5 us ${worst({ Rc, Cc: 8.1e-6, dly: 1.5e-6 })}`)
for (const [V0, u0] of [[0, 0], [15, 12]]) for (const Rs of [1e3, 4.8e3]) for (const [Pw, C] of [[336, 10e-6], [336, 60e-6], [60, 60e-6]]) { let e = V0 * V0 * C / 2, u = u0, r = 0, t = 0; for (; e < 57 * 57 * C / 2; t += 2e-8) { e += Pw * 2e-8; const b = Math.sqrt(2 * e / C); if (b > u) u += (b - u) / Rs / .22e-6 * 2e-8; u = Math.min(u, 12.3); if (!r && u > 9) r = b }
  console.log(`waking from ${V0} V, ${Rs} ohm, ${Pw} W, ${C * 1e6} uF: own supply over 9 V with the bus at ${r ? f(r, 0) + " V" : "over 57 V: TOO LATE"}`) }
console.log(`the poorest set allowed: 6 uF real with one open, cans 6 ohm together, comparator and gate 1.1 us: ${worst({ Rc: 6, Cc: 6e-6, dly: 1.1e-6 })}; with 10 uH ${worst({ Rc: 6, Cc: 6e-6, dly: 1.1e-6, L: 10e-6 })}; with 20 uH ${worst({ Rc: 6, Cc: 6e-6, dly: 1.1e-6, L: 20e-6 })}; with 0.5 uH ${worst({ Rc: 6, Cc: 6e-6, dly: 1.1e-6, L: .5e-6 })}`)
console.log(`current in the resistor (90 %) then after ${f(run({ ...base, L: 2e-6, dly: 1.1e-6, Rc: 6, Cc: 6e-6 }).late * 1e6)} us at 2 uH, ${f(run({ ...base, L: 10e-6, dly: 1.1e-6, Rc: 6, Cc: 6e-6 }).late * 1e6)} at 10 uH`)
console.log(`rest current: ${f(.15 + .15 + .35 + 48 / 221 + 2 * 48 / 1066 + 48 / 99.8, 1)} mA`)
for (const L of [2e-6, 5e-6, 10e-6, 20e-6]) console.log(`resistor and wires ${L * 1e6} uH, cans 6 ohm, 1.1 us, with one ceramic open: ` + [6, 7, 8].map(c => `${c} uF ${worst({ Rc: 6, Cc: c * 1e-6, dly: 1.1e-6, L })}`).join(", "))
// ---- fuse Bel 0680L (2410, 125 V DC, Rev. Nov 2019): 200 % at most 120 s, 300 % at most 3 s. In between a straight line on log paper (assumed). Resistor TT WH: its overload graph
const tf = (x: number) => x >= 3 ? 3 : x > 2 ? 120 * (3 / 120) ** (Math.log(x / 2) / Math.log(1.5)) : NaN
const wh100 = (x: number) => x <= 1 ? Infinity : (10 / x) ** Math.log10(250), wh50 = (x: number) => x <= 1 ? Infinity : x > 5 ? 5 * (5 / x) ** (Math.log(5) / Math.log(2)) : 25 / x
console.log("switch stuck on, no timer. Battery -> amps, watts, fuse opens after at most, resistor may take that power for (by its graph), heat, warmer: resistor and rail together (185 J/K) / rail alone (84)")
for (const A of [2, 2.5]) for (const V of [36, 40, 44, 50.4, 57, 58.1]) { const R = 6.8 * 1.05 + .15, I = (V - .75) / R, W = I * I * 6.8 * 1.05, t = tf(I / A); console.log(`  ${A} A fuse, ${V} V: ${f(I, 1)} A (${f(I / A * 100, 0)} %), ${f(W, 0)} W, fuse ${f(t, 1)} s, one WH100 ${f(wh100(W / 100), 0)} s, two WH50 ${f(wh50(W / 2 / 50), 0)} s, ${f(W * t / 1e3, 1)} kJ, +${f(W * t / 185, 0)} / ${f(W * t / 84, 0)} K`) }
