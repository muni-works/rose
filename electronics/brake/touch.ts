// The film of ONE plate touches the rail somewhere along its length while switch X is stuck on. How much goes into that plate until the cut-off without a program?
// By hand, nothing measured. node touch.ts
// a = part of the film between the plus end and the touch. The rest of the current goes plus -> second plate -> common end -> rest of this film -> touch.
const f = (x: number, d = 0) => x.toFixed(d), A = 32e-3 * 28e-3, SB = 5.67e-8, U = 52, R = 4.7, T = .89
const RS = .05 + .06                                                                 // pack and wires at the low end, switch X (IRF5210S, 60 mohm). A low value gives more power
const flow = (a: number, b: number, gap: number) => ((.03 / gap) * (a - b) + .8 * SB * ((a + 273) ** 4 - (b + 273) ** 4)) * A
const heat = (J: number, warm: number, gap: number, o0 = 40) => {                             // as cover.ts: loose plate, nothing spreads sideways, chest 55 C, rail 60 C, all at once
  let p = warm + J / 3.25, c = warm > 60 ? 75 : 55, s = 55, o = o0, C = c, S = s, O = o; const P = p, dt = .02, cc = .5e-3 * A * 7850 * 500, cs = 2.5e-3 * A * 1200 * 1300
  for (let t = 0; t < 1200; t += dt) { const x = flow(p, c, 5e-3), r = flow(p, 60, 1e-3), b = flow(c, s, gap), w = .2 / 2.5e-3 * A * (s - o)
    p -= (x + r) / 3.25 * dt; c += (x - b) / cc * dt; s += (b - w) / (cs / 2) * dt; o += (w - 10 * A * (o - 30)) / (cs / 2) * dt; C = Math.max(C, c); S = Math.max(S, s); O = Math.max(O, o) }
  return `plate ${f(P)}, cover ${f(C)}, skin inside ${f(S)}, outside ${f(O)} C` }
const at = (a: number) => { const direct = R * a, round = R + R * (1 - a), Rp = 1 / (1 / direct + 1 / round), I = U / (Rp + RS), V = I * Rp
  const plate = V * V / direct + (V / round) ** 2 * R * (1 - a); return { I, V, plate, dens: V * V / direct / a, D: V * (1 - a) / (2 - a) } }
console.log(`X stuck on, touch at part a of the film, bus ${U} V, ${T} s, IF THE FILM LASTS. Plate warm at 127 C, 4 mm to the skin`)
for (const a of [1, .75, .5, .35, .25, .15]) { const x = at(a), E = x.plate * T
  console.log(`a ${a}: ${f(x.I)} A, ${f(x.plate)} W in this plate = ${f(E)} J, film part loaded like ${f(x.dens)} W on the whole one | rail +${f(x.V * x.I * T / 100)} K | light sees ${f(x.V - x.D)} V | ${heat(E, 127, 4e-3)}`)
  console.log(`      cut after 30 ms instead (firmware, proposed): ${f(x.plate * .03)} J | ${heat(x.plate * .03, 127, 4e-3)}`) }
console.log("Other distances to the skin, the full 0.89 s. In brackets: skin outside 52 C at the start instead of 40")
for (const a of [1, .75, .5, .25]) for (const gap of [4, 5.9, 6.8]) { const E = at(a).plate * T; console.log(`a ${a}, ${gap} mm: ${heat(E, 127, gap * 1e-3)}   (${heat(E, 127, gap * 1e-3, 52)})`) }
console.log("TT allows about 1,100 W for 0.16 s on the whole film (read off the graph), 180 J")
