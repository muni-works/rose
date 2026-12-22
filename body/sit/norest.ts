// Sits down for real, with zero (or any) joint friction all the time, stays without power, then gets up again.
// BODY=narrow HIP=95 node norest.ts SEED RUNS '{"fr":0,"rests":{"play":2}}' [seconds without power] [starts to skip]
// HOLDS = no fall, nothing but feet on the floor, and no joint moves more than 1 degree in the last 5 s. Zero friction leaves slow settling inside the grooves.
// Per start: how it sat after that time, and whether it stood afterwards. DO NOT MAKE anything from this.
import { buildRobot, judgeSitting, randomStarts, run, UNDISTURBED } from './robot.ts'
const [, , seed, runs, options = '{}', still = '10', skip = '0'] = process.argv, o = JSON.parse(options)
const robot = buildRobot(), sit = run(robot, { ...UNDISTURBED, rest: 10 }).end, next = seed === 'ref' ? () => ({ ...UNDISTURBED }) : randomStarts(+seed)
const lean = (p) => [p.back, p.forward, p.side].map((x) => x.toFixed(0)).join('/') // back / forward / side
for (let i = 0; i < +skip; i++) next()
for (let i = +skip; i < +skip + +runs; i++) {
  const start = { ...next(), ...o, rest: +still }, a = run(robot, start), b = run(robot, { ...start, gap: 9, rise: { T: 3, gd: .05, fr: o.fr } })
  const e = a.end, slow = e.moved ? Math.max(...e.moved.slice(0, -3)) : 99, holds = !/fell/.test(judgeSitting(e, sit)) && slow <= 1 && e.complete, big = Object.entries(e.joints).filter(([n]) => /roll|yaw|waist/.test(n)).sort((x, y) => Math.abs(y[1]) - Math.abs(x[1]))[0]
  console.log(`${seed} ${i}  ${holds ? 'HOLDS' : 'NO'} | ${judgeSitting(e, sit)} | sideways or twisted most ${big[0]} ${big[1].toFixed(1)}, lean ${e.lean.toFixed(0)}/${e.side.toFixed(0)}, speed ${e.speed.toFixed(3)}, moved ${e.moved ? Math.max(...e.moved.slice(0, -3)).toFixed(2) : '-'} | up: ${b.kind}, ${b.allAmps?.toFixed(0)} A, knee ${b.knee?.toFixed(0)} N.m, slid ${b.slip?.toFixed(0)} mm | slope ${start.slope.toFixed(1)} | leans down ${lean(b.tilted.down)}, up ${lean(b.tilted.up)}`)
}
process.exit(0)
