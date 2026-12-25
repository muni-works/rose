// Mini, from the K1 recordings scaled as in load.ts / regen.ts: how long one leg port stays above a current, and what walking returns to the 48 V bus.
//   node --experimental-strip-types port-times.ts TRACE.booster.tsv...
import { readFileSync } from 'node:fs'
const kk = (o: number, kt: number) => 1.5 * o / kt ** 2, ETA = .85, HOT = 1.3
const R = [kk(.23, 1.09), kk(.23, 1.09), kk(.55, 1.22), kk(.23, 1.09)], A = kk(1.5, 1.48), PK = [36, 36, 17, 36]
const J = ['Hip_Pitch', 'Hip_Roll', 'Hip_Yaw', 'Knee_Pitch', 'Ankle_Pitch', 'Ankle_Roll'], s = 24.5 * 1.06 / (19.67 * .95), sw = Math.sqrt(.95 / 1.06)
const clip = (x: number, m: number) => Math.max(-m, Math.min(m, x)), LIM = [14, 16, 18, 20]
const best: Record<string, number> = {}, ev: Record<string, number> = {}, sh: Record<string, number> = {}, seen = new Set<string>()
let dur = 0, n = 0, Emax = 0, Pneg = 0, Etot = 0, KE = 0, dqm = 0, gap = 0
for (const f of process.argv.slice(2)) {
  const T = readFileSync(f, 'utf8'), key = T.length + T.slice(2000, 2300)
  if (seen.has(key)) continue
  seen.add(key)
  const L = T.trim().split('\n'), c = (L[1] ?? '').replace(/^# /, '').split('\t')
  if (!['tau_Left_Hip_Pitch', 't_policy_s', 'dq_Left_Hip_Pitch'].every(k => c.includes(k))) continue
  const w = L.slice(2).filter(l => l[0] !== '#').map(l => { const v = l.split('\t').map(Number); return Object.fromEntries(c.map((x, i) => [x, v[i]])) }).filter(x => x.vx !== 0 || x.wz !== 0)
  if (w.length < 100) continue
  n++
  const run: Record<string, number> = {}
  let E = 0
  for (let i = 1; i < w.length; i++) {
    const dt = w[i].t_policy_s - w[i - 1].t_policy_s
    if (!(dt > 0 && dt < .1)) { E = 0; for (const k in run) run[k] = 0; continue }
    dur += dt; gap = Math.max(gap, dt)
    let net = 0
    for (const S of ['Left', 'Right']) {
      const q = J.map(j => w[i][`dq_${S}_${j}`] * sw), t = J.map((j, m) => m < 4 ? clip(w[i][`tau_${S}_${j}`] * s, PK[m]) : w[i][`tau_${S}_${j}`] * s)
      const a = clip((t[4] + t[5]) / 2, 14), b = clip((t[4] - t[5]) / 2, 14)
      t[4] = a + b; t[5] = a - b // two ankle motors, capped
      let heat = A * (a * a + b * b), draw = 0
      for (let m = 0; m < 4; m++) heat += R[m] * t[m] ** 2
      t.forEach((x, m) => { const p = x * q[m]; draw += p > 0 ? p / ETA : p * ETA; net += p; dqm = Math.max(dqm, Math.abs(q[m])) })
      net += heat; draw += heat * HOT
      KE = Math.max(KE, .5 * .5 * (q[0] ** 2 + q[1] ** 2) + .5 * .05 * q[3] ** 2)
      for (const V of [36, 44, 50]) for (const I of LIM) {
        const k = `${V} V >${I} A`, r = S + k, on = draw / V > I
        if (on && !run[r]) ev[k] = (ev[k] ?? 0) + 1
        if (on) sh[k] = (sh[k] ?? 0) + dt
        run[r] = on ? (run[r] ?? 0) + dt : 0
        best[k] = Math.max(best[k] ?? 0, run[r])
      }
    }
    Pneg = Math.max(Pneg, -net)
    if (net < 0) Etot -= net * dt
    E = Math.max(0, E - net * dt); Emax = Math.max(Emax, E)
  }
}
console.log(`${n} different recordings, ${dur.toFixed(0)} s of walking, longest sample step ${(gap * 1e3).toFixed(0)} ms`)
for (const k in best) console.log(k.padEnd(12), `longest ${best[k].toFixed(3)} s, ${ev[k] ?? 0} times, ${(100 * (sh[k] ?? 0) / dur / 2).toFixed(2)} % of the time`)
console.log(`returned, winding loss only: most stored at once ${Emax.toFixed(2)} J, peak ${Pneg.toFixed(0)} W, average ${(Etot / dur).toFixed(2)} W; most movement energy in one leg ${KE.toFixed(1)} J; fastest joint ${dqm.toFixed(1)} rad/s`)
