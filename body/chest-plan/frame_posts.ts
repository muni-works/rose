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
  'stepped plate, back of it (4 thick)': ring(42.5, 65, 7, 11),
}
const gapBox = (a: Box, b: Box) => Math.hypot(...[0, 2, 4].map((k) => Math.max(a[k] - b[k + 1], b[k] - a[k + 1], 0)))
// parts from fit.ts with the pack's front at x 39, nerv 110 high (its own wish)
const NEAR: Record<string, Box> = {
  pack: [-58.5, 39, -53.5, 41.5, 90, 212], 'pack plug side': [-60.5, -2, 41.5, 60.5, 96, 186], 'front plate': [40, 42, -58, 34, 84, 215],
  nerv: [42, 67.1, -56, 24, 121, 231], 'nerv upper plugs': [53.6, 64.6, -42, -8, 231, 256], 'nerv right plugs': [53.6, 64.6, -71, -56, 133, 158],
  'nerv battery plug': [53.6, 64.6, 24, 74, 152, 175], 'panel power board': [52, 65, 27, 64, 182, 231], 'brake board': [-42.5, 37.5, -40, 40, 232.5, 240.5],
}
const POSTS: Record<string, [Box, number]> = {}
for (const [n, s] of [['left', 1], ['right', -1]] as [string, number][]) for (const [f, x0, x1] of [['front', 43, 51], ['back', -55, -43]] as [string, number, number][]) {
  const [a, b] = f === 'front' && s < 0 ? [57.5, 62] : [54, 59] // the right front one passes outside nerv's edge
  POSTS[`${n} ${f}`] = [[x0, x1, s > 0 ? a : -b, s > 0 ? b : -a, 215, 310.5], s]
}
for (const [n, [b, s]] of Object.entries(POSTS)) {
  const m = s > 0 ? b : [b[0], b[1], -b[3], -b[2], b[4], b[5]]
  const g = [...Object.entries(SHAPES).map(([k, p]) => [k, Math.min(...p.map((q) => inside(q, m)))] as [string, number]), ...Object.entries(NEAR).map(([k, q]) => [k, gapBox(b, q)] as [string, number])]
  console.log(n.padEnd(12), 'y', b[2], b[3], '|', g.filter((q) => q[1] < 12).sort((p, q) => p[1] - q[1]).map(([k, v]) => `${k} ${v.toFixed(1)}`).join(', '))
}
// one arm's worst tilting load: a couple between the plate's upper and lower screws, 80 apart, shared by two posts; the posts are held 10 mm from there (neck plate above, a cross strip below)
for (const M of [50, 105]) for (const [w, t] of [[8, 4.5], [8, 6], [12, 5]]) { const F = (M * 1e3) / 80 / 2; console.log(`tilting ${M} N.m, post ${w} x ${t}: ${F.toFixed(0)} N per screw, ${((F * 10) / ((w * t * t) / 6)).toFixed(0)} MPa in bending (6061 yields at 240)`) }
