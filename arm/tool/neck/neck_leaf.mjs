// Leaf springs of the neck chuk: force, stress, what the seat carries. Hand formulas, flat lug on a leaf bent up in the middle.
//   node neck_leaf.mjs [thickness 0.6] [bow 0.6] [width 3.0]
const [t = .6, h = .6, w = 3] = process.argv.slice(2).map(Number)
const E = 204e3, L = 16.5, GAP = .75, R = 25.6 // 17-7PH; span over 38 deg at r 25.6; lug to claw when seated (neck_pins.loon)
const EI = E * w * t ** 3 / 12, bend = 8 * h / L ** 2
// left = bow still left. Until 2/3 is pressed out the lug touches the middle only; after that the middle lies flat and the touching points move out
const force = left => { const a = Math.sqrt(6 * left / bend); return a >= L / 2 ? 48 * EI * (h - left) / L ** 3 : 2 * EI * bend / a }
console.log(`leaf ${t} x ${w}, bow ${h}, 17-7PH (yields near 1500 MPa): pressed flat ${(4 * E * t * h / L ** 2).toFixed(0)} MPa, never more, because then the lug sits on it solid`)
for (const e of [.1, 0, -.1]) { const left = GAP + e - t; if (left <= 0) { console.log(`gap ${(GAP + e).toFixed(2)}: solid`); continue } const F = 3 * force(left)
  console.log(`gap ${(GAP + e).toFixed(2)}: ${F.toFixed(0)} N on the seat, twist ${(F * .15 * (R + 17) / 1e3).toFixed(1)} N m at friction 0.15, seat opens on one side at about ${(F * 23.3 / 1e3).toFixed(1)} N m, then rocks ${left.toFixed(2)} mm, seat ${(2.5 * 100 / F).toFixed(1)} K/W`) }
