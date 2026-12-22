// Every net over 25 V in normal use has to be in the clearance class HV48, by the written voltages, not by hand.
//   vcad export nogn.loon board.vcad --no-cache
//   node tools/hv_class.ts board.vcad
// Fails if a net over 25 V is missing in the class, if a net in the class isn't over 25 V, or if a part (plugs excepted)
// joins such a net to one without a written voltage. So a new net on the 48 V side can't be forgotten quietly.
import { readFileSync } from "node:fs";

const LIMIT = 25;
const here = new URL("..", import.meta.url).pathname;
type Sch = { components: { ref: string }[]; nets: Record<string, string[]> };
const find = (o: any): Sch | undefined => {
  if (!o || typeof o !== "object") return undefined;
  if (Array.isArray(o.components) && o.nets && !Array.isArray(o.nets)) return o;
  for (const v of Object.values(o)) { const r = find(v); if (r) return r; }
  return undefined;
};
const [file] = process.argv.slice(2);
const sch = file ? find(JSON.parse(readFileSync(file, "utf8"))) : undefined;
if (!sch) { console.error("usage: node tools/hv_class.ts board.vcad"); process.exit(64); }

const written = JSON.parse(readFileSync(here + "nogn.volts.json", "utf8"));
// `neighbours`: low in normal use, no fault voltage written yet, so the voltage check doesn't read them.
const volts: Record<string, { high: number }> = { ...written.nets, ...written.neighbours };
const inClass = [...readFileSync(here + "nogn.loon", "utf8").matchAll(/^\[EcadInClass "([^"]+)" "HV48"\]/gm)].map((m) => m[1]);
const high = Object.keys(volts).filter((n) => volts[n].high > LIMIT);

const parts = new Map<string, Set<string>>();
for (const [net, pins] of Object.entries(sch.nets)) for (const p of pins) {
  const ref = p.slice(0, p.lastIndexOf("."));
  if (!parts.has(ref)) parts.set(ref, new Set());
  parts.get(ref)!.add(net);
}
const problems = [
  ...high.filter((n) => !inClass.includes(n)).map((n) => `${n}: ${volts[n].high} V, not in HV48`),
  ...inClass.filter((n) => !high.includes(n)).map((n) => `${n}: in HV48, but not written as over ${LIMIT} V`),
  ...Object.keys(volts).filter((n) => !(n in sch.nets)).map((n) => `${n}: has a voltage, but isn't on the board`),
  ...[...parts].filter(([ref, nets]) => !/^J\d/.test(ref) && [...nets].some((n) => high.includes(n)))
    .flatMap(([ref, nets]) => [...nets].filter((n) => !(n in volts) && n !== "GND").map((n) => `${n}: no written voltage, touches the 48 V side at ${ref}`)),
];
console.log(problems.length ? problems.join("\n") : `ok: ${high.length} nets over ${LIMIT} V, all in HV48, every neighbour has a voltage`);
process.exitCode = problems.length ? 1 : 0;
