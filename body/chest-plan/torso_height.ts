// Mini, narrow shoulders: how much longer must the torso get so that everything above the battery fits? Boxes and cylinders, all mm, nominal sizes.
// The shoulder axis and the neck plate are raised separately. Today: axis z 206, neck plate top 235.5, pack top 212.
const S = Math.sin(Math.PI / 18), C = Math.cos(Math.PI / 18), FACE = 78.5, PACK = 212, PACK_Y = 48.75, BARRIER_Y = 58.75
const cyl = (r: number, from: number, to: number) => {
  const p: number[][] = []
  for (let o = from; o <= to + 1e-9; o += 0.5) for (const q of [1, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1, 0].map((n) => n * r)) for (let k = 0; k < 360; k += 3) {
    const u = q * Math.cos((k * Math.PI) / 180), v = q * Math.sin((k * Math.PI) / 180)
    p.push([u, FACE - o * C - v * S, o * S - v * C])
  }
  return p
}
const motor = [...cyl(39.25, 0, 28), ...cyl(32.5, 28, 41.5)]
const low = (p: number[][], y: number) => Math.min(...p.filter((q) => q[1] <= y).map((q) => q[2]))
const longer = (axis: number) => axis - 206
const AIR = 15, SHIELD = 2.5, UNDER = 3, BOARD = 8 // hart: air, shield, air under the brake board. brake: board with parts
const GAP = 4 // air under the shoulder motor or stop: 2, plus 2 for tolerances (guess)
const over = PACK + AIR + SHIELD
const f = (n: number) => n.toFixed(1)

console.log('1. torso longer by, so that the shoulder motor clears')
console.log('   air + shield over the pack:', f(longer(over + GAP - low(motor, PACK_Y))))
for (const half of [34, 40]) console.log(`   the same plus the brake board, ${2 * half} across:`, f(longer(over + UNDER + BOARD + GAP - low(motor, half))))
console.log('2. stop spring round the motor, torso longer by: clears the shield over the pack and stays 10 mm (+2) from the pack in every direction')
for (const [w, d] of [[125, 28], [125, 15], [125, 10], [115, 15], [115, 10], [107, 10], [107, 14]]) {
  const r = cyl(w / 2, 0, d), top = low(r, PACK_Y)
  const need = Math.max(...r.map((q) => { const dy = Math.max(q[1] - PACK_Y, 0); return dy >= 12 ? -1e9 : PACK + Math.sqrt(144 - dy * dy) - q[2] }), over + GAP - top)
  console.log(`   ${w} wide ${d} deep:`, need < -1e8 ? 'always clear' : f(longer(need)))
}
console.log('3. neck motor, 28 or 30 deep under the chuk, over air + shield + brake board: neck plate up by', [28, 30].map((d) => f(over + UNDER + BOARD + GAP + d - 235.5)).join(' or '))
console.log('4. smallest air between chuk (78 across, top 20 mm) or neck motor (50 across, to -30) and the shoulder motor; plate raised over the axis by')
for (const extra of [0, 10, 20, 30, 40]) {
  const air = (r: number, from: number, to: number) => {
    let m = 1e9
    for (const q of motor) { const z = q[2] - (29.5 + extra), dz = Math.max(from - z, z - to, 0), dr = Math.hypot(q[0], q[1]) - r; m = Math.min(m, dr <= 0 && dz === 0 ? dr : Math.hypot(Math.max(dr, 0), dz)) }
    return m
  }
  const widest = (from: number, to: number) => { let r = 20; while (r < 60 && air(r + 0.25, from, to) >= 5) r += 0.25; return 2 * r }
  console.log(`   ${extra}: chuk 78: ${f(air(39, -20, 0))}, motor 50: ${f(air(25, -30, 0))} | widest with 5 mm air at 0..-10: ${widest(-10, 0)}, -10..-20: ${widest(-20, -10)}, -20..-30: ${widest(-30, -20)}`)
}
const TORSO = 65 // the neck plate goes 20 higher than that: add 20 to the height and to the space above the battery, see "extra" 20 in 4
console.log('5. total height with skul\'s neck, chuk level with the plate, torso +65:', 571.5 + 400 + TORSO)
const z0 = 206 + TORSO + 29.5 - TORSO - 206 // axis under the chuk's top face
console.log('   shoulder motor\'s highest point over the chuk\'s top face:', f(Math.max(...motor.map((q) => q[2])) - z0), '| nearest to the middle, at that height under/over the face:', [8, 4, 0, -5, -10, -15, -20, -25, -30].map((h) => `${h}: ${f(Math.min(...motor.filter((q) => Math.abs(q[2] - z0 - h) <= 1).map((q) => q[1])))}`).join('  '))
console.log('   battery to neck motor space (30 deep):', 235.5 + TORSO - 30 - PACK)
// nerv's board (right edge y -56, x from 52, plugs up to z 256) against a flat stop ring
for (const [w, d] of [[107, 10], [115, 10], [125, 10]]) { const q = cyl(w / 2, 0, d).filter((p) => p[1] <= 60 && p[2] + 206 + TORSO <= 260); console.log(`   ring ${w} x ${d} near nerv's board corner reaches x`, q.length ? f(Math.max(...q.map((p) => p[0]))) : 'nowhere near') }
console.log('6. upper arm to chest side at rest, 2.5 deg outward, by distance under the axis:', [0, 40, 60, 80, 120].map((h) => `${h}: ${f(FACE + 71 * C - 32 - 94 + h * Math.tan((2.5 * Math.PI) / 180))}`).join('  '))
console.log('7. lymb\'s flat stop: 120 across, from 7 behind the motor\'s face to 20 in front (disc). Torso +65')
{
  const q = cyl(60, -20, 7).map((p) => [p[0], p[1], p[2] + 206 + TORSO]), m = (g: (p: number[]) => number) => f(Math.min(...q.map(g)))
  const dist = (p: number[]) => Math.hypot(Math.max(p[1] - PACK_Y, 0), Math.max(p[2] - PACK, 0))
  console.log('   air to the pack:', m(dist), '| highest over the chuk\'s top face:', f(-Math.min(...q.map((p) => -p[2])) - (235.5 + TORSO)), '| nearest to the middle:', m((p) => p[1]), '| furthest from the middle:', f(-Math.min(...q.map((p) => -p[1]))))
  console.log('   air to the chuk, 78 across, top 20 mm:', m((p) => { const dz = Math.max(280.5 - p[2], p[2] - 300.5, 0); return Math.hypot(Math.max(Math.hypot(p[0], p[1]) - 39, 0), dz) }))
  for (const h of [0, 15, 30, 45, 59]) { const y = Math.max(...q.filter((p) => Math.abs(p[2] - (206 + TORSO - h)) < 2).map((p) => p[1])); console.log(`   ${h} under the axis: disc to upper arm`, f(FACE + 71 * C - 32 + h * Math.tan((2.5 * Math.PI) / 180) - y)) }
}
