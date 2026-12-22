// Checks polarised capacitors, LEDs, clamp chips and one-way symbols, and names every diode a person must read.
// The direction of discrete clamps and rectifiers is checked by multisim (hart-check, run=clamps), not here.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/polarity-check/polarity.ts board.vcad [--low NET]... [--read FILE] [--json]
//
// Exit 0: nothing wrong and nothing undecided. 1: a part is backwards, or its symbol hides its direction.
// 2: a person must read some parts. Their reading goes in a file (see README.md) and is void when a net changes.
// It starts from the full part list and names every part it could not decide. An undecided part is not a pass.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

export type Pin = { number: string; name?: string };
export type Part = { ref: string; value: string; footprintId?: string; pins: Pin[]; properties?: { lib_id?: string } };
export type Schematic = { components: Part[]; nets: Record<string, string[]> };
/** backwards: connected the wrong way round. symbol: connected, but drawn so the direction can't be trusted. */
export type Status = "backwards" | "symbol" | "undecided" | "ok";
export type Row = { ref: string; value: string; symbol: string; status: Status; why: string };
export type Reading = { value: string; ends: string; by: string; why: string };
export type Report = { rows: Row[]; clampTool: string[]; unpolarised: string[]; notCovered: string[]; total: number };

const GROUND = /^(?:[A-Z0-9]+_)?[APDS]?GND(?:_[A-Z0-9]+)?$|^VSS[A-Z]?$/i;

// Anode and cathode pin pairs of the multi-diode parts, from KiCad's symbols and the makers' sheets.
const PAIRS: Record<string, [string, string][]> = {
  "Diode:BAT54C": [["1", "3"], ["2", "3"]],
  "Diode:BAV70": [["1", "3"], ["2", "3"]],
  "Diode:BAT54S": [["1", "3"], ["3", "2"]],
  "Diode:BAV99": [["1", "3"], ["3", "2"]],
  "Diode:BAT54A": [["3", "1"], ["3", "2"]],
};

// TVS families whose number says the direction: "CA" ends a two-way part, "A" a one-way part.
const TVS = /\b(?:\d\.\d)?(?:SM[A-D]J|SMF|SMDJ|SMA6J|P[46]?(?:SM[A-C]J?|KE)|1\.5KE)\d+(?:\.\d+)?(CA|C|A)?\b/i;
const CLAMP_CHIP = /^(TVS\d{4}|USBLC6|TPD\d+[A-Z]|PRTR5V)/i;
const ONE_WAY_TEXT = /one[- ]way|unidirectional/i;
const TWO_WAY_TEXT = /two[- ]way|bidirectional/i;
const POLAR_CAP = /tantal|electrolyt|\balu\b|aluminium|aluminum|polymer|poscap|os-?con|hybrid/i;

export const tvsDirection = (value: string): "one-way" | "two-way" | undefined => {
  const m = TVS.exec(value);
  const suffix = m?.[1]?.toUpperCase();
  if (suffix === "A") return "one-way";
  if (suffix) return "two-way";
  if (TWO_WAY_TEXT.test(value)) return "two-way";
  if (ONE_WAY_TEXT.test(value)) return "one-way";
  return undefined;
};

/** Volts of a rail whose name states them: +3V3, 5V, +5V_ISO. */
export const railVolts = (net: string, low: Set<string>): number | undefined => {
  if (GROUND.test(net) || low.has(net)) return 0;
  const m = /^([+-]?)(\d+)V(\d*)(?:_|$)/.exec(net);
  return m ? Number(`${m[1] === "-" ? "-" : ""}${m[2]}.${m[3] || 0}`) : undefined;
};

type Verdict = { status: Status; why: string };

const judge = (anode: string | undefined, cathode: string | undefined, low: Set<string>, kind: "led" | "capacitor"): Verdict => {
  if (!anode || !cathode) return { status: "undecided", why: `not connected at both ends (${anode ?? "open"}, ${cathode ?? "open"})` };
  const ends = kind === "led" ? `anode ${anode}, cathode ${cathode}` : `minus ${anode}, plus ${cathode}`;
  if (anode === cathode) return { status: "backwards", why: `both ends on ${anode}` };
  const a = railVolts(anode, low);
  const k = railVolts(cathode, low);
  if (a !== undefined && k !== undefined && k < a) return { status: "backwards", why: `${kind === "led" ? "cathode" : "plus"} on the lower rail: ${ends}` };
  if (kind === "led") {
    if (a !== undefined && a <= 0) return { status: "backwards", why: `LED anode on the low rail: ${ends}` };
    if (k !== undefined && k > 0) return { status: "backwards", why: `LED cathode on a supply: ${ends}` };
    if (a !== undefined || k !== undefined) return { status: "ok", why: ends };
    return { status: "undecided", why: `no rail at either end: ${ends}` };
  }
  if (k !== undefined && k <= 0) return { status: "backwards", why: `plus on ground: ${ends}` };
  if (a !== undefined && a <= 0) return { status: "ok", why: ends };
  if (a !== undefined && k !== undefined) return { status: "ok", why: ends };
  return { status: "undecided", why: `direction depends on the circuit: ${ends}` };
};

/** Diodes with an end on ground are the clamp tool's. The rest depend on the circuit, so a person reads them. */
const forReader = (pairs: [string | undefined, string | undefined][], low: Set<string>): Verdict | undefined => {
  const open = pairs.filter(([a, k]) => !a || !k || (railVolts(a, low) !== 0 && railVolts(k, low) !== 0));
  const text = open.map(([a, k]) => `anode ${a ?? "open"}, cathode ${k ?? "open"}`);
  return open.length ? { status: "undecided", why: `depends on the circuit: ${[...new Set(text)].join("; ")}` } : undefined;
};

/** Clamp chips: every ground pin on ground, no supply pin on it. An unused line tied to ground is normal. */
const clampChip = (pins: [string, string | undefined][], low: Set<string>): Verdict => {
  const isGround = (name: string) => /^(GND|VSS|EP|PAD|VN)$/i.test(name);
  const isSupply = (name: string) => /^(IN|VBUS|VCC|VDD|VP)$/i.test(name);
  const wired = pins.filter((p): p is [string, string] => p[1] !== undefined);
  if (!wired.some(([n]) => isGround(n))) return { status: "undecided", why: "clamp chip without a connected pin named ground" };
  const bad = wired.filter(([n, net]) => (isGround(n) ? railVolts(net, low) !== 0 : isSupply(n) && railVolts(net, low) === 0));
  const shown = (bad.length ? bad : wired).map(([n, net]) => `${n} on ${net}`);
  return { status: bad.length ? "backwards" : "ok", why: [...new Set(shown)].join(", ") };
};

export const check = (sch: Schematic, lowNets: string[] = [], readings: Record<string, Reading> = {}): Report => {
  const low = new Set(lowNets);
  const netOf = new Map(Object.entries(sch.nets).flatMap(([net, pins]) => pins.map((p) => [p, net] as const)));
  const rows: Row[] = [];
  const clampTool: string[] = [];
  const unpolarised: string[] = [];
  const notCovered: string[] = [];

  for (const part of sch.components) {
    const symbol = part.properties?.lib_id ?? "";
    const { ref, value } = part;
    const text = `${value} ${part.footprintId ?? ""}`;
    const at = (pin: string) => netOf.get(`${ref}.${pin}`);
    const add = (v: Verdict) => {
      const read = readings[ref];
      if (v.status !== "undecided" || !read) return rows.push({ ref, value, symbol, ...v });
      const current = read.value === value && read.ends === v.why;
      if (!current) return rows.push({ ref, value, symbol, status: "undecided", why: `${v.why} (the reading on file is for another part or other nets)` });
      return rows.push({ ref, value, symbol, status: "ok", why: `read by ${read.by}: ${read.why}` });
    };
    const named = (name: string) => part.pins.filter((p) => p.name === name).map((p) => p.number);
    const tvs = tvsDirection(value);

    if (/^Device:C(_Small)?$/.test(symbol)) {
      if (POLAR_CAP.test(text) || /:CP_/.test(text)) add({ status: "symbol", why: "polarised capacitor on a symbol without polarity" });
      else unpolarised.push(ref);
      continue;
    }
    if (/^Device:(C_Polarized|CP)/.test(symbol)) {
      const plus = at("1");
      const minus = at("2");
      add(judge(minus, plus, low, "capacitor"));
      continue;
    }
    if (/^Device:(R|L|FerriteBead|Thermistor|Polyfuse|Fuse|Crystal)(_|$)/.test(symbol)) {
      unpolarised.push(ref);
      continue;
    }
    if (/^Device:D_TVS_Dual/.test(symbol)) {
      add({ status: "undecided", why: "two lines to a common pin: check the part number is two-way, or one-way with its anodes on the common pin" });
      continue;
    }
    if (/^Device:D_TVS/.test(symbol)) {
      if (tvs === "two-way") add({ status: "ok", why: "two-way part on a two-way symbol" });
      else if (tvs === "one-way") {
        const [n1, n2] = [at("1"), at("2")];
        add({ status: "symbol", why: `one-way part on a two-way symbol: pin 1 ${n1}, pin 2 ${n2}` });
      } else add({ status: "undecided", why: "two-way symbol, and the part number doesn't say whether the part is one-way" });
      continue;
    }
    const diode = (pairs: [string | undefined, string | undefined][]) => {
      const v = forReader(pairs, low);
      if (v) add(v);
      else clampTool.push(ref);
    };
    if (PAIRS[symbol]) {
      diode(PAIRS[symbol].map(([a, k]) => [at(a), at(k)]));
      continue;
    }
    if (/^(Device:D(_|$)|Device:LED|Diode:|LED:)/.test(symbol)) {
      const [a, k] = [named("A"), named("K")];
      if (!a.length || !k.length) add({ status: "undecided", why: "the symbol doesn't name an anode and a cathode" });
      else if (tvs === "two-way") add({ status: "symbol", why: "two-way part on a one-way symbol" });
      else if (/LED/.test(symbol)) add(judge(at(a[0]), at(k[0]), low, "led"));
      else diode(a.flatMap((x) => k.map((y) => [at(x), at(y)] as [string | undefined, string | undefined])));
      continue;
    }
    if (CLAMP_CHIP.test(value)) {
      add(clampChip(part.pins.map((p) => [p.name ?? "", at(p.number)]), low));
      continue;
    }
    if (/^(D|LED|TVS|CR|ZD)\d/.test(ref) || tvs || POLAR_CAP.test(text)) {
      add({ status: "undecided", why: "looks one-way, but this symbol isn't one the check knows" });
      continue;
    }
    notCovered.push(ref);
  }
  return { rows, clampTool, unpolarised, notCovered, total: sch.components.length };
};

const main = (argv: string[]) => {
  const low = argv.flatMap((a, i) => (argv[i - 1] === "--low" ? [a] : []));
  const readFile = argv.find((_, i) => argv[i - 1] === "--read");
  const file = argv.find((a, i) => !a.startsWith("--") && !["--low", "--read"].includes(argv[i - 1]));
  const strange = argv.filter((a, i) => a.startsWith("--") && !["--low", "--read", "--json"].includes(a) || (["--low", "--read"].includes(a) && (argv[i + 1] ?? "--").startsWith("--")));
  if (strange.length) console.error(`${strange.join(", ")}: no such option, or nothing after it`);
  if (!file || strange.length) {
    console.error("usage: node polarity.ts board.vcad [--low NET]... [--read FILE] [--json]");
    return 64;
  }
  const sch: Schematic | undefined = JSON.parse(readFileSync(file, "utf8")).schematic;
  if (!sch?.components?.length) {
    console.error(`${file}: no parts in it, so nothing was checked`);
    return 64;
  }
  const unknown = low.filter((n) => !(n in sch.nets));
  if (unknown.length) {
    console.error(`--low ${unknown.join(", ")}: no such net`);
    return 64;
  }
  const r = check(sch, low, readFile ? JSON.parse(readFileSync(readFile, "utf8")) : {});
  const of = (s: Status) => r.rows.filter((x) => x.status === s);
  if (argv.includes("--json")) console.log(JSON.stringify(r, null, 1));
  else {
    for (const s of ["backwards", "symbol", "undecided", "ok"] as const)
      for (const x of of(s)) console.log(`${s.toUpperCase().padEnd(10)}${x.ref.padEnd(6)}${x.value} [${x.symbol}]\n${" ".repeat(16)}${x.why}`);
    console.log(`\n${r.total} parts: ${of("backwards").length} backwards, ${of("symbol").length} on the wrong symbol, ${of("undecided").length} undecided, ${of("ok").length} ok, ${r.unpolarised.length} with no polarity`);
    console.log(`Left to multisim's run=clamps (${r.clampTool.length}): ${r.clampTool.join(" ")}`);
    console.log(`Not covered by this check (${r.notCovered.length}): ${r.notCovered.join(" ")}`);
  }
  if (of("backwards").length || of("symbol").length) return 1;
  return of("undecided").length ? 2 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
