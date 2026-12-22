// Neck loads for options 1 and 2: balance spring, squeeze at the chin, yaw, shear pins, tether. Estimates only.
// Head with cooling, skul's figures: centre of mass at skul x -15, z 121; tilt axis at x 4, z 63. Run: node neck_loads.mjs
const g = 9.81, rad = Math.PI / 180, f = (x, n = 2) => x.toFixed(n).padStart(6)
const UP = 0.058, BACK = 0.019           // centre of mass from the tilt axis: above, behind (m)
const HEADS = [['light', 1.61], ['middle', 2.15], ['heavy', 2.6]] // skul: 2.15 kg +/-25 %, design for 2.6
const HEAVY = HEADS[2][1]
const CHIN = Math.hypot(0.056, 0.018)    // front bottom edge (skul x 60, z 45) from the axis (m)
const R = Math.hypot(UP, BACK), REST = Math.atan2(BACK, UP) / rad // angle where the head balances by itself
const gravity = (m, t, up = UP, back = BACK, lean = 0) => m * g * (up * Math.sin((t + lean) * rad) - back * Math.cos((t + lean) * rad)) // + tips the face down
const tilts = [-20, -10, 0, 10, 18, 20, 30, 40, 45], worst = (20 + REST) * rad
// Stiffest spring that never lifts the lightest head: its linear torque stays under that head's gravity at the far end
const K = HEADS[0][1] * g * R * Math.sin(worst) / worst
const spring = (t, k = K) => -k * (t - REST) * rad
console.log(`balances by itself at ${REST.toFixed(1)} deg; spring ${K.toFixed(3)} N m/rad, zero there; two in parallel, ${(K / 2).toFixed(3)} each`)
const row = (n, h) => console.log(n.padEnd(34) + tilts.map(t => f(h(t))).join(''))
row('tilt', t => t)
for (const [n, m] of HEADS) row(`${n} ${m.toFixed(2)} kg, no spring`, t => gravity(m, t))
for (const [n, m] of HEADS) row(`${n} ${m.toFixed(2)} kg, with spring`, t => gravity(m, t) + spring(t))
row('heavy, one of two springs broken', t => gravity(HEAVY, t) + spring(t, K / 2))
for (const d of [-0.005, 0.005]) for (const [n, m] of [HEADS[0], HEADS[2]]) row(`${n}, centre ${d * 1000} mm further back`, t => gravity(m, t, UP, BACK + d) + spring(t))
for (const l of [20, 45]) row(`heavy, body leaning ${l} forward`, t => gravity(HEAVY, t, UP, BACK, l) + spring(t))
const N = T => (Math.max(0, T) / CHIN).toFixed(0)
console.log(`chin lever ${(CHIN * 1000).toFixed(0)} mm. Squeeze at 45 down, after STOP: none ${N(gravity(HEAVY, 45))} N, spring ${N(gravity(HEAVY, 45) + spring(45))} N, one broken ${N(gravity(HEAVY, 45) + spring(45, K / 2))} N`)
for (const T of [14, 4, 2, 1.5]) console.log(`powered, motor limit ${T} N m: ${N(T + gravity(HEAVY, 45) + spring(45))} N`)
// One music-wire torsion spring: E 206 GPa, rate per radian = E d^4 / (67.9 D n)
for (const [d, D] of [[1.6, 20], [1.8, 22], [2, 24]]) { const n = 206000 * d ** 4 / (67.9 * D * K * 500); const M = K * 500 * worst; console.log(`wire ${d}, mean dia ${D}: ${n.toFixed(1)} coils, ${(n * d + d).toFixed(1)} mm long, ${(32 * M / (Math.PI * d ** 3) * 1.1).toFixed(0)} MPa`) }
// Turn motor: head at 45 down, body on its side. EL05 holds 1.1 N m
console.log(`turn motor, robot on its side: ${f(gravity(HEAVY, 45))} N m; body leaning 45: ${f(gravity(HEAVY, 45) * Math.SQRT1_2)}`)
// Knock: force at the centre of mass (z 121) or low on the head (z 45). Claw plane z -51, claws yield at 33 N m. Post joint z 0.
const CLAW = 33, com = 0.121 + 0.051
console.log(`knock on the chuk: ${f(HEAVY * g * com)} N m per g, claws yield at ${f(CLAW / (HEAVY * g * com), 1)} g`)
for (const P of [15, 11]) console.log(`shear pins ${P} N m: let go at ${f(P / (HEAVY * g * 0.121), 1)} g; claws then see ${f(P * com / 0.121, 1)} N m, or ${f(P * 0.096 / 0.045, 1)} from a hit low on the head`)
// Tether: 30 mm of slack, head already moving at v when the pins let go, stops over x (straight-line stretch)
for (const v of [0, 2]) { const E = x => HEAVY * (v * v / 2 + g * (0.03 + x)); console.log(`tether, ${v} m/s: ${f(E(0.02), 1)} J, ${(2 * E(0.02) / 0.02).toFixed(0)} N if it stretches 20 mm, ${(Math.sqrt(2 * E(0) * 5.5e5)).toFixed(0)} N in 100 mm of 1.5 mm steel rope`) }
