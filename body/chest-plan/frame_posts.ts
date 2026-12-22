// Mini, narrow shoulders: do four posts fit round the shoulder motors instead of the side rails? Boxes and cylinders, mm, nominal sizes. DO NOT MAKE.
// Robot's left side is the mirror of the right for motor and stop. x forward, y left, z up. Shoulder axis z 271, neck plate 310.5 to 320.5, pack's front at x 39.
const S = Math.sin(Math.PI / 18), C = Math.cos(Math.PI / 18)
type Box = number[] // x0 x1 y0 y1 z0 z1
const inside = (p: number[], b: Box) => Math.hypot(...[0, 1, 2].map((i) => Math.max(b[2 * i] - p[i], p[i] - b[2 * i + 1], 0)))
// cylinder on the shoulder axis, from o0 to o1 behind (+) or in front (-) of the motor's face
const cyl = (r: number, o0: number, o1: number) => {
  const p: number[][] = []
  for (let o = o0; o <= o1 + 1e-9; o += 0.5) for (const q of [1, 0.95, 0.9, 0.8, 0.65, 0.5]) for (let k = 0; k < 360; k += 2) {
    const u = q * r * Math.cos((k * Math.PI) / 180), v = q * r * Math.sin((k * Math.PI) / 180)
    p.push([u, 78.5 - o * C - v * S, 271 + o * S - v * C])
  }
  return p
}
const ring = (r0: number, r1: number, o0: number, o1: number) => cyl(r1, o0, o1).filter((p) => { const v = (271 - p[2]) * C + (78.5 - p[1]) * S; return Math.hypot(p[0], v) >= r0 })
const SHAPES: Record<string, number[][]> = {
  'motor body': [...cyl(39.25, 0, 28), ...cyl(32.5, 28, 41.5)],
  'shoulder plate (4 thick, flat, right in front of the face, lymb)': ring(42.5, 60, -4, 0), 'plate ears with the screws': [40, -40].flatMap((v) => [47, -47].flatMap((u) => ring(56, 67, -4, 0).filter((p) => Math.hypot(p[0] - u, (271 - p[2]) * C + (78.5 - p[1]) * S - v) < 8))),
}
const gapBox = (a: Box, b: Box) => Math.hypot(...[0, 2, 4].map((k) => Math.max(a[k] - b[k + 1], b[k] - a[k + 1], 0)))
// parts from fit.ts with the pack's front at x 39, nerv 110 high (its own wish)
const NEAR: Record<string, Box> = {
  pack: [-58.5, 39, -53.5, 41.5, 90, 212], 'pack plug side': [-60.5, -2, 41.5, 60.5, 96, 186], 'front plate': [40, 42, -58, 34, 84, 215],
  nerv: [42, 67.1, -55, 25, 121, 231], 'nerv upper plugs': [53.6, 64.6, -41, -7, 231, 256], 'nerv right plugs': [53.6, 64.6, -70, -55, 133, 158],
  'nerv battery plug': [53.6, 64.6, 24, 74, 152, 175], 'panel power board': [52, 65, 27, 64, 182, 231], 'brake board': [-42.5, 37.5, -40, 40, 232.5, 240.5],
}
const POSTS: Record<string, [Box, number]> = {}
for (const [n, s] of [['left', 1], ['right', -1]] as [string, number][]) for (const [f, x0, x1] of [['front', 43, 51], ['back', -55, -43]] as [string, number, number][]) {
  const [a, b] = f === 'front' && s < 0 ? [59, 65] : f === 'front' ? [54, 60] : [54, 59] // the right front one passes outside nerv's edge
  POSTS[`${n} ${f}`] = [[x0, x1, s > 0 ? a : -b, s > 0 ? b : -a, 215, 310.5], s]
}
for (const [n, [b, s]] of Object.entries(POSTS)) {
  const m = s > 0 ? b : [b[0], b[1], -b[3], -b[2], b[4], b[5]]
  const g = [...Object.entries(SHAPES).map(([k, p]) => [k, Math.min(...p.map((q) => inside(q, m)))] as [string, number]), ...Object.entries(NEAR).map(([k, q]) => [k, gapBox(b, q)] as [string, number])]
  console.log(n.padEnd(12), 'y', b[2], b[3], '|', g.filter((q) => q[1] < 12).sort((p, q) => p[1] - q[1]).map(([k, v]) => `${k} ${v.toFixed(1)}`).join(', '))
}
// one arm's worst tilting load: a couple between the plate's upper and lower screws, 80 apart, shared by two posts; the posts are held 10 mm from there (neck plate above, a cross strip below)
for (const M of [50, 105]) for (const [w, t] of [[8, 4.5], [8, 6], [12, 5]]) { const F = (M * 1e3) / 80 / 2; console.log(`tilting ${M} N.m, post ${w} x ${t}: ${F.toFixed(0)} N per screw, ${((F * 10) / ((w * t * t) / 6)).toFixed(0)} MPa in bending (6061 yields at 240)`) }

// ---- tolerances: what is left of each gap when everything is off at once (worst) and as it usually adds up (root of squares). Guesses, nothing measured.
const TOL: Record<string, number> = { 'post: cut and bent': 0.3, 'post: screwed on at the bottom': 0.3, 'rail and deck under it, at z 230 to 310': 0.7, 'shoulder plate: own shape and holes': 0.2, 'motor on its plate': 0.2, 'motor body, size (not measured)': 0.3 }
const all = Object.values(TOL), sum = all.reduce((a, b) => a + b, 0), rss = Math.hypot(...all)
console.log(`\ntolerances together: worst ${sum.toFixed(1)}, usual ${rss.toFixed(1)}`)
// a post gives sideways and lengthways under load: bar held at both ends, load 10 mm from the end; steel 200 GPa, aluminium 69
for (const [n, E, w, t] of [['front, steel 8 x 4.5', 200e3, 8, 4.5], ['back, aluminium 12 x 5', 69e3, 12, 5]] as [string, number, number, number][]) {
  const L = 85, a = 10, F = 656, I = (w * t ** 3) / 12
  const d = (F * a * a * (3 * L - 4 * a)) / (6 * E * I) // both ends free to turn, two loads: the soft case
  console.log(`${n}: gives ${d.toFixed(2)} mm at 105 N.m`)
}
for (const [n, g] of [['motor body to every post', 3.8], ['nerv\'s edge to the right front post', 4], ['pack to the right back post', 3.0]] as [string, number][]) console.log(`${n}: drawn ${g}, left worst ${(g - sum).toFixed(1)}, usual ${(g - rss).toFixed(1)}`)
// cross strip between left and right posts, right under the motors: free height above hart's shield (212 + 15 + 2.5) and the brake board
const low = (y: number, x0: number, x1: number) => Math.min(...SHAPES['motor body'].filter((p) => p[1] <= y && p[0] >= x0 && p[0] <= x1).map((p) => p[2]))
console.log('motor\'s lowest point where a strip passes, x 43 to 51 or -55 to -43:', low(90, 38, 60), '(nothing of the motor is there)')
for (const [n, x0, x1] of [['front', 43, 51], ['back', -55, -43]] as [string, number, number][]) for (const [z0, z1] of [[215, 227], [233, 245], [246, 258]]) {
  const s = [x0, x1, -54, 54, z0, z1]
  const hit = Object.entries(NEAR).map(([k, q]) => [k, gapBox(s, q)] as [string, number]).filter((q) => q[1] < 3).map(([k, v]) => `${k} ${v.toFixed(1)}`)
  console.log(`cross strip ${n}, z ${z0} to ${z1}:`, hit.join(', ') || 'free, 3 mm or more to everything')
}
// one arm's couple goes into the strip as push or pull: 1310 N; a strip 8 x 4
console.log('strip 8 x 4 at 1310 N:', (1310 / 32).toFixed(0), 'MPa, buckles at', ((Math.PI ** 2 * 69e3 * ((8 * 4 ** 3) / 12)) / 108 ** 2).toFixed(0), 'N in aluminium')

// lymb's two plate rings, 107 across: 1300 N at one lug in a caught fall, 1500 with one ring broken, 2200 N once if both rings are gone. Lug next to the front post, 16 mm above its lower end; front posts 8 x 6
for (const F of [1300, 1500, 2200]) { const side = F * Math.cos((50 * Math.PI) / 180), lug = (side * 16 * (95.5 - 16)) / 95.5 / ((6 * 64) / 6), tilt = (656 * 10) / ((8 * 36) / 6); console.log(`front post, lug ${F} N: ${lug.toFixed(0)} MPa, plus tilting 105 N.m ${tilt.toFixed(0)}, together ${(lug + tilt).toFixed(0)}`) }
// neck plate 25 mm higher (+110): posts end at z 335.5, so the shoulder plate's upper screws and the upper lug sit further from the held end. All four posts in tempered steel, 42CrMo4 or similar, about 900 MPa to bending for good (material sheet, thickness under 16 mm)
{
  const L = 120.5, at = (F: number, a: number) => (F * a * (L - a)) / L
  for (const F of [1300, 1600, 2200]) {
    const side = F * Math.cos((50 * Math.PI) / 180), front = at(side, 16) / ((6 * 64) / 6) + at(656, 16) / ((8 * 36) / 6), back = at(side, 27) / ((5 * 144) / 6) + at(656, 25) / ((12 * 25) / 6)
    console.log(`plate +110, lug ${F} N and 105 N.m: front lower ${front.toFixed(0)} MPa, front upper screw alone ${(at(656, 25) / 48).toFixed(0)}, back upper ${back.toFixed(0)}; factor ${(900 / Math.max(front, back)).toFixed(1)}`)
  }
}
