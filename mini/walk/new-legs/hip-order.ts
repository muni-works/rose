// rook full: does it matter which hip motor comes first? Same tuned walk and shoves as ankle.ts, on the mini, printed for 1.82 m and 70 kg.
// GEO picks the order: '{"order":"pry",...}' forward/back, sideways, turn (mini) or '{"order":"pyr",...}' forward/back, turn, sideways (full).
// "dt":0.01443,"ds":0.01443,"knees":2 adds rook full's longer legs (24 mm each, full size) and its second knee motor. Both only work with "pyr".
// Run: GEO='{"order":"pyr","zp":-0.041,"zr":-0.13,"yr":0.078,"zk":-0.316}' node hip-order.ts [plain|shoves|others] [part] [parts]
import { run, JN, GEO } from './walk.ts'
import { readFileSync } from 'node:fs'
const { vc, vmax, step, width, h, ...gt } = JSON.parse(readFileSync(new URL('tuned.json', import.meta.url), 'utf8')).mu, D = Math.PI / 180
const [,, set = 'shoves', part = '0', parts = '1'] = process.argv, J = set === 'plain' ? 0 : 8, n = J ? 24 : 8, off = set === 'others' ? 100 : 0
const BIG = 70 * 1.82 / (27.15 * 1.094), HALF = 28, yb = GEO.order === 'pyr' ? .0349 : .0499 // torque scale; the hip's limit, 120 in full size; forward/back motor's output from the middle
const at = (A: number[], f: number) => { A.sort((x, y) => x - y); return Math.round(A[Math.floor(f * (A.length - 1))] * BIG) }, rms = (A: number[]) => Math.round(Math.sqrt(A.reduce((q, x) => q + x * x, 0) / A.length) * BIG)
for (let s = +part; s < n; s += +parts) { const a = (s * 45 + (off ? 22.5 : 0)) * D, Q: number[][] = [[], [], [], [], [], []], B: number[] = []; let ids: number[] = []
  const r: any = run({ push: J ? [{ t: 3.1 + .037 * s, J: [J * Math.cos(a), J * Math.sin(a), 0] }] : [], est: 1, play: .25, legs: true, lim: HALF, step, width, h: h + ((GEO.dt ?? 0) + (GEO.ds ?? 0)) * .91, vmax, g: { fx: 0, ...gt }, vx: vc * .8, vlim: 7.6, T: J ? 6 : 8, seed: 300 + off + s, stepper: ({ mj, m, d, va, t, k, tilt }: any) => {
    if (!ids.length) ids = ['l0', 'r0'].map(x => mj.mj_name2id(m, mj.mjtObj.mjOBJ_BODY.value ?? mj.mjtObj.mjOBJ_BODY, x))
    const on = t > 1 && tilt < 25; if (on) for (const i of [0, 1]) for (let j = 0; j < 6; j++) Q[j].push(Math.abs(d.qfrc_applied[va[i][j]]))
    mj.mj_step(m, d); if (!on || k % 5) return
    // tipping: the moment across the forward/back axis, at the motor's output
    mj.mj_rnePostConstraint(m, d); ids.forEach((b, i) => { const f = Array.from({ length: 6 }, (_, q) => d.cfrc_int[6 * b + q]), R = Array.from({ length: 9 }, (_, q) => d.xmat[9 * b + q]), rt = m.body_rootid[b], y = (i ? -1 : 1) * (yb - .068)
      const p = [0, 1, 2].map(q => d.xpos[3 * b + q] + R[3 * q + 1] * y - d.subtree_com[3 * rt + q]), F = f.slice(3), M = [f[0] - (p[1] * F[2] - p[2] * F[1]), f[1] - (p[2] * F[0] - p[0] * F[2]), f[2] - (p[0] * F[1] - p[1] * F[0])], ax = [R[1], R[4], R[7]], along = M[0] * ax[0] + M[1] * ax[1] + M[2] * ax[2]
      B.push(Math.hypot(...M.map((v, q) => v - along * ax[q]))) }) } } as any)
  console.log(JSON.stringify({ order: GEO.order, set, s, up: r.fall === null, ...Object.fromEntries([...JN.map((j, i) => [j, Q[i]] as const), ['tipping', B] as const].map(([j, A]) => [j, [rms(A), at(A, .99), at(A, 1)]])) })) }
