// Compares the voltage written down for each net with what each part on it takes, from its maker's sheet.
// nogn had a 5 V clamp chip on the 20 V USB-C supply, and nerv sized a plug for 42 V on a 50.4 V bus.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/voltage-check/voltage.ts board.vcad --volts FILE [--low NET]... [--json]
//
// Exit 0: every part it looks at is within its rating, or a ceramic capacitor over 80 % in a signed short fault, signed as damage after a dead chip, or a Zener signed as conducting on purpose. 1: one is over, or not checked. 64: nothing checked.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { RATINGS, type Hold, type Limit, type Rating } from "./ratings.ts";

export type Pin = { number: string; name?: string };
export type Part = { ref: string; value: string; footprintId?: string; pins: Pin[] };
export type Schematic = { components: Part[]; nets: Record<string, string[]> };
/** For a fault that's over quickly: how long `fault` lasts at most, the highest fault voltage that lasts longer, and how tolerance and temperature are in `fault`. */
export type Short = { seconds: number; lasting: number; worst: string };
/** The highest voltage to ground in normal use and in a fault, and the lowest it can be meanwhile (0 when left out). */
export type Volts = { high: number; fault: number; low?: number; short?: Short; why: string };
/** For two nets that move together: the most `a` can be above `b`. */
export type Between = { a: string; b: string; high: number; fault: number; short?: Short; why: string };
/** Damage that's accepted because the chip that causes it is dead anyway (coordinator, 2026-12-22). One entry per chip and net. */
export type DeadChip = {
  chip: string;
  net: string;
  /** The parts whose rows this signs: the chip itself and parts that are on nothing else. */
  parts: string[];
  /** The highest voltage this signs. */
  upTo: number;
  /** The highest voltage on the net in every fault but this chip's. Every part has to take that. */
  otherwise: number;
  /** How the robot still gets to its safe state with the chip dead. */
  safe: string;
  /** The fuse, resistor or limit that holds the current down, and the part that takes the heat. */
  limit: { by: string; heats: string; watts: number; rated: number };
  noticed: { yes: boolean; how: string };
  /** Who signed. Not the board's owner. */
  by: string;
};
/** A Zener that conducts on purpose, to hold a rail or to pass a level on. Signed by someone other than the board's owner. */
export type Conducts = {
  ref: string;
  /** The resistors that hold its current down. One of them is on the Zener itself. */
  limitedBy: string[];
  /** Its highest current in normal use, and with the worst one of those resistors shorted. */
  mA: { normal: number; shorted: number };
  /** The hottest the board gets there, °C. */
  hottest: number;
  why: string;
  /** `print` stands for everything that was signed. The check prints the right one. It changes with any number here, any value, footprint or net of these parts, and any voltage on those nets. */
  signed?: { by: string; print: string };
};
/** A chip whose own ground pin is on a net that isn't ground. Its limits then count from that pin, through `between`. */
export type Float = { /** The name of its ground pin. */ from: string; why: string };
/** `by` is the board's owner. While it's empty the voltages are a draft: they can show a part is over, never that it's within. `stop` lists the nets of every stop, brake, motor-off and watchdog path. */
export type VoltsFile = { by: string; nets: Record<string, Volts>; between?: Between[]; stop?: string[]; deadChips?: DeadChip[]; conducts?: Conducts[]; /** Chips that sit on a moving net instead of ground. By their ref. */ floats?: Record<string, Float>; /** For a Zener used above the voltage its leakage is given at: what happens if it draws its full test current there. By its ref. */ leaks?: Record<string, string> };
/** "unsigned": within its rating, but only by the draft voltages. "short": a ceramic capacitor above 80 % of its rating, only in a signed short fault. "dead": over, but only on a chip that's dead anyway, signed by someone else. "conducts": a Zener that conducts on purpose, signed by someone else. */
export type Status = "over" | "open" | "unsigned" | "short" | "dead" | "conducts" | "within";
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

/** What makers call the pin a chip's limits are measured from. */
const OWN_GROUND = /^(V-|VEE|VSS|[AP]?GND)$/i;

type Range = { high: number; fault: number; short?: Short };
const NO_VOLTS = "no voltage written for its net";
const text = (n: number) => `${Number(n.toFixed(2))} V`;

/** The rating written in a capacitor's value: "22u 25V X5R". */
const capacitor = (value: string) => {
  const m = /(?:^|\s)\d+(?:\.\d+)?[pnuµm]F?\s+(\d+(?:\.\d+)?)\s?V\b/.exec(value);
  return m ? Number(m[1]) : undefined;
};

/** A written voltage wins over the name: nerv's ID_GND sits behind a diode and isn't 0 V. */
const isGround = (file: VoltsFile, low: string[] = []) => (net: string) => low.includes(net) || (GROUND.test(net) && !(net in file.nets));

const wrongShort = (name: string, v: Range): string[] => {
  if (v.short === undefined) return [];
  const { seconds, lasting, worst } = v.short ?? {};
  if (![seconds, lasting].every(Number.isFinite) || seconds <= 0 || lasting < v.high || lasting > v.fault) return [`${name}: a short fault needs seconds above 0, and high <= lasting <= fault`];
  return worst ? [] : [`${name}: a short fault needs "worst": how tolerance and temperature are in the voltage`];
};

const wrongDead = (sch: Schematic, file: VoltsFile): string[] => {
  const all = file.deadChips ?? [];
  if (!all.length) return [];
  const refs = new Set(sch.components.map((c) => c.ref));
  if (!file.stop?.length) return ['"deadChips" needs "stop": the nets of every stop, brake, motor-off and watchdog path'];
  return [
    ...file.stop.filter((n) => !(n in sch.nets)).map((n) => `stop: ${n}: no such net`),
    ...all.flatMap((d, i) => {
      const name = `dead chip ${d.chip} on ${d.net}`;
      const strange = [d.chip, d.limit?.by, d.limit?.heats, ...(d.parts ?? [])].filter((x) => !refs.has(x));
      if (strange.length) return [`${name}: no such part: ${strange.join(", ")}`];
      if (!(d.net in file.nets)) return [`${name}: no voltage written for the net`];
      if (all.findIndex((x) => x.chip === d.chip && x.net === d.net) !== i) return [`${name}: written twice`];
      if (!d.parts?.length || ![d.upTo, d.otherwise, d.limit.watts, d.limit.rated].every(Number.isFinite) || d.limit.watts < 0 || d.limit.rated <= 0) return [`${name}: needs "parts", and numbers for "upTo", "otherwise", "watts" and "rated"`];
      return d.safe && d.noticed?.how && typeof d.noticed.yes === "boolean" ? [] : [`${name}: needs "safe", and "noticed" with "yes" and "how"`];
    }),
  ];
};

const wrongConducts = (sch: Schematic, file: VoltsFile): string[] => {
  const all = file.conducts ?? [];
  const refs = new Set(sch.components.map((c) => c.ref));
  return all.flatMap((z, i) => {
    const name = `conducts: ${z.ref}`;
    const strange = [z.ref, ...(z.limitedBy ?? [])].filter((x) => !refs.has(x));
    if (strange.length) return [`${name}: no such part: ${strange.join(", ")}`];
    if (!RATINGS.some((x) => x.limits.some((l) => l.zener) && sch.components.find((c) => c.ref === z.ref)!.value.search(x.value) === 0)) return [`${name}: not a Zener with a rating`];
    if (all.findIndex((x) => x.ref === z.ref) !== i) return [`${name}: written twice`];
    if (!z.limitedBy?.length || !z.limitedBy.every((x) => /^R\d/.test(x))) return [`${name}: "limitedBy" needs the resistors that hold its current down`];
    if (![z.mA?.normal, z.mA?.shorted, z.hottest].every(Number.isFinite) || z.mA.normal <= 0 || z.mA.shorted < z.mA.normal) return [`${name}: needs numbers for "hottest" and "mA", with 0 < normal <= shorted`];
    return z.why ? [] : [`${name}: no reason given`];
  });
};

/** Stands for everything somebody signs with a Zener, so a later change voids the signature. */
const printOf = (sch: Schematic, file: VoltsFile, z: Conducts): string => {
  const refs = [z.ref, ...z.limitedBy].sort();
  const parts = refs.map((ref) => {
    const { value, footprintId, pins } = sch.components.find((c) => c.ref === ref)!;
    return [ref, value, footprintId ?? "", pins.map((p) => [p.number, Object.keys(sch.nets).find((n) => sch.nets[n].includes(`${ref}.${p.number}`)) ?? ""]).sort()] as const;
  });
  const nets = [...new Set(parts.flatMap(([, , , pins]) => pins.map(([, net]) => net)))].sort();
  const volts = nets.map((n) => [n, file.nets[n]?.low ?? 0, file.nets[n]?.high ?? null, file.nets[n]?.fault ?? null]);
  const between = (file.between ?? []).filter((x) => nets.includes(x.a) && nets.includes(x.b)).map((x) => [x.a, x.b, x.high, x.fault]).sort();
  return createHash("sha256").update(JSON.stringify([refs, z.mA.normal, z.mA.shorted, z.hottest, z.why, parts, volts, between])).digest("hex").slice(0, 12);
};

const wrongFloats = (sch: Schematic, file: VoltsFile, ground: (net: string) => boolean): string[] =>
  Object.entries(file.floats ?? {}).flatMap(([ref, f]) => {
    const name = `floats: ${ref}`;
    const part = sch.components.find((c) => c.ref === ref);
    if (!part) return [`${name}: no such part`];
    if (!/^U\d/.test(ref)) return [`${name}: only for chips`];
    const pins = part.pins.filter((p) => (p.name || p.number) === f.from);
    if (!pins.length || !OWN_GROUND.test(f.from)) return [`${name}: "from" has to be the chip's own ground pin, such as V- or GND`];
    const nets = new Set(pins.map((p) => Object.keys(sch.nets).find((n) => sch.nets[n].includes(`${ref}.${p.number}`))));
    const [net] = nets;
    if (nets.size !== 1 || !net) return [`${name}: ${f.from} has to be on one net`];
    if (ground(net)) return [`${name}: ${f.from} is on ground, so it doesn't float`];
    return f.why ? [] : [`${name}: no reason given`];
  });

export const wrong = (sch: Schematic, file: VoltsFile, options: { low?: string[] } = {}): string[] => [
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
  ...Object.entries(file.leaks ?? {}).flatMap(([ref, why]) => (!sch.components.some((c) => c.ref === ref) ? [`leaks: ${ref}: no such part`] : why ? [] : [`leaks: ${ref}: no reason given`])),
  ...wrongDead(sch, file),
  ...wrongConducts(sch, file),
  ...wrongFloats(sch, file, isGround(file, options.low)),
];

export const check = (sch: Schematic, file: VoltsFile, options: { low?: string[] } = {}, ratings: Rating[] = RATINGS): Report => {
  const netOf = new Map(Object.entries(sch.nets).flatMap(([net, pins]) => pins.map((p) => [p, net] as const)));
  const ground = isGround(file, options.low);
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

  const ratingOf = (part: Part) => ratings.find((r) => (r.connector ? r.value.test(`${part.value} ${part.footprintId}`) : part.value.search(r.value) === 0));

  /** Another chip on a dead chip's net: every pin it has there takes that voltage to ground, by its maker's sheet. So it isn't damaged. */
  const takes = (part: Part, d: DeadChip) => {
    const rating = /^U\d/.test(part.ref) && !file.floats?.[part.ref] ? ratingOf(part) : undefined;
    return part.pins.filter((p) => netOf.get(`${part.ref}.${p.number}`) === d.net).every((p) => {
      const own = rating?.limits.filter((l) => l.pin?.test((!rating.numbered && p.name) || p.number)) ?? [];
      // A second limit to another pin, such as a gate to its source, would need that pin's voltage as well.
      return own.length > 0 && own.every((l) => !l.to && l.max !== undefined && l.max >= d.upTo);
    });
  };

  /** Why a signature for damage after a dead chip doesn't count, or nothing. */
  const refused = (d: DeadChip, fault: number): string | undefined => {
    if (!file.by) return "the voltages are a draft";
    if (!d.by?.trim()) return "nobody has signed it";
    if (d.by.trim().toLowerCase() === file.by.trim().toLowerCase()) return "signed by the board's owner";
    if (fault > d.upTo) return `signed only up to ${text(d.upTo)}`;
    if (d.limit.watts > d.limit.rated) return `${d.limit.heats} gets ${d.limit.watts} W and takes ${d.limit.rated} W`;
    if (file.stop?.includes(d.net)) return "the net belongs to a stop path";
    const own = new Set(sch.components.find((c) => c.ref === d.chip)!.pins.map((p) => netOf.get(`${d.chip}.${p.number}`)));
    if (!own.has(d.net)) return `${d.chip} isn't on this net`;
    const refs = new Set(sch.nets[d.net].map((at) => at.slice(0, at.lastIndexOf("."))));
    for (const part of sch.components) {
      if (part.ref === d.chip || !refs.has(part.ref)) continue;
      if (!/^([RCDL]|TP)\d/.test(part.ref)) {
        if (takes(part, d)) continue;
        return `${part.ref} is on this net too`;
      }
      const far = part.pins.map((p) => netOf.get(`${part.ref}.${p.number}`)).find((n) => n && n !== d.net && !ground(n) && !own.has(n));
      // Behind a resistor another net begins. It has its own written voltage, and its parts have their own rows.
      if (far && !(/^R\d/.test(part.ref) && file.nets[far])) return `${part.ref} leads on to ${far}`;
    }
    return undefined;
  };

  /** A Zener above its lowest Zener voltage: only fine when it's meant to conduct, stays cool enough and is signed. */
  const conducting = (z: Conducts, a: string, high: number, hold: Hold | undefined): { status: Status; why: string } => {
    const over = (why: string) => ({ status: "over" as const, why: `It conducts on purpose, but ${why}` });
    if (!hold) return over("its rating has no highest Zener voltage and no heat limit yet");
    const held = z.limitedBy.join(" and ");
    if (!z.limitedBy.some((r) => sch.nets[a].some((at) => at.startsWith(`${r}.`)))) return over(`none of ${held} is on ${a}`);
    if (high < hold.most) return over(`${a} is written with ${text(high)}, and it may be up to ${text(hold.most)}`);
    const watts = (z.mA.shorted * hold.most) / 1000;
    const allowed = (hold.junction - z.hottest) / hold.perWatt;
    const heat = `${z.mA.normal} mA, ${z.mA.shorted} mA with one of ${held} shorted: ${watts.toPrecision(2)} W at ${text(hold.most)}, takes ${Math.max(allowed, 0).toPrecision(2)} W at ${z.hottest} °C`;
    if (watts > allowed) return over(heat);
    if (!file.by) return over(`the voltages are a draft. ${heat}`);
    const print = printOf(sch, file, z);
    const by = z.signed?.by?.trim();
    if (!by) return over(`nobody has signed it. ${heat}. To sign: "print": "${print}"`);
    if (by.toLowerCase() === file.by.trim().toLowerCase()) return over("it's signed by the board's owner");
    if (z.signed!.print !== print) return over(`something changed since ${by} signed it. ${heat}. To sign: "print": "${print}"`);
    return { status: "conducts", why: `${heat}. ${z.why}. Signed by ${by}` };
  };

  const compare = (ref: string, name: string, a: string, b: string, limit: Pick<Limit, "use" | "max" | "zener"> & { short?: number }, sheet: string): { status: Status; why: string } => {
    const v = above(a, b);
    if (!v) return { status: "open", why: NO_VOLTS };
    const meant = limit.zener && v.sure && file.conducts?.find((x) => x.ref === ref);
    if (meant) {
      const c = conducting(meant, a, v.high, limit.zener!.hold);
      return { ...c, why: `${name}${a}${ground(b) ? "" : ` to ${b}`}: ${c.why} (${sheet})` };
    }
    if (limit.zener && v.high > limit.use! && v.high < limit.zener.from) {
      const at = `${name}${a}${ground(b) ? "" : ` to ${b}`}: ${text(v.high)} in normal use`;
      const leak = file.leaks?.[ref];
      if (!leak) return { status: "open", why: `${at}. Its leakage is only given at ${text(limit.use!)}, and it draws ${limit.zener.mA} mA from ${text(limit.zener.from)} on (${sheet}). Write in "leaks" what happens if it draws that much` };
      return { status: file.by ? "within" : "unsigned", why: `${sheet}. If it leaks: ${leak}` };
    }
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
    if (over.length) {
      const d = file.deadChips?.find((x) => x.net === a && x.parts.includes(ref));
      const why = `${at}: ${over.join("; ")} (${sheet})`;
      if (!d || v.high > use || limit.max === undefined) return { status: "over", why };
      const no = d.otherwise - (volts(b)?.low ?? 0) > limit.max ? `other faults reach ${text(d.otherwise)}` : refused(d, volts(a)!.fault);
      if (no) return { status: "over", why: `${why}. The signature for a dead ${d.chip} doesn't count: ${no}` };
      const stops = [...new Set(sch.components.find((c) => c.ref === d.chip)!.pins.map((p) => netOf.get(`${d.chip}.${p.number}`)))].filter((n) => n && file.stop?.includes(n));
      return { status: "dead", why: `${why}. Only when ${d.chip} is dead, signed by ${d.by}. Safe: ${d.safe}. Held by ${d.limit.by}, ${d.limit.heats} gets ${d.limit.watts} of ${d.limit.rated} W. ${d.noticed.yes ? "Noticed" : "NOT NOTICED"}: ${d.noticed.how}${stops.length ? `. ${d.chip} is also on stop nets: ${stops.join(", ")}` : ""}` };
    }
    if (!file.by) return { status: "unsigned", why: sheet };
    return { status: "within", why: sheet };
  };

  const left: Record<string, number> = {};
  const grounded: string[] = [];
  let lowPins = 0;
  const rows = sch.components.flatMap((part): Row[] => {
    const found: { pin: string; status: Status; why: string }[] = [];
    let counted = 0;
    const add = (pin: string, r: { status: Status; why: string }) => found.push({ pin, ...r });
    const rating = ratingOf(part);
    const nameOf = (p: Pin) => (!rating?.numbered && p.name) || p.number;
    const on = part.pins.flatMap((p) => {
      const net = netOf.get(`${part.ref}.${p.number}`);
      return net ? [{ name: nameOf(p), net }] : [];
    });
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
        const both = [compare(part.ref, "", a.net, b.net, takes, sheet), compare(part.ref, "", b.net, a.net, takes, sheet)];
        add(ends, both.find((r) => r.status === "over") ?? both.find((r) => r.status === "open") ?? both.find((r) => r.status === "dead") ?? both.find((r) => r.status === "short") ?? both[0]);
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
          for (const to of beside) add(net, compare(part.ref, `${pins} `, net, to, { use: limit.max * SHARE, max: limit.max * SHARE }, `${text(limit.max)} per ${rating!.sheet}, used to ${SHARE * 100} %`));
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
    /** The chip's own ground pin, if it floats. Limits without a second pin count from there. */
    const float = on.find((p) => p.name === file.floats?.[part.ref]?.from);
    const base = float ?? { name: "GND", net: "GND" };
    const paired = (a: string) => a === base.net || file.between?.some((x) => x.a === a && x.b === base.net);
    if (float)
      for (const p of on) {
        if (p.name === base.name) rated.add(p.name);
        else if (!paired(p.net)) {
          // Two nets that move together say nothing by their voltages to ground, and neither does a pin on ground itself.
          rated.add(p.name);
          add(`${p.name}=${p.net}`, { status: "open", why: `the chip floats on ${base.net}. Write in "between" how far ${p.net} can be above it` });
        }
      }
    for (const limit of (rating?.limits ?? []).filter((l) => float || !l.floating)) {
      if (!part.pins.some((p) => limit.pin?.test(nameOf(p)))) add(limit.pin?.source ?? "any pin", { status: "open", why: "the rating names a pin this part doesn't have" });
      for (const p of on.filter((x) => limit.pin?.test(x.name))) {
        const ends = limit.to ? on.filter((x) => limit.to!.test(x.name)) : [base];
        if (!ends.length) add(`${p.name}=${p.net}`, { status: "open", why: "the pin its rating is measured to isn't connected" });
        for (const x of [p, ...ends]) if (ends.length) rated.add(x.name);
        if (float && !limit.to && !paired(p.net)) continue;
        for (const to of new Set(ends.map((x) => x.net))) add(`${p.name}=${p.net}`, compare(part.ref, `${p.name} `, p.net, to, limit, rating!.sheet));
      }
    }
    for (const p of on) {
      if (rated.has(p.name) || (!float && ground(p.net))) continue;
      if (/^[DQ]\d/.test(part.ref)) {
        add(`${p.name}=${p.net}`, { status: "open", why: rating ? "no rating for this pin" : "no rating for this part" });
        continue;
      }
      const v = float ? above(p.net, base.net) : volts(p.net);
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
  const faults = volts.nets ? [...wrong(sch, volts, { low: given("--low") }), ...given("--low").filter((n) => !(n in sch.nets)).map((n) => `${n}: no such net`)] : [`${voltsFile}: no "nets" in it`];
  if (faults.length) {
    console.error(faults.join("\n"));
    return 64;
  }
  const r = check(sch, volts, { low: given("--low") });
  const of = (s: Status) => r.rows.filter((x) => x.status === s);
  const parts = (s: Status) => new Set(of(s).map((x) => x.ref)).size;
  if (argv.includes("--json")) console.log(JSON.stringify(r, null, 1));
  else {
    const label = { over: "OVER", open: "NOT CHECKED", dead: "DEAD CHIP", short: "SHORT FAULT", conducts: "CONDUCTS" };
    for (const s of ["over", "open", "dead", "short", "conducts"] as const) for (const x of of(s)) console.log(`${label[s].padEnd(12)}${x.ref.padEnd(6)}${x.value}\n${" ".repeat(18)}${s === "open" ? `${x.pins}: ` : ""}${x.why}`);
    console.log(`\n${r.total} parts. Over: ${parts("over")}. With something not checked: ${parts("open")}. Over ${SHARE * 100} % in a short fault: ${parts("short")}. Accepted as damage after a dead chip: ${of("dead").length} rows. Zeners conducting on purpose, signed: ${parts("conducts")}. Within, at least in part: ${parts("within")}. Within by the draft only: ${parts("unsigned")}`);
    if (!volts.by) console.log("The voltages are a draft: nobody has signed them, so nothing passes");
    console.log(`Not covered: ${Object.entries(r.left).map(([k, n]) => `${n} ${k}`).join(", ")} (resistors, coils, fuses, test points and the like); ${r.low} chip pins without a rating on nets below ${HIGH} V`);
    if (r.grounded.length) console.log(`Only ground connected, so nothing to compare: ${r.grounded.join(" ")}`);
    console.log("Also not covered: negative voltages, spikes nobody wrote down, spacing on the board, and whether the written voltages are true");
  }
  return of("within").length + of("short").length + of("dead").length + of("conducts").length === r.rows.length && r.rows.length ? 0 : 1;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
