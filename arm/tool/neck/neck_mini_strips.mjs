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
console.log(bad ? 'NOT AS WANTED' : 'every tear meets SEAT first'); process.exit(bad ? 1 : 0)
