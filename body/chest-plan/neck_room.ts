// Mini, narrow shoulders: how much room is there under the neck plate for a turn motor sunk into the chest? Boxes and cylinders, mm, nominal sizes. DO NOT MAKE.
// x forward, y left, z up. Shoulder axis z 271, neck plate's top 320.5 as planned, or 25 higher. The stop rings sit outside the motors' faces and don't reach in here.
const S = Math.sin(Math.PI / 18), C = Math.cos(Math.PI / 18)
const p: number[][] = []
for (const [r, a, b] of [[39.25, 0, 28], [32.5, 28, 41.5]]) for (let o = a; o <= b; o += 0.5) for (let q = 0; q <= 1.0001; q += 0.1) for (let k = 0; k < 360; k += 4) {
  const u = q * r * Math.cos((k * Math.PI) / 180), v = q * r * Math.sin((k * Math.PI) / 180)
  p.push([u, 78.5 - o * C - v * S, 271 + o * S - v * C])
}
// air from a standing cylinder in the middle to a shoulder motor
const air = (r: number, z0: number, z1: number) => p.reduce((m, q) => { const dz = Math.max(z0 - q[2], q[2] - z1, 0), dr = Math.hypot(q[0], q[1]) - r; return Math.min(m, dr <= 0 && dz === 0 ? dr : Math.hypot(Math.max(dr, 0), dz)) }, 1e9)
const widest = (z0: number, z1: number, a: number) => { let r = 5; while (r < 60 && air(r + 0.25, z0, z1) >= a) r += 0.25; return 2 * r }
console.log('shoulder motors: nearest to the middle y', p.reduce((a, q) => Math.min(a, q[1]), 1e9).toFixed(1), ', highest', p.reduce((a, q) => Math.max(a, q[2]), 0).toFixed(1), ', lowest', p.reduce((a, q) => Math.min(a, q[2]), 1e9).toFixed(1))
console.log('widest round body in the middle, with 5 or 3 mm of air to both motors')
for (let z = 243; z < 340; z += 10) console.log(`  z ${z} to ${z + 10}: ${widest(z, z + 10, 5)} / ${widest(z, z + 10, 3)}`)
const FLOOR = 240.5 + 3 // brake board's top and 3 mm
for (const top of [320.5, 345.5]) {
  console.log(`plate's top at ${top}: ${(top - 10 - FLOOR).toFixed(1)} from the brake board to the plate's underside, ${(top - 41 - FLOOR).toFixed(1)} to the lock's lowest point (41 deep), ${(top - 24 - FLOOR).toFixed(1)} to the lock's legs`)
  for (const d of [50, 60, 70, 80]) { let z = FLOOR; while (z < 400 && air(d / 2, z, 400) < 5) z += 0.5; console.log(`  ${d} across fits down to ${(z - top).toFixed(1)} from the plate's top`) }
}
