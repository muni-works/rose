// Small brake channel on nerv: how high does the bus get while it works? Drawn nowhere, by hand, nothing measured. node channel.ts
// Worst corners: on 53.3 V and off 52.6 V, each +-1 % (as on today's board), resistor 6.8 ohm +-5 %, delay of comparator and switch together.
// Only the channel's own capacitors count (2 x 47 uF, 20 % low, 30 % worn). nerv's 47 uF at each port would help, left out.
const f = (x: number, d = 1) => x.toFixed(d)
const run = (P: number, esr: number, dly: number, C: number, R = 6.8 * 1.05, on = 53.3 * 1.01, off = 52.6 * 1.01) => { const h = 5e-8; let q = 50, sw = 0, want = 0, at = 0, hi = 0, n = 0
  for (let t = 0; t < 4e-3; t += h) { // bus v = q + esr * (I_in - v/R*sw)
    const v = (q + esr * P / 53) / (1 + (sw ? esr / R : 0)), w = v > on ? 1 : v < off ? 0 : want
    if (w !== want) { want = w; at = t + dly }
    if (t >= at && sw !== want) { sw = want; n++ }
    q += (P / 53 - (sw ? v / R : 0)) / C * h; hi = Math.max(hi, v) }
  return { hi, kHz: n / 2 / 4e-3 / 1e3 } }
const C = 94e-6 * .8 * .7, DIODE = .75, WIRE = .05 // port diode; limb cable there and back, ohm (assumed)
console.log(`capacitors ${f(C * 1e6, 0)} uF at worst. Highest volts: bus / motor's connector (all power through one limb), and how often it switches`)
for (const P of [26, 141, 336, 400]) for (const dly of [2e-6, 10e-6]) console.log(`${P} W, ${dly * 1e6} us: ` + [.05, .2, .4, .8, 1.5].map(e => { const x = run(P, e, dly, C); return `${e} ohm ${f(x.hi)} / ${f(x.hi + DIODE + P / 53 * WIRE)} (${f(x.kHz, 0)} kHz)` }).join(" | "))
console.log("336 W, how little capacitance is enough (real value at 55 V, own resistance as given)? bus / motor's connector")
for (const e of [.01, .1, .2]) for (const dly of [2e-6, 5e-6, 10e-6]) console.log(`${e} ohm, ${dly * 1e6} us: ` + [10, 20, 30, 40, 53].map(c => { const x = run(336, e, dly, c * 1e-6); return `${c} uF ${f(x.hi)} / ${f(x.hi + DIODE + 336 / 53 * WIRE)} (${f(x.kHz, 0)} kHz)` }).join(" | "))
// Cans with a high resistance and ceramics beside them (nerv's question, 2026-12-23). The comparator sees the jump too, it just needs its delay. One port's own can counted or not.
const two = (P: number, Ce: number, Rc: number, Cc: number, dly: number, port = 0) => { const h = 2e-8, on = 53.3 * 1.01, off = 52.6 * 1.01, R = 6.8 * 1.05; let a = 50, v = 50, b = 50.75, m = 50.75, sw = 0, want = 0, at = 0, hi = 0, him = 0, n = 0
  for (let t = 0; t < 4e-3; t += h) { const w = v > on ? 1 : v < off ? 0 : want; if (w !== want) { want = w; at = t + dly } if (t >= at && sw !== want) { sw = want; n++ }
    const i = P / 53, ic = (v - a) / Rc, j = port ? (v + DIODE - b) / .7 : 0 // port can 47 uF, low and worn, 0.7 ohm, follows the bus through the diode only upwards
    const jp = Math.max(-i, Math.min(i, j)); v += (i - ic - jp - (sw ? v / R : 0)) / Cc * h; a += ic / Ce * h; if (port) b += jp / 26e-6 * h
    m = v + DIODE + i * WIRE; hi = Math.max(hi, v); him = Math.max(him, m) }
  return `${f(hi)} / ${f(him)} (${f(n / 2 / 4e-3 / 1e3, 0)} kHz)` }
console.log("336 W, two cans (53 uF worst) with R together, ceramics' real value beside them: bus / motor's connector")
for (const Rc of [.35, .7, 1.4]) for (const Cc of [2, 9, 18, 30]) console.log(`cans ${Rc} ohm, ceramics ${Cc} uF: ` + [1e-6, 2e-6, 3e-6, 5e-6].map(d => `${d * 1e6} us ${two(336, 53e-6, Rc, Cc * 1e-6, d)}, with port can ${two(336, 53e-6, Rc, Cc * 1e-6, d, 1)}`).join(" | "))
