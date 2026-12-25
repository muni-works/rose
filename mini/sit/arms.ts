// Sitting down from standing with the arms held forward, empty or with something in the hands, with lymb's arm weights.
// node arms.ts ROW SEED RUNS   ROW list = all rows
// Everything else varies as in squat.ts, with 2 N.m of friction. The arms start with the legs: J2 to 45 outward and J4 straight in 0.6 s, J1 down in 1 s.
import { buildRobot, judgeSitting, randomStarts, rounded, run, UNDISTURBED } from './robot.ts'

const both = (j1, j2, j4) => [
  [j1, j2, j4],
  [j1, j2, j4],
]
const LOAD = 0.35 // kg in a hand
const loaded = [LOAD, LOAD]
const TORQUE = { j1: 8.5, j2: 12, j4: 6 } // N.m, lymb's limits; two motors share J2
const slowArms = { j2: 1, j4: 1 }
const LOW = { armTorque: { j1: 8.5, j2: 9, j4: 4 }, armTimes: slowArms }
const ARMS_FIRST = { delay: 3.06, armTimes: { j1: 2.8, j2: 1, j4: 1, wait: -3 } } // s
const FIRST_UP = { ...ARMS_FIRST, straighten: [0.06, 2.8] }

export const ROWS = {
  // straight arms, J1 90 = level
  empty90: { arm: both(90, 0, 0) },
  load90: { arm: both(90, 0, 0), objects: loaded },
  load90late: { arm: both(90, 0, 0), objects: loaded, armTimes: { wait: 0.5 } },
  load90low: { arm: both(90, 0, 0), objects: loaded, ...LOW },
  load90lowJ1late: { arm: both(90, 0, 0), objects: loaded, ...LOW, armTimes: { ...slowArms, j1Wait: 0.5 } },
  load90slowJ1: { arm: both(90, 0, 0), objects: loaded, armTimes: { j1: 2.8 } },
  load60: { arm: both(60, 0, 0), objects: loaded },
  load45: { arm: both(45, 0, 0), objects: loaded },
  load30: { arm: both(30, 0, 0), objects: loaded },
  oneSide45: { arm: both(45, 0, 0), objects: [LOAD, 0] },
  // arms first: they take 2.8 s to come down while the robot stands, the legs start 3 s after them
  empty90first: { arm: both(90, 0, 0), ...ARMS_FIRST },
  load90first: { arm: both(90, 0, 0), objects: loaded, ...ARMS_FIRST },
  load60first: { arm: both(60, 0, 0), objects: loaded, ...ARMS_FIRST },
  load45first: { arm: both(45, 0, 0), objects: loaded, ...ARMS_FIRST },
  // the same, and the body straightens up while the arms come down
  empty90firstUp: { arm: both(90, 0, 0), ...FIRST_UP },
  load90firstUp: { arm: both(90, 0, 0), objects: loaded, ...FIRST_UP },
  load60firstUp: { arm: both(60, 0, 0), objects: loaded, ...FIRST_UP },
  load45firstUp: { arm: both(45, 0, 0), objects: loaded, ...FIRST_UP },
  load90firstUpSlow: { arm: both(90, 0, 0), objects: loaded, delay: 5.56, armTimes: { j1: 5, j2: 1, j4: 1, wait: -5.5 }, straighten: [0.06, 5] },
  // a hand is blocked or held on its way down (blocked: below), or somebody pushes with 10 N for 1 s
  ...Object.fromEntries(
    Object.entries({
      now30: { arm: both(30, 0, 0) }, // the furthest forward the rule allows, hands empty
      hang: { arm: both(0, 20, 90) }, // upper arm hanging, forearm level, hands empty
      up90: { arm: both(90, 0, 0), objects: loaded, ...FIRST_UP },
    }).flatMap(([name, row]) => [
      [name + 'Table1', { ...row, blocked: { sides: ['l'], kind: 'table', react: 'press' } }],
      [name + 'Table2', { ...row, blocked: { sides: ['l', 'r'], kind: 'table', react: 'press' } }],
      [name + 'Limp', { ...row, blocked: { sides: ['l'], kind: 'table', react: 'limp' } }],
      [name + 'Limp01', { ...row, blocked: { sides: ['l'], kind: 'table', react: 'limp', after: 0.1 } }],
      [name + 'Limp02', { ...row, blocked: { sides: ['l'], kind: 'table', react: 'limp', after: 0.2 } }],
      [name + 'Soft', { ...row, blocked: { sides: ['l'], kind: 'table', react: 'soft', after: 0.1 } }],
      [name + 'Hold', { ...row, blocked: { sides: ['l'], kind: 'table', react: 'hold' } }],
      [name + 'Held1', { ...row, blocked: { sides: ['l'], kind: 'held', react: 'press' } }],
      [name + 'Held2', { ...row, blocked: { sides: ['l', 'r'], kind: 'held', react: 'press' } }],
      [name + 'HeldLimp', { ...row, blocked: { sides: ['l'], kind: 'held', react: 'limp' } }],
      [name + 'Push', { ...row, pushed: 10 }],
    ]),
  ),
  // elbow bent, upper arm hanging: J4 90 = forearm level
  level: { arm: both(0, 20, 90), objects: loaded },
  up45: { arm: both(0, 20, 135), objects: loaded },
  down45: { arm: both(0, 20, 45), objects: loaded },
  levelJ1at20: { arm: both(20, 20, 90), objects: loaded },
  levelLow: { arm: both(0, 20, 90), objects: loaded, ...LOW },
}

const [, , row, seed, runs] = process.argv
if (row === 'list') console.log(Object.keys(ROWS).join(' '))
else {
  const robot = buildRobot({ elbows: true })
  const reference = run(robot, { ...UNDISTURBED, arm: both(0, 10, 0), rest: 6 }).end
  const nextStart = randomStarts(+seed)
  for (let i = 0; i < +runs; i++) {
    const { blocked, pushed, ...rest } = ROWS[row]
    const start = { ...nextStart(), fr: 2, armTorque: TORQUE, ...rest, rest: 30 }
    // the hand meets the obstacle at the start, after 30 or after 60 % of J1's way
    if (blocked) start.block = { ...blocked, at: [0, 0.3, 0.6][i % 3] }
    // the push starts somewhere between the first move and the power going off, 5 s later at the latest
    if (pushed) start.push = { F: pushed, dir: i * 2.4, at: -((i * 0.618) % 1) * 4 }
    const { end, hand } = run(robot, start)
    const kind = judgeSitting(end, reference)
    console.log(JSON.stringify({ row, s: +seed, i, kind, lean: rounded(end.lean), arm: end.touching.arm, ...(blocked && { hand: rounded(hand) }) }))
  }
}
