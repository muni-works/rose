// Two quiet blowers (2.22 CFM, 67 Pa each at full speed) through chest A. Same straight-line curve and same loss guesses as before, plus the narrow places from the space plan.
const rho = 1.14,
  c = 4.719e-4
const base = [
  [18e-4, 1.8, 3],
  [20e-4, 1.5, 3],
  [7e-4, 1.5, 2.7],
]
const cases = {
  'as assumed before (12 cm2)': [[12e-4, 1.5, 3]],
  'layer over the plate edge 38x15 -> 5.7 cm2, then blower gap from top and front 7.8 cm2': [
    [5.7e-4, 1.5, 3],
    [7.8e-4, 1.5, 3],
  ],
  'same, front of the gap half blocked by plugs and cable: 5.2 cm2': [
    [5.7e-4, 1.5, 3],
    [5.2e-4, 1.5, 3],
  ],
  'same, only from the top: 2.6 cm2': [
    [5.7e-4, 1.5, 3],
    [2.6e-4, 1.5, 3],
  ],
  'inlet in the rear hatch 12 cm2 as well, gap 5.2 cm2': [
    [12e-4, 1.5, 3],
    [5.2e-4, 1.5, 3],
  ],
}
const loss = (q, w, x) =>
  [...base, ...x].reduce((p, a) => p + a[1 + w] * 0.5 * rho * ((q * c) / a[0]) ** 2, 0) + [8, 25][w] * ((q * c) / 36e-4) ** 1.4
for (const [n, x] of Object.entries(cases)) {
  const r = [0, 1].map((w) => {
    let a = 0,
      b = 5
    for (let i = 0; i < 50; i++) {
      const q = (a + b) / 2
      0.85 * 67 * (1 - q / (2 * 0.85 * 2.22)) > loss(q, w, x) ? (a = q) : (b = q)
    }
    return a
  })
  console.log(
    n,
    '|',
    r[1].toFixed(1),
    'to',
    r[0].toFixed(1),
    'CFM | carries at +15 K',
    r
      .reverse()
      .map((q) => (q * c * rho * 1005 * 15).toFixed(0))
      .join('..'),
    'W',
  )
}
