// The way from the shoulder into the waist: joints, deck, waist screws, bearing. By hand, steady loads, N and mm. DO NOT MAKE.
// node waist.ts
const SHOULDER = 206
const DECK = 84
const MOTOR_OUT = 62.75
const BEARING = 69 // middle of a bearing sitting on the bracket's top
const UPPER_BODY = 250 // N, about 11 kg above the waist plus the arms' share, rough
const PLATE = 92 // front plate, width
const RAILS = 112.8 // middle to middle
const YIELD = 276 // 6061-T6
const SCREW_M4 = 8.78 // mm2
const moment = (F: number, z: number) => F * (SHOULDER - z)
const n = (v: number, d = 0) => v.toFixed(d)

for (const F of [900, 1800]) {
  console.log(`\npush at the shoulder ${n(F)} N: ${n(moment(F, DECK) / 1e3)} N.m at the deck, ${n(moment(F, MOTOR_OUT) / 1e3)} at the waist motor's output`)

  // front plate: its lower corners take the moment, four screws each; the push itself is shared by all eight
  const corner = moment(F, DECK) / PLATE
  const screw = Math.hypot(corner / 4, F / 8)
  console.log(`  front plate: ${n(corner)} N up and down at its lower corners, ${n(screw)} N per M4 with 4 at each corner.`)
  console.log(`    one M4 (8.8) shears at ${n(SCREW_M4 * 0.577 * 640)}, the hole in 2 mm of 6061 gives way at about ${n(4 * 2 * 1.4 * YIELD)}`)
  console.log(`  rail to deck or neck plate, 4x M4: ${n(F / 4)} N per screw`)
  console.log(`  without a front plate, rails pulling on the deck: ${n(moment(F, DECK) / RAILS)} N each, and they bend as well`)

  // deck: from the plate's corner to the bearing or the motor's disc, a strip about 50 wide
  for (const [name, inner] of [['bearing, 30 mm away', 30], ['motor disc only, 53 mm away', 53]] as [string, number][]) {
    const bending = corner * inner
    const thick = (t: number) => (6 * bending) / (50 * t * t)
    console.log(`  deck to ${name}: ${n(thick(3.175))} MPa in 3.175 mm, ${n(thick(7))} in 7 mm; margin 1.5 needs ${n(Math.sqrt((6 * bending * 1.5) / (50 * YIELD)), 1)} mm`)
  }

  // lighter decks above the bearing. Average thickness of the strip gives the weight, deck about 9,700 mm2
  const pull30 = corner * 30
  const flat = (t: number) => (50 * t * t) / 6
  const [skin, rib, height, ribs] = [3, 5, 9, 3] // ribs hanging below a skin
  const area = 50 * skin + ribs * rib * height
  const centre = (50 * skin * (skin / 2) + ribs * rib * height * (skin + height / 2)) / area
  const inertia = (50 * skin ** 3) / 12 + 50 * skin * (centre - skin / 2) ** 2 + (ribs * rib * height ** 3) / 12 + ribs * rib * height * (skin + height / 2 - centre) ** 2
  for (const [name, section, strength, mean] of [
    ['7 mm solid, 6061-T6', flat(7), YIELD, 7],
    ['5 mm solid, 7075-T6', flat(5), 500, 5],
    ['3 mm with three ribs 5 x 9 per 50 mm, 6061-T6', inertia / (skin + height - centre), YIELD, area / 50],
  ] as [string, number, number, number][])
    console.log(`  deck ${name}: ${n(pull30 / section)} MPa, margin ${n((strength * section) / pull30, 1)}, about ${n(mean * 9700 * 2.7e-3)} g if it were like that all over`)

  // six M4 into the output disc, tipping about the disc's edge
  const arms = [0, 60, 120, 180, 240, 300].map((a) => 14.9 + 12 * Math.cos((a * Math.PI) / 180))
  const pull = (moment(F, MOTOR_OUT) * Math.max(...arms)) / arms.reduce((sum, a) => sum + a * a, 0)
  console.log(`  no extra bearing: ${n(pull)} N on the most loaded output screw (proof load M4: 8.8 ${n(SCREW_M4 * 600)}, 12.9 ${n(SCREW_M4 * 970)}), and the motor's bearing gets it all. No rating for it`)

  // crossed roller bearing: P0 = Fr + 2M/dp + 0.44 Fa. Pitch diameters and ratings: THK catalog 510E, RA6008C and RA7008C
  for (const [size, pitch, rating] of [['60 x 76 x 8', 67, 8680], ['70 x 86 x 8', 77, 9800]] as [string, number, number][]) {
    const load = F + (2 * moment(F, BEARING)) / pitch + 0.44 * UPPER_BODY
    console.log(`  crossed roller bearing ${size}: ${n(load)} N against ${rating}: safety ${n(rating / load, 1)}`)
  }
}

console.log('\nflange over the pack at 4.4 kN (stress from flange.ts):')
for (const [t, stress, buckles] of [[2, 233, 271], [2.5, 192, 423]])
  for (const [alloy, strength] of [['6061-T6', 276], ['7075-T6', 500]] as [string, number][])
    console.log(`  ${t} mm, ${alloy}: gives way at ${n((4.4 * Math.min(strength, buckles)) / stress, 1)} kN (${strength < buckles ? 'yields' : 'buckles'})`)
