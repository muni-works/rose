// How hot do the resistors' cover and the printed skin behind it get? Heat balance with a few lumps, calculated, nothing measured. node cover.ts
// Pessimistic: the plate is LOOSE and gives nothing by contact, only through 1 mm of air to the rail. The cover (0.5 mm steel) and the skin (2.5 mm, assumed) count only as large
// as one plate, no heat spreads sideways. Chest 55 C, rail 60 C.
const f = (x: number, d = 0) => x.toFixed(d), A = 32e-3 * 28e-3, SB = 5.67e-8
const flow = (a: number, b: number, gap: number, eps: number) => ((.03 / gap) * (a - b) + eps * SB * ((a + 273) ** 4 - (b + 273) ** 4)) * A   // still air and radiation, W
const run = (J: number[], every: number, gap: number, eps = .8, o0 = 40) => {
  let p = 60, c = 55, s = 55, o = o0, P = 0, C = 0, S = 0, O = 0; const dt = .05, cp = 3.25, cc = .5e-3 * A * 7850 * 500, cs = 2.5e-3 * A * 1200 * 1300
  for (let t = 0, n = 0; t < 1800; t += dt) { if (n < J.length && t >= n * every) p += J[n++] / cp
    const a = flow(p, c, 5e-3, eps), r = flow(p, 60, 1e-3, eps), b = flow(c, s, gap, eps), w = .2 / 2.5e-3 * A * (s - o), out = 10 * A * (o - 30)
    p -= (a + r) / cp * dt; c += (a - b) / cc * dt; s += (b - w) / (cs / 2) * dt; o += (w - out) / (cs / 2) * dt; P = Math.max(P, p); C = Math.max(C, c); S = Math.max(S, s); O = Math.max(O, o) }
  return `plate ${f(P)} C, cover ${f(C)} C, skin inside ${f(S)} C, outside ${f(O)} C` }
// Skin outside starts at 40 C as before, or at 52: where it settles with 55 inside, 30 C in the room and still air (more pessimistic).
for (const o0 of [40, 52]) for (const gap of [2.5, 4, 4.8, 5.9, 6.8, 8.5, 12]) { console.log(`gap ${gap} mm, skin outside ${o0} C at the start`)
  console.log("   5 falls, 30 s apart, one plate loose:                " + run([85, 85, 85, 85, 85], 30, gap * 1e-3, .8, o0))
  console.log("   touch to ground with X stuck on, that plate loose too: " + run([490], 30, gap * 1e-3, .8, o0))
  console.log("   the same after those 5 falls:                          " + run([85, 85, 85, 85, 85 + 490], 30, gap * 1e-3, .8, o0)) }
console.log("490 J = half of 1.1 kW for 0.89 s, the longest the cut-off allows. Three faults at once in the last case")
