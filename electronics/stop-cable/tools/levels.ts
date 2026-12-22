// Worst-case levels of the two stop loops, as nerv sees them.
//   node --experimental-strip-types levels.ts [5v|3v3] [lowest supply] [highest supply]
//   5v-r188 and 5v-r90 are the same with R188 shorted or R90 open.
// Tries every combination of the lowest and highest value of each part. DC only: no timing, no 48 V case.
// Wires: A = STOP_NC, B = GND, C = STOP2_NC, D = STOP2_RET. A-B is contact 1, C-D is contact 2.
// E = START, the start button (normally open) joins it to D. R_START pulls it down on nerv.
type Range = [number, number];
type Values = { r90: number; r174: number; r188: number; gnd: number; box1: number; box2: number; divider: number; supply: Range };
type Case = { name: string; pressed?: boolean; start?: boolean; short?: [string, string] };
const R_START = 10e3;

const sets: Record<string, Values> = {
  "5v": { r90: 2200, r174: 1500, r188: 560, gnd: 21.5, box1: 60, box2: 150, divider: 80e3, supply: [4.75, 5.1] },
  "5v-r188": { r90: 2200, r174: 1500, r188: 0.01, gnd: 21.5, box1: 60, box2: 150, divider: 80e3, supply: [4.75, 5.1] },
  "5v-r90": { r90: 1e9, r174: 1500, r188: 560, gnd: 21.5, box1: 60, box2: 150, divider: 80e3, supply: [4.75, 5.1] },
  "3v3": { r90: 1200, r174: 1100, r188: 270, gnd: 21.5, box1: 60, box2: 100, divider: 1e9, supply: [3.2, 3.4] },
};
const cases: Case[] = [
  { name: "closed" },
  { name: "pressed", pressed: true },
  { name: "STOP_NC to STOP2_NC", short: ["A", "C"] },
  { name: "STOP_NC to STOP2_RET", short: ["A", "D"] },
  { name: "GND to STOP2_NC", short: ["B", "C"] },
  { name: "GND to STOP2_RET", short: ["B", "D"] },
  { name: "contact 1 shorted", short: ["A", "B"] },
  { name: "contact 2 shorted", short: ["C", "D"] },
  { name: "contact 1 shorted, pressed", short: ["A", "B"], pressed: true },
  { name: "contact 2 shorted, pressed", short: ["C", "D"], pressed: true },
  { name: "start pressed", start: true },
  { name: "stop and start pressed", pressed: true, start: true },
  { name: "START to STOP_NC", short: ["E", "A"] },
  { name: "START to STOP_NC, start pressed", short: ["E", "A"], start: true },
  { name: "START to STOP_NC, stop pressed", short: ["E", "A"], pressed: true },
  { name: "START to STOP_NC, both pressed", short: ["E", "A"], pressed: true, start: true },
  { name: "START to GND", short: ["E", "B"] },
  { name: "START to GND, start pressed", short: ["E", "B"], start: true },
  { name: "START to GND, stop pressed", short: ["E", "B"], pressed: true },
  { name: "START to GND, both pressed", short: ["E", "B"], pressed: true, start: true },
  { name: "START to STOP2_NC", short: ["E", "C"] },
  { name: "START to STOP2_NC, start pressed", short: ["E", "C"], start: true },
  { name: "START to STOP2_NC, stop pressed", short: ["E", "C"], pressed: true },
  { name: "START to STOP2_NC, both pressed", short: ["E", "C"], pressed: true, start: true },
  { name: "START to STOP2_RET", short: ["E", "D"] },
  { name: "START to STOP2_RET, start pressed", short: ["E", "D"], start: true },
  { name: "START to STOP2_RET, stop pressed", short: ["E", "D"], pressed: true },
  { name: "START to STOP2_RET, both pressed", short: ["E", "D"], pressed: true, start: true },
];

const within = (v: number, tolerance: number): Range => [v * (1 - tolerance), v * (1 + tolerance)];
const nodes = ["An", "Cn", "Dn", "En", "A", "B", "C", "D", "E"]; // *n = nerv's side of the fuse and resistor

function solve(p: Record<string, number>, c: Case) {
  const parts: [string, string, number][] = [
    ["V", "An", p.r90], ["Cn", "G", p.r174], ["V", "Dn", p.r188],
    ["An", "A", p.wireA + p.cable], ["G", "B", p.wireB + p.cable],
    ["An", "G", p.divider], ["Cn", "G", p.divider], // in front of the processor pins
    ["Cn", "C", p.wireC + p.cable], ["Dn", "D", p.wireD + p.cable],
    ["En", "G", p.rstart], ["En", "E", p.wireD + p.cable],
  ];
  if (!c.pressed) parts.push(["A", "B", p.box1 + p.contact], ["C", "D", p.box2 + p.contact]);
  if (c.start) parts.push(["D", "E", p.contact]);
  if (c.short) parts.push([c.short[0], c.short[1], p.short]);

  const n = nodes.length;
  const m = nodes.map(() => Array(n + 1).fill(0));
  for (const [a, b, ohm] of parts) {
    const g = 1 / Math.max(ohm, 1e-3);
    for (const [x, y] of [[a, b], [b, a]]) {
      const i = nodes.indexOf(x);
      if (i < 0) continue;
      m[i][i] += g;
      const j = nodes.indexOf(y);
      if (j >= 0) m[i][j] -= g;
      else m[i][n] += (y === "V" ? p.supply : 0) * g;
    }
  }
  for (const i of [0, 1, 2, 3]) m[i][n] -= p.leak; // clamps
  for (let i = 0; i < n; i++) m[i][i] += 1e-9;
  for (let i = 0; i < n; i++) {
    let best = i;
    for (let k = i; k < n; k++) if (Math.abs(m[k][i]) > Math.abs(m[best][i])) best = k;
    [m[i], m[best]] = [m[best], m[i]];
    for (let k = 0; k < n; k++) {
      if (k === i) continue;
      const f = m[k][i] / m[i][i];
      if (f) for (let j = i; j <= n; j++) m[k][j] -= f * m[i][j];
    }
  }
  const v = (i: number) => m[i][n] / m[i][i];
  return { stop1: v(0), stop2: v(1), start: v(3), mA1: ((p.supply - v(0)) / p.r90) * 1e3, mA2: ((p.supply - v(2)) / p.r188) * 1e3 };
}

const name = process.argv[2] ?? "5v";
const v = sets[name];
if (!v) throw new Error(`unknown set ${name}, use one of ${Object.keys(sets).join(", ")}`);
if (process.argv[3]) v.supply = [Number(process.argv[3]), Number(process.argv[4] ?? v.supply[1])];
const ranges: Record<string, Range> = {
  r90: within(v.r90, 0.015), r174: within(v.r174, 0.015), r188: within(v.r188, 0.015),
  wireA: within(48.5, 0.1), wireC: within(48.5, 0.1), wireD: within(48.5, 0.1), wireB: within(v.gnd, 0.1), // resistor plus fuse
  box1: within(v.box1, 0.015), box2: within(v.box2, 0.015),
  rstart: within(R_START, 0.015), divider: within(v.divider, 0.015), cable: [0, 3], contact: [0, 10], short: [0, 5], leak: [0, 50e-6], supply: v.supply,
};
const keys = Object.keys(ranges);
const f = (x: number) => x.toFixed(2);
console.log(`${name}: ${JSON.stringify(v)}`);
for (const c of cases) {
  const lo = { stop1: Infinity, stop2: Infinity, start: Infinity, mA1: Infinity, mA2: Infinity };
  const hi = { stop1: -Infinity, stop2: -Infinity, start: -Infinity };
  for (let bits = 0; bits < 1 << keys.length; bits++) {
    const p: Record<string, number> = {};
    keys.forEach((k, i) => (p[k] = ranges[k][(bits >> i) & 1]));
    const r = solve(p, c);
    for (const k of ["stop1", "stop2", "start", "mA1", "mA2"] as const) lo[k] = Math.min(lo[k], r[k]);
    for (const k of ["stop1", "stop2", "start"] as const) hi[k] = Math.max(hi[k], r[k]);
  }
  const current = c.name === "closed" ? `  at least ${f(lo.mA1)} and ${f(lo.mA2)} mA` : "";
  console.log(`${c.name.padEnd(38)} STOP_NC ${f(lo.stop1)} to ${f(hi.stop1)} V   STOP2_NC ${f(lo.stop2)} to ${f(hi.stop2)} V   START ${f(lo.start)} to ${f(hi.start)} V${current}`);
}
