// Conductors in the four strips of the mini's turning coil: do they fit in 4.6 mm, what do they lose, does a tear always meet SEAT before it meets power? By hand formulas, nothing measured.
//   node neck_mini_strips.mjs
const H = 4.6, EDGE = .25, CU = .035, L = .192, RHO = .0172 * 1.25 // strip height, copper to cut edge, copper thickness (mm), length (m), copper at about 85 °C
// [net, width, gap to the next]. 48 V keeps 0.2 to everything else, SEAT and guard 0.12
const strips = {
  "head's 48 V": [['SEAT1 up', .12, .12], ['GND guard', .15, .2], ['48V_HEAD', null, .2], ['GND guard', .15, .12], ['SEAT1 down', .12, 0]],
  "turn motor's 48 V": [['SEAT2 up', .12, .12], ['GND guard', .15, .2], ['48V_TURN', null, .2], ['GND guard', .15, .12], ['SEAT2 down', .12, 0]],
  GND: [['SEAT1 up again', .12, .2], ['GND', null, .2], ['SEAT2 up again', .12, 0]],
}
const amps = { '48V_HEAD': 3, '48V_TURN': .61, GND: 3.61 } // head's most (nogn), limiter's upper limit
let bad = 0
for (const [name, s] of Object.entries(strips)) {
  const used = 2 * EDGE + s.reduce((a, [, w, g]) => a + (w ?? 0) + g, 0), wide = H - used, main = s.find(c => c[1] === null)[0]
  const R = RHO / (wide * CU), I = amps[main], P = I * I * R, dT = P / (2 * H * 1e-3 * 10) // both faces, 10 W/m2K
  // a tear from either edge has to cut SEAT first, and between SEAT and any 48 V there has to be GND
  const order = s.map(c => c[0]), k = order.indexOf(main), sides = [order.slice(0, k), order.slice(k + 1).reverse()]
  const ok = wide > 1 && sides.every(o => o[0].startsWith('SEAT') && (main === 'GND' || o[1] === 'GND guard')); if (!ok) bad++
  console.log(`${ok ? 'ok   ' : 'WRONG'} ${name}: ${order.join(' | ')}; ${main} ${wide.toFixed(2)} mm wide, ${(R * L * 1e3).toFixed(0)} mohm, ${I} A: ${(I * R * L * 1e3).toFixed(0)} mV, ${(P * L).toFixed(2)} W, about ${dT.toFixed(0)} °C warmer in free air`)
}
const Rs = RHO / (.12 * CU) * L * 3; console.log(`each SEAT wire, three passes: ${Rs.toFixed(1)} ohm (nerv allows 50 for everything added)`)
const bend = CU / 2 * Math.abs(57 * Math.PI / 180) / (L * 1e3); console.log(`copper stretch from turning 57 deg: ${(bend * 100).toFixed(3)} %`)
{ const R = RHO / (.15 * CU), I = amps.GND / 4; console.log(`four guards tied at both ends would each take about ${I.toFixed(1)} A if the GND strip broke: ${(I * I * R).toFixed(0)} W per metre in 0.15 mm. So guards are tied to GND at the lower end only`) }
// Two of everything (planned): head's and turn motor's 48 V side by side in each of two strips, GND in two more. If one strip tears, its twin still carries the current, so there's hardly any voltage across the tear and no arc.
// Every strip has SEAT along both edges, so the tear still switches off.
{ const T = .5, two = { '48 V, each of 2': [.12, .12, .15, .2, null, .2, .15, .2, T, .2, .15, .12, .12], 'GND, each of 2': [.12, .2, null, .2, .12] }
  for (const [name, s] of Object.entries(two)) {
    const wide = H - 2 * EDGE - s.reduce((a, w) => a + (w ?? 0), 0), R = RHO / (wide * CU) * L, I = name[0] === '4' ? amps['48V_HEAD'] : amps.GND; if (wide < 1) bad++
    const heat = i => i * i * R, dT = i => heat(i) / L / (2 * H * 1e-3 * 10)
    console.log(`split, ${name}: ${wide.toFixed(2)} mm wide, both whole ${(I / 2).toFixed(1)} A and about ${dT(I / 2).toFixed(0)} °C warmer; twin torn ${I} A, ${heat(I).toFixed(2)} W, about ${dT(I).toFixed(0)} °C warmer in free air, ${(I * R).toFixed(2)} V across the tear from this length`) }
  const Rt = RHO / (T * CU) * L; console.log(`split, turn motor's 48 V: ${T} mm wide, ${amps['48V_TURN']} A in one: ${(amps['48V_TURN'] ** 2 * Rt).toFixed(2)} W, ${(amps['48V_TURN'] * Rt).toFixed(2)} V across the tear`) }
// Wires that open SEAT when something turns or nods too far, before a strip runs out (3.3 ms to off, nerv)
{ const F = [(73 - 95) / (1 - .572), (113 - 72) / (1 - .572)] // nod at which a strip's fold reaches its clamp (mini_ring.loon)
  for (const [at, end] of [[-25, F[0]], [36, F[1]]]) { const mm = Math.abs(end - at) * Math.PI / 180 * 31; if (mm < 11.9) bad++; console.log(`nod wire opens SEAT at ${at} deg, strip runs out at ${end.toFixed(0)}: ${mm.toFixed(0)} mm ahead, 11.9 needed at 3 m/s`) } }
console.log(bad ? 'NOT AS WANTED' : 'every tear meets SEAT first'); process.exit(bad ? 1 : 0)
