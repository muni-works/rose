// Finds copper of another net under or beside a part's metal. Only solder mask separates the two there, and KiCad's DRC doesn't see it:
// it knows the pads, not how far the part's own metal reaches past them.
//
//   node shared/metal-check/metal.ts board.kicad_pcb board.metal.json --parts FILE --volts FILE [--filled] [--table] [--json]
//
// The metal is the largest the maker's drawing allows, set down out of place by `misplaced`. --filled: the board must have its areas filled.
// Exit 0: nothing too close, every part type on the board has its metal. 1: something is. 64: nothing compared.
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { pathToFileURL } from "node:url";
import { parseSexp, readBoard, type Point, type Shape } from "../copper-check/copper.ts";

type Sexp = string | Sexp[];
type Box = { x0: number; y0: number; x1: number; y1: number };
/** Metal in the part's own frame, seen from above. `lead`: x from-to, half its height, at these y. `mirror`: also at -x. `turned`: also a quarter turn further. */
export type Metal = { box: [number, number, number, number] } | { lead: [number, number]; half: number; at: number[]; mirror?: boolean; turned?: boolean };
/** One type of part. `sheet`: whose drawing, and its page. `open`: what's still missing; its metal is then an assumption. */
export type Type = { mpn: string[]; footprint: string; metal: string; sheet?: string; open?: string; note?: string };
export type MetalFile = {
  by: string; misplaced: number; ground: string;
  /** Least distance for pairs with one side above `from` volts, above `fault` volts when something fails, or on one of these nets, or at one of these parts; and for all others. */
  danger: { apart: number; from: number; fault: number; nets: string[]; parts: string[]; why: string }; other: { apart: number; why: string };
  /** Small parts that the solder pulls onto their pads. */
  light: { misplaced: number; danger: number; other: number; metals: string[]; why: string };
  metals: Record<string, Metal[]>; types: Type[];
  /** Named exceptions: one via each, at this place, never closer than `least`. `until`: when it ends. */
  accepted?: Accepted[];
};
export type Accepted = { ref: string; net: string; at: [number, number]; least: number; by: string; why: string; until: string };
export type Volts = Record<string, { high: number; fault: number }>;
export type Bought = { value: string; footprint: string; mpn?: string };
export type Close = { ref: string; mpn: string; own: string; net: string; kind: string; apart: number; least: number; danger: boolean; at: Point };
/** One row of the table: how far the largest metal, in its right place, reaches past the part's own pads. */
export type Row = { mpn: string; refs: string[]; footprint: string; metal: string; past: number; close: number; sheet?: string; open?: string; note?: string };
export type Report = { rows: Row[]; accepted: Accepted[]; close: Close[]; unknown: string[]; open: string[]; looked: number; pairs: number; filled: boolean };

const lists = (s: Sexp, name: string) => (s as Sexp[]).filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name);
const args = (s: Sexp, name: string) => (lists(s, name)[0] ?? []).slice(1).filter((a): a is string => typeof a === "string");
const bare = (name: string) => name.split(":").at(-1) as string;

export const boxes = (metal: Metal[]): Box[] => metal.flatMap((m): Box[] => {
  if ("box" in m) return [{ x0: m.box[0], y0: m.box[1], x1: m.box[2], y1: m.box[3] }];
  const one = m.at.map((y) => ({ x0: m.lead[0], y0: y - m.half, x1: m.lead[1], y1: y + m.half }));
  const both = m.mirror ? [...one, ...one.map((b) => ({ x0: -b.x1, y0: b.y0, x1: -b.x0, y1: b.y1 }))] : one;
  return m.turned ? [...both, ...both.map((b) => ({ x0: b.y0, y0: b.x0, x1: b.y1, y1: b.x1 }))] : both;
});

const cross = (a: Point, b: Point, p: Point) => (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
const toLine = (p: Point, a: Point, b: Point) => {
  const square = (b.x - a.x) ** 2 + (b.y - a.y) ** 2;
  const t = square ? Math.max(0, Math.min(1, ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / square)) : 0;
  return Math.hypot(p.x - a.x - t * (b.x - a.x), p.y - a.y - t * (b.y - a.y));
};
const lines = (a: Point, b: Point, c: Point, d: Point) =>
  cross(a, b, c) * cross(a, b, d) < 0 && cross(c, d, a) * cross(c, d, b) < 0 ? 0 : Math.min(toLine(a, c, d), toLine(b, c, d), toLine(c, a, b), toLine(d, a, b));
const inside = (p: Point, o: Point[]) => o.reduce((is, a, i) => {
  const b = o[(i + 1) % o.length];
  return a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x ? !is : is;
}, false);
const round = (o: Point[]) => o.map((a, i) => [a, o[(i + 1) % o.length]] as const);
/** Distance between a filled shape and copper: a line, an outline or a filled outline, thickened by `grow`. 0 where they meet. And about where. */
const nearest = (metal: Point[], { points, filled, grow }: Shape): { apart: number; at: Point } => {
  if (inside(points[0], metal) || (filled && inside(metal[0], points))) return { apart: 0, at: inside(points[0], metal) ? points[0] : metal[0] };
  const reach = around(metal);
  let [least, at] = [Infinity, points[0]];
  points.forEach((a, i) => {
    const b = points[(i + 1) % points.length];
    // A side whose box is already further away can't be the closest.
    const away = Math.hypot(Math.max(0, Math.min(a.x, b.x) - reach.x1, reach.x0 - Math.max(a.x, b.x)), Math.max(0, Math.min(a.y, b.y) - reach.y1, reach.y0 - Math.max(a.y, b.y)));
    if (away < least) for (const [c, d] of round(metal)) {
      const apart = lines(a, b, c, d);
      if (apart < least) [least, at] = [apart, [a, b, c, d].reduce((p, q) => (toLine(q, ...(q === a || q === b ? [c, d] as const : [a, b] as const)) < toLine(p, ...(p === a || p === b ? [c, d] as const : [a, b] as const)) ? q : p))];
    }
  });
  return { apart: Math.max(0, least - grow), at };
};
const between = (metal: Point[], shape: Shape) => nearest(metal, shape).apart;
const around = (points: Point[], grow = 0): Box => {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const p of points) [x0, y0, x1, y1] = [Math.min(x0, p.x), Math.min(y0, p.y), Math.max(x1, p.x), Math.max(y1, p.y)];
  return { x0: x0 - grow, y0: y0 - grow, x1: x1 + grow, y1: y1 + grow };
};
const meet = (a: Box, b: Box) => a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1;
/** Rounded corners and drawings in hundredths leave this much. */
const TINY = 0.03;
const TOUCH = 0.01;
/** Points across a rectangle, a tenth of a millimetre apart. */
const grid = ([a, b, , d]: Point[]): Point[] => {
  const steps = (p: Point, q: Point) => Math.max(1, Math.ceil(Math.hypot(p.x - q.x, p.y - q.y) / 0.1));
  const [n, m] = [steps(a, b), steps(a, d)];
  return Array.from({ length: (n + 1) * (m + 1) }, (_, i) => [(i % (n + 1)) / n, Math.floor(i / (n + 1)) / m]).map(([u, v]) => ({ x: a.x + u * (b.x - a.x) + v * (d.x - a.x), y: a.y + u * (b.y - a.y) + v * (d.y - a.y) }));
};

type Copper = { net: string; kind: string; ref?: string; shape: Shape; box: Box };

export const check = (text: string, file: MetalFile, parts: Bought[], volts: Volts): Report => {
  const sexp = parseSexp(text);
  const board = readBoard(sexp);
  const copper = Object.fromEntries(["FCu", "BCu"].map((layer): [string, Copper[]] => {
    const made = (net: string, kind: string, shape: Shape, ref?: string): Copper => ({ net, kind, ref, shape, box: around(shape.points, shape.grow) });
    return [layer, [
      ...board.vias.filter((v) => [v.startLayer, v.endLayer].includes(layer)).map((v) => made(v.net, "via", { points: [v.position], filled: false, grow: v.diameter / 2 })),
      ...board.traces.filter((t) => t.layer === layer).map((t) => made(t.net, "track", { points: [t.start, t.end], filled: false, grow: t.width / 2 })),
      ...board.pads.filter((p) => p.layers.includes(layer)).flatMap((p) => p.shapes.map((s) => made(p.net, `pad of ${p.name.split(" pad ")[0]}`, s, p.name.split(" pad ")[0]))),
      ...board.zones.filter((z) => z.layer === layer).flatMap((z) => (z.copper ?? []).map((points) => made(z.net, "area", { points, filled: true, grow: 0 }))),
    ]];
  }));
  // A net without a voltage counts as high.
  const high = (net: string) => net !== "" && net !== file.ground && (!volts[net] || volts[net].high > file.danger.from || volts[net].fault > file.danger.fault);
  const named = (net: string) => file.danger.nets.some((n) => (n.endsWith("*") ? net.startsWith(n.slice(0, -1)) : n === net));
  const [close, unknown, open]: [Map<string, Close>, Set<string>, Set<string>] = [new Map(), new Set(), new Set()];
  const rows = new Map<string, Row>();
  const used = new Set<Accepted>();
  let [looked, pairs] = [0, 0];
  for (const f of lists(sexp[0], "footprint")) {
    const own = (name: string) => lists(f, "property").find((p) => p[1] === name)?.[2] as string;
    const [ref, value, footprint] = [own("Reference"), own("Value"), bare(f[1] as string)];
    // Holes, drawings and bare contacts: nothing is bought for them.
    if (args(f, "attr").some((a) => a === "exclude_from_bom" || a === "dnp")) continue;
    // What's in brackets after the value is a remark.
    const mpn = parts.find((p) => p.value === value.replace(/ \(.*$/, "") && bare(p.footprint) === footprint)?.mpn;
    if (!mpn) { unknown.add(`${ref}: no order number for ${value} on ${footprint}`); continue; }
    const type = file.types.find((t) => t.mpn.includes(mpn) && t.footprint === footprint);
    if (!type || !file.metals[type.metal]) { unknown.add(`${mpn} on ${footprint} (${ref})`); continue; }
    if (type.open) open.add(`${mpn}: ${type.open}`);
    looked++;
    const row = rows.get(mpn + footprint) ?? { mpn, refs: [], footprint, metal: type.metal, past: 0, close: 0, sheet: type.sheet, open: type.open, note: type.note };
    rows.set(mpn + footprint, row);
    row.refs.push(ref);
    const light = file.light.metals.includes(type.metal);
    const [off, danger, other] = light ? [file.light.misplaced, file.light.danger, file.light.other] : [file.misplaced, file.danger.apart, file.other.apart];
    const [fx, fy, turned = 0] = args(f, "at").map(Number);
    const back = args(f, "layer")[0] === "B.Cu";
    const layer = back ? "BCu" : "FCu";
    const [cos, sin] = [Math.cos((turned * Math.PI) / 180), Math.sin((turned * Math.PI) / 180)];
    const put = (b: Box, grow: number): Point[] => [[b.x0 - grow, b.y0 - grow], [b.x1 + grow, b.y0 - grow], [b.x1 + grow, b.y1 + grow], [b.x0 - grow, b.y1 + grow]]
      // KiCad stores a part on the back turned over, with y the other way.
      .map(([x, y]) => [x, back ? -y : y])
      .map(([x, y]) => ({ x: fx + x * cos + y * sin, y: fy - x * sin + y * cos }));
    for (const box of boxes(file.metals[type.metal])) {
      const right = put(box, -1e-3);
      const mine = new Set(copper[layer].filter((c) => c.ref === ref && meet(c.box, around(right)) && between(right, c.shape) === 0).map((c) => c.net));
      const metal = put(box, off);
      // A lead that stays on its own pad when it's centred: the pad's clearance counts for it, and out of place it only must not touch.
      const pads = copper[layer].filter((c) => c.ref === ref && mine.has(c.net) && meet(c.box, around(right)));
      if (file.metals[type.metal].length) row.past = Math.max(row.past, ...grid(right).map((q) => Math.min(9, ...pads.map((p) => between([q, q, q], p.shape)))));
      const onPads = grid(put(box, -TINY)).every((q) => pads.some((p) => between([q, q, q], p.shape) <= TINY));
      const reach = around(metal, Math.max(danger, other));
      for (const c of copper[layer]) {
        if (c.ref === ref || (c.net && mine.has(c.net)) || !meet(c.box, reach)) continue;
        pairs++;
        const bad = file.danger.parts.includes(ref) || [c.net, ...mine].some((n) => high(n) || named(n));
        const { apart, at } = nearest(metal, c.shape);
        const wanted = onPads ? TOUCH : bad ? danger : other;
        if (apart >= wanted - 1e-4) continue;
        // Beside the part's own next pad, that pad is the limit: its maker put it there. Copper of the same net only mustn't come closer.
        const next = copper[layer].filter((p) => p.ref === ref && p.net === c.net && c.net !== "");
        const least = Math.max(TOUCH, Math.min(wanted, ...next.map((p) => between(metal, p.shape))));
        if (apart >= least - 1e-4) continue;
        const v = c.shape.points[0];
        const yes = c.kind === "via" ? file.accepted?.find((e) => e.ref === ref && e.net === c.net && Math.hypot(e.at[0] - v.x, e.at[1] - v.y) < 0.01 && apart >= e.least - 1e-3) : undefined;
        if (yes) { used.add(yes); continue; }
        const names = [...mine].sort().join("+") || "(no net)";
        const key = [ref, names, c.net, c.kind, ...(c.kind === "via" ? [c.shape.points[0].x, c.shape.points[0].y] : [])].join(" ");
        if (apart < (close.get(key)?.apart ?? Infinity)) close.set(key, { ref, mpn, own: names, net: c.net || "(no net)", kind: c.kind, apart: +apart.toFixed(3), least: +least.toFixed(3), danger: bad, at: { x: +at.x.toFixed(2), y: +at.y.toFixed(2) } });
      }
    }
  }
  for (const e of file.accepted ?? []) if (!used.has(e)) unknown.add(`exception for ${e.net} at ${e.ref} isn't needed any more, take it out`);
  for (const c of close.values()) for (const r of rows.values()) if (r.refs.includes(c.ref)) r.close++;
  return { rows: [...rows.values()], accepted: [...used], close: [...close.values()].sort((a, b) => +b.danger - +a.danger || a.apart - b.apart), unknown: [...unknown], open: [...open], looked, pairs, filled: board.zones.some((z) => z.copper?.length) };
};

const main = (argv: string[]) => {
  const option = (name: string) => (argv.includes(name) ? argv[argv.indexOf(name) + 1] : undefined);
  const files = argv.filter((a, i) => !a.startsWith("--") && !["--parts", "--volts"].includes(argv[i - 1]));
  const [parts, volts] = [option("--parts"), option("--volts")];
  if (files.length !== 2 || !parts || !volts) {
    console.error("metal.ts board.kicad_pcb board.metal.json --parts FILE --volts FILE [--filled] [--table] [--json]");
    return 64;
  }
  const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
  const file: MetalFile = read(files[1]);
  const report = check(readFileSync(files[0], "utf8"), file, read(parts), read(volts).nets);
  if (argv.includes("--table")) {
    console.log("| Part | On the board | Drawing | Metal | Footprint | Past its pads | Result |\n|---|---|---|---|---|---|---|");
    for (const r of report.rows) {
      const ends = boxes(file.metals[r.metal]).map((b) => `${+(b.x1 - b.x0).toFixed(2)} x ${+(b.y1 - b.y0).toFixed(2)}`);
      const result = [r.close ? `**${r.close} too close**` : "", r.open ? `**open:** ${r.open}` : "", r.note ? `**look:** ${r.note}` : ""].filter(Boolean).join("; ") || "ok";
      console.log(`| ${r.mpn} | ${r.refs.length > 6 ? `${r.refs.length} pieces` : r.refs.join(", ")} | ${r.sheet ?? "none"} | ${[...new Set(ends)].join(", ") || "none beside the pins"} | ${r.footprint} | ${r.past.toFixed(2)} mm | ${result} |`);
    }
  } else if (argv.includes("--json")) console.log(JSON.stringify(report, null, 1));
  else {
    for (const c of report.close) console.log(`${c.danger ? "!" : " "} ${c.ref.padEnd(5)} ${c.own.padEnd(14)} <-> ${c.net.padEnd(12)} ${c.kind.padEnd(12)} ${c.apart.toFixed(3)} mm, at least ${c.least} mm, at ${+c.at.x.toFixed(2)},${+c.at.y.toFixed(2)}`);
    for (const u of report.unknown) console.log(`FAILED: ${u}`);
    for (const e of report.accepted) console.log(`accepted: ${e.net} via at ${e.ref}, ${e.least} mm (${e.by}): ${e.why}. Ends: ${e.until}`);
    for (const o of report.open) console.log(`open: ${o}`);
    console.log(`${basename(files[0])}: ${report.looked} parts, ${report.pairs} neighbours, ${report.close.length} too close${report.filled ? "" : "; areas not filled, so not looked at"}`);
  }
  if (!report.looked) return 64;
  if (argv.includes("--filled") && !report.filled) { console.error("FAILED: the areas aren't filled"); return 1; }
  return report.close.length || report.unknown.length ? 1 : 0;
};
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
