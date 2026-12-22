// Plan for the round board in the head's half of the mini lock: how wide, how long, how many mΩ has each power track, does it all fit side by side? By hand, not laid out.
//   node neck_mini_board.mjs
// Angles as in mini_contacts.loon. All power runs from its pad towards 0 deg and out at the window (solder holes from 5 to 20 and 335 to 350 deg), away from the T1 pair at 270. Four layers, 1.6 thick
const D = Math.PI / 180, R0 = 8.2, R1 = 20.3, EDGE = .5, AIR = .5, HEAD = 3.9, MOTOR = .61
// [name, pad's angle and radius, exit angle, layer, track's inner and outer radius, amps with its twin dead]
const T = [['head 48 V, pin 140', 140, 18.5, 15, 2, 14.5, 19.8, HEAD], ['head 48 V, pin 163', 163, 18.5, 5, 2, 8.7, 14.0, HEAD],
  ['head GND, pin 72', 72, 18.5, 350, 3, 14.5, 19.8, HEAD], ['head GND, pin 95', 95, 18.5, 340, 3, 8.7, 14.0, HEAD],
  ['motor 48 V, pin 157', 157, 12, 18, 4, 14.5, 16.0, MOTOR], ['motor 48 V, pin 247', 247, 12, 10, 4, 12.5, 14.0, MOTOR],
  ['motor GND, pin 67', 67, 12, 345, 4, 10.6, 12.0, MOTOR], ['motor GND, pin 337', 337, 12, 335, 4, 8.7, 10.1, MOTOR]]
let bad = 0; const say = (ok, t) => { if (!ok) bad++; console.log(`${ok ? 'ok   ' : 'WRONG'} ${t}`) }
const arc = (a, b) => ((a - b) % 360 + 360) % 360, sweep = T.map(t => [t[1], arc(t[1], t[3])])
// Same layer, same angle: never closer than AIR
for (let i = 0; i < T.length; i++) for (let j = i + 1; j < T.length; j++) { const a = T[i], b = T[j]; if (a[4] !== b[4]) continue
  const meet = Array.from({ length: 360 }, (_, k) => k).some(k => [a, b].every(t => arc(t[1], k) <= arc(t[1], t[3]))), gap = Math.max(a[5], b[5]) - Math.min(a[6], b[6]); if (meet) say(gap >= AIR - 1e-9, `layer ${a[4]}: ${a[0]} and ${b[0]} ${gap.toFixed(2)} mm apart`) }
say(T.every(t => t[5] >= R0 + EDGE - 1e-9 && t[6] <= R1 - EDGE + 1e-9), `all tracks ${EDGE} mm or more from the board's edges`)
// T1 at 270 leaves at 320: nothing with power may lie there on any layer
const t1 = [265, 325], cross = T.filter(t => { for (let k = t1[0]; k <= t1[1]; k++) if (arc(t[1], k) <= arc(t[1], t[3])) return true }).map(t => t[0]); say(!cross.length, `T1's sector, 265 to 325 deg: ${cross.length ? 'crossed by ' + cross.join(', ') : 'no power on any layer'}`)
// The GND pads' vias go down through layer 2, right through the 48 V tracks there. Placed in a row along the track they cost it one hole and its clearance in width
const via = .4 + .1 * 2 + .2 * 2, thin = Math.min(...T.filter(t => t[7] === HEAD).map(t => t[6] - t[5])) - via; say(thin >= 4, `next to other tracks' vias ${thin.toFixed(1)} mm of the head's tracks are left (hole 0.4, ring 0.1, 0.2 of air inside the board)`)
const cu = +(process.argv[2] || .07), rho = t => .0172 * (1 + .0039 * (t - 20))
console.log(`copper ${cu} mm, 105 deg C:`)
for (const [n, p, r, e, l, a, b, A] of T) { const w = b - a, m = (a + b) / 2, len = arc(p, e) * D * m + Math.abs(r - m) + 3, R = rho(105) * len / (w * cu); console.log(`  ${n}: layer ${l}, ${w.toFixed(1)} wide, ${len.toFixed(0)} long, ${R.toFixed(1)} mΩ (${(R * rho(20) / rho(105)).toFixed(1)} at 20), ${(A * A * R).toFixed(0)} mW at ${A} A`) }
console.log(bad ? `${bad} WRONG` : 'fits on paper'); process.exit(bad ? 1 : 0)
