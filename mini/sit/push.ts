// Pushes the sitting robot, motors off, at shoulder height in eight directions.
// node push.ts SEED STARTS FRICTION
// Touch: 1 s at 10, 20, 30 and 40 N, judged 9 s after it ends. Slow push: 5 N more every second until the trunk has tilted by 15 degrees,
// a hip or ankle has rolled by 25, or anything but the feet touches the floor.
// Only starts that end sitting without a push count. dir: 0 = pushed forward, 90 = to the robot's left.
import { buildRobot, judgeSitting, randomStarts, rounded, run, UNDISTURBED } from './robot.ts'

const [, , seed, starts, friction = '2'] = process.argv
const fr = +friction
const robot = buildRobot()
const armsIn = [
  [0, -10],
  [0, -10],
]
const reference = run(robot, { ...UNDISTURBED, arm: armsIn, rest: 6 }).end
const nextStart = randomStarts(+seed)
const print = (row) => console.log(JSON.stringify({ s: +seed, fr, ...row }))

for (let i = 0; i < +starts; i++) {
  const start = { ...nextStart(), fr }
  const base = judgeSitting(run(robot, { ...start, rest: 16 }).end, reference)
  print({ i, base })
  if (base !== 'sits') continue
  for (let dir = 0; dir < 360; dir += 45) {
    const angle = (dir / 45) * (Math.PI / 4)
    for (const F of [10, 20, 30, 40]) {
      const r = run(robot, { ...start, rest: 16, push: { F, dir: angle } })
      print({ i, F, dir, kind: judgeSitting(r.end, reference), tilt: rounded(r.pushed.tilt) })
    }
    const { pushed } = run(robot, { ...start, rest: 45, push: { rate: 5, dir: angle } })
    print({ i, slow: rounded(pushed.force), dir, end: pushed.end ?? 'legs or floor', at3: rounded(pushed.forceAt3) })
  }
}
