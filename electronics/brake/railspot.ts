// How hot does the inside of the left rail get right behind a brake resistor, where the pack's two wires go up? Calculated, nothing measured. node railspot.ts
// Rail 90 x 122 x 3.2 mm aluminium (rose, a4d98487), starts at 50 C, gives nothing away. Four tight plates 32 x 28 mm, places ASSUMED: x -17 and 17, z 147 and 181.
// The heat goes straight into the rail under the plate, no delay in plate or grease: pessimistic. Aluminium 150 W/mK (assumed, typical for 6061 it's 167).
const h = 2e-3, NX = 45, NZ = 61, th = 3.2e-3, rc = 2.43e6, k = 150, C = rc * h * h * th, dt = .01, g = k * th * dt / C
const x = (i: number) => -45 + 2 * i, z = (j: number) => 85 + 2 * j, PL = [[-17, 147], [17, 147], [-17, 181], [17, 181]]
const cells = PL.map(([a, b]) => { const s: number[] = []; for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) if (Math.abs(x(i) - a) <= 16 && Math.abs(z(j) - b) <= 14) s.push(j * NX + i); return s })
type P = { t: number, d: number, J: number[] }
const run = (ps: P[], end: number) => { let T = new Float64Array(NX * NZ).fill(50), hot = 0, wire = 0, over60 = 0, over70 = 0
  for (let t = 0; t < end; t += dt) { const N = T.slice()
    for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) { const q = j * NX + i, c = T[q]; N[q] += g * ((i ? T[q - 1] - c : 0) + (i < NX - 1 ? T[q + 1] - c : 0) + (j ? T[q - NX] - c : 0) + (j < NZ - 1 ? T[q + NX] - c : 0)) }
    for (const p of ps) if (t >= p.t && t < p.t + p.d) p.J.forEach((J, n) => { for (const q of cells[n]) N[q] += J * dt / p.d / cells[n].length / C })
    T = N; let w = 0; for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) { const v = T[j * NX + i]; if (v > hot) hot = v; if (x(i) >= -24 && x(i) <= -16 && z(j) >= 108 && z(j) <= 150 && v > w) w = v }
    wire = Math.max(wire, w); if (w > 60) over60 += dt; if (w > 70) over70 += dt }
  return `behind the wires at most ${wire.toFixed(0)} C (over 70 C for ${over70.toFixed(1)} s), hottest spot ${hot.toFixed(0)} C, whole rail in the end ${(T.reduce((a, b) => a + b) / T.length).toFixed(0)} C` }
const falls = [0, 30, 60, 90, 120].map((t) => ({ t, d: .23, J: [42.5, 42.5, 42.5, 42.5] })), T0 = 121
console.log("5 falls, 170 J each, 30 s apart:                      " + run(falls, 150))
for (const [n, J] of [["touch at the far end, X stuck on, 0.89 s (490 J each in two)", [490, 490, 0, 0]], ["touch in the middle (1,010 J in the plate at the wires)", [1010, 190, 0, 0]], ["touch at 1/4 (1,770 J there)", [1770, 130, 0, 0]]] as [string, number[]][]) {
  console.log(n + ": " + run([{ t: 0, d: .89, J }], 60)); console.log("   the same 1 s after the 5th fall: " + run([...falls, { t: T0, d: .89, J }], T0 + 60)) }
