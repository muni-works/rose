// Slow sit with the brake gone: two budgets for rose's simulation. Calculated, nothing measured. Run: node slowsit.ts
// 1. Bus: the pack can't take energy (nerv's Q1 blocks), only nerv's own load does. Energy that lifts the bus from a full pack to the mark.
const V0 = 50.4, MARK = 57, LOAD = 1.5 // V, V, W (nerv's lowest own load, nerv's estimate 2026-12-22, was 5)
for (const [n, C] of [["brake board unplugged, C7 aged and cold", 25e-6], ["the same with 4 x 20 uF at the limb ports", 105e-6], ["brake board connected but dead, aged", 1.5e-3]] as [string, number][])
  console.log(`${n}: ${(C * 1e6).toFixed(0)} uF, ${(.5 * C * (MARK ** 2 - V0 ** 2) * 1e3).toFixed(0)} mJ up to ${MARK} V; 10 W back lasts ${(.5 * C * (MARK ** 2 - V0 ** 2) / (10 - LOAD) * 1e3).toFixed(1)} ms`)
// 2. Heat of an RS06 standing still. Maker's stall table (arm/INTERFACES.md), from cold, on its heat sink. Loss = K * torque^2
const K = .2904, HOLD = 8, tab = [[17, 15], [20, 11]]
const J = Math.min(...tab.map(([T, s]) => K * T * T * s))
console.log(`budget from cold, 11 to 15 s: ${tab.map(([T, s]) => (K * T * T * s / 1e3).toFixed(2)).join(" and ")} kJ`)
// Warm start: the lasting 8 N.m bring the winding to its limit, the rise goes with torque^2. So after a long walk at root mean square W, 1 - (W/8)^2 of the budget is left
for (const w of [0, 3, 4, 5, 6, 7]) { const left = 1 - (w / HOLD) ** 2
  console.log(`walk at ${w} N.m rms: ${(left * 100).toFixed(0)} % left, ${(J * left / 1e3).toFixed(2)} kJ; allowed over the sit: ${[5, 8, 11, 14].map(s => `${s} s ${Math.sqrt(J * left / s / K).toFixed(1)}`).join(", ")} N.m rms`) }
// 3. audit, 2026-12-22: in a warm leg the lasting torque is less than 8 N.m, and EVERY window of the sit has to pass the maker's table, not only the mean over 14 s
const win = [[1, 36], [11, 20], [15, 17], [200, 11]]
for (const H of [8, 7, 6]) for (const w of [0, 4, 5, 6]) { const left = Math.max(0, 1 - (w / H) ** 2)
  console.log(`lasting ${H} N.m, walk ${w} N.m rms: ${(left * 100).toFixed(0)} % left; highest rms in any window of ${win.map(([s, T]) => `${s} s ${(T * Math.sqrt(left) * (s > 100 ? H / HOLD : 1)).toFixed(1)}`).join(", ")} N.m`) }
// 4. When nerv has to end a walk: the part of the reserve one slow sit needs, from its torque
for (const r of [8, 10, 12, 14]) { const need = r * r * 14 * K / J; console.log(`sit with ${r} N.m rms over 14 s needs ${(need * 100).toFixed(0)} % of the reserve: walk ends at the latest at limit - ${need.toFixed(2)} x (limit - cold)`) }

// 5. rose, 2026-12-22: walking turns the motor, so it gets the maker's table for TURNING (from cold, on the maker's heat sink): 11 N.m rated, 13 for 1360 s ...
// Part of the reserve used by walking for t seconds = (torque / torque the table allows for t)^2. The sit stays on the stalled budget J.
const turn = [[1360, 13], [280, 15], [70, 18], [21, 23]], RATED = 11
const allowed = (s: number) => { if (s >= 1360) return Math.max(RATED, 13 - (13 - RATED) * Math.min(1, (s - 1360) / 2240)) // assumed: down to rated after one hour
  for (let i = 1; i < turn.length; i++) if (s >= turn[i][0]) { const [a, A] = turn[i - 1], [b, B] = turn[i]; return A * (B / A) ** (Math.log(s / a) / Math.log(b / a)) } return 23 }
// one simulated slow sit (rose): torque^2 x time
const sit: [string, number, number][] = [["knee", 1430, 10.5], ["hip roll", 17, 11.5], ["hip pitch", 760, 5]] // joint, N^2m^2s, walking rms
for (const [j, s2, w0] of sit) { const need = K * s2 / J, stop = need + .1
  console.log(`\n${j}: sit needs ${(need * 100).toFixed(0)} %, walk ends at ${(stop * 100).toFixed(0)} % left`)
  for (const f of [...(j === "knee" ? [5, 7.3, 10.5, 11, 11.1, 13.7] : j === "hip roll" ? [7, 11.5, 12, 12.3, 15] : [3.5, 5, 6.5]).map(w => w / w0)]) for (const cool of [1, .85]) { const w = w0 * f, left = (t: number) => 1 - (w / cool / allowed(t)) ** 2
    let t = 21; while (t < 7200 && left(t) > stop) t *= 1.01
    console.log(`  walk ${w.toFixed(1)} N.m, mount ${cool === 1 ? "as the maker's" : "15 % worse"}: after 5 min ${(left(300) * 100).toFixed(0)} % left; walk ends after ${t >= 7200 ? "more than 2 h" : t <= 21.1 ? "under 21 s" : (t / 60).toFixed(1) + " min"} from cold`) } }

// 6. RS02 (hip yaw) and RS00 (one ankle motor), maker's tables from lymb (English manuals 260713), walking values from rose's POWER.md. Same method as part 5.
const small: [string, number[][], number, number, number, number, number[]][] = [ // name, turning table [s, N.m], rated turning, sit torque^2 x time, stall budget torque^2 x time near 14 s, stall table's time for it, walking rms
  ["hip yaw RS02", [[838, 9], [250, 10], [165, 11], [71, 12], [42, 13], [29, 14], [18, 15]], 6, 150, 15 ** 2 * 10, 10, [2.2, 6.5, 7.4]],
  ["ankle RS00", [[285, 6], [94, 7], [53, 8], [20, 10], [10, 12]], 5, 130, 9 ** 2 * 9, 9, [3.4, 4, 5, 5.2]]]
for (const [n, tb, rated, s2, bud, bs, walks] of small) { const stop = s2 / bud + .1, t0 = tb[0][0], T0 = tb[0][1]
  const al = (s: number) => { if (s >= t0) return Math.max(rated, T0 - (T0 - rated) * Math.min(1, (s - t0) / (3600 - t0)))
    for (let i = 1; i < tb.length; i++) if (s >= tb[i][0]) { const [a, A] = tb[i - 1], [b, B] = tb[i]; return A * (B / A) ** (Math.log(s / a) / Math.log(b / a)) } return tb.at(-1)![1] }
  console.log(`\n${n}: sit needs ${(100 * s2 / bud).toFixed(0)} % (stall table at ${bs} s), walk ends at ${(stop * 100).toFixed(0)} % left`)
  for (const w of walks) for (const cool of [1, .85]) { let t = tb.at(-1)![0]; while (t < 7200 && 1 - (w / cool / al(t)) ** 2 > stop) t *= 1.01
    console.log(`  walk ${w} N.m, mount ${cool === 1 ? "as the maker's" : "15 % worse"}: walk ends after ${t >= 7200 ? "more than 2 h" : (t / 60).toFixed(1) + " min"} from cold`) } }

// 7. rose's 105 simulated sits, 2026-12-22 (14.1 s, narrow body): typical and highest torque^2 x time of one motor. Ankle: the worst motor of each start (rose corrected 66 to 154); the other typical values are over all motors of that joint, so perhaps too low. How long may the walk before it be?
const turnT = (tb: number[][], rated: number, cool: number) => (s: number) => { const [t0, T0] = tb[0]; if (s >= t0) return cool * Math.max(rated, T0 - (T0 - rated) * Math.min(1, (s - t0) / (3600 - t0)))
  for (let i = 1; i < tb.length; i++) if (s >= tb[i][0]) { const [a, A] = tb[i - 1], [b, B] = tb[i]; return cool * A * (B / A) ** (Math.log(s / a) / Math.log(b / a)) } return cool * tb.at(-1)![1] }
for (const [n, tb, rated, bud, typ, top, walks] of [["knee RS06", turn, RATED, J / K, 830, 1820, [5, 8, 10.5, 11]], ["hip pitch RS06", turn, RATED, J / K, 280, 980, [5]], ["hip yaw RS02", small[0][1], 6, small[0][4], 85, 380, [2.2, 6.5, 7.4]], ["ankle RS00", small[1][1], 5, small[1][4], 154, 457, [3.4, 4, 5, 5.2]]] as [string, number[][], number, number, number, number, number[]][])
  for (const [w0, s2] of [["typical start", typ], ["worst start", top]] as [string, number][]) { const stop = s2 / bud + .1, T = (c: number, w: number) => { const al = turnT(tb, rated, c); let t = 1; if (1 - (w / al(tb.at(-1)![0])) ** 2 <= stop) return "under " + tb.at(-1)![0] + " s"; t = tb.at(-1)![0]; while (t < 7200 && 1 - (w / al(t)) ** 2 > stop) t *= 1.01; return t >= 7200 ? "over 2 h" : (t / 60).toFixed(1) + " min" }
    const max = (c: number) => (turnT(tb, rated, c)(270) * Math.sqrt(Math.max(0, 1 - stop))).toFixed(1)
    console.log(`${n}, ${w0}: sit needs ${(100 * s2 / bud).toFixed(0)} % + 10. Walk of 4.5 min fits up to ${max(1)} N.m (mount 15 % worse: ${max(.85)}). ${walks.map(w => `${w} N.m: ${T(1, w)} (${T(.85, w)})`).join(", ")}`) }
