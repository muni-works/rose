// Brake board, all numbers of BRAKE.md. Calculated, nothing measured. Run: node calc.ts  (Node 22.18 or later, no dependencies)
import { run, TAU, KICK, TX } from "./chatter.ts"
const f = (x: number, n = 2) => x.toFixed(n)

// ---- 1. thresholds of one decider ----
const Rt = 400e3, Rb = 41200 + 475, Rf = 9.1e6, R12 = 12.09
const thr = (rt: number, rb: number, rf: number, v: number, out: number) => v * (1 + rt / rb + rt / rf) - out * rt / rf
const on = [1e9, 0], off = [1e9, 0]
for (let m = 0; m < 128; m++) { const s = (i: number) => (m >> i & 1) ? 1 : -1
  const tr = .001 + 10e-6 * 40                                     // 0.1 %, 10 ppm/K over 40 K
  const rt = Rt * (1 + s(0) * tr), rb = Rb * (1 + s(1) * tr), rf = Rf * (1 + s(2) * .012)
  const ref = 5 * (1 + s(3) * (.0044 + .00012)), ofs = s(4) * .0065  // LM4050A: 22 mV over temperature + ageing. TLV1805: 6.5 mV
  const h = s(5) > 0 ? .014 : 0                                    // TLV1805's own hysteresis: 14 mV typical, NO limits in the sheet. Assumed 0 to 28 mV
  const a = thr(rt, rb, rf, ref + ofs + h, 0), b = thr(rt, rb, rf, ref + ofs - h, R12 * (1 + s(6) * .025))
  on[0] = Math.min(on[0], a); on[1] = Math.max(on[1], a); off[0] = Math.min(off[0], b); off[1] = Math.max(off[1], b) }
const onN = thr(Rt, Rb, Rf, 5.007, 0), offN = thr(Rt, Rb, Rf, 4.993, R12)
console.log(`1. thresholds on BRK_BUS: on ${f(onN)} (${f(on[0])} to ${f(on[1])}) V, off ${f(offN)} (${f(off[0])} to ${f(off[1])}) V`)

// ---- 2. a fall, in time, with the model of chatter.ts: motors return a fixed power ----
const FET = 4.9e-3 * 1.7 + .060 * 1.6, SH = 2e-3, DIODE = .75                // Y hot, X (IRF5210S, 60 mR at most) hot; nerv's diode between port and brake bus
const R = 2.35, lo = R * .9, hot = R * 1.1 * 1.11                   // +-10 %; +600 ppm/K over about 180 K
const C = 4 * 470e-6, ESR = .033 / 4, none = 1e9
const four = (x: number) => [x, x + .05, x + .1, x + .15]
const fall = (P: number, c: number, esr: number, r: number[], on4 = four(onN), off4 = four(offN)) => {
  const T = 170 / P, x = run({ P, C: c, esr, L: 80e-9, Cb: 7e-6, rb: .057, tau: TAU, del: 1.2e-6, K: KICK, tx: TX, Lc: 1e-6, R: r.map(q => q + FET + SH), on: on4, off: off4 }, T, .5e-3, 20e-9)
  return `bus at most ${f(x.hi, 1)} V, ports ${f(x.hi + DIODE, 1)} V | resistors ${x.J.map(q => f(q, 0)).join(" and ")} J in ${f(T * 1e3, 0)} ms | ${f(x.kHz, 1)} kHz | capacitors ${f(x.rms, 1)} A rms` }
const I0q = 2.7 // mA, from part 5
console.log('2. falls')
console.log('   750 W, both channels, typical:          ', fall(750, C, ESR, [R, R]))
console.log('   1,000 W, one channel dead, worst case:  ', fall(1000, C * .8, ESR * 1.5, [hot, none], Array(4).fill(on[1]), Array(4).fill(off[1])))
console.log('   1,000 W, one dead, one capacitor open:  ', fall(1000, C * .8 * .75, ESR * 1.5 * 1.33, [hot, none], Array(4).fill(on[1]), Array(4).fill(off[1])))
console.log('   1,000 W, one dead, resistor at -10 %:   ', fall(1000, C, ESR, [lo, none]))
const Vh = Math.sqrt(1000 * (hot + FET + SH))
console.log(`   one hot channel fully on holds 1,000 W at ${f(Vh)} V and takes ${f(on[1] ** 2 / (hot + FET + SH), 0)} W at ${f(on[1])} V`)
console.log(`   highest channel current: ${f(on[1] / (lo + 4e-3 + .04 + SH), 1)} A; per resistor ${f(on[1] / (2 * lo), 1)} A of 15.2 A allowed (TT)`)

console.log(`   threshold to full current: about ${f((3 * TAU * 1.12 + .5e-6 + 48e-9 / .1 + 1e-6) * 1e6, 1)} us from rest (filter 3 time constants +12 %, comparator, 48 nC at 100 mA, 1 us spare)`)
console.log(`   one of two parallel resistors open: 4.7 ohm +-10 % holds ${f(55 ** 2 / 5.17, 0)} to ${f(55 ** 2 / 4.23, 0)} W at 55 V, ${f(60 ** 2 / 5.17, 0)} to ${f(60 ** 2 / 4.23, 0)} W at 60 V. Test current at 50 V: ${f(50 / 4.7, 0)} A instead of ${f(50 / 2.35, 0)} A`)
console.log(`   ground open on J1: ${f(I0q * 100 / 1e3)} V across R16`)

// ---- 3. resistors ----
const m = 6.5e-3, cp = 500                                         // WDBR1/2: 6.5 g of steel (TT); heat capacity of steel, textbook
console.log(`3. one fall: ${170 / 2} J and ${1000 / 2} W for 170 ms in each of two resistors. TT's curve, read off the graph: about 1.1 kW and 180 J at 0.16 s`)
console.log(`   plate alone, no heat to the metal below: +${f(85 / (m * cp), 0)} K`)
const rail = 100 // J/K, rose: BRAKE-ROOM.md. Limit 60 C, starts at 50 C
console.log(`   5 falls of 170 J into rose's rail, no cooling: +${f(850 / rail, 1)} K; 10 falls: +${f(1700 / rail, 0)} K; allowed +10 K`)
console.log(`   sitting down: 0.4 J each (rose, after the motors' losses): rail +${f(100 * .4 / rail, 1)} K after 100 sits without cooling`)
console.log(`   average at one fall every 10 s: ${170 / 10} W, every 30 s: ${f(170 / 30, 1)} W`)

// ---- 3b. a plate without contact to the rail, and a resistor that never switches off ----
{ const heat = m * cp, dT = 5 * 85 / heat, hot = 50 + dT, T = (x: number) => (x + 273) ** 4
  const rad = .9 * 5.67e-8 * 32e-3 * 28e-3 * (T(hot) - T(50))
  console.log(`   loose plate after 5 falls in a row, all heat kept: ${f(hot, 0)} C, ${f(5 * 85, 0)} J stored. It radiates at most ${f(rad, 1)} W per side. All of it into the rail: +${f(425 / rail, 1)} K`)
  for (const [n, g] of [["pressed on with grease, 0.5 K/W (assumed)", 2], ["0.3 mm of air", .026 * 32e-3 * 28e-3 / .3e-3 + .012], ["hanging free in still air, 10 W/m2K on both sides", 10 * 2 * 32e-3 * 28e-3]] as [string, number][])
    console.log(`   30 s after a fall, plate ${n}: +${f(85 / heat * Math.exp(-30 * g / heat), 1)} K left of +26`)
  const P = 50.4 ** 2 / 2.35; console.log(`   A_D touching ground: ${f(P, 0)} W without end. Rail +${f(P / rail, 0)} K per second, from 50 to 60 C in ${f(10 * rail / P, 1)} s, +100 K in ${f(100 * rail / P, 0)} s, no cooling counted`) }

// ---- 4. switches ----
const I = 25.4, tsw = 8.7e-9 / .1, fs = 30e3, Rds = 4.9e-3 * 1.75
const cond = I * I * Rds, sw = .5 * 54 * I * tsw * 2 * fs
console.log(`4. each FET while braking: conduction ${f(cond, 1)} W, switching ${f(sw, 1)} W (only one of the two switches first), ${f((cond + sw) * .17, 2)} J in 170 ms`)
console.log(`   shunt ${f(I * I * SH, 1)} W, short-circuit trip ${f(12.09 * 7.15 / 1007.15 / SH, 0)} A`)

{ const I = 25.4, r = .060 * 1.6, w = I * I * r; console.log(`   X (plus side): ${f(w, 0)} W while braking, ${f(w * .23, 1)} J in the longest fall, chip at most +${f(w * .75, 0)} K above its tab (0.75 K/W, IR data sheet)`)
  for (const kHz of [30, 61]) console.log(`   Y at ${kHz} kHz: ${f(I * I * Rds + 54 * I * tsw * kHz * 1e3, 1)} W; its 12 V supply then needs a bus of ${f(13.1 + (.43 + 48e-9 * kHz * 1e6) * 4.8, 0)} V`)
  const E = .5 * 1.2e-6 * I * I; console.log(`   one freewheel diode open: ${f(E * 1e3, 2)} mJ per switching into Y (274 mJ allowed once, TI), at 15 kHz ${f(E * 15e3, 0)} W and ${f(E * 15e3 * .23, 1)} J in a fall, at 30 kHz ${f(E * 30e3, 0)} W and ${f(E * 30e3 * .23, 1)} J`)
  // X alone (IR PD-97049B): heat from fig. 11's network, plateau 6.3 V and 81 nC (120 at most) from fig. 6 and the table
  const Z = (t: number) => .128309 * (1 - Math.exp(-t / 69e-6)) + .377663 * (1 - Math.exp(-t / 1.772e-3)) + .244513 * (1 - Math.exp(-t / 10.024e-3))
  for (const Q of [81e-9, 120e-9]) { const t = Q * 2.2e3 / 6.3, P = 54 * 54 / 2.12; console.log(`   X opens into a touch to ground, ${f(Q * 1e9, 0)} nC: ${f(t * 1e6, 0)} us, at most ${f(P / 4, 0)} W, ${f(P / 6 * t * 1e3, 1)} mJ, chip +${f(P / 6 * 1.3 * Z(t), 0)} K`) }
  for (const [n, J, dT] of [['one channel dead', 14.2, 46], ['both channels', 7.1, 23]] as [string, number, number][]) for (const s of [10, 30]) console.log(`   chip of X, ${n}, a longest fall every ${s} s: ${[25, 40].map(r => f(50 + J / s * r + J * 1.83 + dT, 0)).join(' to ')} C with 25 to 40 K/W from tab to air (assumed), 150 allowed`)
  // cut-off: R22 820k, C18 1u (0.75 to 1.12 of that, assumed), LIVE 0.93 to 1 of the supply, threshold 1.3/2.3 of it. LIVE counted as high all through a fall, which a fast sensor does better
  const thr = 1.3 / 2.3, tau = (k: number) => .82 * k, T = (k: number, x: number) => -tau(k) * Math.log(1 - x)
  const lo2 = T(.75, thr * .98), hi2 = T(1.12, thr * 1.02 / .93)
  console.log(`   cut-off without a program: after ${f(T(1, thr), 2)} s live (${f(lo2, 2)} to ${f(hi2, 2)}), longest fall 0.23 s. Until nerv is off (+20 ms): rail +${f((hi2 + .02) * 1081 / 100, 0)} K`)
  for (const k of [1, .75]) { let v = 0; const p: number[] = []; for (let n = 0; n < 20; n++) { v = 1 - (1 - v) * Math.exp(-.23 / tau(k)); p.push(v); v *= Math.exp(-.57 / (.83 * k)) }
    console.log(`   falls of 0.23 s, one every 0.8 s, C18 at ${k}: after 1, 2, 3, 20 falls ${[0, 1, 2, 19].map(i => f(p[i], 2)).join(", ")} of the supply, trips at ${f(thr * .98, 2)} at the lowest`) } }

// ---- 5. own consumption ----
const V = 50, blk = { regulator: 25, comparator: 135, reference: (12.09 - 5) / 49.9e3 * 1e6, divider: V / (Rt + Rb) * 1e6, feedback: 12 }
const one = Object.values(blk).reduce((a, b) => a + b, 0), rest = 2 * (135 + 12) + 2 * (V / .415) + V / 1.034 + 25 + 12 + 30 /* test amplifiers are off except during a test */, mcu = 500
const I0 = (4 * one + rest + mcu) / 1e3
console.log(`5. own consumption at ${V} V: ${f(I0)} mA typical (block ${f(one, 0)} uA, monitor chip assumed ${mcu} uA), ${f(I0 * V, 0)} mW`)
for (const p of [50.4, 36, 30]) console.log(`   pack ${p} V, ports off: bus about ${f(p - .4 - I0 * 2.35, 1)} V`)
const Rbl = 1 / (4 / (Rt + Rb) + 1 / 1.034e6 + 2 / .415e6)
console.log(`   discharge 50 to 10 V by the dividers alone (${f(Rbl / 1e3, 0)} kohm): ${f(Rbl * C * Math.log(5), 0)} s; to 5 V ${f(Rbl * C * Math.log(10), 0)} s`)

// ---- 6. test pulse ----
for (const v of [50, 36, 24]) { const s = v / (1 + Rt / Rb), t = -49.9e3 * 3.3e-9 * Math.log(1 - s / R12)
  console.log(`6. test pulse at ${v} V: about ${f(t * 1e6, 0)} us, ${f(v * v / R * t, 2)} J, bus falls ${f(v / R * t / C, 1)} V`) }
// Can the test tell 2.35 ohm from 4.7 ohm? Bus and current are read by the same converter with the same reference, so its error cancels.
for (const v of [50, 24]) { const cold = 1 - 6e-4 * 45, warm = 1 + 6e-4 * 80   // resistor -20 to 105 C
  const gain = .013 + .01 + .015 + .02, zero = (.15e-3 + .1e-3) + 4 * 2.85 / 4096 / 20   // shunt, amplifier, bus divider, sag; offset + drift, 4 steps of the converter (assumed)
  const i = (r: number) => v / (r + .03), good = v / (2.35 * 1.1 * warm + .03 + .1) * SH * (1 - gain) - zero, open = i(4.7 * .9 * cold) * SH * (1 + gain) + zero
  console.log(`   test at ${v} V: good pair reads at least ${f(good / v * 1e3, 3)} mV per V of bus, one open at most ${f(open / v * 1e3, 3)}: ${good > open ? "always told apart" : "NOT SAFE"}, gap ${f((good - open) * 20 * 1e3, 0)} mV after the amplifier`) }
{ const q = (r: number) => 50 / r * 81e-6; console.log(`   the same test shows an open capacitor: bus sags ${f(q(R * 1.1) / (C * 1.2), 1)} to ${f(q(lo) / (C * .8), 1)} V with both, ${f(q(R * 1.1) / (C * .6), 1)} to ${f(q(lo) / (C * .4), 1)} V with one. Per amp-second: ${f(1 / (C * .8) / 1e3, 2)} at most against ${f(1 / (C * .6) / 1e3, 2)} at least`) }
const rate = 49.9e3 * 3.3e-9 * .5 / (1e6 * 3.3e-9)
console.log(`   monitor gone wild on all lines at once: each channel at most about ${f(rate * 100, 1)} % on = ${f(rate * 50 * 50 / R, 0)} W`)
// With X in the path: at 10 V on its gate it passes about 102 A at 50 V (IR fig. 3, typical; no maximum in the sheet), 112 A at 10.6 V
{ const h = 1e-9
  for (const [Is, L, n] of [[102, .22e-6, "choke 0.2 uH"], [112, .22e-6, "choke 0.2 uH, Zener high"], [102, .02e-6, "no choke"]] as [number, number, string][]) { let i = 0, s = 0, t = 0, trip = -1, E = 0
    while (trip < 0 || t < trip + .5e-6) { t += h; const u = i >= Is ? 54 - .016 * i : .06 * i; i = Math.min(Is, i + (54 - .016 * i - (i >= Is ? 0 : .06 * i)) / L * h); s += (i * SH - s) * h / 1.5e-6; if (trip < 0 && s > .093) trip = t; E += u * i * h }
    console.log(`8. hard short behind X, ${n}: X limits to ${f(i, 0)} A, ${f(t * 1e6)} us, ${f(E * 1e3, 1)} mJ in X, chip about +${f(E / t * .128309 * (1 - Math.exp(-t / 69e-6)) + E / t * .377663 * t / 1.772e-3, 0)} K`) } }
// The same without X's limit, as an upper bound for Y:
// ---- 8. short-circuit switch-off: 43 A nominal (39 to 47), filter 1.5 us, then comparator 0.25 us (TI, typical) and gate of Y 0.25 us (estimate) ----
{ const h = 1e-9, RC = 1.5e-6
  for (const [n, L] of [["at the pads, choke down to 0.2 uH", .22e-6], ["at the pads, choke down to 0.33 uH", .35e-6], ["at the pads, choke still at 0.7 uH", .7e-6], ["at the far end of 20 cm of wire", 1.1e-6], ["at the pads WITHOUT a choke", .02e-6]] as [string, number][]) {
    let i = 0, s = 0, t = 0, trip = -1; while (trip < 0 || t < trip + .5e-6) { t += h; i += (54 - .016 * i) / L * h; s += (i * SH - s) * h / RC; if (trip < 0 && s > .093) trip = t }
    console.log(`8. hard short ${n}: ${f(i, 0)} A, over after ${f(t * 1e6)} us, ${f(L * i * i / 2 * 1e3, 1)} mJ in the choke, I2t about ${f(i * i * t / 3, 2)} A2s`) }
  for (const Ls of [1, 2, 3, 5]) { let i = 0, s = 0, m = 0; for (let t = 0; t < 8e-6; t += h) { const di = (56 * Math.min(1, t / 1e-7) - 2.12 * i) / .7e-6; i += di * h; s += (i * SH + Ls * 1e-9 * di - s) * h / RC; m = Math.max(m, s) }
    console.log(`   switching on into 2.12 ohm, shunt with ${Ls} nH: ${f(m * 1e3, 0)} mV behind the filter, trips at 86 (79 at the lowest)`) } }
console.log(`   12 V rail with gates switching at 46 kHz: needs a bus of ${f(12.1 + 1 + (.43 + 48e-9 * 46e3 * 1e3) * 4.8, 0)} V or more`)
console.log(`   U20 driving a shutdown net high: ${f(2.85 * 75 / 1075, 2)} V (on is certain below 0.4 V). NTC wire on 56 V: ${f(2 * 2 * 53 / 100, 1)} mA into the 2.85 V clamp for both channels (15 mA allowed)`)
// ---- 7. stuck on, if the second switch did not exist ----
console.log(`7. stuck on at 50.4 V without a second switch: ${f(50.4 ** 2 / R, 0)} W, ${f(50.4 / R, 0)} A out of the pack`)
