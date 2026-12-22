// front plate with a flange folded back over the pack: L section, aluminium 6061. Load goes in at the flange's height.
// node flange.ts   By hand. DO NOT MAKE.
const E = 7e4,
  L = 109.6
for (const [tf, bf, tw, hw] of [
  [2, 20, 2, 40],
  [2.5, 20, 2, 40],
  [2.5, 20, 2, 25],
]) {
  const Af = tf * bf,
    Aw = tw * hw,
    A = Af + Aw,
    zf = 0,
    zw = -(tf + hw) / 2,
    cz = (Aw * zw) / A,
    cx = (Af * (-bf / 2) + Aw * (tw / 2)) / A
  const Iy = (bf * tf ** 3) / 12 + Af * cz ** 2 + (tw * hw ** 3) / 12 + Aw * (zw - cz) ** 2,
    Ix = (tf * bf ** 3) / 12 + Af * (-bf / 2 - cx) ** 2 + (hw * tw ** 3) / 12 + Aw * (tw / 2 - cx) ** 2
  for (const F of [4400, 8800]) {
    const ez = Math.abs(cz),
      ex = Math.abs(-bf / 2 - cx)
    const s =
      F / A +
      (F * ez * Math.max(Math.abs(tf / 2 - cz), Math.abs(zw - hw / 2 - cz))) / Iy +
      (F * ex * Math.max(Math.abs(-bf - cx), Math.abs(tw - cx))) / Ix
    console.log(
      'flange',
      bf,
      'x',
      tf,
      'web',
      hw,
      'x',
      tw,
      '| F',
      F / 1e3,
      'kN: middle at most',
      s.toFixed(0),
      'MPa; flange alone near the left rail',
      (F / Af).toFixed(0),
      '| flange buckles locally at',
      (0.43 * 0.9 * E * (tf / bf) ** 2).toFixed(0),
      '| Euler',
      ((Math.PI ** 2 * E * Math.min(Ix, Iy)) / L ** 2 / 1e3).toFixed(0),
      'kN, moves up',
      ((F * ez * L * L) / 8 / E / Iy).toFixed(2),
      'mm',
    )
  }
}
