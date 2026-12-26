// Does the mini walk with its own motors and masses, with targets sent only every 10 ms? Nothing here is measured. Units m, kg, s, N.m.
// MuJoCo 4.2.0 (official WASM). A plain model-based walker: it steps to where the weight is heading, no learning.
// Every 10 ms the controller reads positions that are 10 ms old and sends each drive a torque plus soft position and speed targets; the drives do the rest at 1 kHz.
import load from '@mujoco/mujoco'
const mj = await load(), D = Math.PI / 180, G = 9.81
export type V3 = [number, number, number]
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]], sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k]
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const clip = (x: number, a: number, b = a) => Math.max(b === a ? -Math.abs(a) : a, Math.min(b, x))
type M3 = number[]
const rot = (ax: 0 | 1 | 2, a: number): M3 => { const c = Math.cos(a), s = Math.sin(a); return ax === 0 ? [1, 0, 0, 0, c, -s, 0, s, c] : ax === 1 ? [c, 0, s, 0, 1, 0, -s, 0, c] : [c, -s, 0, s, c, 0, 0, 0, 1] }
const mm = (a: M3, b: M3): M3 => [0, 1, 2].flatMap(i => [0, 1, 2].map(j => a[3 * i] * b[j] + a[3 * i + 1] * b[3 + j] + a[3 * i + 2] * b[6 + j]))
const mv = (a: M3, v: V3): V3 => [0, 1, 2].map(i => a[3 * i] * v[0] + a[3 * i + 1] * v[1] + a[3 * i + 2] * v[2]) as V3
const tr = (a: M3): M3 => [a[0], a[3], a[6], a[1], a[4], a[7], a[2], a[5], a[8]]
const col = (a: M3, j: number): V3 => [a[j], a[3 + j], a[6 + j]]

// ---- the robot. Leg: roll, pitch, yaw, knee, ankle pitch, ankle roll. Offsets from joint to joint, left leg
export const GEO = { order: 'rpy', zp: -.126, zr: -.03, yr: .048, yy: .079, zy: -.196, zk: -.316, ...JSON.parse(process.env.GEO ?? '{"order":"pry","zp":-0.041,"zr":-0.13,"yr":0.078,"zk":-0.316}') }
const DT = GEO.dt ?? 0, DS = GEO.ds ?? 0, K2 = GEO.knees ?? 1 /* rook full: thigh and shin longer by this, motors per knee */, Y3 = GEO.order === 'pyr', NEW = GEO.order === 'pry' || Y3, ZA = -.534 - DT - DS, ZT = -.066
export const OFF: V3[] = Y3 ? [[0, .068, GEO.zp], [0, GEO.yr - .068, ZT - GEO.zp], [0, 0, GEO.zr - ZT], [0, GEO.yy - GEO.yr, GEO.zk - DT - GEO.zr], [0, 0, ZA - GEO.zk + DT], [0, 0, 0]] : NEW ? [[0, .068, GEO.zp], [0, GEO.yr - .068, GEO.zr - GEO.zp], [0, GEO.yy - GEO.yr, GEO.zy - GEO.zr], [0, 0, GEO.zk - GEO.zy], [0, 0, ZA - GEO.zk], [0, 0, 0]] : [[0, GEO.yr, GEO.zr], [0, GEO.yy - GEO.yr, GEO.zp - GEO.zr], [0, 0, GEO.zy - GEO.zp], [0, 0, GEO.zk - GEO.zy], [0, 0, ZA - GEO.zk], [0, 0, 0]], AX = (Y3 ? [1, 2, 0, 1, 1, 0] : NEW ? [1, 0, 2, 1, 1, 0] : [0, 1, 2, 1, 1, 0]) as (0 | 1 | 2)[]
const RI = Y3 ? 2 : NEW ? 1 : 0, PI_ = 1 - RI
export const SOLE = .038, FOOT = { x0: -.044, x1: .112, y: .029 }
// link masses and middles: hip arm, upper thigh, yaw motor + lower thigh + knee motor, shin with ankle motors, foot. Drawn metal, motors from the maker's sheets, covers and cables guessed
const LINK: { m: number, c: V3, I: V3 }[] = [...(NEW ? [{ m: 1.09, c: [-.002, (GEO.yr - .068) * .75, (GEO.zr - GEO.zp) * .8] as V3, I: [.002, .002, .001] as V3 }, { m: .35, c: [.03, 0, -.03] as V3, I: [.0004, .0004, .0002] as V3 }] : [{ m: .95, c: [-.012, .024, -.075] as V3, I: [.002, .002, .001] as V3 }, { m: .29, c: [0, -.02, -.03] as V3, I: [.0004, .0004, .0002] as V3 }]), { m: 1.92, c: [0, 0, -.055], I: [.006, .006, .002] } , { m: 1.38, c: [.004, 0, -.11], I: [.006, .006, .001] }, { m: 0, c: [0, 0, 0], I: [0, 0, 0] }, { m: .42, c: [.03, 0, -.024], I: [.0003, .0009, .0009] }]
if (Y3) { LINK[0] = { m: 1.09, c: [-.002, .0075, -.034], I: [.002, .002, .001] }; LINK[1] = { m: .87, c: [.01, 0, -.06], I: [.0012, .0012, .0008] }; LINK[3].c = [.004, 0, -.11 - DS * .5]; LINK[3].m += DS * 1.2; LINK[2] = { m: 1.40 + DT * 1.2, c: [0, 0, -.139 - DT * .7], I: [.004, .004, .0015] } }
const TN06 = [[0, 36], [29.3, 36], [31.4, 33], [36.7, 26], [41.9, 18], [44.8, 10], [45, 0]], TN00 = [[0, 14], [10.5, 14], [15.7, 12], [20.9, 9.5], [26.2, 6.5], [29.5, 4], [31.4, 2], [33, 0]]
const TN = (T: number[][], w: number) => { for (let i = 1; i < T.length; i++) if (w <= T[i][0]) return T[i - 1][1] + (T[i][1] - T[i - 1][1]) * (w - T[i - 1][0]) / (T[i][0] - T[i - 1][0]); return 0 }
const MOT = { RS06: { pk: 36, k: .377, w: 50 }, RS02: { pk: 17, k: .721, w: 43 }, RS00: { pk: 14, k: 1.335, w: 33 } }
export const JN = [...(Y3 ? ['pitch', 'yaw', 'roll'] : NEW ? ['pitch', 'roll', 'yaw'] : ['roll', 'pitch', 'yaw']), 'knee', 'apitch', 'aroll'], LIM = [36, 36, 36, 36 * K2, 26, 29], ETA = .85
export const GAIN = { kz: 1.4, kt: 140, dt: 16, mid: .03, dbl: .06, lift: .05, end: .82, kh: 220, dh: 5, ks: 1.5, up: 1, sm: .5, fx: 0, by: 1 } as { [k: string]: number }
export type Opt = { mu?: number, slope?: number, bumps?: number, seed?: number, extra?: number, T?: number, step?: number, h?: number, vx?: number, vy?: number, wz?: number, push?: { t: number, J: V3 }[], mode?: 'walk' | 'stand' | 'squat' | 'one', maxs?: number, drop?: number, roll?: number, hipgeo?: boolean, limA?: number, vlim?: number /* rad/s, enforced */, depth?: number, noise?: number, delay?: number, ctrl?: number, width?: number, log?: boolean, low?: number, lean?: number, per?: number, hold?: number, one?: boolean, limit?: number, waistMax?: number, g?: { [k: string]: number }, trace?: boolean, cap?: number, vary?: boolean, film?: boolean,
  lim?: number /* hip and knee motors held to this torque */, legs?: boolean /* legs can hit each other */, play?: number /* gear play, degrees */, est?: number /* position, speed and tilt from joint angles and a motion sensor instead of the simulator; 1 = the errors in EST */,
  pre?: { A: number, V: number, every: number, age: number } /* the power board's limit as it would really run: every `every` ms it works out the current from joint readings `age` ms old and scales the commands to at most A amps at V volts */,
  body?: (x: string) => string /* changes the robot's description */, hook?: (h: Hook) => number[][] | null /* for falls: may take over the leg torques; the run then goes on to T */ }
export type Hook = { mj: any, m: any, d: any, t: number, tilt: number, qa: number[][], va: number[][], U: number[][] }
// errors of the estimate, each drawn once per run within +-: joint zero deg, tilt deg, accelerometer m/s2, gyro rad/s, centre of weight m; and noise per reading
const EST = { zero: .3, tilt: .7, acc: .15, gyro: .01, com: .008, accN: .3, gyroN: .02, load: .15 }
const rng = (s: number) => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296 }
// ends of travel, left leg: metal stops, or the software limit where there is none (hip yaw, ankle roll)
const LO = Y3 ? [-120 * D, -45 * D, -24 * D, 2 * D, -45 * D, -20 * D] : [...(NEW ? [-120 * D, -24 * D] : [-24 * D, (GEO.pmax ?? -95) * D]), -45 * D, 2 * D, -45 * D, -20 * D], HI = Y3 ? [50 * D, 45 * D, 48 * D, 124 * D, 35 * D, 20 * D] : [...(NEW ? [50 * D, 48 * D] : [48 * D, 50 * D]), 45 * D, 124 * D, 35 * D, 20 * D]
export const xml = (o: Opt) => {
  const mu = o.mu ?? .8, V = rng((o.seed ?? 1) * 7 + 3), v = (k: number) => o.vary ? 1 + k * (2 * V() - 1) : 1, sh = (k: number) => o.vary ? k * (2 * V() - 1) : 0, g = (t: string) => `<geom contype="1" conaffinity="2" friction="${mu} .01 .001" ${t}/>`, R = rng(o.seed ?? 1)
  // for leg against leg: thigh with its motors, shin with its motors, foot
  const hit = (i: number, s: number) => { const c = `contype="${s > 0 ? 4 : 8}" conaffinity="${s > 0 ? 8 : 4}" friction=".3 .01 .001"`; return i === 2 ? `<geom type="capsule" fromto="0 ${s * .014} ${Y3 ? GEO.zy - GEO.zr : 0} 0 ${s * .014} ${(Y3 ? GEO.zy - GEO.zr : 0) - .12}" size=".04" ${c}/>` : i === 3 ? `<geom type="capsule" fromto="0 ${s * .01} 0 0 ${s * .01} -.16" size=".035" ${c}/>` : i === 5 ? `<geom type="box" pos="${(FOOT.x0 + FOOT.x1) / 2} 0 -.02" size="${(FOOT.x1 - FOOT.x0) / 2} ${FOOT.y} .018" ${c}/>` : '' }
  const leg = (s: number, n: string) => { const go = (i: number): string => { if (i > 5) return ''; const L = LINK[i], p = OFF[i]
      const hp = OFF[1], geo = o.hipgeo && i === 0 ? g(`name="${n}hip" type="capsule" fromto="-.012 ${s * hp[1]} ${hp[2]} .012 ${s * hp[1]} ${hp[2]}" size=".047"`) : o.hipgeo && i === 2 ? g(`name="${n}th" type="capsule" fromto="0 0 0 0 0 ${OFF[3][2] * .6}" size=".048"`) : i === 3 ? g(`name="${n}sh" type="capsule" fromto="0 0 -.03 0 0 -.17" size=".045"`) : i === 5 ? g(`name="${n}foot" type="box" pos="${(FOOT.x0 + FOOT.x1) / 2} 0 -.033" size="${(FOOT.x1 - FOOT.x0) / 2} ${FOOT.y} .005"`) : ''
      const inr = L.m ? `<inertial pos="${L.c[0]} ${s * L.c[1]} ${L.c[2]}" mass="${L.m * v(.1)}" diaginertia="${L.I.join(' ')}"/>` : `<inertial pos="0 0 0" mass=".01" diaginertia=".00002 .00002 .00002"/>`
      return `<body name="${n}${i}" pos="${p[0]} ${s * p[1]} ${p[2]}"><joint name="${n}${JN[i]}" axis="${[0, 1, 2].map(k => +(k === AX[i])).join(' ')}" range="${s < 0 && i === RI ? -HI[i] : LO[i]} ${s < 0 && i === RI ? -LO[i] : HI[i]}" armature="${i < 4 ? .02 : .015}" damping=".1" frictionloss="${(i < 4 ? .4 : .3) * v(.8)}"/>${inr}${geo}${o.legs ? hit(i, s) : ''}${go(i + 1)}</body>` }
    return go(0) }
  const bumps = o.bumps ? Array.from({ length: 160 }, (_, i) => { const h = R() * o.bumps!; return `<geom type="box" pos="${.25 + Math.floor(i / 4) * .12 + .03 * R()} ${((i % 4) - 1.5) * .13} ${h / 2}" size=".05 .055 ${Math.max(h / 2, .0005)}" contype="2" conaffinity="1" friction="${mu} .01 .001"/>` }).join('') : ''
  return `<mujoco><option timestep=".001" integrator="implicitfast" gravity="${G * Math.sin((o.slope ?? 0) * D)} 0 ${-G * Math.cos((o.slope ?? 0) * D)}"/><compiler angle="radian" autolimits="true"/><default><geom solref=".006 1" condim="4"/></default>
 <worldbody><geom name="floor" type="plane" size="50 50 .1" contype="2" conaffinity="1" friction="${mu} .01 .001"/>${bumps}
 <body name="pelvis" pos="0 0 ${.572 + DT + DS}"><freejoint name="root"/><inertial pos="-.008 0 0" mass="${NEW ? 2.6 : 2.65}" diaginertia=".012 .006 .012"/>${g(`name="pel" type="box" pos="0 0 ${NEW ? -.03 : -.02}" size=".045 ${NEW ? .06 : .09} .06"`)}
 <body name="torso"><joint name="waist" axis="0 0 1" armature=".01" damping=".1" frictionloss=".3"/><inertial pos="${-.004 + sh(.012)} ${sh(.008)} ${.19 + sh(.02)}" mass="${5.35 * v(.12) + (o.extra ?? 0)}" diaginertia=".045 .04 .025"/>${g('name="chest" type="box" pos="0 0 .21" size=".06 .09 .12"')}
 <body><geom type="box" pos="0 0 ${.43 - DT - DS}" size=".07 .07 .09" mass="1.9" contype="0" conaffinity="0"/>
 ${[1, -1].map(s => `<geom type="sphere" pos="0 ${s * .06} .271" size=".035" mass=".38" contype="0" conaffinity="0"/><geom type="capsule" fromto="0 ${s * .15} .25 .0 ${s * .16} -.05" size=".03" mass="${3.1 * v(.1)}" contype="0" conaffinity="0"/>`).join('')}</body></body>
 ${leg(1, 'l')}${leg(-1, 'r')}</body></worldbody></mujoco>`
}
// leg posture -> where every joint is and points, in the pelvis frame
const fk = (s: number, q: number[]) => { let p: V3 = [0, 0, 0], R: M3 = [1, 0, 0, 0, 1, 0, 0, 0, 1]; const pos: V3[] = [], ax: V3[] = [], com: V3[] = []
  for (let i = 0; i < 6; i++) { p = add(p, mv(R, [OFF[i][0], s * OFF[i][1], OFF[i][2]])); pos.push(p); ax.push(col(R, AX[i])); R = mm(R, rot(AX[i], q[i])); com.push(add(p, mv(R, [LINK[i].c[0], s * LINK[i].c[1], LINK[i].c[2]]))) }
  return { pos, ax, com, p, R } }
const solve = (A: number[][], b: number[]) => { const n = b.length; for (let i = 0; i < n; i++) { let p = i; for (let j = i + 1; j < n; j++) if (Math.abs(A[j][i]) > Math.abs(A[p][i])) p = j;[A[i], A[p]] = [A[p], A[i]];[b[i], b[p]] = [b[p], b[i]]; for (let j = i + 1; j < n; j++) { const f = A[j][i] / A[i][i]; for (let k = i; k < n; k++) A[j][k] -= f * A[i][k]; b[j] -= f * b[i] } } const x = Array(n).fill(0); for (let i = n - 1; i >= 0; i--) { let v = b[i]; for (let k = i + 1; k < n; k++) v -= A[i][k] * x[k]; x[i] = v / A[i][i] } return x }
// foot pose (ankle position and direction in the pelvis frame) -> joint angles
const ik = (s: number, p: V3, R: M3, q0: number[]) => { let q = [...q0]
  for (let n = 0; n < 12; n++) { const f = fk(s, q), e = sub(p, f.p), E = mm(R, tr(f.R)), w: V3 = [(E[7] - E[5]) / 2, (E[2] - E[6]) / 2, (E[3] - E[1]) / 2], r = [...e, ...mul(w, .2)]
    if (Math.hypot(...r) < 1e-5) break
    const J = f.pos.map((_, i) => [...cross(f.ax[i], sub(f.p, f.pos[i])), ...mul(f.ax[i], .2)]), A = r.map((_, i) => r.map((_, j) => J.reduce((t, c) => t + c[i] * c[j], 0) + (i === j ? 2e-5 : 0))), y = solve(A, [...r])
    q = q.map((v, i) => { const l = s < 0 && i === RI ? -HI[i] : LO[i], h = s < 0 && i === RI ? -LO[i] : HI[i]; return Math.max(l, Math.min(h, v + clip(J[i].reduce((t, c, k) => t + c * y[k], 0), .4))) }) }
  return q }
const yawOf = (R: M3) => Math.atan2(R[3], R[0])
export const run = (o: Opt) => {
  // B: a second set of settings with quicker steps. The walk changes to it for `keep` seconds when the weight's speed changes in a way the steps don't explain (a shove)
  let g_: any = { bob: 0, ...GAIN, ...o.g }; const oB = (o as any).B, gA = g_, gB: any = oB && { bob: 0, ...GAIN, ...oB }
  const m = mj.MjModel.from_xml_string(o.body ? o.body(xml(o)) : xml(o)), d = new mj.MjData(m), id = (t: any, n: string) => mj.mj_name2id(m, t.value ?? t, n), Jt = mj.mjtObj.mjOBJ_JOINT, Bt = mj.mjtObj.mjOBJ_BODY, Gt = mj.mjtObj.mjOBJ_GEOM
  const S = [1, -1], N = ['l', 'r'], qa = N.map(n => JN.map(j => m.jnt_qposadr[id(Jt, n + j)])), va = N.map(n => JN.map(j => m.jnt_dofadr[id(Jt, n + j)])), wq = m.jnt_qposadr[id(Jt, 'waist')], wv = m.jnt_dofadr[id(Jt, 'waist')]
  const torso = id(Bt, 'torso'), feet = N.map(n => id(Gt, n + 'foot')), bodyGeoms = ['pel', 'chest'].map(n => id(Gt, n)), mass = m.body_subtreemass[0], dt = .001, Tc = o.ctrl ?? .01, nc = Math.round(Tc / dt), delay = Math.round((o.delay ?? .01) / dt), R = rng((o.seed ?? 1) + 77), nz = o.noise ?? 1
  let Ts = o.step ?? .4, W = o.width ?? .15, h0 = o.h ?? .545, hot = -9, inB = false, errN = 0, nHot = 0; const hA = h0, T = o.T ?? 12, mode = o.mode ?? 'walk'
  // start: standing, knees bent, on a slope already leaning into it
  const q0 = S.map(s => ik(s, [o.slope ? .5 * Math.tan(o.slope * D) : 0, s * GEO.yy, -(h0 - SOLE)], [1, 0, 0, 0, 1, 0, 0, 0, 1], NEW ? [-.4, 0, 0, .8, -.4, 0] : [0, -.4, 0, .8, -.4, 0])); q0.forEach((q, k) => q.forEach((v, i) => { d.qpos[qa[k][i]] = v })); d.qpos[2] = h0 + (o.drop ?? 0) + .078 * Math.abs(Math.sin((o.roll ?? 0) * D)); if (o.roll) { d.qpos[3] = Math.cos(o.roll * D / 2); d.qpos[4] = Math.sin(o.roll * D / 2) } mj.mj_forward(m, d)
  const PL = (o.play ?? 0) * D, was = [0, 1].map(() => Array(6).fill(1)) // which way each gear is pressed
  type Sen = { p: V3, v: V3, R: M3, w: V3, q: number[][], dq: number[][], c: V3, cv: V3, f: number[], wq: number, wdq: number, tR: M3 }
  let lastc: V3 | null = null, cvf: V3 = [0, 0, 0]
  const sense = (): Sen => { const X = d.xmat, b = 9 * id(Bt, 'pelvis'), Rm = Array.from({ length: 9 }, (_, i) => X[b + i]), t = 9 * torso, n = (k: number) => nz * k * (R() + R() - 1)
    const tilt = mm(rot(0, n(.004)), rot(1, n(.004))), w = mv(Rm, [d.qvel[3] + n(.03), d.qvel[4] + n(.03), d.qvel[5] + n(.03)]), P: V3 = [d.qpos[0], d.qpos[1], d.qpos[2]], v: V3 = [d.qvel[0] + n(.03), d.qvel[1] + n(.03), d.qvel[2] + n(.02)]
    const c: V3 = [d.subtree_com[0] + n(.002), d.subtree_com[1] + n(.002), d.subtree_com[2]], cv: V3 = [d.subtree_linvel?.[0] ?? 0, 0, 0]; void cv
    return { p: P, v, R: mm(tilt, Rm), w, q: qa.map(a => a.map(i => d.qpos[i])), dq: va.map(a => a.map(i => d.qvel[i])), c, cv: [cvf[0] + n(.03), cvf[1] + n(.03), cvf[2]], f: load2(), wq: d.qpos[wq], wdq: d.qvel[wv], tR: Array.from({ length: 9 }, (_, i) => X[t + i]) } }
  // what a robot really has: joint angles with a zero error and play, a motion sensor with bias, contact guessed from the leg motors
  const Re = rng((o.seed ?? 1) * 13 + 5), E1 = o.est ?? 0, bi = (k: number) => E1 * k * (2 * Re() - 1), B = { q: [0, 1].map(() => Array.from({ length: 6 }, () => bi(EST.zero * D))), t: [bi(EST.tilt * D), bi(EST.tilt * D)], a: [bi(EST.acc), bi(EST.acc), bi(EST.acc)] as V3, w: [bi(EST.gyro), bi(EST.gyro), bi(EST.gyro)] as V3, c: [bi(EST.com), bi(EST.com), 0] as V3, f: [1 + bi(EST.load), 1 + bi(EST.load)] }
  const es = { p: [0, 0, h0] as V3, v: [0, 0, 0] as V3, a: [null, null] as (V3 | null)[] }
  const guess = (s: Sen): Sen => { const n = (k: number) => E1 * k * (R() + R() - 1), Rt: M3 = Array.from({ length: 9 }, (_, i) => d.xmat[9 * id(Bt, 'pelvis') + i]), RE = mm(mm(rot(0, B.t[0] + n(.002)), rot(1, B.t[1] + n(.002))), Rt), w = add(add(mv(Rt, [d.qvel[3], d.qvel[4], d.qvel[5]]), B.w), [n(EST.gyroN), n(EST.gyroN), n(EST.gyroN)])
    const q = s.q.map((a, i) => a.map((v, j) => v + B.q[i][j] + PL / 2 * was[i][j])), f = s.f.map((v, i) => Math.max(0, v * B.f[i] + n(12))), acc = add(add([d.qacc[0], d.qacc[1], d.qacc[2]], B.a), [n(EST.accN), n(EST.accN), n(EST.accN)])
    es.v = add(es.v, mul(acc, dt)); es.p = add(es.p, mul(es.v, dt)); const sum = f[0] + f[1]
    for (const i of [0, 1]) { const F = fk(S[i], q[i]), r = mv(RE, F.p); if (f[i] < 30) { es.a[i] = null; continue } if (!es.a[i]) es.a[i] = add(es.p, r)
      let vk = mul(cross(w, r), -1); for (let j = 0; j < 6; j++) vk = sub(vk, mul(mv(RE, cross(F.ax[j], sub(F.p, F.pos[j]))), s.dq[i][j])); const k = f[i] / sum; es.v = add(es.v, mul(sub(vk, es.v), 25 * dt * k)); es.p = add(es.p, mul(sub(sub(es.a[i]!, r), es.p), 25 * dt * k)) }
    const rel: V3 = [d.subtree_com[0] - d.qpos[0], d.subtree_com[1] - d.qpos[1], d.subtree_com[2] - d.qpos[2]], c = add(es.p, mv(RE, add(mv(tr(Rt), rel), B.c))), cv = add(es.v, [cvf[0] - d.qvel[0], cvf[1] - d.qvel[1], cvf[2] - d.qvel[2]])
    return { ...s, p: es.p, v: es.v, R: RE, w, q, f, c, cv } }
  const load2 = () => { const F = [0, 0], con = d.contact, f = new mj.DoubleBuffer(6); for (let i = 0; i < d.ncon; i++) { const k = con.get(i), a = k.geom1, b = k.geom2; k.delete(); for (const s of [0, 1]) if (a === feet[s] || b === feet[s]) { mj.mj_contactForce(m, d, i, f); F[s] += f.GetView()[0] } } f.delete(); return F }
  const hist: Sen[] = [], KP = [0, 0].map(() => Array(6).fill(0)), KD = [0, 0].map(() => Array(6).fill(1)), QD = q0.map(q => [...q]), VD = [0, 0].map(() => Array(6).fill(0)), TF = [0, 0].map(() => Array(6).fill(0)); let wT = 0
  let d0 = [0, 0] // floor height under each foot
  let Tl = .95 * Ts // how long steps really take, learned while walking
  // gait
  let st = 0, t0 = mode === 'walk' || mode === 'one' ? 1.2 : 1e9, phase: 'stand' | 'step' = 'stand', lift: V3 = [0, 0, 0], goal: V3 = [0, 0, 0], anchor: V3[] = [], steps = 0, yawRef = 0, swq = [...q0[1]], lateDrop = 0, prevGoal: V3 | null = null, lastTd = 0
  const rec: { P: number, leg: number[], tq: number[], waist: number, regen: number }[] = [], peak = Array(6).fill(0), sq = Array(6).fill(0), maxW = Array(6).fill(0); const tqAll: Float32Array[] = Array.from({ length: 6 }, () => new Float32Array(2 * Math.ceil(T / dt) + 4)), wAll = Array.from({ length: 6 }, () => new Float32Array(2 * Math.ceil(T / dt) + 4)); let qmax = 0; let waistPk = 0, waistSq = 0, fall: number | null = null, n = 0, tiltMax = 0, stumble = 0, satT = 0, minStep = 9, tr2: string[] = [], capHit = 0, scale = 1; const old: { q: number[][], w: number[][] }[] = []; const film: number[][] = [], ph = new Float32Array(2 * Math.ceil(T / dt) + 4), px = new Float32Array(Math.ceil(T / dt) + 4), kq = new Float32Array(2 * Math.ceil(T / dt) + 4)
  const watts = (u: number[], ws: number[]) => u.reduce((sum, t, j) => { const w = ws[j], pm = t * w; let heat = j < 4 ? MOT.RS06.k * t ** 2 : 0; if (j > 3) { const a = t / LIM[j] * 14; heat = 2 * MOT.RS00.k * a * a } return sum + (pm > 0 ? pm / ETA : pm * ETA) + heat }, 0)
  const LM = LIM.map((l, j) => Math.min(l * (o.vary ? .9 : 1), j < 4 ? (o.lim ?? 99) * (j === 3 ? K2 : 1) : 99)), flip = [0, 1].map(() => Array(6).fill(0))
  const pushes = (o.push ?? []).map(p => ({ ...p })), cmd = { x: 0, y: 0, w: 0 }; let pv: V3 | null = null, zl: V3 = [0, 0, 0], rs: V3 = [0, 0, 0], trim = 0, tp: V3 = [0, 0, 0], tt = 0
  for (let k = 0; k * dt < T; k++) { const t = k * dt
    const cn: V3 = [d.subtree_com[0], d.subtree_com[1], d.subtree_com[2]]; if (lastc) { const a = .08; cvf = cvf.map((v, i) => v + a * ((cn[i] - lastc![i]) / dt - v)) as V3 } lastc = cn
    hist.push(o.est ? guess(sense()) : sense()); if (hist.length > delay + 1) hist.shift()
    // sl: on a slope the weight pulls sideways too. The robot knows it from its tilt sensor and its flat feet
    if (k % nc === 0) { const x = hist[0], up = (delay * dt + Tc / 2) * g_.up, om = Math.sqrt(G / Math.max(.3, x.c[2] - Math.min(d0[0], d0[1]))), c = add(x.c, mul(x.cv, up)), sl = Math.tan((o.slope ?? 0) * D) * (x.c[2] - Math.min(d0[0], d0[1])), xi: V3 = [c[0] + sl + x.cv[0] / om, c[1] + x.cv[1] / om, 0], pp = add(x.p, mul(x.v, up)), yaw = yawOf(x.R)
      const Rp = mm([1, -x.w[2] * up, x.w[1] * up, x.w[2] * up, 1, -x.w[0] * up, -x.w[1] * up, x.w[0] * up, 1], x.R)
      const F = S.map((s, i) => fk(s, x.q[i])), ank = F.map(f => add(x.p, mv(x.R, f.p))), cy = Math.cos(yawRef), sy = Math.sin(yawRef), H = (v: V3): V3 => [cy * v[0] - sy * v[1], sy * v[0] + cy * v[1], v[2]], Hi = (v: V3): V3 => [cy * v[0] + sy * v[1], -sy * v[0] + cy * v[1], v[2]]
      const ramp = (a: number, b: number, r: number) => a + clip(b - a, r); if (phase === 'step') { cmd.x = inB ? ramp(cmd.x, oB.vx ?? .35, 2 * Tc) : ramp(cmd.x, (o.vx ?? 0) + trim, .4 * Tc); cmd.y = ramp(cmd.y, o.vy ?? 0, .3 * Tc); cmd.w = ramp(cmd.w, o.wz ?? 0, .6 * Tc); yawRef += cmd.w * Tc }
      d0 = ank.map(a => a[2] - SOLE)
      { const dv: V3 = pv ? [x.cv[0] - pv[0] - om * om * (x.c[0] - zl[0]) * Tc, x.cv[1] - pv[1] - om * om * (x.c[1] - zl[1]) * Tc, 0] : [0, 0, 0]; pv = x.cv; const k9 = 1 - Tc / .08; rs = [rs[0] * k9 + dv[0], rs[1] * k9 + dv[1], 0]; const el = t - t0 < .1, yy = rs[1] * (st === 0 ? 1 : -1); errN = phase === 'step' && steps > 0 ? Math.max(((el ? -.114 : -.012) - rs[0]) / (el ? .21 : .125), Math.abs(yy - (el ? -.04 : .011)) / (el ? .1 : .085)) : 0 }
      if (oB) { if (phase === 'step' && steps > 1 && errN > (oB.th ?? 1)) hot = t
        const want = t - hot < (oB.keep ?? 1.5); if (want !== inB) { inB = want; nHot += +want; const T2 = want ? oB.step : o.step!; t0 = t - (t - t0) * T2 / Ts; Tl *= T2 / Ts; Ts = T2; W = want ? oB.width : o.width!; g_ = want ? gB : gA; prevGoal = null }
        h0 += clip((inB ? oB.h : hA) - h0, .08 * Tc) }
      let leanNow = 0; let share = [.5, .5], zmp: V3[], hz = h0
      const ground = Math.min(...ank.map(a => a[2])) - SOLE
      if (phase === 'stand' && t >= t0) { // shift the weight over the left foot, then lift the right one
        const u = (t - t0) / (mode === 'one' ? 2 : .5); if (u >= 1) { phase = 'step'; st = 0; t0 = t; lift = ank[1]; prevGoal = null; anchor = ank.map(a => [...a] as V3); steps = 0; swq = [...x.q[1]] } }
      const inFoot = (i: number, p: V3): V3 => { const l = Hi(sub(p, ank[i])); return add([ank[i][0], ank[i][1], 0], H([clip(l[0], FOOT.x0 + .012, FOOT.x1 - .018), clip(l[1], -(FOOT.y - .007), FOOT.y - .007), 0])) }
      let stance: number[]
      if (phase === 'stand') { let mid = mul(add(ank[0], ank[1]), .5); if (mode === 'squat') { const per = o.per ?? 4, a = clip((t - 1) / per, 0, 1) * 2 * Math.PI, dn = t > 1 ? (1 - Math.cos(a)) / 2 : 0; hz = h0 - (h0 - (o.low ?? .4)) * dn; leanNow = (o.lean ?? 0) * D * Math.pow(dn, +(process.env.LE ?? 1)) }
        const lean = t >= t0 ? (t - t0) / (mode === 'one' ? 2 : .5) : 0, ref: V3 = add(mid, H([g_.mid, mode === 'one' ? Math.min(1, lean * 1.25) * GEO.yy : lean * .5 * .52 * W * (st === 0 ? 1 : 1), 0])), tgt: V3 = [ref[0] + 2.2 * (xi[0] - ref[0]), ref[1] + 2.2 * (xi[1] - ref[1]), 0]
        // split between both feet by where the pressure point should be sideways
        const a = Hi(sub(ank[0], ank[1])), l = Hi(sub(tgt, ank[1])); const w = clip(l[1] / a[1], .02, .98); share = [w, 1 - w]; const e = l[0] - w * a[0]; zmp = [0, 1].map(i => inFoot(i, add(ank[i], H([e, 0, 0])))); stance = [0, 1] }
      else { const sw = 1 - st, s = S[st], tau = t - t0, E = Math.exp(om * Tl), rest = Math.max(0, Tl - tau), L = cmd.x * Tl, by0 = g_.by * W / (E + 1), sway = cmd.y * Tl
        // where the weight's path should be now, seen from the stance ankle's working point; side: inward
        const foot0 = add(ank[st], H([g_.mid, 0, 0])), nom: V3 = [L / (E - 1) * Math.exp(om * tau), -s * by0 * Math.exp(om * tau) + sway / (E - 1) * Math.exp(om * tau), 0], er = mode === 'one' ? Hi(sub(xi, foot0)) : sub(Hi(sub(xi, foot0)), nom), kz = mode === 'one' ? 2.2 : g_.kz
        const want = add(foot0, H([kz * er[0], kz * er[1], 0])), z = inFoot(st, want)
        const dbl = steps > 0 ? clip(tau / g_.dbl, 0, 1) : 1; stance = dbl < 1 ? [0, 1] : [st]; share = st === 0 ? [dbl, 1 - dbl] : [1 - dbl, dbl]; zmp = [z, z]; zmp[sw] = inFoot(sw, z)
        hz = h0 + g_.bob * Math.sin(Math.PI * clip(tau / Tl, 0, 1)); if (mode === 'walk') leanNow = g_.ln ?? 0; if (mode === 'one') { const a = clip((tau - 1.5) / (o.per ?? 4), 0, 1) * 2 * Math.PI, dn = (1 - Math.cos(a)) / 2; hz = h0 - (o.depth ?? 0) * dn; leanNow = (o.lean ?? 0) * D * Math.pow(dn, +(process.env.LE ?? 1)) }
        // next step: from where the weight will be when this one ends
        const xe = add(z, mul(sub(xi, z), Math.exp(om * rest))), b = H([L / (E - 1), -(-s) * by0 + sway / (E - 1), 0]); let g = sub([xe[0], xe[1], 0], add(b, H([g_.mid, 0, 0])))
        const rel = Hi(sub(g, ank[st])); rel[0] = clip(rel[0], -(o.maxs ?? .34) + .06, o.maxs ?? .34); const side = -s * rel[1]; rel[1] = -s * clip(side, .098, .30); g = add(ank[st], H([rel[0], rel[1], 0])); if (tau < .8 * Ts || !prevGoal) goal = prevGoal ? add(prevGoal, mul(sub(g, prevGoal), g_.sm)) : g; prevGoal = goal
        const one = mode === 'one'; const landed = !one && tau > .55 * Ts && x.f[sw] > 40
        const u = (q: number) => clip((q - .05) / (g_.end * Ts - .05 + .0001), 0, 1), path = (q: number): V3 => { if (one) { const b = clip(q / 1, 0, 1), c = b * b * (3 - 2 * b); return [lift[0] - .0 * c, lift[1], lift[2] + .07 * c] } const a = u(q), e = (1 - (g_.cu ?? 0)) * a * a * a * (10 - 15 * a + 6 * a * a) + (g_.cu ?? 0) * a * a * (3 - 2 * a), gz = ank[st][2], late = Math.max(0, q - Ts * .97), up2 = g_.lift * Math.sin(Math.PI * Math.min(1, a) ** (g_.fe ?? 1)); return [lift[0] + (goal[0] - lift[0]) * e, lift[1] + (goal[1] - lift[1]) * e, lift[2] + (gz - lift[2]) * e + up2 - .35 * late] }
        if (tau > .04 || steps === 0) { const Rf = mm(tr(Rp), rot(2, yawRef)), q1 = ik(S[sw], mv(tr(Rp), sub(path(tau + Tc / 2), pp)), Rf, swq), p2 = add(pp, mul(x.v, Tc)), q2 = ik(S[sw], mv(tr(Rp), sub(path(tau + 1.5 * Tc), p2)), Rf, q1); swq = q1; for (let i = 0; i < 6; i++) { QD[sw][i] = q1[i]; VD[sw][i] = clip((q2[i] - q1[i]) / Tc, (o as any).vmax ?? 12) } }
        if (landed || !one && tau > Ts + .12) { steps++; if (g_.ti && steps > 2 && t - hot > 3) { const v = Hi(sub(x.p, tp))[0] / Math.max(.05, t - tt); trim = clip(trim + g_.ti * ((o.vx ?? 0) - v), -.3, .8) } tp = x.p; tt = t; Tl += .25 * (clip(tau, .7 * Ts, 1.1 * Ts) - Tl); minStep = Math.min(minStep, Math.abs(Hi(sub(ank[sw], ank[st]))[1])); st = sw; t0 = t; lift = ank[1 - st]; prevGoal = null; swq = [...x.q[1 - st]]; lastTd = t; if (mode === 'walk' && o.log) tr2.push(`${t.toFixed(2)} step ${steps} ${N[st]} at ${Hi(ank[st]).map(v => v.toFixed(3)).join(' ')} v ${Hi(x.cv).map(v => v.toFixed(2)).join(' ')}`) } }
      // whole-body push: toward height hz, upright, and with the pressure point where it should be
      const z = zmp.reduce((a, p, i) => add(a, mul(p, share[i])), [0, 0, 0] as V3), Fz = clip(mass * (G + (g_.kv ?? 60) * (hz + ground - pp[2]) - (g_.dv ?? 12) * x.v[2]), .35 * mass * G, 1.7 * mass * G), hc = c[2] - ground
      const Rt = mm(tr(mm(rot(2, yawRef), rot(1, leanNow))), Rp), tiltE: V3 = [(Rt[7] - Rt[5]) / 2, (Rt[2] - Rt[6]) / 2, (Rt[3] - Rt[1]) / 2], M = add(mul(H(tiltE), -g_.kt), mul(x.w, -g_.dt)), Fh = H(((): V3 => { const l = Hi([Fz * (c[0] - z[0]) / hc - M[1] / hc, Fz * (c[1] - z[1]) / hc + M[0] / hc, 0]); return l })())
      zl = z; const lim = .6 * (o.mu ?? .8) * Fz, k0 = Math.min(1, lim / Math.max(1e-6, Math.hypot(Fh[0], Fh[1]))), Ft: V3 = [Fh[0] * k0, Fh[1] * k0, Fz], Mz = clip(M[2] * (g_.yw ?? 1), 6)
      for (const i of [0, 1]) { const on = stance.includes(i) && share[i] > .02, f = F[i]
        for (let j = 0; j < 6; j++) { const a = mv(x.R, f.ax[j]), r = add(x.p, mv(x.R, f.pos[j])); let tq = 0
          if (on) { const p: V3 = [zmp[i][0], zmp[i][1], ank[i][2] - SOLE]; tq -= dot(a, cross(sub(p, r), mul(Ft, share[i]))) + a[2] * Mz * share[i] }
          for (let l = j; l < 6; l++) tq -= dot(a, cross(sub(add(x.p, mv(x.R, f.com[l])), r), [0, 0, -LINK[l].m * G]))
          const light = on ? clip(1 - x.f[i] / (.25 * mass * G * share[i]), 0, 1) : 0
          if (on && j > 3) { const flat = mm(tr(mm(x.R, f.R)), rot(2, yawRef)), e = j === 4 ? (flat[2] - flat[6]) / 2 : (flat[7] - flat[5]) / 2; TF[i][j] = tq * (1 - light); QD[i][j] = x.q[i][j] + e; VD[i][j] = 0; KP[i][j] = light * .27 * g_.kh; KD[i][j] = .4 * g_.ks + light * .24 * g_.dh; continue }
          TF[i][j] = tq; if (on) { KP[i][j] = 0; KD[i][j] = (j < 4 ? 1 : .4) * g_.ks; VD[i][j] = x.dq[i][j] * (g_.vd ?? .7) } else { KP[i][j] = (Y3 ? [1, .55, 1, 1, .27, .27] : [1, 1, .55, 1, .27, .27])[j] * g_.kh; KD[i][j] = (Y3 ? [1, .6, 1, 1, .24, .24] : [1, 1, .6, 1, .24, .24])[j] * g_.dh } } }
      if (Math.acos(clip(x.tR[8], 1)) / D > 50 || x.p[2] < .22) { fall ??= t; if (!o.hook && !(o as any).stepper) break } }
    if (o.pre) { old.push({ q: qa.map(a => a.map(i => d.qpos[i])), w: va.map(a => a.map(i => d.qvel[i])) }); if (old.length > o.pre.age + 1) old.shift()
      if (k % o.pre.every === 0) { const x = old[0], raw = [0, 1].map(i => TF[i].map((f, j) => f + KP[i][j] * (QD[i][j] - x.q[i][j]) + KD[i][j] * (VD[i][j] - x.w[i][j])))
        const need = (s: number) => raw.reduce((a, u, i) => a + watts(u.map((v, j) => clip(s * v, LM[j])), x.w[i]), 120 + MOT.RS02.k * wT * wT + Math.abs(wT * d.qvel[wv]) / ETA)
        let a = 0, b = 1; if (need(1) > o.pre.A * o.pre.V) { for (let q = 0; q < 14; q++) { const c = (a + b) / 2; if (need(c) > o.pre.A * o.pre.V) b = c; else a = c } scale = a; capHit += o.pre.every * dt } else scale = 1 } }
    // drives, 1 kHz
    let P = 0, Pr = 0; const leg = [0, 0], tqs: number[] = []
    const power = (u: number[], i: number) => watts(u, va[i].map(a => d.qvel[a]))
    const U = [0, 1].map(i => { const u = TF[i].map((f, j) => clip(scale * (f + KP[i][j] * (QD[i][j] - d.qpos[qa[i][j]]) + KD[i][j] * (VD[i][j] - d.qvel[va[i][j]])), LM[j]))
      for (let j = 0; j < 6; j++) { const w = d.qvel[va[i][j]], w0 = j < 4 ? MOT.RS06.w : MOT.RS00.w
        if (!o.vlim) { if (u[j] * w > 0) u[j] = clip(u[j], LM[j] * clip(2.5 * (1 - Math.abs(w) / w0), 0, 1)); continue }
        // RobStride's T-N curves (48 V) moved to 42 V, and the program's speed limit: no push above it, brake back to it
        const a = Math.abs(w), top = TN(j < 4 ? TN06 : TN00, a * 48 / 42) * (j < 3 ? 1 : j === 3 ? K2 : LIM[j] / 14)
        if (u[j] * w > 0) u[j] = clip(u[j], Math.min(LM[j], top) * clip((o.vlim - a) / (.1 * o.vlim), 0, 1))
        if (a > o.vlim) u[j] = clip(u[j] - Math.sign(w) * 8 * (a - o.vlim), LM[j]) }
      const over = Math.abs(u[4]) / LIM[4] + Math.abs(u[5]) / LIM[5]; if (over > 1) { u[4] /= over; u[5] /= over } return u })
    // gear play: when the torque changes direction, the motor first crosses the gap and nothing arrives
    if (PL) for (const i of [0, 1]) for (let j = 0; j < 6; j++) { const sg = Math.sign(U[i][j]) || 1; if (sg !== was[i][j]) { was[i][j] = sg; flip[i][j] = clip(Math.sqrt(2 * PL * (j < 4 ? .02 : .015) / Math.max(.5, Math.abs(U[i][j]))), 0, .02) } if (flip[i][j] > 0) { flip[i][j] -= dt; U[i][j] = 0 } }
    wT = clip(-120 * d.qpos[wq] - 5 * d.qvel[wv], o.waistMax ?? 17)
    const ww = wT * d.qvel[wv], Pw = (ww > 0 ? ww / ETA : ww * ETA) + MOT.RS02.k * wT * wT
    // the cap: all leg torques go down together until the pack gives no more than this many amps at 44 V
    if (o.cap) for (let q = 0; q < 8; q++) { const p = power(U[0], 0) + power(U[1], 1) + Pw + 120; if (p <= o.cap * 44) break; capHit += q ? 0 : dt; for (const u of U) for (let j = 0; j < 6; j++) u[j] *= Math.max(.7, Math.sqrt(o.cap * 44 / p)) }
    const own = o.hook?.({ mj, m, d, t, tilt: Math.acos(clip(d.xmat[9 * torso + 8], 1)) / D, qa, va, U }); if (own) own.forEach((u, i) => { U[i] = u })
    for (const i of [0, 1]) { const u = U[i]; leg[i] = power(u, i)
      for (let j = 0; j < 6; j++) { d.qfrc_applied[va[i][j]] = u[j]; peak[j] = Math.max(peak[j], Math.abs(u[j])); tqAll[j][2 * k + i] = u[j]; wAll[j][2 * k + i] = d.qvel[va[i][j]]; if (j === 3) qmax = Math.max(qmax, d.qpos[qa[i][3]]); sq[j] += u[j] ** 2; maxW[j] = Math.max(maxW[j], Math.abs(d.qvel[va[i][j]])); if (Math.abs(u[j]) > .99 * LM[j]) satT += dt; tqs.push(u[j]) } }
    ph[2 * k] = phase === 'step' ? 1 + st : 0; ph[2 * k + 1] = t - t0; px[k] = d.qpos[0]; kq[2 * k] = d.qpos[qa[0][3]]; kq[2 * k + 1] = d.qpos[qa[1][3]];
    d.qfrc_applied[wv] = wT; waistPk = Math.max(waistPk, Math.abs(wT)); waistSq += wT * wT
    P = leg[0] + leg[1] + Pw; Pr = P; n++
    if (k % 1 === 0) rec.push({ P: P + 120, leg, tq: tqs, waist: wT, regen: Pr })
    for (const p of pushes) { const on = t >= p.t && t < p.t + .1; for (let a = 0; a < 3; a++) d.xfrc_applied[6 * torso + a] = on ? p.J[a] / .1 : (t < p.t || t > p.t + .11 ? d.xfrc_applied[6 * torso + a] * (pushes.length > 1 ? 1 : 0) : 0) }
    if (pushes.length > 1) { const act = pushes.find(p => t >= p.t && t < p.t + .1); for (let a = 0; a < 3; a++) d.xfrc_applied[6 * torso + a] = act ? act.J[a] / .1 : 0 }
    if (o.film && k % 33 === 0) film.push(Array.from({ length: 7 }, (_, i) => d.qpos[i]).concat([d.qpos[wq]], ...qa.map(a => a.map(i => d.qpos[i])), d.xpos[3 * torso] * 0))
    if ((o as any).stepper) (o as any).stepper({ mj, m, d, t, k, qa, va, wv, torso, tilt: Math.acos(clip(d.xmat[9 * torso + 8], 1)) / D }); else mj.mj_step(m, d); tiltMax = Math.max(tiltMax, Math.acos(clip(d.xmat[9 * torso + 8], 1)) / D)
  }
  const r = { kq, nHot, ph, px, tqAll, wAll, n, qmax, fall, steps, dist: Math.hypot(d.qpos[0], d.qpos[1]), x: d.qpos[0], y: d.qpos[1], z: d.qpos[2], mass, tiltMax, peak, rms: sq.map(v => Math.sqrt(v / n / 2)), maxW, waistPk, waistRms: Math.sqrt(waistSq / n), satT, rec, minStep, capHit, film, tr: tr2 }; d.delete(); m.delete(); return r
}
// current from the pack at V volts, 5 ms average: peaks above `lim`, how long, how close together
export const amps = (rec: { P: number }[], V = 44, lim = 28) => { const w = 5, a: number[] = []; let s = 0; rec.forEach((r, i) => { s += Math.max(r.P, 0); if (i >= w) s -= Math.max(rec[i - w].P, 0); a.push(s / Math.min(i + 1, w) / V) })
  const ev: { t: number, len: number }[] = []; let on = -1; a.forEach((v, i) => { if (v > lim && on < 0) on = i; if (v <= lim && on >= 0) { ev.push({ t: on / 1e3, len: (i - on) / 1e3 }); on = -1 } }); return { max: Math.max(...a), mean: a.reduce((x, y) => x + y, 0) / a.length, ev, a } }
if (process.argv[1]?.endsWith('walk.ts')) { const o: Opt = JSON.parse(process.argv[2] ?? '{}'), t = Date.now(), r = run(o), A = amps(r.rec); r.tr.slice(0, +(process.env.LINES ?? 200)).forEach(l => console.log(l))
  console.log(JSON.stringify(o), r.fall === null ? 'STANDS' : 'FALLS at ' + r.fall.toFixed(2), 'steps', r.steps, 'x', r.x.toFixed(2), 'y', r.y.toFixed(2), 'z', r.z.toFixed(3), 'kg', r.mass.toFixed(1), 'tilt', r.tiltMax.toFixed(0), '\n peak', r.peak.map(v => v.toFixed(0)).join(' '), 'rms', r.rms.map(v => v.toFixed(1)).join(' '), 'speed', r.maxW.map(v => v.toFixed(0)).join(' '), 'at limit', r.satT.toFixed(2) + 's', 'waist', r.waistPk.toFixed(1), r.waistRms.toFixed(1), '\n amps mean', A.mean.toFixed(1), 'max', A.max.toFixed(1), 'over 28:', A.ev.length, 'longest', Math.max(0, ...A.ev.map(e => e.len)).toFixed(3), ((Date.now() - t) / 1e3).toFixed(0) + 's') }
