// Load box (LOAD-BOX.md): thresholds, window, relay delay and supply of loadbox.loon at the worst tolerances. Calculated, nothing measured. Run: node loadbox-parts.ts
type R = [number, number]                                  // value, tolerance
const span = (f: (x: number[]) => number, xs: R[]) => { let lo = 1e9, hi = -1e9; for (let m = 0; m < 1 << xs.length; m++) { const v = f(xs.map(([a, t], i) => a * (1 + (m >> i & 1 ? t : -t)))); lo = Math.min(lo, v); hi = Math.max(hi, v) } return [lo, f(xs.map(x => x[0])), hi] }
const show = (n: string, [a, b, c]: number[]) => console.log(`${n}: ${a.toFixed(2)} / ${b.toFixed(2)} / ${c.toFixed(2)} V`)
// resistors 0.1 % + 25 ppm x 40 C = 0.2 %; reference 0.1 % + 100 ppm x 40 C = 0.5 %, comparator offset 5 mV = 0.1 % of it
const T = .002, REF: R = [5, .006]
const thr = (rb1: number, rb2: number, win: boolean, on: boolean) => span(([ref, t1, t2, b, b2, h, w]) => { const t = t1 + t2, o = on ? 12 : .2
  return ref + t * (ref / (b + b2) + (ref - o) / h + (win ? ref / w : 0)) }, [REF, [49.9e3, T], [49.9e3, T], [rb1, T], [rb2, .01], [1.2e6, .01], [49.9e3, T]])
for (const [n, a, b, w] of [["channel 1 at rest", 10e3, 274, false], ["channel 1 in the window", 10e3, 274, true], ["channel 2", 7.87e3, 100, false]] as [string, number, number, boolean][]) { show(n + ", on", thr(a, b, w, false)); show(n + ", off", thr(a, b, w, true)) }
// timing: channel 1 switches with a gap between pulses from t = 0, S1 is on. Gate thresholds of the 2N7000 0.8 to 3 V
const seq = (gap: number, vt: number, k: number, energy: boolean) => { let h = 0, T1 = 0, w = 0, ow = 0, bl = 0, start = -1, end = -1, trip = -1, next = 0; const dt = 5e-6, ct = 2.2e-6 * k, cw = 1e-6 * k, cb = .47e-6 * k, ch = 22e-9 * k
  for (let t = 0; t < 1.2; t += dt) {
    const win = w > vt; if (win && start < 0) start = t; if (!win && start >= 0 && end < 0) end = t
    // in and after the window the channel only switches if the drive keeps feeding the bus
    if ((start < 0 || (energy && t > start + .002)) && t >= next) { h += (11.3 - h) * (1 - Math.exp(-5e-6 / (150 * ch))); next = t + gap }
    const i = Math.max(0, h - .6 - T1) / 220e3; h -= (h / 330e3 + i) / ch * dt
    const out = T1 > 2.5 ? 12 * 22 / 26.7 : .2, d = out - ow; ow = out
    T1 += (i + (ow - T1) / 240e3) / ct * dt
    w = Math.max(-.7, w + d); w -= w / 160e3 / cw * dt; bl += (ow - bl) / 1e6 / cb * dt
    if (trip < 0 && start >= 0 && h > vt && bl > vt) trip = t }
  return { start, end, trip } }
for (const energy of [false, true]) for (const gap of [70e-6, 1.4e-3]) { const a = [.8, 3].flatMap(v => [.95, 1.05].map(k => seq(gap, v, k, energy))), m = (f: (x: typeof a[0]) => number) => `${(Math.min(...a.map(f)) * 1e3).toFixed(0)} to ${(Math.max(...a.map(f)) * 1e3).toFixed(0)} ms`
  console.log(`${energy ? "drive keeps feeding the bus" : "drive switches off"}, pulse every ${gap * 1e6} us: window starts after ${m(x => x.start)}, lasts ${m(x => x.end - x.start)}, relay ${a.every(x => x.trip < 0) ? "stays on" : a.some(x => x.trip < 0) ? "SOMETIMES trips" : "told to drop " + m(x => x.trip - x.start) + " after its start"}`) }
// 12 V at a low bus: follower with hFE 30; load = comparator 1 mA, driver 1.5, reference, pull-up at a low output
for (const v of [12, 15, 30, 48, 64, 68.6]) { let o = 5; for (let i = 0; i < 400; i++) { const I = 2.5e-3 + Math.max(0, o - 5) / 10e3 + o / 4.7e3; o = .95 * o + .05 * Math.max(0, Math.min(13 - .7, v - I / 31 * 22e3 - .7, v - I * 1e3 - .3)) }
  console.log(`bus ${v} V: ${o.toFixed(1)} V supply, reference ${o > 6 ? `works, ${((o - 5) / 10).toFixed(2)} mA (needs 0.1)` : "NOT YET"}`) }
console.log(`empty from 68.6 to 5 V, 170 uF: ${(15e3 * 170e-6 * Math.log(68.6 / 5)).toFixed(1)} s by the 15k alone`)
console.log(`follower shorted: ${(68.6 - 15).toFixed(0)} mA into the 15 V Zener (${((68.6 - 15) * .015).toFixed(1)} W), ${((68.6 - 15) ** 2 / 1e3).toFixed(1)} W in the 1k`)
console.log(`gate through 10 ohm: ${(98e-9 / (7 / 12.8) * 1e6).toFixed(2)} us. Relay: base ${(47 / 22).toFixed(1)} mA, light at least ${((12 - 1.4) / 1.8 * 2).toFixed(1)} mA at 5 V (200 %), so ${((12 - 1.4) / 1.8 * 2 / 2.15).toFixed(1)} times that; coil needs a gain of ${(27 / 2.15).toFixed(0)} from Q1, the sheet gives 30`)
// S1 off: C21 (at most 9.9 V) through 1k and a diode, against 220k from A_H. The window needs 2.5 V
console.log(`S1 off: C21 below 1 V after ${(1e3 * 2.2e-6 * 1.05 * Math.log((9.9 - .6) / (1 - .6 - .05)) * 1e3).toFixed(0)} ms`)
console.log(`Q1 while the coil empties: ${(52 + 47 * 1.06 + 1).toFixed(0)} V of 300`)
