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
const CLAW = 33, SEAM = -0.027, SEAT = -0.057, CLAWS = -0.051, JOINT = 0.0045 // skul z of each plane (m); torso z = skul z + 563 mm
const HITS = [['at its centre', 0.121], ['low on the head', 0.045]], W = HEAVY * g
console.log(`knock on the claws: ${f(W * (0.121 - CLAWS))} N m per g, 6061 claws yield at ${f(CLAW / (W * (0.121 - CLAWS)), 1)} g`)
// Shear pins: 6 radial pins, 1.6 mm, 1100-H14 aluminium, single shear at r 21.4 mm (30 deg cone). A side knock loads them along the neck axis.
// 75 MPa shear and +/-14 % are handbook-type values, not measured. Weakest direction M = 3 r F, strongest 3 r F / cos 30.
const F1 = 75 * Math.PI * 0.64, MID = 3 * 0.0214 * F1, LOW = MID * 0.86, HIGH = MID * 1.14 / Math.cos(30 * rad)
console.log(`shear pins: ${F1.toFixed(0)} N each; bending ${f(MID, 1)} N m, lowest ${f(LOW, 1)}, highest ${f(HIGH, 1)}; straight pull ${(6 * F1 * 0.86).toFixed(0)} N lowest; twist ${f(6 * 0.0214 * F1 * 0.86, 1)} N m lowest`)
const G1 = W * (0.121 - JOINT)
console.log(`they see ${f(G1)} N m per g sideways: let go at ${f(LOW / G1, 1)} to ${f(HIGH / G1, 1)} g. Robot on its side with the motor at 2 N m: ${f(G1 + 2)} N m; 2 g: ${f(2 * G1)}; 5 g shaking: ${f(5 * G1)}`)
for (const [n, z] of HITS) { const F = HIGH / (z - JOINT); console.log(`highest pins, hit ${n}: ${F.toFixed(0)} N sideways; seam ${f(F * (z - SEAM), 1)}, claws ${f(F * (z - CLAWS), 1)}, flange ${f(F * (z - SEAT), 1)} N m`) }
const JAM = 10 * W
console.log(`head jammed, 10 g at its centre: ${JAM.toFixed(0)} N; seam ${f(JAM * (0.121 - SEAM), 1)}, claws ${f(JAM * (0.121 - CLAWS), 1)}, flange ${f(JAM * (0.121 - SEAT), 1)} N m`)
// Chuk, hand formulas. 145 MPa = disc bending at 33 N m on the metal left between the holes (section tool). kt: hole in a bent plate
const kt = r => 1.79 + 0.25 / (0.39 + r) + 0.81 / (1 + r * r) - 0.26 / (1 + r ** 3), KT = kt(4.4 / 6 / 2)
// Head-plate lugs: 3, 1.65 thick, 40 deg wide at r 23.5, load 2.5 mm out, worst lug M / (1.5 r). Screws: 4x M3 at r 27.5, worst M / 2 r
const lug = M => 6 * M / (1.5 * 0.026) * 2.5 / (23.5 * 40 * rad * 1.65 ** 2), screw = M => M / 0.055
for (const [n, M] of [['robot on its side + 2 N m', (G1 + 2) * 1.0 + W * (JOINT - CLAWS)], ['2 g', 2 * W * (0.121 - CLAWS)], ['highest pins, low hit', HIGH / (0.045 - JOINT) * (0.045 - CLAWS)], ['jammed, 10 g', JAM * (0.121 - CLAWS)]])
  console.log(`${n.padEnd(26)} ${f(M, 1)} N m at the claws: disc at the holes ${f(145 * M / CLAW * KT, 0)} MPa (kt ${KT.toFixed(1)}), claws ${f(276 * M / CLAW, 0)}, lugs ${f(lug(M), 0)}, worst screw ${f(screw(M), 0)} N`)
// Post legs at z 10 (14 x 4 and 12 x 3 mm) and the two 6710 bearings, 12 mm apart around z -22
for (const [n, F, z] of [['highest pins, centre hit', HIGH / (0.121 - JOINT), 0.121], ['highest pins, low hit', HIGH / (0.045 - JOINT), 0.045], ['jammed, 10 g', JAM, 0.121]]) { const M = F * (z - 0.01) / 2 * 1000; console.log(`${n.padEnd(26)} legs ${f(M / (4 * 14 ** 2 / 6), 0)} and ${f(M / (3 * 12 ** 2 / 6), 0)} MPa; worst bearing ${f(F * (z + 0.022) / 0.012 + F / 2, 0)} N`) }
// Leaf spring 17-7PH 0.75 x 4, about 14.8 mm between its end lands, pressed in the middle
for (const d of [0.3, 0.35, 0.6]) console.log(`leaf pressed ${d} mm: ${(48 * 200000 * (4 * 0.75 ** 3 / 12) * d / 14.8 ** 3).toFixed(0)} N each, ${(6 * 200000 * 0.75 * d / 14.8 ** 2).toFixed(0)} MPa`)
// Tether: folded strap in the middle of the pin joint. Its stitching tears at TEAR over STROKE, then the strap itself holds.
const TEAR = 650, STROKE = 0.03, BODY = 57 * g, STIFF = 6.7e5 // N, m, N, N/m (nylon strap, guess)
console.log(`strap tears at ${TEAR} N: stops the head from ${f(Math.sqrt(2 * (TEAR - W) * STROKE / HEAVY), 1)} m/s; 2 m/s uses ${(HEAVY * 2 / (TEAR - W) * 1000).toFixed(0)} mm. Head tipping on the cup's edge: ${f(TEAR * 0.025, 1)} N m at the joint, claws up to ${f(TEAR * 0.025 / (0.045 - JOINT) * (0.045 - CLAWS), 1)}, flange ${f(TEAR * 0.025 / (0.045 - JOINT) * (0.045 - SEAT), 1)}`)
console.log(`robot lifted by the head: ${BODY.toFixed(0)} N hanging. Pins break at ${(6 * F1 * 0.86).toFixed(0)} N or more`)
for (const v of [0.3, 0.5]) { const left = Math.max(0, 57 * v * v / 2 - (TEAR - BODY) * STROKE); console.log(`  dropping at ${v} m/s when they break: ${left ? 'stitching used up, strap sees ' + (BODY + Math.sqrt(BODY ** 2 + 2 * STIFF * left)).toFixed(0) + ' N' : 'stops within ' + (57 * v * v / 2 / (TEAR - BODY) * 1000).toFixed(0) + ' mm'}`) }
// Stops: motor at full torque by fault, plus a head arriving at 5 rad/s. Rubber pads 1.1 and 2 mm
const IN = HEAVY * (R * R + 0.4 * 0.09 ** 2)
console.log(`tilt stop: RS00 at 14 N m gives ${(14 / 0.023).toFixed(0)} N, finger ${(14 / 0.023 * 6 * 6 / (3 * 100)).toFixed(0)} MPa; head at 5 rad/s carries ${f(IN * 25 / 2)} J. Turn stop: EL05 at 6 N m gives ${(6 / 0.03).toFixed(0)} N`)
