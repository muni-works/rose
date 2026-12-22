// Checks the capacitors, coils and filters each chip needs, against the maker's sheet, from the full part list.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/supply-parts/supply.ts board.vcad [--low NET]... [--read FILE] [--json]
//
// Exit 0: every chip has a rule and meets it. 1: a part is wrong or missing. 2: a chip is partly checked or not checked.
// A chip without a rule is NOT CHECKED, never a pass. See README.md for what the check can't see.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { railVolts, type Part, type Schematic } from "../polarity-check/polarity.ts";
import { RULES, type Need, type Rule } from "./rules.ts";

export type Status = "wrong" | "partly" | "unchecked" | "ok";
export type Row = { ref: string; value: string; status: Status; why: string };
/** A person's reading of one "partly" line. It is void when the part or the line changes. */
export type Reading = { value: string; line: string; by: string; why: string };
export type Report = { rows: Row[]; notChips: string[]; total: number };

const SCALE: Record<string, number> = { p: 1e-6, n: 1e-3, u: 1, "µ": 1, "μ": 1, m: 1e3 };

/** Size from the start of a value, in µF or µH: "4.7u 10V", "100n", "4u7". A maker's part number may come first or last. */
export const micro = (value: string): number | undefined => {
  const m = /(?:^|\s)(\d+(?:\.\d+)?)([pnuµμm])(\d*)(?:[FH])?(?=$|[\s,(])/.exec(value);
  return m ? Number(m[3] ? `${m[1]}.${m[3]}` : m[1]) * SCALE[m[2]] : undefined;
};

/** Ohms from a resistor's value: "33", "33R", "4.7k", "4k7". */
export const ohms = (value: string): number | undefined => {
  const m = /^(\d+(?:\.\d+)?)([RkKM]?)(\d*)(?=$|[\s,(])/.exec(value);
  return m ? Number(m[3] ? `${m[1]}.${m[3]}` : m[1]) * ({ k: 1e3, K: 1e3, M: 1e6 }[m[2]] ?? 1) : undefined;
};

const show = (x: number, unit: string) => (x < 1 ? `${+(x * 1e3).toPrecision(3)} n${unit}` : `${+x.toPrecision(3)} u${unit}`);
const UNFITTED = /\bDNP\b|not fitted/i;
const WORST: Status[] = ["wrong", "unchecked", "partly", "ok"];

export const check = (sch: Schematic, lowNets: string[] = [], readings: Record<string, Reading[]> = {}, rules: Rule[] = RULES): Report => {
  const low = new Set(lowNets);
  const netOf = new Map(Object.entries(sch.nets).flatMap(([net, pins]) => pins.map((p) => [p, net] as const)));
  const two = sch.components.flatMap((p) => {
    const kind = /^Device:(C|R|L)(_|$)/.exec(p.properties?.lib_id ?? "")?.[1];
    const [a, b] = [netOf.get(`${p.ref}.1`), netOf.get(`${p.ref}.2`)];
    return kind && a && b && a !== b ? [{ ref: p.ref, value: p.value, kind, a, b }] : [];
  });
  const across = (kind: string, net: string) => two.filter((p) => p.kind === kind && (p.a === net || p.b === net)).map((p) => ({ ...p, other: p.a === net ? p.b : p.a }));

  const judge = (part: Part, need: Need): { status: Status; why: string } => {
    const nets = (name: RegExp) => [...new Set(part.pins.filter((p) => name.test(p.name ?? "")).flatMap((p) => netOf.get(`${part.ref}.${p.number}`) ?? []))];
    const on = nets(need.pin);
    const pin = need.pin.source.replace(/[\^$\\]/g, "");
    if (!on.length) return { status: "partly", why: `${pin}: no connected pin with this name` };
    if (on.length > 1) return { status: "partly", why: `${pin}: on several nets (${on.join(", ")})` };
    const net = on[0];

    if (need.kind === "cap") {
      const to = need.to && nets(need.to);
      if (to && to.length !== 1) return { status: "partly", why: `${pin}: can't find the other pin, ${need.to?.source}` };
      const found = across("C", net).filter((c) => (to ? c.other === to[0] : railVolts(c.other, low) === 0));
      const unread = found.filter((c) => micro(c.value) === undefined || UNFITTED.test(c.value)).map((c) => c.ref);
      const sizes = found.map((c) => micro(c.value) ?? 0);
      const total = +(need.each ? Math.max(0, ...sizes) : sizes.reduce((s, x) => s + x, 0)).toPrecision(6);
      const has = `${pin} on ${net}: ${found.length ? `${show(total, "F")} (${found.map((c) => c.ref).join(" ")})` : "no capacitor"}`;
      if (unread.length) return { status: "partly", why: `${has}; no clear size, or maybe not fitted: ${unread.join(", ")}` };
      if (need.max !== undefined && total > need.max) return { status: "wrong", why: `${has}, at most ${show(need.max, "F")} allowed` };
      if (need.min !== undefined && total < need.min) return { status: "wrong", why: `${has}, at least ${show(need.min, "F")} needed` };
      // The makers count on a ceramic keeping half its printed value (TI: -50 %). Under that, only the part's own curve can tell.
      if (need.real && need.min !== undefined && total * 0.5 < need.min) return { status: "partly", why: `${has}, ${show(need.min, "F")} needed at the working voltage: read the part's curve` };
      return { status: "ok", why: has };
    }
    if (need.kind === "coil") {
      const found = across("L", net);
      if (found.length !== 1) return { status: found.length ? "partly" : "wrong", why: `${pin} on ${net}: ${found.length} coils` };
      const [coil] = found;
      const size = micro(coil.value);
      const has = `${pin} on ${net}: ${coil.ref} ${coil.value}`;
      if (size === undefined) return { status: "partly", why: `${has}: can't read its size` };
      if (size < need.min || size > need.max) return { status: "wrong", why: `${has}, ${show(need.min, "H")} to ${show(need.max, "H")} needed` };
      if (need.part && !need.part.test(coil.value)) return { status: "wrong", why: `${has}, but ${need.partWhy}` };
      return { status: "ok", why: has };
    }
    const found = across("R", net).filter((r) => railVolts(r.other, low) !== 0);
    const has = `${pin} on ${net}: ${found.map((r) => `${r.ref} ${r.value} from ${r.other}`).join(", ") || "no resistor in series"}`;
    const sizes = found.map((r) => ohms(r.value));
    if (sizes.some((s) => s !== undefined && s >= need.min && s <= need.max)) return { status: "ok", why: has };
    if (sizes.includes(undefined)) return { status: "partly", why: `${has}: can't read a value` };
    return { status: "wrong", why: `${has}, ${need.min}${need.max > need.min ? ` to ${need.max}` : ""} ohm needed` };
  };

  const rows: Row[] = [];
  const notChips: string[] = [];
  for (const part of sch.components) {
    const { ref, value } = part;
    const rule = rules.find((r) => r.chip.test(value));
    if (!rule && !/^(U|IC)\d/.test(ref)) {
      notChips.push(ref);
      continue;
    }
    if (!rule) {
      rows.push({ ref, value, status: "unchecked", why: "no rule for this chip yet" });
      continue;
    }
    const lines = rule.needs.map((n) => judge(part, n)).concat((rule.person ?? []).map((why) => ({ status: "partly" as Status, why })));
    if (!lines.length) lines.push({ status: "ok", why: `its sheet asks for no supply parts (${rule.sheet})` });
    for (const { status, why } of lines) {
      const line = status === "ok" ? why : `${why} [${rule.sheet}]`;
      const read = status === "partly" ? readings[ref]?.find((r) => r.value === value && r.line === line) : undefined;
      rows.push({ ref, value, status: read ? "ok" : status, why: read ? `read by ${read.by}: ${read.why}` : line });
    }
  }
  return { rows, notChips, total: sch.components.length };
};

const main = (argv: string[]) => {
  const low = argv.flatMap((a, i) => (argv[i - 1] === "--low" ? [a] : []));
  const readFile = argv.find((_, i) => argv[i - 1] === "--read");
  const file = argv.find((a, i) => !a.startsWith("--") && !["--low", "--read"].includes(argv[i - 1]));
  const strange = argv.filter((a, i) => a.startsWith("--") && !["--low", "--read", "--json"].includes(a) || (["--low", "--read"].includes(a) && (argv[i + 1] ?? "--").startsWith("--")));
  if (strange.length) console.error(`${strange.join(", ")}: no such option, or nothing after it`);
  if (!file || strange.length) {
    console.error("usage: node supply.ts board.vcad [--low NET]... [--read FILE] [--json]");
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
  const chips = [...new Set(r.rows.map((x) => x.ref))];
  const worst = (ref: string) => WORST.find((s) => r.rows.some((x) => x.ref === ref && x.status === s));
  const count = (s: Status) => chips.filter((c) => worst(c) === s).length;
  if (argv.includes("--json")) console.log(JSON.stringify(r, null, 1));
  else {
    for (const s of WORST) for (const x of r.rows.filter((y) => y.status === s)) console.log(`${(s === "unchecked" ? "NOT CHECKED" : s.toUpperCase()).padEnd(12)}${x.ref.padEnd(6)}${x.value}\n${" ".repeat(18)}${x.why}`);
    console.log(`\n${r.total} parts, ${chips.length} chips: ${count("wrong")} wrong, ${count("partly")} partly checked, ${count("unchecked")} not checked, ${count("ok")} ok`);
    console.log(`Not chips, so not covered here (${r.notChips.length}): ${r.notChips.join(" ")}`);
  }
  if (count("wrong")) return 1;
  return count("partly") || count("unchecked") ? 2 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
