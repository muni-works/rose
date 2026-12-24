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
/** `necks`: by net, tracks narrower than the class. Void when they get narrower or longer. */
export type Signed = { necks?: Record<string, Signature & { narrowest: number; length: number }>; distances?: Record<string, Distance>; ignored?: Record<string, Signature>; /** Rules in the .kicad_dru that allow less than the widest class, by name. */ less?: Record<string, Signature>; excluded?: Signature & { count: number }; found?: Record<string, Signature & { count: number }> };
const by = (s?: Signature) => Boolean(s?.by && s.why);
type Volts = Record<string, { high: number; fault: number }>;
export type Report = { wrong: string[]; open: string[]; notes: string[]; classes: { name: string; clearance: number; nets: string[] }[]; inBoardFile: boolean };

const KICAD = "10.0.9";
/** Nets that reach this voltage must be in a class with a signed distance. */
const HIGH = 30;
/** The working rule in the README, from there up to 100 V: outer copper under solder mask, and bare pads and leads. */
const OUTER = 0.3;
/** A length in a rule. Without a unit, or with one that isn't known here, it's NaN and the rule stays open. */
const millimetres = (text: unknown) => {
  const [, n, unit] = /^([\d.]+)(mm|mil|in|um)$/.exec(String(text)) ?? [];
  return Number(n) * ({ mm: 1, mil: 0.0254, in: 25.4, um: 0.001 }[unit] ?? NaN);
};
const barePads = (volts: number) => (volts > 50 ? 0.5 : 0.4);
/** Every distance, width, hole and edge rule. They count at any severity: KiCad calls some only a warning, such as hole_to_hole. */
const ZERO = ["shorting_items", "tracks_crossing", "unconnected_items"];
const COUNTED = [...ZERO, "clearance", "creepage", "copper_edge_clearance", "hole_clearance", "hole_to_hole", "holes_co_located", "drill_out_of_range", "microvia_drill_out_of_range", "annular_width", "via_diameter", "track_width", "connection_width", "zones_intersect", "invalid_outline", "items_not_allowed", "solder_mask_bridge"];
const OLD_LIMITS = ["trace_min", "clearance_min", "trace_clearance", "zone_clearance", "via_min_size", "via_min_drill", "via_min_annulus", "uvia_min_size", "uvia_min_drill", "through_hole_min", "hole_to_hole_min", "edge_clearance", "copper_edge_clearance"];
/** KiCad stops listing a type at one of these numbers. */
const cutOff = (n: number) => n === 199 || n >= 499;
/** Nets per proof board, so that its list is never cut off. */
const GROUP = 90;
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
/** Tracks name their net by its number in older files. Only the list at the top says which numbers those are. */
const netsOf = (board: Sexp[]) => {
  const codes = new Map(lists(board, "net").filter((n) => n.length === 3).map((n) => [n[1] as string, n[2] as string]));
  const names = all(board, "net").map((n) => (n.length === 2 ? (codes.get(String(n[1])) ?? n[1]) : n.at(-1)));
  return [...new Set(names.filter((n): n is string => typeof n === "string" && n !== "" && !n.startsWith("unconnected-(")))];
};

export const compare = (loon: LoonRules, boardText: string, project: Project, volts?: Volts, dru = "", signed: Signed = {}, pins: Record<string, string[]> = {}): Report => {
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

  // Old limits in the board's setup count like the classes: with even one there, KiCad 10.0.9 ignores the project's.
  const old = (lists(board, "setup")[0] ?? []).filter((c): c is Sexp[] => Array.isArray(c) && OLD_LIMITS.includes(c[0] as string));
  if (old.length) wrong.push(`the board file has its own smallest sizes, so KiCad ignores the ones in the project file: ${old.map((c) => `${c[0]} ${c[1]}`).join(", ")}`);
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
    const gone = Object.keys(volts).filter((n) => !known.has(n));
    if (gone.length) wrong.push(`has a voltage, but isn't on the board: ${gone.join(" ")}`);
    const highClasses = new Set(high.map((n) => loonClass.get(n)).filter((c) => c !== undefined));
    const silent = nets.filter((n) => !volts[n] && highClasses.has(loonClass.get(n)!));
    if (silent.length) open.push(`in a high-voltage class, but without a voltage: ${silent.join(" ")}`);
    const low = nets.filter((n) => volts[n] && volts[n].fault < HIGH && highClasses.has(loonClass.get(n)!));
    if (low.length) notes.push(`in a high-voltage class, but under ${HIGH} V: ${low.join(" ")}`);
    // A net that shares a part with a high one is where a forgotten net hides. Plugs join everything, so they're left out.
    const refs = (n: string) => (pins[n] ?? []).map((p) => p.slice(0, p.lastIndexOf("."))).filter((r) => !/^J\d/.test(r));
    const highParts = new Set(high.flatMap(refs));
    // Every voltage is measured against ground, so ground itself has none.
    const ground = /^(GND|AGND|PGND)$/;
    const beside = nets.filter((n) => !volts[n] && !loonClass.has(n) && !ground.test(n)).flatMap((n) => refs(n).filter((r) => highParts.has(r)).slice(0, 1).map((r) => `${n} (${r})`));
    if (beside.length) open.push(`no voltage, but on a part with a high-voltage net: ${beside.join(" ")}`);
    const unknown = nets.filter((n) => !volts[n] && !loonClass.has(n) && !ground.test(n) && !beside.some((b) => b.startsWith(`${n} (`)));
    if (unknown.length) open.push(`no class and no voltage, so not checked: ${unknown.join(" ")}`);
    for (const [name, c] of want) {
      const top = Math.max(0, ...high.filter((n) => loonClass.get(n) === name).map((n) => volts[n].fault));
      if (!top) continue;
      if (less(c.clearance, OUTER)) wrong.push(`class ${name}: ${mm(c.clearance)} for ${top} V, the rule for outer layers is ${mm(OUTER)}`);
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
  // KiCad's conditions aren't worked out here: a rule may reach the bare pads of every high-voltage net, so the widest of their distances counts.
  const widest = Math.max(loon.defaultRules.clearance, ...[...want.values()].map((w) => w.clearance), ...Object.values(volts ?? {}).filter((v) => v.fault >= HIGH).map((v) => barePads(v.fault)));
  const smaller = custom.filter((r) => !hiding.includes(r) && spacing(r).some((c) => ["clearance", "physical_clearance"].includes(c[1] as string) && !(millimetres(lists(c, "min")[0]?.[1]) >= widest - 1e-6)));
  const unread = smaller.filter((r) => !by(signed.less?.[r[1] as string]));
  if (unread.length) open.push(`.kicad_dru allows less than ${mm(widest)}, the most any class or bare pad here needs. A person has to read and sign it: ${unread.map((r) => r[1]).join("; ")}`);
  for (const r of smaller.filter((r) => !unread.includes(r))) notes.push(`.kicad_dru allows less in "${r[1]}", ${signed.less![r[1] as string].by}: ${signed.less![r[1] as string].why}`);
  if (custom.length) notes.push(`${custom.length} own rules in the .kicad_dru. They win over the classes: ${[...new Set(custom.map((r) => String(r[1]).replace(/[-\d. ]+$/, "")))].slice(0, 12).join("; ")}`);

  const used = sources[0];
  return { wrong, open, notes, inBoardFile: blocks.length > 0, classes: used.classes.map((c) => ({ name: c.name, clearance: c.clearance, nets: nets.filter((n) => (classIn(used, n)?.name ?? "Default") === c.name) })) };
};

type Xy = [number, number];
const length = (points: Xy[]) => points.slice(1).reduce((n, p, i) => n + Math.hypot(p[0] - points[i][0], p[1] - points[i][1]), 0);
/** Three points on an arc, as a chain of short lines. */
const alongArc = ([a, m, b]: Xy[]): Xy[] => {
  const d = 2 * (a[0] * (m[1] - b[1]) + m[0] * (b[1] - a[1]) + b[0] * (a[1] - m[1]));
  if (Math.abs(d) < 1e-9) return [a, m, b];
  const sq = ([x, y]: Xy) => x * x + y * y;
  const c: Xy = [(sq(a) * (m[1] - b[1]) + sq(m) * (b[1] - a[1]) + sq(b) * (a[1] - m[1])) / d, (sq(a) * (b[0] - m[0]) + sq(m) * (a[0] - b[0]) + sq(b) * (m[0] - a[0])) / d];
  const r = Math.hypot(a[0] - c[0], a[1] - c[1]);
  const angle = (p: Xy) => Math.atan2(p[1] - c[1], p[0] - c[0]);
  const turn = (from: number, to: number) => (((to - from) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);
  const total = turn(angle(a), angle(b));
  const sweep = turn(angle(a), angle(m)) <= total ? total : total - 2 * Math.PI;
  return Array.from({ length: 17 }, (_, i): Xy => [c[0] + r * Math.cos(angle(a) + (sweep * i) / 16), c[1] + r * Math.sin(angle(a) + (sweep * i) / 16)]);
};

/** KiCad's DRC never reports a track that's narrower than its class, only one narrower than the smallest width of the board. */
export const widths = (loon: LoonRules, boardText: string, signed: Signed = {}): { wrong: string[]; open: string[]; notes: string[] } => {
  const wrong: string[] = [];
  const open: string[] = [];
  const notes: string[] = [];
  const board = topLevel(boardText);
  const byCode = new Map(lists(board, "net").filter((n) => n.length === 3).map((n) => [n[1] as string, n[2] as string]));
  const netOf = (s: Sexp[]) => {
    const n = String(lists(s, "net")[0]?.at(-1) ?? "");
    return byCode.get(n) ?? n;
  };
  const xy = (s: Sexp[]): Xy => [Number(s[1]), Number(s[2])];
  const tracks = [...lists(board, "segment"), ...lists(board, "arc")].map((t) => {
    const ends = ["start", "mid", "end"].flatMap((k) => lists(t, k).slice(0, 1).map(xy));
    return { net: netOf(t), width: Number(lists(t, "width")[0]?.[1]), layer: String(lists(t, "layer")[0]?.[1]), ends, length: length(ends.length === 3 ? alongArc(ends) : ends) };
  });
  const areaOf = (shape: Sexp[]) => {
    const p = lists(lists(shape, "pts")[0] ?? [], "xy").map(xy);
    return Math.abs(p.reduce((n, a, i) => n + a[0] * p[(i + 1) % p.length][1] - p[(i + 1) % p.length][0] * a[1], 0)) / 2;
  };
  const poured = new Map<string, number>();
  const unfilled = new Set<string>();
  for (const z of lists(board, "zone")) {
    if (lists(z, "keepout").length) continue;
    const net = (lists(z, "net_name")[0]?.[1] as string | undefined) || netOf(z);
    const filled = lists(z, "filled_polygon");
    if (!filled.length) unfilled.add(net);
    poured.set(net, (poured.get(net) ?? 0) + (filled.length ? filled : lists(z, "polygon")).reduce((n, f) => n + areaOf(f), 0));
  }
  for (const c of loon.classRules ?? []) for (const net of loon.netClassAssignments?.[c.name] ?? []) {
    const own = tracks.filter((t) => t.net === net);
    const narrow = own.filter((t) => less(t.width, c.traceWidth));
    if (!narrow.length) continue;
    // The longest piece: narrow tracks that meet end to end.
    const groups: { points: Set<string>; length: number }[] = [];
    for (const t of narrow) {
      const points = new Set([t.ends[0], t.ends.at(-1)!].map((p) => `${t.layer} ${p[0].toFixed(3)} ${p[1].toFixed(3)}`));
      const joined = groups.filter((g) => [...points].some((p) => g.points.has(p)));
      const merged = { points: new Set([...points, ...joined.flatMap((g) => [...g.points])]), length: t.length + joined.reduce((n, g) => n + g.length, 0) };
      groups.splice(0, groups.length, ...groups.filter((g) => !joined.includes(g)), merged);
    }
    const narrowest = Math.min(...narrow.map((t) => t.width));
    const total = narrow.reduce((n, t) => n + t.length, 0);
    const area = poured.get(net) ?? 0;
    const inTracks = own.reduce((n, t) => n + t.length * t.width, 0);
    const text = `${net}, class ${c.name} ${mm(c.traceWidth)}: down to ${mm(narrowest)}, ${total.toFixed(1)} of ${own.reduce((n, t) => n + t.length, 0).toFixed(1)} mm of its tracks too narrow, longest piece ${Math.max(...groups.map((g) => g.length)).toFixed(1)} mm`;
    const s = signed.necks?.[net];
    if (by(s) && !less(narrowest, s!.narrowest) && total <= s!.length + 0.05) notes.push(`${text}. ${s!.by}: ${s!.why}`);
    else if (area > 2 * inTracks) open.push(`${text}. It runs mostly in copper areas, ${area.toFixed(0)} mm² against ${inTracks.toFixed(0)} mm² of tracks${unfilled.has(net) ? " (outlines, not all are filled in the file)" : ""}: the power check has to show that these tracks don't carry its current`);
    else wrong.push(`${text}${s ? ". The signature doesn't cover that" : ""}`);
  }
  return { wrong, open, notes };
};

type Pair = { net: string; name: string; clearance: number; gap: number; tooClose: boolean; pads?: boolean; ids: [string, string] };
type Limit = { type: string; name: string; tried: number; limit: number; ids: string[] };
/** One thing just below each smallest size. */
const tooSmall = (loon: LoonRules, net: string) => {
  const limits: Limit[] = [];
  const text: string[] = [];
  const id = () => `00000000-0000-4000-9000-${String(text.length).padStart(12, "0")}`;
  const track = (x: number, y: number, width: number) => {
    text.push(`(segment (start ${x} ${y}) (end ${x + 3} ${y}) (width ${width}) (layer "F.Cu") (net ${net}) (uuid "${id()}"))`);
    return `00000000-0000-4000-9000-${String(text.length - 1).padStart(12, "0")}`;
  };
  const via = (x: number, y: number, size: number, drill: number) => {
    text.push(`(via (at ${x} ${y}) (size ${size.toFixed(4)}) (drill ${drill.toFixed(4)}) (layers "F.Cu" "B.Cu") (net ${net}) (uuid "${id()}"))`);
    return `00000000-0000-4000-9000-${String(text.length - 1).padStart(12, "0")}`;
  };
  const add = (type: string, name: string, limit: number, step: number, make: (tried: number) => string[]) => {
    const tried = limit - step;
    if (tried > 0) limits.push({ type, name, tried, limit, ids: make(tried) });
  };
  const drill = Math.max(loon.minDrill, 0.3);
  const ring = Math.max(loon.minAnnularRing, 0.1) + 0.1;
  const wide = Math.max(loon.defaultRules.traceWidth, 0.3);
  add("track_width", "smallest track", loon.defaultRules.traceWidth, 0.01, (w) => [track(-20, 10, w)]);
  add("drill_out_of_range", "smallest hole", loon.minDrill, 0.02, (d) => [via(-20, 20, d + 2 * ring, d)]);
  add("annular_width", "smallest ring", loon.minAnnularRing, 0.01, (r) => [via(-20, 30, drill + 2 * r, drill)]);
  add("hole_to_hole", "hole to hole", loon.holeToHole, 0.02, (g) => [via(-20, 40, drill + 2 * ring, drill), via(-20 + drill + g, 40, drill + 2 * ring, drill)]);
  text.push(`(gr_line (start -20 50) (end -10 50) (stroke (width 0.05) (type solid)) (layer "Edge.Cuts") (uuid "00000000-0000-4000-9000-000000000999"))`);
  add("copper_edge_clearance", "copper to board edge", loon.edgeClearance, 0.03, (g) => [track(-17, Number((50 + g + wide / 2).toFixed(4)), wide)]);
  return { limits, text };
};

/** The board's own head and rules without its parts and copper, plus two pairs of tracks per net: 0.02 mm too close and 0.02 mm far enough apart. A high-voltage net gets a pair of bare pads that are too close as well. */
export const proofBoards = (loon: LoonRules, boardText: string, group = GROUP, volts: Volts = {}): { text: string; pairs: Pair[]; limits: Limit[] }[] => {
  const board = topLevel(boardText);
  const nets = netsOf(board);
  const loonClass = new Map(Object.entries(loon.netClassAssignments ?? {}).flatMap(([name, list]) => list.map((n) => [n, name] as const)));
  const plain = nets.filter((n) => !loonClass.has(n));
  const other = plain.find((n) => n === "GND") ?? plain[0];
  if (!other) return [];
  const codes = new Map(lists(board, "net").filter((n) => n.length === 3).map((n) => [n[2] as string, n[1] as string]));
  const id = (net: string) => codes.get(net) ?? JSON.stringify(net);
  // One net of the default class is enough. In the others every net counts, because each can be missing.
  const first = plain.find((n) => n !== other);
  const list = [
    ...(first ? [{ net: first, name: "Default", clearance: loon.defaultRules.clearance }] : []),
    ...(loon.classRules ?? []).flatMap((c) => nets.filter((n) => loonClass.get(n) === c.name).map((net) => ({ net, name: c.name, clearance: c.clearance }))),
  ];
  const width = Math.max(0.2, loon.defaultRules.traceWidth);
  const head = withoutCopper(boardText);
  const boards: { text: string; pairs: Pair[]; limits: Limit[] }[] = [];
  for (let from = 0; from < list.length; from += group) boards.push(oneBoard(list.slice(from, from + group), from * 4));
  return boards;

  function oneBoard(part: typeof list, firstId: number) {
    const pairs: Pair[] = [];
    const tracks: string[] = [];
    for (const { net, name, clearance } of part) for (const tooClose of [true, false]) {
      const y = 10 + pairs.length * 5;
      const gap = clearance + (tooClose ? -0.02 : 0.02);
      const ids = [0, 1].map((k) => `00000000-0000-4000-8000-${String(firstId + pairs.length * 2 + k).padStart(12, "0")}`) as [string, string];
      [net, other].forEach((n, k) => {
        const at = (y + k * (width + gap)).toFixed(4);
        tracks.push(`(segment (start 10 ${at}) (end 20 ${at}) (width ${width}) (layer "F.Cu") (net ${id(n)}) (uuid "${ids[k]}"))`);
      });
      pairs.push({ net, name, clearance, gap, tooClose, ids });
    }
    // Only "too close": parts may have their own signed rule, and a wider one does no harm.
    part.filter(({ net }) => (volts[net]?.fault ?? 0) >= HIGH).forEach(({ net, name }, i) => {
      const clearance = barePads(volts[net].fault);
      const gap = clearance - 0.02;
      const ids = [0, 1].map((k) => `00000000-0000-4000-a000-${String(firstId + i * 2 + k).padStart(12, "0")}`) as [string, string];
      const pads = [net, other].map((n, k) => `(pad "${k + 1}" smd rect (at ${(k * (1 + gap)).toFixed(4)} 0) (size 1 1) (layers "F.Cu" "F.Mask") (net ${id(n)}${codes.has(n) ? ` ${JSON.stringify(n)}` : ""}) (uuid "${ids[k]}"))`);
      tracks.push(`(footprint "proof:pads" (layer "F.Cu") (at 40 ${10 + i * 5}) (attr smd) ${pads.join(" ")})`);
      pairs.push({ net, name, clearance, gap, tooClose: true, pads: true, ids });
    });
    const small = firstId === 0 ? tooSmall(loon, id(other)) : { limits: [], text: [] };
    return { text: `${head}\n${[...tracks, ...small.text].join("\n")}\n)\n`, pairs, limits: small.limits };
  }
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
    const text = `${cutOff(n) ? "at least " : ""}${n} ${type}${kinds ? ` (${kinds})` : ""}`;
    const s = signed.found?.[type];
    if (ZERO.includes(type) || cutOff(n) || !by(s) || s!.count !== n) wrong.push(`on the board: ${text}${s && s.count !== n ? `, signed for ${s.count}` : ""}`);
    else notes.push(`on the board: ${text}, ${s!.by}: ${s!.why}`);
  }
  return { wrong, notes, counts };
};

export const readProof = (pairs: Pair[], drc: Drc, limits: Limit[] = []): { failed: string[]; proven: string[]; limits: string[] } => {
  const hit = (p: Pair) => drc.violations.some((v) => v.type === "clearance" && p.ids.every((id) => v.items.some((i) => i.uuid === id)));
  const failed = drc.kicad_version === KICAD ? [] : [`the proof ran in KiCad ${drc.kicad_version}, not ${KICAD}`];
  for (const p of pairs) {
    if (p.pads && !hit(p)) failed.push(`${p.net}: bare pads ${mm(p.gap)} apart aren't reported, the rule is ${mm(p.clearance)}`);
    else if (p.tooClose && !hit(p)) failed.push(`class ${p.name}, ${p.net}: a gap of ${mm(p.gap)} isn't reported, the Loon wants ${mm(p.clearance)}`);
    if (!p.tooClose && hit(p)) failed.push(`class ${p.name}, ${p.net}: a gap of ${mm(p.gap)} is reported, though the Loon only wants ${mm(p.clearance)}`);
  }
  const reported = (l: Limit) => drc.violations.some((v) => v.type === l.type && l.ids.every((id) => v.items.some((i) => i.uuid === id)));
  for (const l of limits) if (!reported(l)) failed.push(`${l.name}: ${mm(l.tried)} isn't reported, the Loon wants ${mm(l.limit)}`);
  const names = [...new Set(pairs.map((p) => p.name))].filter((n) => !pairs.some((p) => p.name === n && p.tooClose !== hit(p)));
  return { failed, proven: names.map((n) => `${n} on ${pairs.filter((p) => p.name === n && p.tooClose && !p.pads).length} nets${pairs.some((p) => p.name === n && p.pads) ? " and their bare pads" : ""}`), limits: limits.filter(reported).map((l) => l.name) };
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
const inKicad = async (loon: LoonRules, read: { f: string; text: string }[], signed: Signed, volts?: Volts) => {
  const boards = proofBoards(loon, read[0].text, GROUP, volts);
  const dir = mkdtempSync(join(tmpdir(), "rules-check-"));
  try {
    const names = boards.map((_, i) => `proof${i}`);
    for (const { f, text } of read) for (const name of [...names, "board"]) writeFileSync(join(dir, `${name}${f.slice(f.lastIndexOf("."))}`), text);
    boards.forEach(({ text }, i) => writeFileSync(join(dir, `${names[i]}.kicad_pcb`), text));
    const whole = drc(dir, "board", ["--refill-zones"]);
    whole.catch(() => {});
    const proofs: Drc[] = [];
    for (const name of names) proofs.push(await drc(dir, name, []));
    const proof = proofs.length
      ? readProof(boards.flatMap((b) => b.pairs), { kicad_version: proofs.find((p) => p.kicad_version !== KICAD)?.kicad_version ?? KICAD, violations: proofs.flatMap((p) => p.violations) }, boards.flatMap((b) => b.limits))
      : { failed: ["no net to try the rules on"], proven: [], limits: [] };
    return { ...proof, board: readBoard(await whole, signed) };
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
  const find = <T,>(o: unknown, is: (o: object) => boolean, depth = 0): T | undefined => {
    if (!o || typeof o !== "object" || depth > 8) return undefined;
    if (is(o)) return o as T;
    for (const v of Object.values(o)) {
      const r = find<T>(v, is, depth + 1);
      if (r) return r;
    }
    return undefined;
  };
  const doc = JSON.parse(readFileSync(vcad, "utf8"));
  const loon = find<LoonRules>(doc, (o) => "defaultRules" in o);
  const pins = find<{ nets: Record<string, string[]> }>(doc, (o) => "components" in o && "nets" in o && !Array.isArray(o.nets))?.nets;
  const [pro, dru] = ["pro", "dru"].map((e) => pcb.replace(/pcb$/, e));
  if (!loon || !existsSync(pro)) {
    console.error(loon ? `${pro}: missing, so KiCad would use its own rules` : `${vcad}: no design rules in it`);
    return 64;
  }
  const read = [pcb, pro, ...(existsSync(dru) ? [dru] : [])].map((f) => ({ f, text: readFileSync(f, "utf8") }));
  const json = (f?: string) => (f ? JSON.parse(readFileSync(f, "utf8")) : undefined);
  const v = json(named["--volts"]);
  const signed: Signed = json(named["--signed"]) ?? {};
  const r = compare(loon, read[0].text, JSON.parse(read[1].text), v?.nets, read[2]?.text, signed, pins);
  const w = widths(loon, read[0].text, signed);
  r.wrong.push(...w.wrong);
  r.open.push(...w.open);
  r.notes.push(...w.notes);
  if (v && !v.by) r.open.push("the voltages are a draft, nobody has signed them");
  const kicad = flags.has("--kicad") ? await inKicad(loon, read, signed, v?.nets) : undefined;
  if (kicad && !v) r.open.push("bare pads weren't tried: that needs --volts");
  if (kicad) {
    r.wrong.push(...kicad.failed, ...kicad.board.wrong);
    r.notes.push(...kicad.board.notes);
  } else r.open.push("the DRC didn't run, and it's not proven that KiCad applies the rules. That needs --kicad");
  const sums = read.map(({ f, text }) => ({ file: basename(f), sha256: createHash("sha256").update(text).digest("hex") }));
  if (flags.has("--json")) console.log(JSON.stringify({ ...r, proven: kicad?.proven ?? [], provenLimits: kicad?.limits ?? [], counts: kicad?.board.counts ?? null, kicad: kicad ? KICAD : null, files: sums }, null, 1));
  else {
    for (const w of r.wrong) console.log(`WRONG  ${w}`);
    for (const o of r.open) console.log(`OPEN   ${o}`);
    for (const n of r.notes) console.log(`note   ${n}`);
    console.log(`\nClasses KiCad uses, from the ${r.inBoardFile ? "board" : "project"} file:`);
    for (const c of r.classes) console.log(`  ${c.name.padEnd(10)}${mm(c.clearance).padEnd(10)}${c.nets.length} nets${c.name === "Default" ? "" : `: ${c.nets.join(" ")}`}`);
    if (!loon.classRules?.length) console.log("The Loon has no classes: the default clearance holds for every net");
    if (kicad?.proven.length) console.log(`Proven, a gap 0.02 mm too narrow is reported: ${kicad.proven.join(", ")}`);
    if (kicad?.limits.length) console.log(`Proven, just under the limit is reported: ${kicad.limits.join(", ")}`);
    if (kicad) console.log(`DRC in KiCad ${KICAD}, planes refilled, any severity: ${Object.entries(kicad.board.counts).map(([k, n]) => `${n} ${k}`).join(", ")}`);
    console.log("Checksums of the files:");
    for (const x of sums) console.log(`  ${x.sha256}  ${x.file}`);
  }
  return r.wrong.length || r.open.length ? 1 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = await main(process.argv.slice(2));
