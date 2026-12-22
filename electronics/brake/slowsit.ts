// Slow sit with the brake gone: two budgets for rose's simulation. Calculated, nothing measured. Run: node slowsit.ts
// 1. Bus: the pack can't take energy (nerv's Q1 blocks), only nerv's own load does. Energy that lifts the bus from a full pack to the mark.
const V0 = 50.4, MARK = 57, LOAD = 5 // V, V, W (nerv's own load is an estimate)
for (const [n, C] of [["brake board unplugged, C7 aged and cold", 25e-6], ["the same with 4 x 20 uF at the limb ports", 105e-6], ["brake board connected but dead, aged", 1.5e-3]] as [string, number][])
  console.log(`${n}: ${(C * 1e6).toFixed(0)} uF, ${(.5 * C * (MARK ** 2 - V0 ** 2) * 1e3).toFixed(0)} mJ up to ${MARK} V; 10 W back lasts ${(.5 * C * (MARK ** 2 - V0 ** 2) / (10 - LOAD) * 1e3).toFixed(1)} ms`)
// 2. Heat of an RS06 standing still. Maker's stall table (arm/INTERFACES.md), from cold, on its heat sink. Loss = K * torque^2
const K = .2904, HOLD = 8, tab = [[17, 15], [20, 11]]
const J = Math.min(...tab.map(([T, s]) => K * T * T * s))
console.log(`budget from cold, 11 to 15 s: ${tab.map(([T, s]) => (K * T * T * s / 1e3).toFixed(2)).join(" and ")} kJ`)
// Warm start: the lasting 8 N.m bring the winding to its limit, the rise goes with torque^2. So after a long walk at root mean square W, 1 - (W/8)^2 of the budget is left
for (const w of [0, 3, 4, 5, 6, 7]) { const left = 1 - (w / HOLD) ** 2
  console.log(`walk at ${w} N.m rms: ${(left * 100).toFixed(0)} % left, ${(J * left / 1e3).toFixed(2)} kJ; allowed over the sit: ${[5, 8, 11, 14].map(s => `${s} s ${Math.sqrt(J * left / s / K).toFixed(1)}`).join(", ")} N.m rms`) }
