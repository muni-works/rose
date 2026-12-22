// Room above the battery with the 55 mm longer torso, all mm. Shoulder motor as two cylinders, tilted 10 degrees, face at FACE.
const S = Math.sin(Math.PI / 18), C = Math.cos(Math.PI / 18)
const FACE = 78.5, AXIS = 261, PACK_TOP = 212, PACK_Y = 48.75, NECK_BOTTOM = 290.5 - 30
const points: number[][] = []
for (const [r, from, to] of [[39.25, -28, 0], [32.5, -41.5, -28]])
  for (let o = from; o <= to; o += 0.5)
    for (const q of [r, r * 0.8, r * 0.6])
      for (let k = 0; k < 360; k++) {
        const u = q * Math.cos((k * Math.PI) / 180), v = q * Math.sin((k * Math.PI) / 180)
        points.push([u, FACE + o * C - v * S, AXIS - o * S - v * C])
      }
const lowest = (y: number) => Math.min(...points.filter((p) => p[1] <= y).map((p) => p[2]))
console.log('motor nearest to the middle:', Math.min(...points.map((p) => p[1])).toFixed(1))
for (const y of [34, 40, 44, PACK_Y, 60, 85]) console.log(`motor above the pack's top, up to ${y} from the middle: ${(lowest(y) - PACK_TOP).toFixed(1)}`)
// a flat board 68 or 80 wide, 8 high: how low must its top be?
for (const w of [68, 80, 90]) console.log(`board ${w} wide: top at most ${(lowest(w / 2) - PACK_TOP - 1.5).toFixed(1)} above the pack with 1.5 air, so ${(lowest(w / 2) - PACK_TOP - 1.5 - 8).toFixed(1)} left under an 8 mm board`)
console.log('neck space ends above the pack by', (NECK_BOTTOM - PACK_TOP).toFixed(1))
