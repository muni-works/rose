// Finger between the mini's head and the neck's edge: gap, lever and force in front and behind. Hand numbers, nothing measured.
//   node neck_mini_pinch.mjs
const rad = Math.PI / 180, g = 9.81e-3
// Edge corners (r, z from the tilt axis): in front 1.5 lower, behind full height. Underside of the head's base 30.5 above the axis, hole r 31.5
const EDGE = { front: [[39.15, 7], [41.4, 2.5]], behind: [[38.4, 8.5], [41.4, 2.5]] }, U = 30.5, HOLE = 31.5
const seg = (p, [a, b], [c, e]) => { const L = (c - a) ** 2 + (e - b) ** 2, s = Math.max(0, Math.min(1, ((p[0] - a) * (c - a) + (p[1] - b) * (e - b)) / L)), q = [a + s * (c - a), b + s * (e - b)]; return [Math.hypot(p[0] - q[0], p[1] - q[1]), q] }
// Nearest spot of the underside (from the hole out to r 45) to the edge at d deg towards that side; lever = how far the force's line passes from the axis. bev: bevel on the hole's lower edge
const spot = (side, d, bev = 0) => { let b = [1e9]; for (let r = HOLE; r <= 45; r += .1) { const u = U + Math.max(0, HOLE + bev - r), x = r * Math.cos(d * rad) + u * Math.sin(d * rad), z = u * Math.cos(d * rad) - r * Math.sin(d * rad), [m, q] = seg([x, z], ...EDGE[side]); if (m < b[0]) { const n = [(x - q[0]) / m, (z - q[1]) / m]; b = [m, Math.abs(x * n[1] - z * n[0]), x, z] } } return b }
// Load: skul's 1.4 kg at (-14, 80.5) from the axis, our 0.12 at 28; spring 1.08 N·m/rad, preload from neck_mini_tilt.mjs. Positive pushes the head forward
const [K, C] = [1.08, -.18], RING = .9, MOT = .13, I = 1.4 * (.0805 ** 2 + .014 ** 2 + .05 ** 2) + .12 * .028 ** 2, ROTOR = .002
const q = f => (1.4 * (-14 * Math.cos(f * rad) + 80.5 * Math.sin(f * rad)) + .12 * 28 * Math.sin(f * rad)) * g
// First touch: net torque goes on pushing while the swing is stopped by finger and head, 39 to 150 N/mm
const peak = (net, w, s, arm) => { const F = net / arm; return F + Math.sqrt(F * F + (I + ROTOR) * (w * rad) ** 2 * s) }
for (const bev of [0, 4]) for (const [side, ds] of [['front', [0, 10, 15, 20, 25, 30, 38]], ['behind', [0, 5, 10, 15, 20]]]) console.log(`gap ${side}, bevel ${bev}: ` + ds.map(d => { const [m, l] = spot(side, d, bev); return `${d}°: ${m.toFixed(1)} mm, lever ${l.toFixed(0)}` }).join('; '))
for (const [side, d, s, bev] of [['front', 30, 1, 0], ['front', 30, 1, 4], ['front', 38, 1, 4], ['behind', 20, -1, 0]]) { const [m, l] = spot(side, d, bev), arm = l / 1e3
  console.log(`\n${side}, ${d}°, bevel ${bev}: gap ${m.toFixed(1)}, lever ${l.toFixed(0)} mm`)
  for (const net of [.2, .3, .4]) console.log(`  motor may push ${net} N·m more than ring and load need: steady ${(net / arm).toFixed(0)} N; first touch ` + [5, 10, 20, 30].map(w => `${w}°/s ${peak(net, w, 39e3, arm).toFixed(0)}-${peak(net, w, 150e3, arm).toFixed(0)}`).join(', '))
  for (const [n, k, c] of [['spring ok', K, C], ['spring broken', 0, 0]]) { const load = l => Math.max(...[-l, l].map(l => s * (q(s * d + l) - k * s * d * rad - c)))
    console.log(`  ${n}: head's weight without any friction ${[0, 25, 45].map(l => `${Math.max(0, load(l) / arm).toFixed(0)} N at ${l}° lean`).join(', ')}; less ring (15 % weak) and motor friction ${[0, 25, 45].map(l => Math.max(0, (load(l) - RING * .85 - MOT) / arm).toFixed(0)).join(', ')} N; motor at 2.8 N·m ${[0, 25, 45].map(l => ((2.8 + load(l) - RING * .85 - MOT) / arm).toFixed(0)).join(', ')} N`) }
  console.log(`  to open the gap by hand with the power off: ${((RING * 1.15 + MOT) / arm).toFixed(0)} N at the edge, ${((RING * 1.15 + MOT) / .13).toFixed(0)} N at the top of the head (130 mm up)`) }
