// Brake plugs: can three amplifiers tell a good contact from a bad one? Ground 2 has none: plus 1 + plus 2 - ground 1.
// Every error at its limit, in the worst direction. Calculated, nothing measured. node contacts.ts
const f = (x: number, d = 1) => x.toFixed(d)
const G = 50, STEP = 4 * 2.85 / 4096                          // converter: 4 steps (assumed, no firmware yet)
const MIX = 5 / 335                                           // the converter's 5 pF (from memory) against 330 pF: rest of the pin read before
type Amp = { off: number, gain: number }
const INA290: Amp = { off: 20e-6, gain: .001 }, INA180: Amp = { off: 150e-6, gain: .01 }   // TI SBOS961C, SBOS741H: limits at 25 C
const SH = .01                                                // WSK2512, 1 %
const read = (mV: number, a: Amp, s: 1 | -1) => (mV * 1e-3 * (1 + s * SH) + s * a.off) * G * (1 + s * a.gain) * (1 + s * MIX) + s * STEP
const share = (p1: number, p2: number, m1: number, s: 1 | -1) => ({                        // lowest (s = 1) or highest (-1) share it can show
  plus1: read(p1, INA290, -s as 1 | -1) / (read(p1, INA290, -s as 1 | -1) + read(p2, INA290, s)),
  minus2: 1 - read(m1, INA180, s) / (read(p1, INA290, -s as 1 | -1) + read(p2, INA290, -s as 1 | -1)) })
const PATH = 8e-3                                             // one contact, its wire and its 2 mohm (assumed)
for (const pair of [18, 30]) {                                // mV through one pair, 9 and 15 A
  const lo = pair * PATH / (PATH + PATH * 1.1), hi = pair - lo          // wires 10 % apart: the weaker one's part, about 47.6 %
  const g = share(lo, hi, hi, 1), o = share(0, pair, pair, -1)
  console.log(`${pair / 2} A in all: a good contact shows at least ${f(g.plus1 * 100)} % (plus), ${f(g.minus2 * 100)} % (ground 2); an open one at most ${f(o.plus1 * 100)} % and ${f(o.minus2 * 100)} %`)
  for (const [n, k] of [["plus", "plus1"], ["ground 2", "minus2"]] as const) {
    let x = 0; for (; x < .1; x += 1e-4) { const a = pair * PATH / (2 * PATH + x), b = pair - a; if (share(a, b, b, -1)[k] < .35) break }
    console.log(`   limit 35 %: surely found from ${f(x * 1e3)} mohm more on (${n})`) }
}
const R = 2 * 8.2                                             // kohm
for (const U of [35, 50, 56]) console.log(`supply at ${U} V: ${f((U - .3 - 3) / R, 2)} mA, the amplifiers take at most ${f(.6 * 2 + .3, 2)}`)
console.log(`one 8.2k shorted at 93.6 V: ${f(90.6 / 8.2)} mA into D101 (15 allowed)`)
console.log(`through nerv's 2.35k during precharge it would cost ${f((50 / R + 50 / 94) * 2.35)} V, so it stays off then`)
