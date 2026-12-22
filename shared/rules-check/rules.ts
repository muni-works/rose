// Compares the design rules KiCad really applies with the ones in the Loon: net classes, which net is in which, and the limits.
// A clean DRC only counts with the design's own rules.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/rules-check/rules.ts board.vcad board.kicad_pcb --volts FILE --signed FILE --kicad [--json]
//
// Reads board.kicad_pro and board.kicad_dru beside the board, as KiCad does. --kicad needs Docker.
// Exit 0: nothing wrong and nothing open. 1: something is. 64: nothing compared.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { pathToFileURL } from "node:url";
import { parseSexp } from "../copper-check/copper.ts";

type Sexp = string | Sexp[];
type Class = { name: string; traceWidth: number; clearance: number; viaDiameter: number; viaDrill: number };
export type LoonRules = { defaultRules: Class; classRules?: Class[]; netClassAssignments?: Record<string, string[]>; edgeClearance: number; holeToHole: number; minAnnularRing: number; minDrill: number };
type ProClass = { name: string; clearance: number; track_width: number; priority?: number };
export type Project = {
  board?: { design_settings?: { rules?: Record<string, number>; rule_severities?: Record<string, string>; drc_exclusions?: unknown[] } };
  net_settings?: { classes?: ProClass[]; netclass_patterns?: { netclass: string; pattern: string }[] | null; netclass_assignments?: Record<string, string | string[]> | null };
};
/** Why a class's clearance is enough: standard, inner or outer layer, covered or bare, pollution. Void with less clearance or more voltage. */
export type Distance = { clearance: number; upTo: number; by: string; why: string };
type Signature = { by: string; why: string };
/** `ignored`: rules KiCad doesn't report, by type or by their name in the .kicad_dru. `found`: violations by type, void when the count changes. */
export type Signed = { distances?: Record<string, Distance>; ignored?: Record<string, Signature>; excluded?: Signature & { count: number }; found?: Record<string, Signature & { count: number }> };
const by = (s?: Signature) => Boolean(s?.by && s.why);
type Volts = Record<string, { high: number; fault: number }>;
export type Report = { wrong: string[]; open: string[]; notes: string[]; classes: { name: string; clearance: number; nets: string[] }[]; inBoardFile: boolean };

const KICAD = "10.0.9";
/** Nets that reach this voltage must be in a class with a signed distance. */
const HIGH = 30;
/** Every distance, width, hole and edge rule. They count at any severity: KiCad calls some only a warning, such as hole_to_hole. */
const ZERO = ["shorting_items", "tracks_crossing", "unconnected_items"];
const COUNTED = [...ZERO, "clearance", "creepage", "copper_edge_clearance", "hole_clearance", "hole_to_hole", "holes_co_located", "drill_out_of_range", "microvia_drill_out_of_range", "annular_width", "via_diameter", "track_width", "connection_width", "zones_intersect", "invalid_outline", "items_not_allowed", "solder_mask_bridge"];
/** KiCad stops listing most types here. */
const CAP = 199;
const mm = (n: number) => `${Number(n.toFixed(3))} mm`;
const less = (a: number, b: number) => a < b - 1e-6;
const lists = (s: Sexp, name: string) => (s as Sexp[]).filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name);
const all = (s: Sexp, name: string): Sexp[][] => (Array.isArray(s) ? [...lists(s, name), ...s.flatMap((c) => all(c, name))] : []);
/** KiCad's patterns: * and ?, or a regular expression. The whole name has to match. */
const matches = (pattern: string, net: string) => {
  if (pattern === net) return true;
  const source = pattern.replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*/g, ".*").replace(/\?/g, ".");
  return new RegExp(`^${source}$`).test(net);
};

type Source = { name: string; classes: ProClass[]; namesOf: (net: string) => string[] };
/** The class whose clearance counts for a net. With several, KiCad takes the first by priority. */
const classIn = (source: Source, net: string) => {
  const found = source.namesOf(net).flatMap((n) => source.classes.find((c) => c.name === n) ?? []);
  return found.sort((a, b) => (a.priority ?? 0) - (b.priority ?? 0))[0] ?? source.classes.find((c) => c.name === "Default");
};
const topLevel = (boardText: string) => (parseSexp(boardText)[0] as Sexp[]) ?? [];
const netsOf = (board: Sexp[]) => [...new Set(all(board, "net").map((n) => n.at(-1)).filter((n): n is string => typeof n === "string" && n !== "" && !n.startsWith("unconnected-(")))];

export const compare = (loon: LoonRules, boardText: string, project: Project, volts?: Volts, dru = "", signed: Signed = {}): Report => {
  const wrong: string[] = [];
  const open: string[] = [];
  const notes: string[] = [];
  const board = topLevel(boardText);
  const nets = netsOf(board);
  const known = new Set(nets);

  const settings = project.net_settings ?? {};
  const fromProject: Source = {
    name: "project file",
    classes: settings.classes ?? [],
    namesOf: (net) => {
      const given = [settings.netclass_assignments?.[net] ?? []].flat();
      return [...new Set([...given, ...(settings.netclass_patterns ?? []).filter((p) => matches(p.pattern, net)).map((p) => p.netclass)])].filter((n) => n !== "Default");
    },
  };
  const blocks = lists(board, "net_class");
  const number = (s: Sexp[], name: string) => Number(lists(s, name)[0]?.[1] ?? NaN);
  const inBoard = new Map(blocks.flatMap((b) => lists(b, "add_net").map((a) => [a[1] as string, b[1] as string] as const)));
  const fromBoard: Source = {
    name: "board file",
    classes: blocks.map((b) => ({ name: b[1] as string, clearance: number(b, "clearance"), track_width: number(b, "trace_width") })),
    namesOf: (net) => (inBoard.has(net) ? [inBoard.get(net)!] : []),
  };
  // KiCad 10.0.9 takes the classes from the board file when it has any, and then ignores the project's.
  // Once KiCad saves the board they're gone from it, and the project's count. So both have to be right.
  const sources = blocks.length ? [fromBoard, fromProject] : [fromProject];
  if (blocks.length) notes.push("the board file has its own classes; KiCad ignores the ones in the project file until it saves the board");

  const want = new Map((loon.classRules ?? []).map((c) => [c.name, c]));
  const loonClass = new Map(Object.entries(loon.netClassAssignments ?? {}).flatMap(([name, list]) => list.map((n) => [n, name] as const)));
  const members = (name: string) => [...loonClass].filter(([, k]) => k === name).map(([n]) => n);
  for (const source of sources) {
    const own = source.classes.find((c) => c.name === "Default");
    if (!own) wrong.push(`${source.name}: no default class, so KiCad uses its own values`);
    else if (!(own.clearance >= loon.defaultRules.clearance - 1e-6)) wrong.push(`${source.name}: default clearance ${mm(own.clearance)}, Loon ${mm(loon.defaultRules.clearance)}`);
    for (const [name, c] of want) {
      const mine = members(name).filter((n) => known.has(n));
      const loose = mine.filter((n) => !((classIn(source, n)?.clearance ?? 0) >= c.clearance - 1e-6));
      if (loose.length) wrong.push(`${source.name}: class ${name}, ${mm(c.clearance)}: less on ${loose.length} of ${mine.length}: ${loose.map((n) => `${n} ${mm(classIn(source, n)?.clearance ?? 0)}`).join(", ")}`);
    }
    if (source === fromBoard) {
      // The board's classes were written from the Loon, so any difference means they're from another state of it.
      const names = new Set(["Default", ...want.keys()]);
      const extra = source.classes.filter((c) => !names.has(c.name)).map((c) => c.name);
      if (extra.length) wrong.push(`board file: classes the Loon doesn't have: ${extra.join(" ")}`);
      const other = nets.filter((n) => (inBoard.get(n) ?? "Default") !== (loonClass.get(n) ?? "Default"));
      const seen = other.filter((n) => !wrong.some((w) => w.startsWith("board file: class ") && w.includes(` ${n} `)));
      if (seen.length) wrong.push(`board file: in another class than in the Loon: ${seen.join(" ")}`);
      for (const c of source.classes) {
        const l = c.name === "Default" ? loon.defaultRules : want.get(c.name);
        if (l && less(l.clearance, c.clearance)) wrong.push(`board file: class ${c.name} ${mm(c.clearance)}, Loon ${mm(l.clearance)}`);
      }
    }
  }
  for (const name of want.keys()) {
    if (!members(name).length) wrong.push(`class ${name}: the Loon puts no net in it`);
    const missing = members(name).filter((n) => !known.has(n));
    if (missing.length) wrong.push(`class ${name}: not on the board: ${missing.join(" ")}. Older board, or renamed`);
  }
  for (const name of new Set(loonClass.values())) if (!want.has(name)) wrong.push(`the Loon puts nets in class ${name}, but never defines it`);

  const rules = project.board?.design_settings?.rules ?? {};
  const limits: [string, string, number][] = [
    ["min_clearance", "smallest clearance", loon.defaultRules.clearance],
    ["min_track_width", "smallest track", loon.defaultRules.traceWidth],
    ["min_copper_edge_clearance", "copper to board edge", loon.edgeClearance],
    ["min_hole_to_hole", "hole to hole", loon.holeToHole],
    ["min_through_hole_diameter", "smallest hole", loon.minDrill],
    ["min_via_annular_width", "smallest ring", loon.minAnnularRing],
  ];
  for (const [key, name, limit] of limits) {
    const have = rules[key];
    if (have === undefined) wrong.push(`${name}: not in the project file, Loon ${mm(limit)}`);
    else if (less(have, limit)) wrong.push(`${name} ${mm(have)}, Loon ${mm(limit)}`);
    else if (less(limit, have)) notes.push(`${name} ${mm(have)} is stricter than the Loon's ${mm(limit)}`);
  }

  // By voltage, not by the list in the Loon: a list made by hand forgets nets.
  if (!volts) open.push("no voltages: nobody knows whether a high-voltage net is missing from its class. That needs --volts");
  else {
    const high = nets.filter((n) => (volts[n]?.fault ?? 0) >= HIGH);
    const without = high.filter((n) => !want.has(loonClass.get(n) ?? ""));
    if (without.length) wrong.push(`${HIGH} V or more, but in no class in the Loon: ${without.map((n) => `${n} ${volts[n].fault} V`).join(", ")}`);
    const unknown = nets.filter((n) => !volts[n] && !loonClass.has(n));
    if (unknown.length) open.push(`no class and no voltage, so not checked: ${unknown.join(" ")}`);
    for (const [name, c] of want) {
      const top = Math.max(0, ...high.filter((n) => loonClass.get(n) === name).map((n) => volts[n].fault));
      if (!top) continue;
      const d = signed.distances?.[name];
      const reason = !d ? "nobody has written why that's enough" : !d.by || !d.why ? "the reason isn't signed" : less(c.clearance, d.clearance) ? `signed for ${mm(d.clearance)}` : d.upTo < top ? `signed up to ${d.upTo} V` : "";
      if (reason) open.push(`class ${name}: ${mm(c.clearance)} for ${top} V: ${reason}`);
      else notes.push(`class ${name}: ${mm(c.clearance)} for ${top} V, ${d.by}: ${d.why}`);
    }
  }

  const design = project.board?.design_settings;
  const severity = design?.rule_severities ?? {};
  const off = COUNTED.filter((k) => severity[k] === "ignore");
  const unsigned = off.filter((k) => ZERO.includes(k) || !by(signed.ignored?.[k]));
  if (unsigned.length) wrong.push(`checks switched off: ${unsigned.join(", ")}`);
  for (const k of off.filter((k) => !unsigned.includes(k))) notes.push(`${k} is switched off, ${signed.ignored![k].by}: ${signed.ignored![k].why}`);
  const warnings = COUNTED.filter((k) => severity[k] === "warning");
  if (warnings.length) notes.push(`only a warning in KiCad, counted here all the same: ${warnings.join(", ")}`);
  const excluded = design?.drc_exclusions?.length ?? 0;
  if (excluded && !(by(signed.excluded) && signed.excluded!.count === excluded)) wrong.push(`${excluded} single violations are hidden by an exclusion in the project file, and nobody has signed that number`);
  else if (excluded) notes.push(`${excluded} excluded single violations, ${signed.excluded!.by}: ${signed.excluded!.why}`);

  const custom = dru ? all(parseSexp(dru) as Sexp, "rule") : [];
  const spacing = (r: Sexp[]) => lists(r, "constraint").filter((c) => ["clearance", "hole_clearance", "edge_clearance", "hole_to_hole", "physical_clearance"].includes(c[1] as string));
  const hiding = custom.filter((r) => spacing(r).length && lists(r, "severity")[0]?.[1] === "ignore" && !by(signed.ignored?.[r[1] as string]));
  if (hiding.length) wrong.push(`.kicad_dru switches a distance off: ${hiding.map((r) => r[1]).join("; ")}`);
  const smaller = custom.filter((r) => !hiding.includes(r) && spacing(r).some((c) => c[1] === "clearance" && !(parseFloat(String(lists(c, "min")[0]?.[1])) >= Math.max(loon.defaultRules.clearance, ...[...want.values()].map((w) => w.clearance)) - 1e-6)));
  if (smaller.length) open.push(`.kicad_dru allows less than the widest class, a person has to read it: ${smaller.map((r) => r[1]).join("; ")}`);
  if (custom.length) notes.push(`${custom.length} own rules in the .kicad_dru. They win over the classes: ${[...new Set(custom.map((r) => String(r[1]).replace(/[-\d. ]+$/, "")))].slice(0, 12).join("; ")}`);

  const used = sources[0];
  return { wrong, open, notes, inBoardFile: blocks.length > 0, classes: used.classes.map((c) => ({ name: c.name, clearance: c.clearance, nets: nets.filter((n) => (classIn(used, n)?.name ?? "Default") === c.name) })) };
};

type Pair = { net: string; name: string; clearance: number; gap: number; tooClose: boolean; ids: [string, string] };
/** The board's own head and rules without its parts and copper, plus two pairs of tracks per net: 0.02 mm too close and 0.02 mm far enough apart. */
export const proofBoard = (loon: LoonRules, boardText: string): { text: string; pairs: Pair[] } => {
  const board = topLevel(boardText);
  const nets = netsOf(board);
  const loonClass = new Map(Object.entries(loon.netClassAssignments ?? {}).flatMap(([name, list]) => list.map((n) => [n, name] as const)));
  const plain = nets.filter((n) => !loonClass.has(n));
  const other = plain.find((n) => n === "GND") ?? plain[0];
  if (!other) return { text: "", pairs: [] };
  const codes = new Map(lists(board, "net").filter((n) => n.length === 3).map((n) => [n[2] as string, n[1] as string]));
  const id = (net: string) => codes.get(net) ?? JSON.stringify(net);
  // One net of the default class is enough. In the others every net counts, because each can be missing.
  const first = plain.find((n) => n !== other);
  const list = [
    ...(first ? [{ net: first, name: "Default", clearance: loon.defaultRules.clearance }] : []),
    ...(loon.classRules ?? []).flatMap((c) => nets.filter((n) => loonClass.get(n) === c.name).map((net) => ({ net, name: c.name, clearance: c.clearance }))),
  ];
  const width = Math.max(0.2, loon.defaultRules.traceWidth);
  const pairs: Pair[] = [];
  const tracks: string[] = [];
  for (const { net, name, clearance } of list) for (const tooClose of [true, false]) {
    const y = 10 + pairs.length * 5;
    const gap = clearance + (tooClose ? -0.02 : 0.02);
    const ids = [0, 1].map((k) => `00000000-0000-4000-8000-${String(pairs.length * 2 + k).padStart(12, "0")}`) as [string, string];
    [net, other].forEach((n, k) => {
      const at = (y + k * (width + gap)).toFixed(4);
      tracks.push(`(segment (start 10 ${at}) (end 20 ${at}) (width ${width}) (layer "F.Cu") (net ${id(n)}) (uuid "${ids[k]}"))`);
    });
    pairs.push({ net, name, clearance, gap, tooClose, ids });
  }
  return { text: `${withoutCopper(boardText)}\n${tracks.join("\n")}\n)\n`, pairs };
};

/** Keeps the text of the head as it is: format, layers, setup, nets and classes. */
const withoutCopper = (text: string) => {
  const keep = new Set(["version", "generator", "generator_version", "general", "paper", "layers", "setup", "net", "net_class", "property"]);
  let out = "(kicad_pcb";
  let depth = 0;
  let start = 0;
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (c === "\\") i++;
      else if (c === '"') quoted = false;
    } else if (c === '"') quoted = true;
    else if (c === "(" && ++depth === 2) start = i;
    else if (c === ")" && depth-- === 2) {
      const part = text.slice(start, i + 1);
      if (keep.has(/^\((\w+)/.exec(part)?.[1] ?? "")) out += `\n${part}`;
    }
  }
  return out;
};

type Violation = { type: string; severity: string; excluded?: boolean; items: { uuid: string }[] };
type Drc = { kicad_version: string; violations: Violation[]; unconnected_items?: unknown[] };
/** Counts what KiCad found on the board itself, by type and at any severity. */
export const readBoard = (drc: Drc, signed: Signed = {}): { wrong: string[]; notes: string[]; counts: Record<string, number> } => {
  const wrong = drc.kicad_version === KICAD ? [] : [`the DRC ran in KiCad ${drc.kicad_version}, not ${KICAD}`];
  const notes: string[] = [];
  const counts: Record<string, number> = {};
  for (const type of COUNTED) {
    const list = drc.violations.filter((v) => v.type === type);
    const n = type === "unconnected_items" ? Math.max(list.length, drc.unconnected_items?.length ?? 0) : list.length;
    counts[type] = n;
    if (!n) continue;
    const kinds = [...new Set(list.map((v) => (v.excluded ? "excluded" : v.severity)))].join(" and ");
    const text = `${n >= CAP ? "at least " : ""}${n} ${type}${kinds ? ` (${kinds})` : ""}`;
    const s = signed.found?.[type];
    if (ZERO.includes(type) || n >= CAP || !by(s) || s!.count !== n) wrong.push(`on the board: ${text}${s && s.count !== n ? `, signed for ${s.count}` : ""}`);
    else notes.push(`on the board: ${text}, ${s!.by}: ${s!.why}`);
  }
  return { wrong, notes, counts };
};

export const readProof = (pairs: Pair[], drc: Drc): { failed: string[]; proven: string[] } => {
  const hit = (p: Pair) => drc.violations.some((v) => v.type === "clearance" && p.ids.every((id) => v.items.some((i) => i.uuid === id)));
  const failed = drc.kicad_version === KICAD ? [] : [`the proof ran in KiCad ${drc.kicad_version}, not ${KICAD}`];
  for (const p of pairs) {
    if (p.tooClose && !hit(p)) failed.push(`class ${p.name}, ${p.net}: a gap of ${mm(p.gap)} isn't reported, the Loon wants ${mm(p.clearance)}`);
    if (!p.tooClose && hit(p)) failed.push(`class ${p.name}, ${p.net}: a gap of ${mm(p.gap)} is reported, though the Loon only wants ${mm(p.clearance)}`);
  }
  const names = [...new Set(pairs.map((p) => p.name))].filter((n) => !pairs.some((p) => p.name === n && p.tooClose !== hit(p)));
  return { failed, proven: names.map((n) => `${n} on ${pairs.filter((p) => p.name === n && p.tooClose).length} nets`) };
};

const drc = (dir: string, name: string, extra: string[]) =>
  new Promise<Drc>((done, fail) => {
    const run = spawn("docker", ["run", "--rm", "--memory", "6g", "--cpus", "2", "-v", `${dir}:/w`, "-w", "/w", "--user", `${process.getuid?.() ?? 0}`, "-e", "HOME=/tmp", `kicad/kicad:${KICAD}`, "kicad-cli", "pcb", "drc", ...extra, "--format", "json", "--severity-all", "-o", `${name}.json`, `${name}.kicad_pcb`]);
    let said = "";
    for (const out of [run.stdout, run.stderr]) out.on("data", (d) => (said += d));
    run.on("error", fail);
    run.on("close", () => {
      const file = join(dir, `${name}.json`);
      if (existsSync(file)) done(JSON.parse(readFileSync(file, "utf8")));
      else fail(new Error(`KiCad gave no result: ${said.trim().slice(-300)}`));
    });
  });

/** Tries the rules and runs the DRC of the whole board, both on scratch copies in a folder of their own. */
const inKicad = async (loon: LoonRules, read: { f: string; text: string }[], signed: Signed) => {
  const { text, pairs } = proofBoard(loon, read[0].text);
  const dir = mkdtempSync(join(tmpdir(), "rules-check-"));
  try {
    for (const { f, text } of read) for (const name of ["proof", "board"]) writeFileSync(join(dir, `${name}${f.slice(f.lastIndexOf("."))}`), text);
    if (pairs.length) writeFileSync(join(dir, "proof.kicad_pcb"), text);
    const [proof, board] = await Promise.all([pairs.length ? drc(dir, "proof", []) : undefined, drc(dir, "board", ["--refill-zones"])]);
    return { ...(proof ? readProof(pairs, proof) : { failed: ["no net to try the rules on"], proven: [] }), board: readBoard(board, signed) };
  } finally {
    rmSync(dir, { recursive: true });
  }
};

const main = async (argv: string[]) => {
  const named: Record<string, string | undefined> = {};
  const flags = new Set<string>();
  const files: string[] = [];
  let bad = false;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--volts" || a === "--signed") {
      named[a] = argv[++i];
      if (!named[a] || named[a]!.startsWith("--")) bad = true;
    } else if (a === "--json" || a === "--kicad") flags.add(a);
    else if (a.startsWith("--")) bad = true;
    else files.push(a);
  }
  const [vcad, pcb] = files;
  if (bad || files.length !== 2 || !pcb.endsWith(".kicad_pcb")) {
    console.error("usage: node rules.ts board.vcad board.kicad_pcb [--volts FILE] [--signed FILE] [--kicad] [--json]");
    return 64;
  }
  const find = (o: unknown, depth = 0): LoonRules | undefined => {
    if (!o || typeof o !== "object" || depth > 8) return undefined;
    if ("defaultRules" in o) return o as LoonRules;
    for (const v of Object.values(o)) {
      const r = find(v, depth + 1);
      if (r) return r;
    }
    return undefined;
  };
  const loon = find(JSON.parse(readFileSync(vcad, "utf8")));
  const [pro, dru] = ["pro", "dru"].map((e) => pcb.replace(/pcb$/, e));
  if (!loon || !existsSync(pro)) {
    console.error(loon ? `${pro}: missing, so KiCad would use its own rules` : `${vcad}: no design rules in it`);
    return 64;
  }
  const read = [pcb, pro, ...(existsSync(dru) ? [dru] : [])].map((f) => ({ f, text: readFileSync(f, "utf8") }));
  const json = (f?: string) => (f ? JSON.parse(readFileSync(f, "utf8")) : undefined);
  const v = json(named["--volts"]);
  const signed: Signed = json(named["--signed"]) ?? {};
  const r = compare(loon, read[0].text, JSON.parse(read[1].text), v?.nets, read[2]?.text, signed);
  if (v && !v.by) r.open.push("the voltages are a draft, nobody has signed them");
  const kicad = flags.has("--kicad") ? await inKicad(loon, read, signed) : undefined;
  if (kicad) {
    r.wrong.push(...kicad.failed, ...kicad.board.wrong);
    r.notes.push(...kicad.board.notes);
  } else r.open.push("the DRC didn't run, and it's not proven that KiCad applies the rules. That needs --kicad");
  const sums = read.map(({ f, text }) => ({ file: basename(f), sha256: createHash("sha256").update(text).digest("hex") }));
  if (flags.has("--json")) console.log(JSON.stringify({ ...r, proven: kicad?.proven ?? [], counts: kicad?.board.counts ?? null, kicad: kicad ? KICAD : null, files: sums }, null, 1));
  else {
    for (const w of r.wrong) console.log(`WRONG  ${w}`);
    for (const o of r.open) console.log(`OPEN   ${o}`);
    for (const n of r.notes) console.log(`note   ${n}`);
    console.log(`\nClasses KiCad uses, from the ${r.inBoardFile ? "board" : "project"} file:`);
    for (const c of r.classes) console.log(`  ${c.name.padEnd(10)}${mm(c.clearance).padEnd(10)}${c.nets.length} nets${c.name === "Default" ? "" : `: ${c.nets.join(" ")}`}`);
    if (!loon.classRules?.length) console.log("The Loon has no classes: the default clearance holds for every net");
    if (kicad?.proven.length) console.log(`Proven, a gap 0.02 mm too narrow is reported: ${kicad.proven.join(", ")}`);
    if (kicad) console.log(`DRC in KiCad ${KICAD}, planes refilled, any severity: ${Object.entries(kicad.board.counts).map(([k, n]) => `${n} ${k}`).join(", ")}`);
    console.log("Checksums of the files:");
    for (const x of sums) console.log(`  ${x.sha256}  ${x.file}`);
  }
  return r.wrong.length || r.open.length ? 1 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = await main(process.argv.slice(2));
