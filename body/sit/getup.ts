// Sits down, 3 s without power, then gets up again, everything varied together, with nerv's current limits.
// node getup.ts SEED RUNS '{"dy":0.05}' '{"T":3,"gd":0.05,"leg":14,"all":28}'   SEED ref = the undisturbed run
// dy: weight shifted sideways, m. T: time to rise, s. leg, all: current limits in A at 36 V.
// fr: joint friction while rising, N.m; random 0.3 to 2 if not given.
import { buildRobot, randomStarts, rounded, run, UNDISTURBED } from './robot.ts'

const [, , seed, runs, startOptions = '{}', riseOptions = '{}'] = process.argv
const { dy = 0, ...changes } = JSON.parse(startOptions)
const rise = { T: 3, gd: 0.05, ...JSON.parse(riseOptions) }
const undisturbed = seed === 'ref'
const robot = buildRobot()
const nextStart = undisturbed ? () => ({ ...UNDISTURBED }) : randomStarts(+seed)

let s = (+seed || 1) * 977 + 5
const nextFriction = () => {
  s = (s * 48271) % 2147483647
  return 0.3 + (1.7 * s) / 2147483647
}
for (let i = 0; i < 5; i++) s = (s * 48271) % 2147483647

const whole = (x) => Math.round(x)
for (let i = 0; i < +runs; i++) {
  const friction = rise.fr ?? (undisturbed ? undefined : nextFriction())
  const start = { ...nextStart(), gap: 9, fr: 2, ...changes, rise: { ...rise, fr: friction } }
  start.com = [start.com[0], start.com[1] + dy, start.com[2]]
  const r = run(robot, start)
  console.log(
    JSON.stringify({
      s: seed,
      i,
      kind: r.kind,
      legA: rounded(r.legAmps),
      allA: rounded(r.allAmps),
      all1sW: whole(r.oneSecondWatts),
      kn: rounded(r.knee),
      share: rounded(r.share),
      lf: rounded(r.factor),
      alpha: rounded(r.scale),
      sat: rounded(r.limited),
      lean: r.leans.map(rounded),
      dh: whole(r.up),
      slip: whole(r.slip),
      fl: rounded(r.end.lean),
      mg: Object.values(r.end.margin).map(whole),
      kg: rounded(r.kg),
      fr: rounded(friction),
      spd: rounded(r.end.speed),
    }),
  )
}
