// Side rail without a rear lip, by hand. N, mm, MPa. DO NOT MAKE. node rail.ts
// Rail held at z 84 (waist deck) and z 256 (top), free to tilt at both ends (cautious). Load at the shoulder, z 206, where the 44 mm hole is.
// Not included: the shoulder motor bolted over the hole (helps), screws, the joint to deck and neck plate.
const [L, below, above] = [172, 122, 50]
const DENSITY = 2.7e-6
type Rect = number[] // x0 x1 y0 y1, y outward from the web's inner face
const WEB = 3.175
const RAILS: [string, number, Rect[]][] = [
  // name, yield strength, rectangles
  ['today: 5052 bent, both lips inward 14', 193, [[-46, 46, 0, WEB], [-46, -42.825, WEB - 14, 0], [42.825, 46, WEB - 14, 0]]],
  ['same without the rear lip', 193, [[-46, 46, 0, WEB], [42.825, 46, WEB - 14, 0]]],
  ['proposal: 6061-T6 milled, front lip 4 thick, 14 outward', 276, [[-46, 44, 0, WEB], [40, 44, WEB, 14]]],
  // Chest E: nerv's board needs the right rail to end at x 30 over its whole height. No lip outward there (capacitor 4). Row by row: alone, then with the 2 mm front plate screwed on as its lip.
  ['chest E, ends at x 30, no lip', 276, [[-46, 30, 0, WEB]]],
  ['the same, front plate as its lip, 40 mm of it counted', 276, [[-46, 30, 0, WEB], [28, 30, -40, 0]]],
  ['the same, 5 mm thick', 276, [[-46, 30, 0, 5], [28, 30, -40, 0]]],
]
const section = (rects: Rect[]) => {
  const area = (r: Rect) => (r[1] - r[0]) * (r[3] - r[2])
  const A = rects.reduce((s, r) => s + area(r), 0)
  const cx = rects.reduce((s, r) => s + (area(r) * (r[0] + r[1])) / 2, 0) / A
  const cy = rects.reduce((s, r) => s + (area(r) * (r[2] + r[3])) / 2, 0) / A
  let [Ix, Iy, Ixy] = [0, 0, 0]
  for (const r of rects) {
    const [dx, dy] = [(r[0] + r[1]) / 2 - cx, (r[2] + r[3]) / 2 - cy]
    Ix += ((r[1] - r[0]) * (r[3] - r[2]) ** 3) / 12 + area(r) * dy * dy
    Iy += ((r[3] - r[2]) * (r[1] - r[0]) ** 3) / 12 + area(r) * dx * dx
    Ixy += area(r) * dx * dy
  }
  return { A, cx, cy, Ix, Iy, Ixy }
}
const withHole = (rects: Rect[]) => rects.flatMap((r) => (r[0] < -22 && r[1] > 22 ? [[r[0], -22, r[2], r[3]], [22, r[1], r[2], r[3]]] : [r]))
// node rail.ts closed: without the hole, for a motor that sits 7 mm further out
const closed = process.argv[2] === 'closed'
for (const [name, strength, rects] of RAILS) {
  const cut = closed ? rects : withHole(rects)
  const s = section(cut)
  const moment = (below * above) / L // per newton
  let stress = 0
  for (const r of cut)
    for (const x of [r[0], r[1]])
      for (const y of [r[2], r[3]])
        stress = Math.max(stress, Math.abs((moment * (s.Iy * (y - s.cy) - s.Ixy * (x - s.cx))) / (s.Ix * s.Iy - s.Ixy ** 2)))
  const twist = cut.reduce((sum, r) => {
    const [u, v] = [r[1] - r[0], r[3] - r[2]]
    return sum + (Math.max(u, v) * Math.min(u, v) ** 3) / 3
  }, 0)
  const thickest = Math.max(...cut.map((r) => Math.min(r[1] - r[0], r[3] - r[2])))
  const torque = (((0.577 * strength * twist) / thickest) * L) / below
  const grams = 2 * section(rects).A * L * DENSITY * 1000
  console.log(`${name}: yields at ${(strength / stress / 1000).toFixed(2)} kN sideways, ${(torque / 60 / 1000).toFixed(2)} kN fore-aft 60 mm outside; both ${grams.toFixed(0)} g`)
}
