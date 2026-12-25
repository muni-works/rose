// The mini's turning coil with every power strip doubled and staggered in length (planned, not drawn): do the strips stay apart, which tears first when it's pulled, how warm do they get? By formula, nothing measured.
//   node neck_mini_coil.mjs
const D = Math.PI / 180, PITCH = .4, THICK = .2, HEIGHT = 4.6, NEED = 12 // strip spacing at the ends, least distance between strips anywhere (mm), lead for nerv's 3.3 ms at 3 m/s
// a strip lies at a + (b - a)(w u^2 + (1 - w)(2u - u^2)), u from the post to the head; w follows from its length. Same curve as mini_ring.loon
const wOf = (s, T) => 2 - 3 * ((s.L / T - s.a) / (s.b - s.a)), at = (s, w, u) => s.a + (s.b - s.a) * (w * u * u + (1 - w) * (2 * u - u * u))
const clean = (S, T, gap) => { const w = S.map(s => wOf(s, T)), du = 2 * Math.PI / T, last = S.length - 1; if (w.some(x => x < 0 || x > 1)) return false
  for (let k = 0; k <= 100; k++) { const u = k / 100; for (let i = 0; i < last; i++) if (at(S[i + 1], w[i + 1], u) - at(S[i], w[i], u) < THICK) return false
    if (u + du <= 1 && at(S[0], w[0], u + du) - at(S[last], w[last], u) < gap) return false }
  return true }
const reach = (S, T0, gap) => [1, -1].map(d => { let y = 0; while (y < 120 && clean(S, T0 + d * (y + 1) * D, gap)) y++; return clean(S, T0, gap) ? y : -1 })
let bad = 0; const say = (ok, t) => { if (!ok) bad++; console.log(`${ok ? 'ok   ' : 'WRONG'} ${t}`) }
{ const r = reach([{ a: 12.9, b: 28.5, L: 192 }], 3 * Math.PI, 1.2); say(r[0] === 67 && r[1] === 67, `check of the formula: today's coil, one block 1.2 thick, stays clean to ${r[0]} and ${r[1]} deg (known: 67)`) }
// From the post outwards. No two 48 V strips side by side, also not between one turn and the next
const T0 = 2.4 * 2 * Math.PI, IN = 12.25, OUT = 29.3, STEP_IN = .3, STEP_OUT = .9
const names = ['SEAT', '48 V A', 'GND A', '48 V B', 'GND B', 'signals'], L = [282.2, 296.2, 302.2, 316.2, 322.2, 328.3], step = [0, 1, 0, 1, 0, 0]
let a = IN, off = 0; const S = names.map((n, i) => { if (i) { a += step[i] ? STEP_IN : PITCH; off += step[i] ? STEP_OUT : PITCH } return { n, a, off, L: L[i] } }); for (const s of S) s.b = OUT - off + s.off
const r = reach(S, T0, THICK); say(Math.min(...r) >= 67, `six strips, 2.4 turns: apart to ${r[0]} and ${r[1]} deg, wanted 67. Ends at r ${S[0].a.toFixed(1)} to ${S.at(-1).a.toFixed(1)} on the post, ${S[0].b.toFixed(1)} to ${S.at(-1).b.toFixed(1)} on the head`)
{ let m = 99; for (let c = 0; c < 64; c++) m = Math.min(m, ...reach(S.map((s, i) => ({ ...s, L: s.L + (c >> i & 1 ? .5 : -.5) })), T0, THICK)); say(m >= 67, `with every length up to 0.5 mm off, in any combination: apart to ${m} deg`) }
const len = n => S.find(s => s.n === n).L, powerA = Math.max(len('48 V A'), len('GND A')), powerB = Math.min(len('48 V B'), len('GND B'))
say(Math.min(len('48 V A'), len('GND A')) - len('SEAT') >= NEED, `pulled out: SEAT goes ${(Math.min(len('48 V A'), len('GND A')) - len('SEAT')).toFixed(0)} mm before the first power strip, ${NEED} needed`)
say(powerB - powerA >= NEED, `then the A strips, the B strips ${(powerB - powerA).toFixed(0)} mm later, ${NEED} needed`)
say(S.every((s, i) => !(s.n.startsWith('48') && S[(i + 1) % S.length].n.startsWith('48'))), 'something else lies between the two 48 V strips all the way')
// Heat with one of every pair dead, for good, at what nerv's port lets through: 3.9 A for the head, 0.61 behind the turn motor's limiter. In the ball only one face counts, the other lies on the motor
const HEAD = 3.9, TURN = .61, GLUE = 105, FREE = 180 // deg C: acrylic glue (UL figure for DuPont's Pyralux FR), all-polyimide laminate (older DuPont data sheet for Pyralux AP; DuPont's page now says 200)
const warm = (w, cu, area, air) => { let t = air, p; for (let k = 0; k < 60; k++) { const rho = .0172 * (1 + .0039 * (t - 20)); p = 2 * HEAD ** 2 * rho / cu * (1 / w.head + 1 / w.gnd) / 2 + 2 * TURN ** 2 * rho / (w.turn * cu); t = air + p / (area * 10); if (t > 400) break } return t }
const coil = { head: HEIGHT - .5 - .12 - .12 - .15 - .2 - .2 - .15 - .2 - .5 - .2 - .15 - .12 - .12, gnd: HEIGHT - .5 - .12 - .2 - .2 - .5 - .2 - .12, turn: .5 }
const front = { head: 7, gnd: 7, turn: 1.7 }, back = { head: 4.6, gnd: 4.6, turn: 1.3 } // of 20 mm, the back one shares it with the signals: T1, 1 mm shield, 2 mm gap, ground, 48 V (nogn)
console.log(`coil: head's 48 V ${coil.head.toFixed(2)} mm wide, head's ground ${coil.gnd.toFixed(2)}, turn motor's two 0.5 each`)
for (const [n, w, cu, area] of [['coil, copper 0.035', coil, .035, 2 * (HEIGHT + S.length * PITCH) * 1e-3], ['coil, copper 0.07', coil, .07, 2 * (HEIGHT + S.length * PITCH) * 1e-3], ['front strip in the ball, 0.012', front, .012, .02], ['back strip in the ball, 0.012', back, .012, .02], ['back strip in the ball, 0.018', back, .018, .02]])
  console.log(`${n}: ${[50, 75, 87].map(air => { const t = warm(w, cu, area, air); return `${air} -> ${t.toFixed(0)}` }).join(', ')} deg C (limits: glue ${GLUE}, without glue ${FREE})`)
console.log(bad ? 'NOT AS WANTED' : 'as wanted'); process.exit(bad ? 1 : 0)
