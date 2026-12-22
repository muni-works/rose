// Lists every part that sits between a pack-voltage net and a logic net, and fails until each has a written result for
// "this part fails as a dead short". On nerv one dead breaker chip could have put 54 V on both STOP latches this way.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/bridge-check/bridge.ts board.vcad --high NET... [--low NET]... [--logic NET]... [--read FILE] [--json]
//
// Exit 0: every bridge has a result, and none is unsafe. 1: a result is missing, outdated or unsafe. 64: nothing checked.
// It says which parts to look at. Following the fault from there is a person's work: see README.md.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

export type Pin = { number: string; name?: string };
export type Part = { ref: string; value: string; pins: Pin[]; properties?: { lib_id?: string } };
export type Schematic = { components: Part[]; nets: Record<string, string[]> };
/** A person's result for one part. `ends` is the text the check printed; the result is void when it changes. */
export type Reading = { value: string; ends: string; by: string; safe: boolean; why: string };
export type Status = "unsafe" | "open" | "safe";
export type Row = { ref: string; value: string; ends: string; status: Status; why: string };
export type Options = { high: string[]; low?: string[]; logic?: string[] };
export type Report = { rows: Row[]; high: string[]; unused: string[]; /** Parts on a high net that reach no logic net. */ noLogic: string[]; total: number };

const GROUND = /^(?:[A-Z0-9]+_)?[APDS]?GND(?:_[A-Z0-9]+)?$|^VSS[A-Z]?$/i;
/** Resistors up to this many ohms, or of unreadable value, pass the voltage on. A larger one is a bridge: the only thing between the two nets. */
const PASSES = 100;

const ohms = (value: string): number | undefined => {
  const m = /^(\d+(?:\.\d+)?)(m|[RkKM])?(\d*)(?=$|[\s,(])/.exec(value);
  return m ? Number(m[3] ? `${m[1]}.${m[3]}` : m[1]) * ({ m: 1e-3, k: 1e3, K: 1e3, M: 1e6 }[m[2]] ?? 1) : undefined;
};
type End = { net: string; names: string[] };
/** True when `text` lists exactly these pins, in any order. It's never split up, because pin names can hold brackets and commas. */
const lists = (text: string, names: string[]): boolean =>
  names.length === 1 ? text === names[0] : names.some((n, i) => text.startsWith(`${n}, `) && lists(text.slice(n.length + 2), names.toSpliced(i, 1)));
/** True when `text` is what the check prints for these ends. vcad exports differ in the order of a part's pins, which doesn't change the circuit. */
const says = (text: string, sides: End[][]): boolean => {
  const ends = sides.flatMap((side, i) => side.map((end, k) => ({ ...end, before: k ? ", " : i ? " | " : "" })));
  const from = (rest: string, [end, ...more]: typeof ends): boolean => {
    if (!end) return rest === "";
    const open = `${end.before}${end.net} (`;
    // The list ends at the ")" after which everything else fits too.
    return rest.startsWith(open) && [...rest.matchAll(/\)/g)].some(({ index }) => index >= open.length && lists(rest.slice(open.length, index), end.names) && from(rest.slice(index + 1), more));
  };
  return from(text, ends);
};
/** Some vcad exports write an unnamed pin as "~" instead of its number. That only does for parts that work the same both ways round. */
const eitherWay = (part: Part) => part.pins.length === 2 && /^Device:[RCL](_Small)?$/.test(part.properties?.lib_id ?? "") && !/\b(alu|polymer|tantalum|electrolytic)/i.test(part.value);
/** Volts of a supply whose name states them: +3V3, 12V, +5V_BK. Such a net is what the check protects, so it never counts as high. */
const named = (net: string) => {
  const m = /^\+?(\d+)V(\d*)(?:_|$)/.exec(net);
  return m ? Number(`${m[1]}.${m[2] || 0}`) : undefined;
};

/** Pairs of pins that carry the voltage on while the part works: fuse, coil, small resistor, switch, diode forwards. */
const passes = (part: Part): [string, string][] => {
  const symbol = part.properties?.lib_id ?? "";
  const by = (name: RegExp) => part.pins.filter((p) => name.test(p.name ?? "")).map((p) => p.number);
  const both = (a: string[], b: string[]) => a.flatMap((x) => b.flatMap((y): [string, string][] => [[x, y], [y, x]]));
  const all = part.pins.map((p) => p.number);
  if (/^Device:(Fuse|Polyfuse|L|FerriteBead)(_|$)/.test(symbol)) return both(all, all);
  if (/^Device:R(_|$)/.test(symbol)) return (ohms(part.value) ?? 0) <= PASSES ? both(all, all) : [];
  // By pin name, because boards draw their own symbols for switches.
  if (by(/^G$/).length) return both(by(/^D$/), by(/^S$/));
  if (/^Transistor_BJT/.test(symbol)) return both(by(/^C$/), by(/^E$/));
  // Some diode symbols name no pins. Then both ways count, which can only list too much.
  if (/^(Device:D(_|$)|Diode:)/.test(symbol) && !by(/^(A\d?|K)$/).length) return both(all, all);
  if (/^(Device:D(_|$)|Diode:)/.test(symbol)) return by(/^A$/).flatMap((a) => by(/^K$/).map((k): [string, string] => [a, k]));
  // Several separate diodes in one part, by pin name again: A1 to K1, A2 to K2.
  return by(/^A\d$/).flatMap((a) => by(new RegExp(`^K${part.pins.find((p) => p.number === a)!.name![1]}$`)).map((k): [string, string] => [a, k]));
};

export const check = (sch: Schematic, options: Options, readings: Record<string, Reading> = {}): Report => {
  const low = new Set(options.low);
  const logic = new Set(options.logic);
  const netOf = new Map(Object.entries(sch.nets).flatMap(([net, pins]) => pins.map((p) => [p, net] as const)));
  const ground = (net: string) => GROUND.test(net) || low.has(net);
  const stops = (net: string) => ground(net) || logic.has(net) || named(net) !== undefined;

  const high = new Set(options.high);
  const links = sch.components.flatMap((p) => passes(p).map(([a, b]) => [netOf.get(`${p.ref}.${a}`), netOf.get(`${p.ref}.${b}`)]));
  for (let size = 0; size !== high.size; ) {
    size = high.size;
    for (const [a, b] of links) if (a && b && high.has(a) && !stops(b)) high.add(b);
  }

  const noLogic: string[] = [];
  const rows = sch.components.flatMap((part): Row[] => {
    const pins = new Map<string, string[]>();
    for (const { number, name } of part.pins) {
      const net = netOf.get(`${part.ref}.${number}`);
      if (net && !ground(net)) pins.set(net, [...new Set([...(pins.get(net) ?? []), (name === "~" ? "" : name) || number])]);
    }
    const side = (wanted: boolean) => [...pins].filter(([net]) => high.has(net) === wanted).map(([net, names]): End => ({ net, names })).sort((a, b) => (a.net < b.net ? -1 : 1));
    const [from, to] = [side(true), side(false)];
    if (from.length && !to.length) noLogic.push(part.ref);
    if (!from.length || !to.length) return [];
    const row = { ref: part.ref, value: part.value, ends: [from, to].map((side) => side.map(({ net, names }) => `${net} (${names.join(", ")})`).join(", ")).join(" | ") };
    const read = readings[part.ref];
    const unnamed = [from, to].map((side) => side.map(({ net }) => ({ net, names: ["~"] })));
    const same = (ends: string) => says(ends, [from, to]) || (eitherWay(part) && says(ends, unnamed));
    if (!read) return [{ ...row, status: "open", why: "no result written" }];
    if (read.value !== part.value || !same(read.ends)) return [{ ...row, status: "open", why: "the result on file is for another part or other nets" }];
    if (!read.by || !read.why) return [{ ...row, status: "open", why: "the result on file lacks a name or a reason" }];
    return [{ ...row, status: read.safe === true ? "safe" : "unsafe", why: `${read.by}: ${read.why}` }];
  });
  // A pin the netlist names but the part doesn't have can't be followed, so its part may be missing above.
  const known = new Set(sch.components.flatMap((c) => c.pins.map((p) => `${c.ref}.${p.number}`)));
  for (const [at, net] of netOf) if (!known.has(at) && !ground(net)) rows.push({ ref: at.split(".")[0], value: "", ends: `${net} (${at})`, status: "open", why: "the netlist names a pin this part doesn't have" });
  const listed = new Set(rows.map((r) => r.ref));
  return { rows, high: [...high].sort(), unused: Object.keys(readings).filter((r) => !listed.has(r)), noLogic, total: sch.components.length };
};

const main = (argv: string[]) => {
  const flags = ["--high", "--low", "--logic", "--read"];
  const given = (flag: string) => argv.filter((_, i) => argv[i - 1] === flag);
  const file = argv.find((a, i) => !a.startsWith("--") && !flags.includes(argv[i - 1]));
  const strange = argv.filter((a, i) => a.startsWith("--") && ![...flags, "--json"].includes(a) || (flags.includes(a) && (argv[i + 1] ?? "--").startsWith("--")));
  if (strange.length) console.error(`${strange.join(", ")}: no such option, or nothing after it`);
  if (!file || !given("--high").length || strange.length) {
    console.error("usage: node bridge.ts board.vcad --high NET... [--low NET]... [--logic NET]... [--read FILE] [--json]");
    return 64;
  }
  const sch: Schematic | undefined = JSON.parse(readFileSync(file, "utf8")).schematic;
  if (!sch?.components?.length) {
    console.error(`${file}: no parts in it, so nothing was checked`);
    return 64;
  }
  const unknown = ["--high", "--low", "--logic"].flatMap(given).filter((n) => !(n in sch.nets));
  if (unknown.length) {
    console.error(`${unknown.join(", ")}: no such net`);
    return 64;
  }
  const [readFile] = given("--read");
  const r = check(sch, { high: given("--high"), low: given("--low"), logic: given("--logic") }, readFile ? JSON.parse(readFileSync(readFile, "utf8")) : {});
  const of = (s: Status) => r.rows.filter((x) => x.status === s);
  if (argv.includes("--json")) console.log(JSON.stringify(r, null, 1));
  else {
    for (const s of ["unsafe", "open", "safe"] as const) for (const x of of(s)) console.log(`${s.toUpperCase().padEnd(7)}${x.ref.padEnd(6)}${x.value}\n${" ".repeat(13)}${x.ends}\n${" ".repeat(13)}${x.why}`);
    console.log(`\n${r.total} parts, ${r.rows.length} between high and logic nets: ${of("unsafe").length} unsafe, ${of("open").length} without a valid result, ${of("safe").length} safe`);
    console.log(`Counted as high (${r.high.length}): ${r.high.join(" ")}`);
    if (r.noLogic.length) console.log(`On a high net, but on no logic net (${r.noLogic.length}): ${r.noLogic.join(" ")}`);
    if (r.unused.length) console.log(`Results for parts that are no longer listed: ${r.unused.join(" ")}`);
    console.log("Not covered: shorts between neighbouring tracks, pins or contacts, and what happens after the first logic net");
  }
  return of("unsafe").length || of("open").length ? 1 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
