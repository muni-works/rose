// The simulated mini for getup.ts, push.ts and headstop.ts: model, random starts, one run from standing to the end, and the sitting rules.
//
// One run:
//   1. squat down with the stored movement, power off 0.4 s after it ends
//   2. optional push on the sitting robot (start.push)
//   3. optional rise (start.rise) with nerv's current limits
//   4. optional head stop during the rise (start.rise.stop): brake, back down the same path, power off again
// Lengths in m, angles in rad inside, degrees in every input and result. x forward, y to the robot's left, z up.
import { FIXED_ARM, SHAPE, STEP_HEIGHT, mj, xml, table } from './sink.ts'

const DEG = Math.PI / 180
const OBJ = mj.mjtObj
const NBIAS = mj.mjNBIAS
const GRAVITY = 9.81
const TICK = 0.005 // nerv's control step, s
const GAP = 0.02 // length of the one gap in the sensor data, s
const LEG_JOINTS = ['roll', 'pitch', 'yaw', 'knee', 'apitch', 'aroll']
const SIDEWAYS = ['lroll', 'rroll', 'laroll', 'raroll']
const jointNames = (arm) => ['waist', ...['l', 'r'].flatMap((side) => [...LEG_JOINTS, ...arm].map((joint) => side + joint))]

const idOf = (model, type, name) => mj.mj_name2id(model, type.value ?? type, name)
const clamp = (x, low, high) => Math.max(low, Math.min(high, x))
const smooth = (t) => {
  const u = clamp(t, 0, 1)
  return u * u * (3 - 2 * u)
}
const smoother = (t) => {
  const u = clamp(t, 0, 1)
  return u * u * u * (10 - 15 * u + 6 * u * u)
}

const isAnkle = (name) => /apitch|aroll/.test(name)
const isArm = (name) => /j1|j2|j4/.test(name)
const kindOf = (name) => {
  if (isArm(name)) return name.slice(1)
  if (name === 'waist') return 'waist'
  if (/roll|yaw/.test(name)) return 'straight'
  if (name.endsWith('apitch')) return 'ankle'
  return name.endsWith('knee') ? 'knee' : 'hip'
}

// ---- the stored movement down ----
// Knee angles are evenly spread; hip and ankle follow so that the weight stays over the foot.
const STOPS = { ankle: 45, knee: 124, hip: +(process.env.HIP ?? 99) }
const SQUAT_TIME = 2.8
const BALANCE_FADES_FROM = 2.4
const HOLD_AFTER_SQUAT = 0.4
const SQUAT_GAIN = { angle: 0.5, rate: 0.1 } // ankle correction from the tilt sensor
const ANKLE_TORQUE = 19.5 // N.m, pitch or roll
const LEG_TORQUE = 36 // N.m, hip and knee

const storedRows = () => {
  const rows = []
  for (let i = 1; i <= 6; i++) {
    const knee = 25 + (i / 7) * 85
    const pose = table(knee, { x: 0.03 })
    rows.push([(SQUAT_TIME * i) / 7, pose.h / DEG, knee, pose.a / DEG])
  }
  rows.push([SQUAT_TIME, -(STOPS.hip - 1), STOPS.knee - 1, -(STOPS.ankle - 1)])
  return rows
}

// ---- the path up: hip, knee and ankle for a knee angle in degrees ----
const RISE_FROM = 118
const RISE_TO = 25
const pathCache = {}
const riseDefault = 0.036
const pathPose = (knee) => {
  const at = (whole) => (pathCache[whole] ??= table(whole, { x: riseDefault }))
  const below = Math.floor(knee)
  const p = at(below)
  const q = at(below + 1)
  const u = knee - below
  return { h: p.h + (q.h - p.h) * u, k: p.k + (q.k - p.k) * u, a: p.a + (q.a - p.a) * u }
}

// Knee angle over time while rising. With a head stop: brake, wait, and go back down to where the rise began.
const risePlan = (rise) => {
  const up = (t) => RISE_FROM + (RISE_TO - RISE_FROM) * smoother(t / rise.T)
  if (!rise.stop) return { knee: up, back: () => 0 }
  const { at, brake = 0.3, slowest = 2.8, shortest = 1.2, hold = 0.4 } = rise.stop
  const eps = 1e-3
  const tStop = at * rise.T
  const kneeAtStop = up(tStop)
  const speed = (up(tStop + eps) - up(tStop - eps)) / 2 / eps
  const top = kneeAtStop + (speed * brake) / 2
  const downTime = Math.max(shortest, (slowest * (RISE_FROM - top)) / (RISE_FROM - RISE_TO))
  const tTurn = tStop + brake
  const tDown = tTurn + downTime
  const blend = Math.min(0.8, downTime)
  const knee = (t) => {
    if (t < tStop) return up(t)
    if (t < tTurn) return kneeAtStop + speed * (t - tStop - (t - tStop) ** 2 / 2 / brake)
    return top + (RISE_FROM - top) * smoother((t - tTurn) / downTime)
  }
  const plan = { knee, top, powerOff: tDown + hold, back: (t) => smooth((t - (tDown - blend)) / blend) }
  return rise.stop.wrong ? afterWrongCommands(rise, plan, tStop, kneeAtStop) : plan
}

// The head sends wrong joint angles for a while before it goes silent: rise.stop.wrong = { s: 0.05, offset: { lknee: 20, ... } } in degrees,
// or { s, zero: true } for all joints at 0. nerv then can't trust the path any more. It starts from the joint angles it measures.
const afterWrongCommands = (rise, plan, tStop, kneeAtStop) => {
  const { slowest = 2.8, shortest = 1.2, hold = 0.4, wrong } = rise.stop
  const settle = 0.3 // s, over which the difference between the measured pose and the path fades
  plan.tTakeOver = tStop + wrong.s
  plan.knee = (t) => (t < tStop ? RISE_FROM + (RISE_TO - RISE_FROM) * smoother(t / rise.T) : kneeAtStop)
  plan.back = () => 0
  plan.wrongNow = (t) => t >= tStop && t < plan.tTakeOver
  plan.takeOver = (t, measuredKnee) => {
    const top = clamp(measuredKnee, RISE_TO, RISE_FROM)
    const downTime = Math.max(shortest, (slowest * (RISE_FROM - top)) / (RISE_FROM - RISE_TO))
    const blend = Math.min(0.8, downTime)
    const tDown = t + settle + downTime
    plan.top = top
    plan.knee = (u) => top + (RISE_FROM - top) * smoother((u - t - settle) / downTime)
    plan.back = (u) => smooth((u - (tDown - blend)) / blend)
    plan.settled = (u) => smooth((u - t) / settle)
    plan.powerOff = tDown + hold
  }
  plan.powerOff = plan.tTakeOver + settle + slowest + hold // the longest it can take
  return plan
}

// ---- model ----
// NECK=0.4: neck motors without power the whole time. The head (1.5 kg) nods against that friction in N.m, to its stops at 35 degrees down and 22.5 back,
// and turns freely. Not set: head fixed to the trunk, as in every other table.
const LOOSE_NECK = process.env.NECK === undefined ? undefined : +process.env.NECK
const straightArm = (side) =>
  `<geom type="capsule" fromto="0 0 -.015 0 0 -.295" size=".03" mass="3.1" contype="0" conaffinity="0"/>` +
  `<geom name="${side}armg" type="capsule" fromto="0 0 -.03 0 0 -.40" size=".03" mass="0" contype="4" conaffinity="0" friction=".5 .01 .001"/>` +
  `<geom name="${side}hand" type="sphere" pos="0 0 -.40" size=".03" mass="0.001" contype="1" conaffinity="2"/>`

// The shoulder is where the axes of J1 and J2 cross; the elbow sits 175 mm below it. The object is a point 293 mm from the elbow.
const bentArm = (side) =>
  `<inertial pos="0 0 -.063" mass="1.94" diaginertia=".0084 .0084 .002"/>` +
  `<geom name="${side}armg" type="capsule" fromto="0 0 -.03 0 0 -.16" size=".03" mass="0" contype="4" conaffinity="0" friction=".5 .01 .001"/>` +
  `<body name="${side}fore" pos="0 0 -.175"><joint name="${side}j4" axis="0 -1 0" range="-5 150"/>` +
  `<inertial pos="0 0 -.178" mass="1.01" diaginertia=".0045 .0045 .001"/>` +
  `<geom name="${side}foreg" type="capsule" fromto="0 0 -.02 0 0 -.29" size=".03" mass="0" contype="4" conaffinity="0" friction=".5 .01 .001"/>` +
  `<geom name="${side}hand" type="sphere" pos="0 0 -.293" size=".03" mass="0" contype="1" conaffinity="2"/>` +
  `<body name="${side}object" pos="0 0 -.293"><inertial pos="0 0 0" mass=".0001" diaginertia="1e-7 1e-7 1e-7"/></body></body>`

// elbows: arms with an elbow and lymb's calculated weights (22 Dec), for poses with something in the hands.
// Without: straight arms of 3.1 kg, as in every table before.
export function buildRobot({ elbows = false } = {}) {
  let x = xml({ dt: 0.002 })
    .replaceAll('range="-110 50"', `range="${-STOPS.hip} 50"`)
    .replaceAll('range="0 128"', `range="0 ${STOPS.knee}"`)
    .replaceAll('range="-35 35"', `range="${-STOPS.ankle} 45"`)
  for (const side of ['l', 'r'])
    x = x.replace(
      `<body name="${side}lo"`,
      `<geom name="${side}seat" type="sphere" size=".045" contype="1" conaffinity="2" friction=".8 .01 .001"/><body name="${side}lo"`,
    )
  if (LOOSE_NECK !== undefined) {
    const before = x
    x = x.replace(/<geom name="head"[^>]*\/>/, (g) => {
      const kg = +g.match(/mass="([^"]+)"/)[1]
      return `<body name="neck" pos="0 0 .375"><joint name="neckturn" axis="0 0 1" range="-90 90"/><inertial pos="0 0 0" mass="${(kg - 1.5).toFixed(2)}" diaginertia=".0003 .0003 .0003"/>` +
        `<body name="nod" pos="0 0 .05"><joint name="necknod" axis="0 1 0" range="-22.5 35"/>` + g.replace(/pos="[^"]*"/, 'pos="-.008 0 .026"').replace(/mass="[^"]*"/, 'mass="1.5"') + '</body></body>'
    })
    if (x === before) throw Error('head')
  }
  // the fixed arms become arms with two shoulder joints
  for (const sign of [1, -1]) {
    const side = sign > 0 ? 'l' : 'r'
    const y = sign * SHAPE.armY
    x = x.replace(
      FIXED_ARM(sign),
      `<body name="${side}ar" pos="0 ${y} ${SHAPE.armZ}">` +
        `<joint name="${side}j1" axis="0 -1 0" range="-100 210"/><joint name="${side}j2" axis="${sign} 0 0" range="-30 170"/>` +
        (elbows ? bentArm(side) : straightArm(side)) +
        '</body>',
    )
  }
  const armMotors = ['l', 'r'].flatMap((side) => ['j1', 'j2', ...(elbows ? ['j4'] : [])].map((joint) => side + joint))
  const armMotor = (name) =>
    `<general name="${name}" joint="${name}" gaintype="fixed" biastype="affine" gainprm="1" biasprm="0 0 0" ` +
    `forcerange="${name.endsWith('j1') ? '-17 17' : '-9 9'}"/>`
  x = x.replace(/<\/actuator>/, armMotors.map(armMotor).join('') + '</actuator>')
  // an arm can come to rest on a leg
  for (const geom of ['lthg', 'lshg', 'rthg', 'rshg'])
    x = x.replace(new RegExp(`<geom contype="1" conaffinity="2"([^>]*name="${geom}")`), '<geom contype="1" conaffinity="6"$1')
  if ((x.match(/conaffinity="6"/g) ?? []).length !== 4) throw Error('leg geoms')

  const model = mj.MjModel.from_xml_string(x)
  // the longer foot: toe +15 mm, heel +10 mm
  const [toe, heel] = [0.015, 0.01]
  for (const foot of ['lfoot', 'rfoot']) {
    const g = idOf(model, OBJ.mjOBJ_GEOM, foot)
    model.geom_pos[3 * g] = (0.066 + toe - heel) / 2
    model.geom_size[3 * g] = (0.146 + toe + heel) / 2
    model.geom_rbound[g] = 0.2
  }
  const names = jointNames(['j1', 'j2', ...(elbows ? ['j4'] : [])])
  return {
    model,
    names,
    kinds: names.map(kindOf),
    mass: [...model.body_mass],
    centre: [...model.body_ipos],
    inertia: [...model.body_inertia],
    torqueRange: [...model.actuator_forcerange],
    bias: [...model.actuator_biasprm],
    jointRange: [...model.jnt_range],
  }
}

// ---- starts ----
export const UNDISTURBED = {
  mass: 1, // factor on 24.5 kg
  com: [0, 0, 0], // weight of the trunk moved by, m
  mu: 0.8, // floor
  fr: 2, // joint friction, N.m
  slope: 0,
  dir: 0, // of the slope, rad
  st: [0, 0, 0, 0, 0, 0], // end stops off by, degrees
  kp: 1, // factor on stiffness
  cx: 0.03, // weight ahead of the ankle, m
  vx: 0,
  vy: 0,
  yaw: 0, // both hips twisted, degrees
  delay: 0.06, // s
  arm: [
    [0, 10],
    [0, 10],
  ], // left, right: J1 forward, J2 outward, J4 elbow
  imu: 0, // tilt sensor off by, degrees
  rb: 0, // tilt rate off by, degrees/s
  gap: 9, // when the sensor data has its gap, s
}

export function randomStarts(seed) {
  let s = seed * 7919 + 3
  const next = () => (s = (s * 48271) % 2147483647)
  for (let i = 0; i < 5; i++) next()
  const between = (a, b) => a + ((b - a) * next()) / 2147483647
  // The order of these draws fixes which robot belongs to which seed.
  return () => {
    const start = {
      mass: between(0.92, 1.08),
      com: [between(-0.02, 0.02), between(-0.01, 0.01), between(-0.03, 0.03)],
      mu: between(0.4, 1),
      fr: between(0, 1),
      slope: between(0, 3),
      dir: between(-Math.PI, Math.PI),
      st: Array.from({ length: 6 }, () => between(-2, 2)),
      kp: between(0.85, 1.15),
      cx: between(0.015, 0.05),
      vx: between(-0.1, 0.1),
      vy: between(-0.1, 0.1),
      yaw: between(-10, 10),
      delay: between(0.05, 0.12),
      arm: [0, 1].map(() => [between(0, 60), between(-20, 20)]),
      imu: between(-1, 1),
      gap: between(0, 2.8),
      rb: between(-2, 2),
    }
    start.imu *= 3
    return start
  }
}

// ---- one run ----
export function run(robot, start) {
  const m = robot.model
  const { names: NAMES, kinds: KIND } = robot
  const joint = (name) => idOf(m, OBJ.mjOBJ_JOINT, name)
  const body = (name) => idOf(m, OBJ.mjOBJ_BODY, name)
  const geom = (name) => idOf(m, OBJ.mjOBJ_GEOM, name)

  setModel(robot, start, joint, body)
  const d = new mj.MjData(m)
  mj.mj_setConst(m, d)
  mj.mj_resetData(m, d)
  const q = d.qpos
  const qAdr = (name) => m.jnt_qposadr[joint(name)]
  const qi = NAMES.map(qAdr)
  const vi = NAMES.map((name) => m.jnt_dofadr[joint(name)])
  const ai = NAMES.map((name) => idOf(m, OBJ.mjOBJ_ACTUATOR, name))
  const COUNT = NAMES.length

  const pelvis = body('pelvis')
  const torso = body('torso')
  const leftFoot = 3 * body('lft')
  const rightFoot = 3 * body('rft')
  const pelvisPos = 3 * pelvis
  const rot = d.xmat
  const pelvisRot = 9 * pelvis
  const leanNow = () => Math.atan2(rot[pelvisRot + 2], rot[pelvisRot + 8])
  const sideNow = () => Math.atan2(rot[pelvisRot + 5], rot[pelvisRot + 8])
  const footXY = () => [leftFoot, rightFoot].map((b) => [d.xpos[b], d.xpos[b + 1]])
  const pelvisHeight = () => d.xpos[pelvisPos + 2] - (d.xpos[leftFoot + 2] + d.xpos[rightFoot + 2]) / 2

  const standing = standUp(m, d, start, qAdr, geom, leftFoot, pelvisPos, NAMES.includes('lj4'))
  // start.split = degrees: left leg that far forward, right leg back, both feet flat (a held step)
  const split = (start.split ?? 0) * DEG
  const splitBy = NAMES.map((n) => ({ lpitch: -split, lapitch: split, rpitch: split, rapitch: -split })[n] ?? 0)
  if (split) {
    NAMES.forEach((_, i) => (q[qi[i]] += splitBy[i]))
    mj.mj_forward(m, d)
    q[2] += 0.0385 - Math.min(d.xpos[leftFoot + 2], d.xpos[rightFoot + 2])
    mj.mj_forward(m, d)
  }
  const q0 = qi.map((i) => q[i])
  const stiffness = NAMES.map((n) => (isAnkle(n) ? 268 : n === 'waist' ? 90 : isArm(n) ? 60 : 300) * start.kp)
  const damping = NAMES.map((n) => (isAnkle(n) ? 6.7 : n === 'waist' ? 5 : isArm(n) ? 3 : 5))
  const torqueLimit = { ankle: ANKLE_TORQUE, knee: LEG_TORQUE, hip: LEG_TORQUE, ...(start.waistMax && { waist: start.waistMax }) }

  // motors: torque = command - stiffness x angle - damping x speed
  const powerOn = () => {
    for (let i = 0; i < COUNT; i++) {
      m.actuator_biasprm[NBIAS * ai[i] + 1] = -stiffness[i]
      m.actuator_biasprm[NBIAS * ai[i] + 2] = -damping[i]
    }
  }
  const powerOff = () => {
    for (let i = 0; i < COUNT; i++) {
      m.actuator_biasprm[NBIAS * ai[i] + 1] = 0
      m.actuator_biasprm[NBIAS * ai[i] + 2] = -0.05
      d.ctrl[ai[i]] = 0
    }
  }
  const setTorqueRange = (i, torque) => {
    m.actuator_forcerange[2 * ai[i]] = -torque
    m.actuator_forcerange[2 * ai[i] + 1] = torque
  }
  for (let i = 0; i < COUNT; i++) if (torqueLimit[KIND[i]]) setTorqueRange(i, torqueLimit[KIND[i]])
  // the arms' own torque limits: start.armTorque = { j1: 8.5 }
  for (let i = 0; i < COUNT; i++) if (start.armTorque?.[KIND[i]]) setTorqueRange(i, start.armTorque[KIND[i]])
  powerOn()

  // ---- times ----
  const stand = table(25, { x: 0.03 })
  const standRow = [stand.h / DEG, stand.k / DEG, stand.a / DEG]
  const slower = start.slower ?? 1 // the whole way down takes so many times longer
  const rows = [
    [0, ...standRow],
    [start.delay, ...standRow],
    ...storedRows().map(([t, ...pose]) => [t * slower + start.delay, ...pose]),
  ]
  const rise = start.rise ?? null
  const plan = rise && risePlan(rise)
  const tOff = rows.at(-1)[0] + HOLD_AFTER_SQUAT
  const tRise = tOff + (start.rest ?? 3)
  let tOffAgain = rise?.stop ? tRise + start.delay + plan.powerOff : Infinity
  let tEnd = rise?.stop ? tOffAgain + (rise.stop.rest ?? 16) : rise ? tRise + rise.T + 4 : tOff + (start.rest ?? 30)

  const stored = (t, column) => {
    let i = 0
    while (i < rows.length - 2 && t > rows[i + 1][0]) i++
    const [a, b] = [rows[i], rows[i + 1]]
    const u = clamp((t - a[0]) / Math.max(1e-6, b[0] - a[0]), 0, 1)
    return a[column] + (b[column] - a[column]) * u * u * (3 - 2 * u)
  }
  const hipOffset = standing.h - stand.h
  const ankleOffset = standing.a - stand.a
  const lean0 = leanNow()
  const storedLean0 = -(stand.h + stand.k + stand.a)

  // ---- state ----
  let command = NAMES.map((_, i) => stiffness[i] * q0[i])
  const sendCommand = () => {
    for (let i = 0; i < COUNT; i++) d.ctrl[ai[i]] = command[i]
  }
  sendCommand()
  let wantedLean = null // rad, planned lean on the way down
  let lastTick = -1
  let powered = true // of the squat
  let rising = false
  let risen = false // the rise was broken off and is over
  let from = null // joint angles, path pose and lean error at the start of the rise
  const touched = {}
  const range = { low: null, high: null }
  const pushed = {}
  const tilted = { down: { back: 99, forward: -99, side: 0 }, up: { back: 99, forward: -99, side: 0 } } // how far the trunk leans, degrees: until it sits, while it rises
  const turn = { sit: 0, rise: 0 } // fastest the body tilts while powered, degrees/s
  mj.mj_forward(m, d)
  const height0 = pelvisHeight()
  const meter = powerMeter(m, d, { NAMES, KIND, qi, vi, ai, stiffness, damping, torqueLimit, setTorqueRange, rise })
  const load = legLoad(m, d, pelvisPos, leftFoot, rightFoot)

  // seconds each arm joint takes; wait: all of them start later than the legs; j1Wait: J1 later still
  const armTimes = { j1: 1, j2: 0.6, j4: 0.6, wait: 0, j1Wait: 0, ...start.armTimes }
  const squatStep = (t) => {
    // The start pose leans back to balance arms held forward. straighten [from, seconds]: give that up earlier, while the arms come down.
    const [fadeFrom, fadeTime] = start.straighten ?? [start.delay + BALANCE_FADES_FROM * slower, 0.4 * slower]
    const keep = 1 - smooth((t - fadeFrom) / fadeTime)
    const wanted = -(stored(t, 1) + stored(t, 2) + stored(t, 3)) * DEG + (lean0 - storedLean0) * keep
    wantedLean = wanted
    const error = leanNow() + start.imu * DEG - wanted
    const rate = d.qvel[4] + start.rb * DEG
    const balance = (start.gain?.angle ?? SQUAT_GAIN.angle) * error + (start.gain?.rate ?? SQUAT_GAIN.rate) * rate
    sendCommand() // what was worked out one step ago
    command = NAMES.map((_, i) => {
      const target = {
        hip: () => stored(t, 1) * DEG + hipOffset * keep,
        knee: () => stored(t, 2) * DEG + 0 * keep,
        ankle: () => stored(t, 3) * DEG + ankleOffset * keep + balance,
        j1: () => q0[i] * (1 - smooth((t - start.delay - armTimes.wait - armTimes.j1Wait) / armTimes.j1)),
        j2: () => q0[i] + (45 * DEG - q0[i]) * smooth((t - start.delay - armTimes.wait) / armTimes.j2),
        j4: () => q0[i] * (1 - smooth((t - start.delay - armTimes.wait) / armTimes.j4)),
        waist: () => q0[i] * Math.max(0, 1 - t / 0.5),
        straight: () => q0[i] * Math.max(0, 1 - t / 0.5),
      }[KIND[i]]
      // start.move = (joint name, t) => degrees added to that joint's target on the way down
      return stiffness[i] * (target() + splitBy[i] + (start.move?.(NAMES[i], t) ?? 0) * DEG)
    })
  }

  const beginRise = () => {
    rising = true
    if (rise.fr !== undefined) for (let i = 6; i < m.nv; i++) m.dof_frictionloss[i] = rise.fr
    const pose = pathPose(RISE_FROM)
    from = { feet: footXY(), joints: qi.map((i) => q[i]), pose, error: leanNow() + start.imu * DEG + (pose.h + pose.k + pose.a) }
    powerOn()
    command = NAMES.map((_, i) => stiffness[i] * from.joints[i])
    sendCommand()
  }

  // rise.tilt = { from, kind, by }: from that time on (s into the rise) the tilt sensor is "frozen", "jump"s by so many degrees, or nerv "ignore"s it
  // noticed: so many seconds later nerv stops using it. check = { deg, s }: nerv stops using it once it disagrees with both legs by deg for s seconds
  let frozen = null
  let ignoredFrom = Infinity
  const tiltReading = (since) => {
    const now = { lean: leanNow() + start.imu * DEG, rate: d.qvel[4] + start.rb * DEG, ignored: false }
    const fault = rise.tilt
    if (since >= ignoredFrom) return { ...now, ignored: true }
    if (!fault || since < fault.from) return now
    if (fault.noticed !== undefined && since >= fault.from + fault.noticed) return { ...now, ignored: true }
    if (fault.kind === 'frozen') return (frozen ??= now)
    if (fault.kind === 'jump') return { ...now, lean: now.lean + fault.by * DEG }
    return { ...now, ignored: true }
  }

  // With both feet flat, the leg angles say how far the trunk leans. The leg that agrees better counts, so one tipped foot is no fault.
  const windows = [0.02, 0.05, 0.1].map((s) => ({ s, recent: [], most: 0 }))
  let disagreeSince = null
  const compareWithLegs = (since, lean) => {
    const gaps = ['l', 'r'].map((side) => Math.abs(lean + q[qAdr(side + 'pitch')] + q[qAdr(side + 'knee')] + q[qAdr(side + 'apitch')]) / DEG)
    const gap = Math.min(...gaps)
    for (const w of windows) {
      w.recent.push([since, gap])
      while (since - w.recent[0][0] > w.s) w.recent.shift()
      if (since >= w.s) w.most = Math.max(w.most, Math.min(...w.recent.map((g) => g[1])))
    }
    const check = rise.tilt?.check
    if (!check || gap <= check.deg) disagreeSince = null
    else {
      disagreeSince ??= since
      if (since - disagreeSince >= check.s) ignoredFrom = Math.min(ignoredFrom, since)
    }
  }

  // rise.stuck = { from, joint }: that joint jams. result.behind = when a leg joint was first 10 degrees behind its path for 50 ms
  let behindSince = null
  let behind = null
  const watchJoints = (since) => {
    const stuck = rise.stuck
    if (stuck && since >= stuck.from) m.dof_frictionloss[vi[NAMES.indexOf(stuck.joint)]] = 200
    const late = NAMES.some((_, i) => ['hip', 'knee', 'ankle'].includes(KIND[i]) && Math.abs(command[i] / stiffness[i] - q[qi[i]]) > 10 * DEG)
    if (!late) behindSince = null
    else {
      behindSince ??= since
      if (since - behindSince >= 0.05) behind ??= since
    }
  }

  const riseStep = (t) => {
    const since = t - tRise - start.delay
    if (plan.takeOver && !plan.settled && since >= plan.tTakeOver) {
      const measured = qi.map((i) => q[i])
      plan.takeOver(since, (q[qAdr('lknee')] + q[qAdr('rknee')]) / 2 / DEG)
      tOffAgain = tRise + start.delay + plan.powerOff
      tEnd = tOffAgain + (rise.stop.rest ?? 16)
      const path = pathPose(plan.top)
      const onPath = { hip: path.h, knee: path.k, ankle: path.a, j2: 20 * DEG }
      plan.offset = measured.map((angle, i) => angle - (onPath[KIND[i]] ?? 0))
    }
    const pose = pathPose(plan.knee(since))
    const back = plan.back(since)
    const errorKept = Math.max(back, 1 - smooth(since / 0.6))
    const poseKept = Math.max(back, 1 - smooth(since / 1))
    const sensor = tiltReading(since)
    if (!sensor.ignored) compareWithLegs(since, sensor.lean)
    const error = sensor.lean + (pose.h + pose.k + pose.a) - from.error * errorKept
    const ankleMax = (rise.ankleMax ?? Infinity) * DEG
    const balance = sensor.ignored ? 0 : clamp(0.5 * error + (rise.gd ?? 0.05) * sensor.rate, -ankleMax, ankleMax)
    sendCommand()
    const path = { hip: [pose.h, from.pose.h], knee: [pose.k, from.pose.k], ankle: [pose.a, from.pose.a], j2: [20 * DEG, 20 * DEG] }
    command = NAMES.map((_, i) => {
      const [now, first] = path[KIND[i]] ?? [0, 0]
      let target = now + (from.joints[i] - first) * poseKept
      if (plan.settled) target += plan.offset[i] * (1 - plan.settled(since))
      if (plan.wrongNow?.(since)) return stiffness[i] * wrongAngle(rise.stop.wrong, NAMES[i], target)
      // never past the pose it sat in, or the motor presses against the end stop
      if (KIND[i] === 'hip') target = Math.max(target, from.joints[i])
      if (KIND[i] === 'knee') target = Math.min(target, from.joints[i])
      return stiffness[i] * (target + (KIND[i] === 'ankle' ? balance : 0))
    })
    watchJoints(since)
    meter.limit()
    load.read(t, since)
    meter.lean(leanNow() / DEG)
  }

  // start.block = { sides, at, kind, react }: something stops a hand when J1 has done that share of its way, until 10 s after the power goes off.
  // kind "table" only stops it from going down, "held" keeps it where it is, both ways. The arm then keeps "press"ing with its full torque,
  // goes "limp", or "hold"s the angles it has, or presses on "soft"ly with at most 2 N.m per joint;
  // start.block.after = s until it does so, 0.2 for "hold" if not given, otherwise 0. Needs a robot with elbows. result.hand = largest force on a hand, N
  const HAND = { stiffness: 3000, damping: 60 } // N/m, N s/m
  const blocked = {}
  let handForce = 0
  const armStart = start.delay + armTimes.wait
  const blockStep = (t) => {
    const block = start.block
    if (!block || t < armStart + block.at * armTimes.j1) return
    for (const side of block.sides) {
      const b = body(side + 'object')
      const now = [0, 1, 2].map((k) => d.xpos[3 * b + k])
      const state = (blocked[side] ??= { t, anchor: now, last: now })
      let force = now.map((x, k) => HAND.stiffness * (state.anchor[k] - x) - (HAND.damping * (x - state.last[k])) / dt)
      if (block.kind === 'table') force = now[2] < state.anchor[2] ? [0, 0, Math.max(0, force[2])] : [0, 0, 0]
      if (t > tOff + 10) force = [0, 0, 0]
      state.last = now
      handForce = Math.max(handForce, Math.hypot(...force))
      for (let k = 0; k < 3; k++) d.xfrc_applied[6 * b + k] = force[k]
      if (powered && block.react !== 'press' && t >= state.t + (block.after ?? (block.react === 'hold' ? 0.2 : 0))) {
        state.held ??= qi.map((i) => q[i])
        NAMES.forEach((name, i) => {
          if (name[0] !== side || !isArm(name)) return
          if (block.react === 'soft') {
            m.actuator_forcerange[2 * ai[i]] = -2
            m.actuator_forcerange[2 * ai[i] + 1] = 2
            return
          }
          if (block.react === 'hold') command[i] = stiffness[i] * state.held[i]
          else {
            m.actuator_biasprm[NBIAS * ai[i] + 1] = 0
            m.actuator_biasprm[NBIAS * ai[i] + 2] = -0.05
            command[i] = 0
          }
          d.ctrl[ai[i]] = command[i]
        })
      }
    }
  }

  const pushStep = (t) => {
    const p = start.push
    const since = t - tOff - (p.at ?? 6)
    if (since < 0) return false
    const { dur = 1, height = 0.2 } = p
    const force = p.rate ? p.rate * since : since < dur ? p.F * clamp(Math.min(since / 0.1, (dur - since) / 0.1), 0, 1) : 0
    const up = [2, 5, 8].map((k) => rot[9 * torso + k]) // the trunk's own up direction
    pushed.up ??= up
    const arm = up.map((u, k) => d.xpos[3 * torso + k] + height * u - d.xipos[3 * torso + k])
    const fx = force * Math.cos(p.dir)
    const fy = force * Math.sin(p.dir)
    const w = 6 * torso
    d.xfrc_applied[w] = fx
    d.xfrc_applied[w + 1] = fy
    d.xfrc_applied[w + 3] = -arm[2] * fy
    d.xfrc_applied[w + 4] = arm[2] * fx
    d.xfrc_applied[w + 5] = arm[0] * fy - arm[1] * fx
    const tilt = Math.acos(Math.min(1, up[0] * pushed.up[0] + up[1] * pushed.up[1] + up[2] * pushed.up[2])) / DEG
    pushed.force = force
    pushed.tilt = Math.max(pushed.tilt ?? 0, tilt)
    if (tilt > 3) pushed.forceAt3 ??= force
    if (!p.rate || (tilt <= 15 && force <= 150)) return false
    pushed.end = tilt > 15 ? 'tilt' : 'held'
    return true
  }

  // start.rests = { play: 2, opens: 1 }: grooves that hold a folded leg sideways and against twisting. Fully folded they leave "play" degrees
  // each way, and "opens" degrees more for every degree the knee or hip is less folded, whichever is further from its stop.
  const free = Object.fromEntries(['lroll', 'rroll', 'lyaw', 'ryaw'].map((n) => [n, [robot.jointRange[2 * joint(n)], robot.jointRange[2 * joint(n) + 1]]]))
  const restsStep = () => {
    const { play, opens = 1, waist } = start.rests
    // waist: a catch at straight ahead, so many degrees wide, only while the motors are off
    if (waist !== undefined) for (const k of [0, 1]) m.jnt_range[2 * joint('waist') + k] = powered || rising ? robot.jointRange[2 * joint('waist') + k] : (k ? 1 : -1) * waist * DEG
    for (const side of ['l', 'r']) {
      const kneeLeft = m.jnt_range[2 * joint(side + 'knee') + 1] - q[qAdr(side + 'knee')]
      const hipLeft = q[qAdr(side + 'pitch')] - m.jnt_range[2 * joint(side + 'pitch')]
      for (const [name, left] of [[side + 'roll', hipLeft], [side + 'yaw', kneeLeft]]) {
        const room = play * DEG + opens * Math.max(0, left)
        m.jnt_range[2 * joint(name)] = Math.max(free[name][0], -room)
        m.jnt_range[2 * joint(name) + 1] = Math.min(free[name][1], room)
      }
    }
  }

  // ---- the run ----
  const dt = 0.002
  const names = {
    head: 'head',
    chestm: 'chest',
    lseat: 'seat',
    rseat: 'seat',
    lknee: 'knee',
    rknee: 'knee',
    pelvis: 'pelvis',
    lhand: 'hand',
    rhand: 'hand',
  }
  const partOf = Object.fromEntries(Object.entries(names).map(([g, part]) => [geom(g), part]))
  const floor = geom('floor')
  const ground = [floor, geom('step')]
  let last = 0
  for (let step = 0, t = 0; t < tEnd; step++, t = step * dt) {
    last = t
    if (powered && t >= tOff) {
      powered = false
      powerOff()
    }
    const tick = Math.floor(t / TICK + 1e-6)
    const fresh = tick !== lastTick && !(t >= start.gap && t < start.gap + GAP)
    if (fresh) lastTick = tick
    if (powered && fresh) squatStep(t)
    if (rising && t >= tOffAgain) {
      rising = false
      risen = true
      powerOff()
    }
    if (rise && !rising && !risen && t >= tRise) beginRise()
    if (rising && fresh) riseStep(t)
    if (fresh && (powered || rising)) {
      const phase = rising ? 'rise' : 'sit'
      turn[phase] = Math.max(turn[phase], Math.hypot(d.qvel[3], d.qvel[4]) / DEG)
    }
    if (step % 5 === 0) {
      const p = rising || risen ? tilted.up : tilted.down
      const [a, b] = [leanNow() / DEG, Math.abs(sideNow() / DEG)]
      Object.assign(p, { back: Math.min(p.back, a), forward: Math.max(p.forward, a), side: Math.max(p.side, b) })
    }
    if (start.push && pushStep(t)) break
    blockStep(t)
    if (start.rests) restsStep()
    // start.each(state) runs before every step, for faults and straps from outside (fault.ts). It may return 'off' (motors off) or 'end'
    if (start.each) {
      const wish = start.each({ t, step, m, d, q, powered, names: NAMES, qi, vi, ai, command, stiffness, torso, geom, wantedLean, lean: leanNow(), side: sideNow() })
      if (wish === 'end') break
      if (wish === 'off' && powered) {
        powered = false
        powerOff()
      }
    }
    mj.mj_step(m, d)

    if (t >= tEnd - 5 && step % 25 === 0) {
      const now = [...qi.map((i) => q[i] / DEG), q[0] * 1e3, q[1] * 1e3, q[2] * 1e3]
      range.low = now.map((x, i) => Math.min(range.low?.[i] ?? x, x))
      range.high = now.map((x, i) => Math.max(range.high?.[i] ?? x, x))
    }
    if (start.frames?.t.length && t >= start.frames.t[0]) {
      start.frames.t.shift()
      start.frames.o.push(picture(d, body, t))
    }
    if (!start.each && !powered && !rising && step % 25 === 0 && SIDEWAYS.some((name) => Math.abs(q[qAdr(name)]) > 25 * DEG)) break
    if (step % 5 === 0) {
      for (const [a, b] of contacts(d)) {
        const part = partOf[ground.includes(a) ? b : a]
        if (part) touched[part] ??= t
      }
      if (touched.head || touched.chest || touched.pelvis || rot[pelvisRot + 8] < 0.35) break
    }
  }

  // ---- the end pose ----
  const lean = leanNow() / DEG
  const side = sideNow() / DEG
  let speed = 0
  for (let i = 0; i < m.nv; i++) speed = Math.max(speed, i < 3 ? Math.abs(d.qvel[i]) * 3 : Math.abs(d.qvel[i]))
  const tiltOf = (name) => Math.acos(Math.min(1, rot[9 * body(name) + 8])) / DEG
  const armGeoms = ['larmg', 'rarmg', 'lforeg', 'rforeg'].map(geom).filter((g) => g >= 0)
  const touching = { leftFoot: 0, rightFoot: 0, other: 0, arm: 0 }
  for (const [a, b] of contacts(d)) {
    if (armGeoms.includes(a) || armGeoms.includes(b)) {
      touching.arm++
      continue
    }
    const onFloor = ground.includes(a) || ground.includes(b)
    const part = ground.includes(a) ? b : a
    if (onFloor && part === geom('lfoot')) touching.leftFoot++
    else if (onFloor && part === geom('rfoot')) touching.rightFoot++
    else touching.other++
  }
  const end = {
    joints: Object.fromEntries(NAMES.map((name, i) => [name, q[qi[i]] / DEG])),
    height: pelvisHeight() * 1e3,
    x: (d.xpos[pelvisPos] - (d.xpos[leftFoot] + d.xpos[rightFoot]) / 2) * 1e3,
    y: (d.xpos[pelvisPos + 1] - (d.xpos[leftFoot + 1] + d.xpos[rightFoot + 1]) / 2) * 1e3,
    footTilt: [tiltOf('lft'), tiltOf('rft')],
    touching,
    touched,
    moved: range.low ? range.high.map((x, i) => x - range.low[i]) : null,
    complete: last >= tEnd - 0.05,
    lean,
    side,
    speed,
    margin: balanceMargin(m, d, geom('lfoot'), pelvisPos, leftFoot, rightFoot),
  }
  if (LOOSE_NECK !== undefined) end.nod = q[qAdr('necknod')] / DEG
  const result = { end, tilted, pushed, turn, hand: handForce, rose: rising || risen, brokenOff: risen, top: plan?.top, fell: fallSide(end) }
  if (rise) {
    const feet = footXY()
    Object.assign(result, meter.result(), load.result(), {
      behind,
      legGap: windows.map((w) => w.most), // most the tilt sensor disagreed with both legs for 0.02, 0.05 and 0.1 s, degrees
      ignoredFrom,
      up: (pelvisHeight() - height0) * 1e3,
      slip: from ? Math.max(...feet.map((p, i) => Math.hypot(p[0] - from.feet[i][0], p[1] - from.feet[i][1]))) * 1e3 : 0,
      kg: m.body_mass.reduce((a, b) => a + b, 0),
    })
    result.kind = rose(end, result, tRise)
  }
  d.delete()
  return result
}

const wrongAngle = (wrong, name, target) => (wrong.zero ? 0 : target + (wrong.offset[name] ?? 0) * DEG)

// Puts one start's masses, frictions, end stops and slope into the model. Everything a run may change is reset here.
function setModel(robot, start, joint, body) {
  const m = robot.model
  for (let i = 0; i < robot.torqueRange.length; i++) m.actuator_forcerange[i] = robot.torqueRange[i]
  for (let i = 0; i < robot.bias.length; i++) m.actuator_biasprm[i] = robot.bias[i]
  for (let i = 0; i < robot.mass.length; i++) {
    m.body_mass[i] = robot.mass[i] * start.mass
    for (let k = 0; k < 3; k++) {
      m.body_inertia[3 * i + k] = robot.inertia[3 * i + k] * start.mass
      m.body_ipos[3 * i + k] = robot.centre[3 * i + k]
    }
  }
  for (const name of ['lroll', 'rroll', 'lyaw', 'ryaw', 'waist']) for (const k of [0, 1]) m.jnt_range[2 * joint(name) + k] = robot.jointRange[2 * joint(name) + k]
  const torso = body('torso')
  for (let k = 0; k < 3; k++) m.body_ipos[3 * torso + k] += start.com[k]
  // start.objects: kg in the left and right hand
  for (const [i, side] of ['l', 'r'].entries()) if (start.objects?.[i]) m.body_mass[body(side + 'object')] = start.objects[i]
  for (let i = 0; i < m.ngeom; i++) m.geom_friction[3 * i] = start.mu
  m.opt.noslip_iterations = 30
  for (let i = 6; i < m.nv; i++) {
    m.dof_frictionloss[i] = start.fr
    m.dof_solref[2 * i] = 0.004
    m.dof_solref[2 * i + 1] = 1
    m.dof_solimp[5 * i] = 0.9999
    m.dof_solimp[5 * i + 1] = 0.9999
  }
  if (LOOSE_NECK !== undefined) {
    m.dof_frictionloss[m.jnt_dofadr[joint('necknod')]] = LOOSE_NECK
    m.dof_frictionloss[m.jnt_dofadr[joint('neckturn')]] = 0
  }
  let n = 0
  for (const side of ['l', 'r'])
    for (const [name, end, angle] of [
      ['pitch', 0, -STOPS.hip],
      ['knee', 1, STOPS.knee],
      ['apitch', 0, -STOPS.ankle],
    ])
      m.jnt_range[2 * joint(side + name) + end] = (angle + start.st[n++]) * DEG
  const slope = start.slope * DEG
  m.opt.timestep = 0.002
  m.opt.gravity[0] = GRAVITY * Math.sin(slope) * Math.cos(start.dir)
  m.opt.gravity[1] = GRAVITY * Math.sin(slope) * Math.sin(start.dir)
  m.opt.gravity[2] = -GRAVITY * Math.cos(slope)
}

// The standing pose: weight start.cx ahead of the ankles, arms moved outward until they are clear of the body.
function standUp(m, d, start, qAdr, geom, leftFoot, pelvisPos, elbows) {
  const q = d.qpos
  for (const [i, side] of ['l', 'r'].entries()) {
    q[qAdr(side + 'yaw')] = start.yaw * DEG
    q[qAdr(side + 'j1')] = start.arm[i][0] * DEG
    q[qAdr(side + 'j2')] = start.arm[i][1] * DEG
    if (elbows) q[qAdr(side + 'j4')] = (start.arm[i][2] ?? 0) * DEG
  }
  let pose
  let ahead = start.cx
  for (let i = 0; i < 5; i++) {
    pose = table(25, { x: ahead })
    for (const side of ['l', 'r']) {
      q[qAdr(side + 'pitch')] = pose.h
      q[qAdr(side + 'knee')] = pose.k
      q[qAdr(side + 'apitch')] = pose.a
    }
    const lean = -(pose.h + pose.k + pose.a)
    q[3] = Math.cos(lean / 2)
    q[5] = Math.sin(lean / 2)
    q[2] = 0.6
    mj.mj_forward(m, d)
    const real =
      d.subtree_com[pelvisPos] -
      d.xpos[leftFoot] +
      (m.opt.gravity[0] / GRAVITY) * (d.subtree_com[pelvisPos + 2] - d.xpos[leftFoot + 2])
    ahead += start.cx - real
  }
  q[2] += STEP_HEIGHT + 0.0385 - d.xpos[leftFoot + 2]
  d.qvel[0] = start.vx
  d.qvel[1] = start.vy
  for (let i = 0; i < 40; i++) {
    mj.mj_forward(m, d)
    const pairs = contacts(d)
    const hits = ['l', 'r'].filter((side) => pairs.some((pair) => pair.includes(geom(side + 'armg')) || (elbows && pair.includes(geom(side + 'foreg')))))
    if (!hits.length) break
    for (const side of hits) q[qAdr(side + 'j2')] += 2 * DEG
  }
  return pose
}

const contacts = (d) => {
  if (!d.ncon) return []
  const list = d.contact
  const pairs = []
  for (let i = 0; i < d.ncon; i++) {
    const contact = list.get(i)
    pairs.push([contact.geom1, contact.geom2])
    contact.delete()
  }
  list.delete()
  return pairs
}

// nerv's limits: scale a leg's torques so that its calculated power stays under the cap, then all motors together.
function powerMeter(m, d, { NAMES, KIND, qi, vi, ai, stiffness, damping, torqueLimit, setTorqueRange, rise }) {
  const VOLTS = 36
  const ELECTRONICS = 54 // W, everything that isn't a motor
  const HEAT = NAMES.map((n) => (isAnkle(n) ? 0 : /yaw|j1|j2|j4|waist/.test(n) ? 0.721 : 0.377)) // W per (N.m)^2
  const ANKLE_HEAT = 1.335 // two motors share pitch and roll through rods
  const ROD = 1.64
  const groups = { l: [], r: [], rest: [] }
  NAMES.forEach((name, i) => groups[/^[lr](?!j\d)/.test(name) ? name[0] : 'rest'].push(i))
  const limitOf = (i) => torqueLimit[KIND[i]] ?? (/aroll/.test(NAMES[i]) ? ANKLE_TORQUE : /roll/.test(NAMES[i]) ? LEG_TORQUE : 17)
  const legCap = (rise?.leg ?? 14) * VOLTS
  const allCap = (rise?.all ?? 28) * VOLTS
  const windows = { l: [], r: [], all: [] } // the last 0.1 s
  const sums = { l: 0, r: 0, all: 0 }
  const trace = []
  const peak = { leg: 0, all: 0, limited: 0, scale: 1, lean: [99, -99] }

  const limit = () => {
    const torque = NAMES.map((_, i) => {
      const wanted = d.ctrl[ai[i]] - stiffness[i] * d.qpos[qi[i]] - damping[i] * d.qvel[vi[i]]
      return clamp(wanted, -limitOf(i), limitOf(i))
    })
    const power = (group, scale) => {
      let watts = 0
      const ankle = {}
      for (const i of group) {
        const f = torque[i] * scale
        const mechanical = f * d.qvel[vi[i]]
        watts += HEAT[i] * f * f + (mechanical > 0 ? mechanical / 0.85 : 0)
        if (isAnkle(NAMES[i])) ankle[NAMES[i]] = f
      }
      for (const side of 'lr') {
        const pitch = ankle[side + 'apitch']
        const roll = ankle[side + 'aroll']
        if (pitch !== undefined) watts += ANKLE_HEAT * (((pitch + roll) / ROD) ** 2 + ((pitch - roll) / ROD) ** 2)
      }
      return watts
    }
    // the largest scale from 0 to 1 that keeps the power under the cap
    const solve = (watts, cap) => {
      if (watts(1) <= cap) return 1
      let [low, high] = [0, 1]
      for (let i = 0; i < 20; i++) {
        const middle = (low + high) / 2
        if (watts(middle) > cap) high = middle
        else low = middle
      }
      return low
    }
    const left = solve((s) => power(groups.l, s), legCap)
    const right = solve((s) => power(groups.r, s), legCap)
    const fixed = power(groups.rest, 1) + ELECTRONICS
    const both = solve((s) => power(groups.l, left * s) + power(groups.r, right * s) + fixed, allCap)
    for (const [group, scale] of [
      [groups.l, left * both],
      [groups.r, right * both],
    ])
      for (const i of group) setTorqueRange(i, Math.max(0.01, scale < 1 ? Math.abs(torque[i]) * scale : limitOf(i)))

    const scale = Math.min(left, right) * both
    peak.scale = Math.min(peak.scale, scale)
    if (scale < 0.999) peak.limited += TICK
    const now = { l: power(groups.l, left * both), r: power(groups.r, right * both) }
    now.all = now.l + now.r + fixed
    trace.push(now.all)
    for (const key of ['l', 'r', 'all']) {
      windows[key].push(now[key])
      sums[key] += now[key]
      if (windows[key].length > 20) sums[key] -= windows[key].shift()
      const mean = sums[key] / windows[key].length
      if (key === 'all') peak.all = Math.max(peak.all, mean)
      else peak.leg = Math.max(peak.leg, mean)
    }
  }
  const lean = (now) => (peak.lean = [Math.min(peak.lean[0], now), Math.max(peak.lean[1], now)])
  const result = () => {
    const second = 200
    let [best, sum] = [0, 0]
    for (let i = 0; i < trace.length; i++) {
      sum += trace[i]
      if (i >= second) sum -= trace[i - second]
      if (i >= second - 1) best = Math.max(best, sum / second)
    }
    return { legAmps: peak.leg / VOLTS, allAmps: peak.all / VOLTS, oneSecondWatts: best, scale: peak.scale, limited: peak.limited, leans: peak.lean }
  }
  return { limit, lean, result }
}

// Largest share of the weight on one leg, largest knee torque, and how much heavier the robot gets while it speeds up.
function legLoad(m, d, pelvisPos, leftFoot, rightFoot) {
  const knees = ['lknee', 'rknee'].map((name) => idOf(m, OBJ.mjOBJ_ACTUATOR, name))
  const peak = { share: 0, factor: 0, knee: 0 }
  let before = null
  let speedBefore = null
  let acceleration = 0
  const read = (t, since) => {
    peak.knee = Math.max(peak.knee, ...knees.map((k) => Math.abs(d.actuator_force[k])))
    const z = d.subtree_com[pelvisPos + 2]
    const y = d.subtree_com[pelvisPos + 1] - (z * m.opt.gravity[1]) / m.opt.gravity[2]
    const left = d.xpos[leftFoot + 1]
    const right = d.xpos[rightFoot + 1]
    const share = (y - right) / (left - right)
    if (since > 0.1) peak.share = Math.max(peak.share, share, 1 - share)
    if (before) {
      const speed = (z - before.z) / (t - before.t)
      if (speedBefore !== null) {
        acceleration += 0.1 * ((speed - speedBefore) / (t - before.t) - acceleration)
        if (since > 0.15) peak.factor = Math.max(peak.factor, 1 + acceleration / GRAVITY)
      }
      speedBefore = speed
    }
    before = { z, t }
  }
  return { read, result: () => peak }
}

// How far the weight is inside the feet, mm, slope included.
function balanceMargin(m, d, footGeom, pelvisPos, leftFoot, rightFoot) {
  const [gx, gy, gz] = m.opt.gravity
  const z = d.subtree_com[pelvisPos + 2]
  const x = d.subtree_com[pelvisPos] - (z * gx) / gz
  const y = d.subtree_com[pelvisPos + 1] - (z * gy) / gz
  const middle = (d.xpos[leftFoot] + d.xpos[rightFoot]) / 2 + m.geom_pos[3 * footGeom]
  const half = m.geom_size[3 * footGeom]
  const halfWidth = m.geom_size[3 * footGeom + 1]
  return {
    front: (middle + half - x) * 1e3,
    back: (x - (middle - half)) * 1e3,
    side: Math.min(d.xpos[leftFoot + 1] + halfWidth - y, y - (d.xpos[rightFoot + 1] - halfWidth)) * 1e3,
  }
}

const picture = (d, body, t) => ({
  t: +t.toFixed(2),
  b: Object.fromEntries(
    ['pelvis', 'torso', 'lth', 'lsh', 'lft', 'rth', 'rsh', 'rft', 'lar', 'rar', 'lfore', 'rfore']
      .map((name) => [name, body(name)])
      .filter(([, i]) => i > 0)
      .map(([name, i]) => [name, [0, 1, 2].map((k) => +d.xpos[3 * i + k].toFixed(3))]),
  ),
})

// ---- what counts as what ----
const fallSide = (end) => {
  if (Math.abs(end.side) > Math.abs(end.lean) * 1.3) return 'fell sideways'
  return end.lean > 0 ? 'fell forward' : 'fell back'
}

function rose(end, r, tRise) {
  const hits = Object.keys(end.touched).filter((part) => end.touched[part] > tRise - 0.01 || /head|chest|pelvis/.test(part))
  if (!r.rose) return 'never sat'
  if (!end.complete || hits.some((part) => /head|chest|pelvis/.test(part)) || Math.abs(end.lean) > 45 || Math.abs(end.side) > 45) return r.fell
  if (hits.length) return 'touched: ' + hits.join('+')
  if (r.up < -15) return 'not all the way up'
  if (Math.max(...end.footTilt) > 3) return 'foot not flat'
  const { front, back, side } = end.margin
  if (Math.min(front, back, side) < 20 || Math.abs(end.lean) > 15 || Math.abs(end.side) > 5) return 'poor balance'
  if (end.speed > 0.1) return 'still moving'
  return r.slip > 20 ? 'foot slid' : 'stands'
}

// SITTING, by what it must be. reference = the end of an undisturbed run. The same rules as in squat.ts.
export function judgeSitting(end, reference) {
  const j = end.joints
  const largest = (...names) => Math.max(...names.map((name) => Math.abs(j[name])))
  const parts = Object.keys(end.touched)
  const stoppedEarly = !end.complete && largest(...SIDEWAYS) < 25
  if (parts.some((part) => /head|chest|pelvis/.test(part)) || Math.abs(end.lean) >= 60 || Math.abs(end.side) >= 60 || stoppedEarly)
    return fallSide(end)
  if (largest(...SIDEWAYS) >= 10) return 'legs slid apart'
  if (parts.length || end.touching.other) return 'something else touched: ' + (parts.join('+') || 'at the end')
  if (!end.moved || end.moved.slice(0, -3).some((x) => x > 0.2) || end.moved.slice(-3).some((x) => x > 1)) return 'still moving'
  if (Math.max(...end.footTilt) > 3 || end.touching.leftFoot < 1 || end.touching.rightFoot < 1) return 'foot not flat'
  for (const side of 'lr') {
    for (const [name, stop] of [
      ['pitch', -STOPS.hip],
      ['knee', STOPS.knee],
      ['apitch', -STOPS.ankle],
    ])
      if (Math.abs(j[side + name] - stop) > 4) return 'not at the end pose: ' + name
    for (const name of ['roll', 'yaw', 'aroll']) if (Math.abs(j[side + name]) > 5) return 'not at the end pose: ' + name
  }
  if (Math.abs(j.waist) > 5) return 'not at the end pose: waist'
  if (Math.abs(end.height - reference.height) > 20 || Math.abs(end.x - reference.x) > 35 || Math.abs(end.y - reference.y) > 25)
    return 'pelvis out of place'
  return 'sits'
}

export const rounded = (x) => (typeof x === 'number' ? +x.toFixed(2) : x)
