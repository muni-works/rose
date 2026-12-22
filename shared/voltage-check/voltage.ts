// Compares the voltage written down for each net with what each part on it takes, from its maker's sheet.
// nogn had a 5 V clamp chip on the 20 V USB-C supply, and nerv sized a plug for 42 V on a 50.4 V bus.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/voltage-check/voltage.ts board.vcad --volts FILE [--low NET]... [--json]
//
// Exit 0: every part it looks at is within its rating, or a ceramic capacitor over 80 % in a signed short fault. 1: one is over, or not checked. 64: nothing checked.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { RATINGS, type Limit, type Rating } from "./ratings.ts";

export type Pin = { number: string; name?: string };
export type Part = { ref: string; value: string; footprintId?: string; pins: Pin[] };
export type Schematic = { components: Part[]; nets: Record<string, string[]> };
/** For a fault that's over quickly: how long `fault` lasts at most, the highest fault voltage that lasts longer, and how tolerance and temperature are in `fault`. */
export type Short = { seconds: number; lasting: number; worst: string };
/** The highest voltage to ground in normal use and in a fault, and the lowest it can be meanwhile (0 when left out). */
export type Volts = { high: number; fault: number; low?: number; short?: Short; why: string };
/** For two nets that move together: the most `a` can be above `b`. */
export type Between = { a: string; b: string; high: number; fault: number; short?: Short; why: string };
/** `by` is the board's owner. While it's empty the voltages are a draft: they can show a part is over, never that it's within. */
export type VoltsFile = { by: string; nets: Record<string, Volts>; between?: Between[] };
/** "unsigned": within its rating, but only by the draft voltages. "short": a ceramic capacitor above 80 % of its rating, only in a signed short fault. */
export type Status = "over" | "open" | "unsigned" | "short" | "within";
export type Row = { ref: string; value: string; pins: string; status: Status; why: string };
export type Report = { rows: Row[]; /** Parts of a kind it doesn't look at. */ left: Record<string, number>; /** Parts with nothing but ground connected. */ grounded: string[]; low: number; total: number };

const GROUND = /^(?:[A-Z0-9]+_)?[APDS]?GND(?:_[A-Z0-9]+)?$|^VSS[A-Z]?$/i;
/** Ceramic capacitors and connectors are used up to this share of their rating. */
const SHARE = 0.8;
/** A ceramic capacitor may see its full rating in a fault that lasts no longer than this (coordinator, 2026-12-22). */
const SHORT_SECONDS = 1;
/** Chip pins on a net at or above this need a rating, whatever the pin is called: it's above every logic supply. */
const HIGH = 6;
const SUPPLY = /^([ADP]?V(?!SS|EE|REF)|IN\b|PP|ANODE|CATHODE)/i;

type Range = { high: number; fault: number; short?: Short };
const NO_VOLTS = "no voltage written for its net";
const text = (n: number) => `${Number(n.toFixed(2))} V`;

/** The rating written in a capacitor's value: "22u 25V X5R". */
const capacitor = (value: string) => {
  const m = /(?:^|\s)\d+(?:\.\d+)?[pnuµm]F?\s+(\d+(?:\.\d+)?)\s?V\b/.exec(value);
  return m ? Number(m[1]) : undefined;
};

const wrongShort = (name: string, v: Range): string[] => {
  if (v.short === undefined) return [];
  const { seconds, lasting, worst } = v.short ?? {};
  if (![seconds, lasting].every(Number.isFinite) || seconds <= 0 || lasting < v.high || lasting > v.fault) return [`${name}: a short fault needs seconds above 0, and high <= lasting <= fault`];
  return worst ? [] : [`${name}: a short fault needs "worst": how tolerance and temperature are in the voltage`];
};

export const wrong = (sch: Schematic, file: VoltsFile): string[] => [
  ...Object.entries(file.nets).flatMap(([net, v]) => {
    if (!(net in sch.nets)) return [`${net}: no such net`];
    if (![v.high, v.fault, v.low ?? 0].every(Number.isFinite) || (v.low ?? 0) > v.high || v.high > v.fault) return [`${net}: needs numbers with low <= high <= fault`];
    return v.why ? wrongShort(net, v) : [`${net}: no reason given`];
  }),
  ...(file.between ?? []).flatMap((x) => {
    const name = `${x.a} above ${x.b}`;
    if (![x.a, x.b].every((n) => n in sch.nets)) return [`${name}: no such net`];
    if (![x.high, x.fault].every(Number.isFinite) || x.high > x.fault) return [`${name}: needs numbers with high <= fault`];
    return x.why ? wrongShort(name, x) : [`${name}: no reason given`];
  }),
];

export const check = (sch: Schematic, file: VoltsFile, options: { low?: string[] } = {}, ratings: Rating[] = RATINGS): Report => {
  const low = new Set(options.low);
  const netOf = new Map(Object.entries(sch.nets).flatMap(([net, pins]) => pins.map((p) => [p, net] as const)));
  // A written voltage wins over the name: nerv's ID_GND sits behind a diode and isn't 0 V.
  const ground = (net: string) => low.has(net) || (GROUND.test(net) && !(net in file.nets));
  const volts = (net: string): Volts | undefined => (ground(net) ? { high: 0, fault: 0, why: "ground" } : file.nets[net]);

  /** How far `a` can be above `b`. `sure` is false when it only follows from two nets that may move together. */
  const above = (a: string, b: string): (Range & { sure: boolean }) | undefined => {
    if (a === b) return { high: 0, fault: 0, sure: true };
    const written = file.between?.find((x) => x.a === a && x.b === b);
    if (written) return { ...written, sure: true };
    const [x, y] = [volts(a), volts(b)];
    const under = y?.low ?? 0;
    const short = x?.short && { ...x.short, lasting: x.short.lasting - under };
    return x && y && { high: x.high - under, fault: x.fault - under, short, sure: ground(a) || ground(b) };
  };

  const compare = (name: string, a: string, b: string, limit: Pick<Limit, "use" | "max"> & { short?: number }, sheet: string): { status: Status; why: string } => {
    const v = above(a, b);
    if (!v) return { status: "open", why: NO_VOLTS };
    const use = limit.use ?? limit.max ?? 0;
    const long = v.short && v.short.seconds > SHORT_SECONDS;
    // The owner signs the time, so a draft can't use it.
    if (file.by && v.short && !long && limit.short !== undefined && limit.max !== undefined && v.high <= use && v.short.lasting <= limit.max && v.fault > limit.max && v.fault <= limit.short)
      return { status: "short", why: `${name}${a}${ground(b) ? "" : ` to ${b}`}: ${text(v.fault)} for at most ${v.short.seconds} s, ${text(v.short.lasting)} lasting, takes ${text(limit.short)} (${v.short.worst})` };
    const over = [
      ...(v.high > use ? [`${text(v.high)} in normal use, ${limit.use === undefined ? "takes" : "made for"} ${text(use)}`] : []),
      ...(limit.max !== undefined && v.fault > limit.max ? [`${text(v.fault)} in a fault${limit.short !== undefined && long ? ` of ${v.short!.seconds} s, longer than ${SHORT_SECONDS} s` : ""}, takes ${text(limit.max)}`] : []),
    ];
    const at = `${name}${a}${ground(b) ? "" : ` to ${b}`}`;
    if (over.length && !v.sure) return { status: "open", why: `${at}: up to ${over.join("; ")}, if the two nets move apart. Write the most they can differ` };
    if (over.length) return { status: "over", why: `${at}: ${over.join("; ")} (${sheet})` };
    if (!file.by) return { status: "unsigned", why: sheet };
    return { status: "within", why: sheet };
  };

  const left: Record<string, number> = {};
  const grounded: string[] = [];
  let lowPins = 0;
  const rows = sch.components.flatMap((part): Row[] => {
    const on = part.pins.flatMap((p) => {
      const net = netOf.get(`${part.ref}.${p.number}`);
      return net ? [{ name: p.name || p.number, net }] : [];
    });
    const found: { pin: string; status: Status; why: string }[] = [];
    let counted = 0;
    const add = (pin: string, r: { status: Status; why: string }) => found.push({ pin, ...r });
    const rating = ratings.find((r) => (r.connector ? r.value.test(`${part.value} ${part.footprintId}`) : part.value.search(r.value) === 0));
    const done = () => {
      // No part of a kind it looks at may disappear: it gets a row, or it's counted.
      if (!found.length && on.length && on.every((p) => ground(p.net))) grounded.push(part.ref);
      else if (!found.length && !counted) add(on.map((p) => `${p.name}=${p.net}`).join(" ") || "no pin", { status: "open", why: "nothing on it could be compared" });
      const rows = new Map<string, Row>();
      for (const { pin, status, why } of found) {
        const row = rows.get(status + why);
        if (!row) rows.set(status + why, { ref: part.ref, value: part.value, pins: pin, status, why });
        else if (!row.pins.split(" ").includes(pin)) row.pins += ` ${pin}`;
      }
      return [...rows.values()];
    };

    if (/^C\d/.test(part.ref)) {
      const [a, b] = on;
      if (!a || !b) {
        add(a?.net ?? "no pin", { status: "open", why: "both ends aren't connected" });
        return done();
      }
      const rated = capacitor(part.value);
      const ends = `${a.net}/${b.net}`;
      if (rated === undefined) add(ends, { status: "open", why: "no voltage rating in its value" });
      else {
        const limit = /\b(alu|polymer|tantalum|electrolytic)/i.test(part.value) ? rated : rated * SHARE;
        const sheet = `${text(rated)} in its value${limit < rated ? `, used to ${SHARE * 100} %` : ""}`;
        const takes = { use: limit, max: limit, short: limit < rated ? rated : undefined };
        const both = [compare("", a.net, b.net, takes, sheet), compare("", b.net, a.net, takes, sheet)];
        add(ends, both.find((r) => r.status === "over") ?? both.find((r) => r.status === "open") ?? both.find((r) => r.status === "short") ?? both[0]);
      }
      return done();
    }

    if (/^(J|P|BB|CN)\d/.test(part.ref)) {
      const live = [...new Set(on.map((p) => p.net))].filter((n) => !ground(n));
      const limit = rating?.limits[0];
      for (const net of live) {
        const pins = on.filter((p) => p.net === net).map((p) => p.name).join(" ");
        if (!limit?.max) add(net, { status: "open", why: "no rating for this connector" });
        else {
          // To ground, or to every other net when the connector has no ground.
          const others = [...new Set(on.map((p) => p.net))].filter((n) => n !== net);
          const beside = others.find(ground) ? [others.find(ground)!] : others.filter((n) => volts(n));
          if (!beside.length) add(net, { status: "open", why: "no ground and no second net with a voltage on this connector" });
          for (const to of beside) add(net, compare(`${pins} `, net, to, { use: limit.max * SHARE, max: limit.max * SHARE }, `${text(limit.max)} per ${rating!.sheet}, used to ${SHARE * 100} %`));
        }
      }
      return done();
    }

    if (!/^[UYDQ]\d/.test(part.ref) && !rating) {
      const kind = /^[A-Z]+/i.exec(part.ref)?.[0] ?? part.ref;
      left[kind] = (left[kind] ?? 0) + 1;
      return [];
    }

    const rated = new Set<string>();
    for (const limit of rating?.limits ?? []) {
      if (!part.pins.some((p) => limit.pin?.test(p.name || p.number))) add(limit.pin?.source ?? "any pin", { status: "open", why: "the rating names a pin this part doesn't have" });
      for (const p of on.filter((x) => limit.pin?.test(x.name))) {
        const ends = limit.to ? on.filter((x) => limit.to!.test(x.name)) : [{ name: "GND", net: "GND" }];
        if (!ends.length) add(`${p.name}=${p.net}`, { status: "open", why: "the pin its rating is measured to isn't connected" });
        for (const x of [p, ...ends]) if (ends.length) rated.add(x.name);
        for (const to of new Set(ends.map((x) => x.net))) add(`${p.name}=${p.net}`, compare(`${p.name} `, p.net, to, limit, rating!.sheet));
      }
    }
    for (const p of on) {
      if (rated.has(p.name) || ground(p.net)) continue;
      if (/^[DQ]\d/.test(part.ref)) {
        add(`${p.name}=${p.net}`, { status: "open", why: rating ? "no rating for this pin" : "no rating for this part" });
        continue;
      }
      const v = volts(p.net);
      // Some symbols only number their pins. There a supply net counts as a supply pin.
      const supply = SUPPLY.test(p.name) || (/^(Pin_)?\d+$/.test(p.name) && p.net.startsWith("+"));
      if (supply || (v && v.fault >= HIGH)) add(`${p.name}=${p.net}`, { status: "open", why: "no rating for this pin" });
      else if (!v) add(`${p.name}=${p.net}`, { status: "open", why: `no rating for this pin, and ${NO_VOLTS}` });
      else counted++;
    }
    lowPins += counted;
    return done();
  });
  const known = new Set(sch.components.flatMap((c) => c.pins.map((p) => `${c.ref}.${p.number}`)));
  for (const [at, net] of netOf) if (!known.has(at) && !ground(net)) rows.push({ ref: at.split(".")[0], value: "", pins: `${at}=${net}`, status: "open", why: "the netlist names a pin this part doesn't have" });
  return { rows, left, grounded, low: lowPins, total: sch.components.length };
};

const main = (argv: string[]) => {
  const flags = ["--volts", "--low"];
  const given = (flag: string) => argv.filter((_, i) => argv[i - 1] === flag);
  const file = argv.find((a, i) => !a.startsWith("--") && !flags.includes(argv[i - 1]));
  const strange = argv.filter((a, i) => (a.startsWith("--") && ![...flags, "--json"].includes(a)) || (flags.includes(a) && (argv[i + 1] ?? "--").startsWith("--")));
  if (strange.length) console.error(`${strange.join(", ")}: no such option, or nothing after it`);
  const [voltsFile] = given("--volts");
  if (!file || !voltsFile || strange.length) {
    console.error("usage: node voltage.ts board.vcad --volts FILE [--low NET]... [--json]");
    return 64;
  }
  const sch: Schematic | undefined = JSON.parse(readFileSync(file, "utf8")).schematic;
  if (!sch?.components?.length) {
    console.error(`${file}: no parts in it, so nothing was checked`);
    return 64;
  }
  const volts: VoltsFile = JSON.parse(readFileSync(voltsFile, "utf8"));
  const faults = volts.nets ? [...wrong(sch, volts), ...given("--low").filter((n) => !(n in sch.nets)).map((n) => `${n}: no such net`)] : [`${voltsFile}: no "nets" in it`];
  if (faults.length) {
    console.error(faults.join("\n"));
    return 64;
  }
  const r = check(sch, volts, { low: given("--low") });
  const of = (s: Status) => r.rows.filter((x) => x.status === s);
  const parts = (s: Status) => new Set(of(s).map((x) => x.ref)).size;
  if (argv.includes("--json")) console.log(JSON.stringify(r, null, 1));
  else {
    const label = { over: "OVER", open: "NOT CHECKED", short: "SHORT FAULT" };
    for (const s of ["over", "open", "short"] as const) for (const x of of(s)) console.log(`${label[s].padEnd(12)}${x.ref.padEnd(6)}${x.value}\n${" ".repeat(18)}${s === "open" ? `${x.pins}: ` : ""}${x.why}`);
    console.log(`\n${r.total} parts. Over: ${parts("over")}. With something not checked: ${parts("open")}. Over ${SHARE * 100} % in a short fault: ${parts("short")}. Within, at least in part: ${parts("within")}. Within by the draft only: ${parts("unsigned")}`);
    if (!volts.by) console.log("The voltages are a draft: nobody has signed them, so nothing passes");
    console.log(`Not covered: ${Object.entries(r.left).map(([k, n]) => `${n} ${k}`).join(", ")} (resistors, coils, fuses, test points and the like); ${r.low} chip pins without a rating on nets below ${HIGH} V`);
    if (r.grounded.length) console.log(`Only ground connected, so nothing to compare: ${r.grounded.join(" ")}`);
    console.log("Also not covered: negative voltages, spikes nobody wrote down, spacing on the board, and whether the written voltages are true");
  }
  return of("within").length + of("short").length === r.rows.length && r.rows.length ? 0 : 1;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
