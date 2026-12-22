// Checks every pad of the final KiCad board against its source footprint: copper, hole, solder mask and paste, plus copper and mask
// drawn in the footprint itself. vcad draws pads whose copper is offset from the hole at the wrong place, in its Gerbers and in the
// board file that `vcad fab-prep` writes. KiCad's DRC can't notice, because it only sees that board. This uses none of vcad's code.
//
//   node shared/pad-check/pads.ts board.kicad_pcb --footprints DIR [--footprints DIR]... [--loon board.vcad] [--json]
//
// Exit 0: every pad matches. 1: something is wrong or couldn't be checked. 64: nothing could be compared.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { parseSexp } from "../copper-check/copper.ts";

type Point = { x: number; y: number };
type Sexp = string | Sexp[];
/** area: closed outline. path: open line or arc through its points. ring: circle around its one point. `edge` is the line's width, or twice the corner radius. */
type Shape = { kind: "area" | "path" | "ring"; points: Point[]; edge: number; filled: boolean; radius: number };
type Pad = { name: string; type: string; looks: string; at: Point; copper: Shape[]; hole?: Shape; layers: string[]; mask?: number; paste?: [number, number]; unread: string[] };
type Drawn = { layer: string; shape: Shape; mask?: number };
type Part = { ref: string; lib: string; back: boolean; at: Point; angle: number; pads: Pad[]; drawn: Drawn[]; unread: string[]; areas: number; keepouts: number };
type Row = { ref: string; lib: string; pad: string; status: "wrong" | "not checked"; why: string };
type Source = { text: string } | { problem: string };
type Placed = { ref: string; footprintName: string; position: Point; rotation: number; front: boolean };

const TOL = 0.002; // mm. vcad rounds to four digits, KiCad to six
const TURN = 0.05; // degrees

const lists = (s: Sexp, name: string) => (s as Sexp[]).filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name);
const args = (s: Sexp, name: string) => (lists(s, name)[0] ?? []).slice(1) as string[];
const number = (s: Sexp, name: string): number | undefined => (args(s, name)[0] === undefined ? undefined : +args(s, name)[0]);
const point = (s: Sexp, name: string): Point => ({ x: +args(s, name)[0], y: +args(s, name)[1] });
const add = (a: Point, b: Point): Point => ({ x: a.x + b.x, y: a.y + b.y });
const turn = (p: Point, degrees: number): Point => {
  const [c, s] = [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)];
  return { x: p.x * c + p.y * s, y: p.y * c - p.x * s };
};
const gap = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);
const near = (a = 0, b = 0) => Math.abs(a - b) <= TOL;
const turned = (a: number, b: number) => Math.abs(((((a - b) % 360) + 540) % 360) - 180);
const round = (n: number) => +n.toFixed(3);
const show = (p: Point) => `${round(p.x)},${round(p.y)}`;

/** A shape written as gr_... in a custom pad or fp_... in a footprint. Undefined: this check can't read it. */
const drawing = (item: Sexp[]): Shape | undefined => {
  const kind = (item[0] as string).slice(3);
  const edge = number(item, "width") ?? number(lists(item, "stroke")[0] ?? [], "width") ?? 0;
  const fill = args(item, "fill")[0];
  const filled = kind === "poly" ? !["no", "none"].includes(fill) : ["yes", "solid"].includes(fill);
  const shape = (as: Shape["kind"], points: Point[], radius = 0): Shape => ({ kind: as, points, edge, filled: as !== "path" && filled, radius });
  const pts = (lists(item, "pts")[0] ?? []).slice(1) as Sexp[][];
  if (kind === "poly" && pts.every((p) => p[0] === "xy")) return shape("area", pts.map((p) => ({ x: +p[1], y: +p[2] })));
  if (kind === "curve") return shape("path", pts.map((p) => ({ x: +p[1], y: +p[2] })));
  if (kind === "line") return shape("path", [point(item, "start"), point(item, "end")]);
  if (kind === "arc" && lists(item, "mid").length) return shape("path", [point(item, "start"), point(item, "mid"), point(item, "end")]);
  if (kind === "circle") return shape("ring", [point(item, "center")], gap(point(item, "center"), point(item, "end")));
  if (kind === "rect") {
    const [a, b] = [point(item, "start"), point(item, "end")];
    return shape("area", [a, { x: b.x, y: a.y }, b, { x: a.x, y: b.y }]);
  }
  return undefined;
};

const box = (w: number, h: number, corner: number): Shape => {
  const [x, y] = [w / 2 - corner, h / 2 - corner];
  return { kind: "area", points: [{ x: -x, y: -y }, { x, y: -y }, { x, y }, { x: -x, y }], edge: 2 * corner, filled: true, radius: 0 };
};
const CORNERS: Record<string, [number, number]> = { top_left: [-1, -1], top_right: [1, -1], bottom_right: [1, 1], bottom_left: [-1, 1] };

/** Copper of a pad around its own middle, before it is turned. Undefined: a shape this check doesn't know. */
const outline = (pad: Sexp[], kind: string): Shape[] | undefined => {
  const [w, h = w] = args(pad, "size").map(Number);
  const small = Math.min(w, h);
  if (kind === "circle") return [box(w, w, w / 2)];
  if (kind === "oval") return [box(w, h, small / 2)];
  if (kind === "rect") return [box(w, h, 0)];
  if (kind === "trapezoid") {
    const [dx = 0, dy = 0] = args(pad, "rect_delta").map((n) => +n / 2);
    const [x, y] = [w / 2, h / 2];
    return [{ ...box(w, h, 0), points: [{ x: -x - dy, y: y + dx }, { x: x + dy, y: y - dx }, { x: x - dy, y: -y + dx }, { x: -x + dy, y: -y - dx }] }];
  }
  if (kind === "roundrect") {
    const cut = small * (number(pad, "chamfer_ratio") ?? 0);
    // Each cut corner is one more line to compare.
    const cuts = cut ? args(pad, "chamfer").map((c): Shape => {
      const [sx, sy] = CORNERS[c];
      return { kind: "path", points: [{ x: sx * (w / 2 - cut), y: (sy * h) / 2 }, { x: (sx * w) / 2, y: sy * (h / 2 - cut) }], edge: 0, filled: false, radius: 0 };
    }) : [];
    return [box(w, h, small * Math.min(0.5, number(pad, "roundrect_rratio") ?? 0)), ...cuts];
  }
  if (kind === "custom") {
    const parts = [outline(pad, args(lists(pad, "options")[0] ?? [], "anchor")[0] ?? "circle")?.[0], ...((lists(pad, "primitives")[0] ?? []).slice(1) as Sexp[][]).map(drawing)];
    return parts.every((p) => p !== undefined) ? parts : undefined;
  }
  return undefined;
};

// What a pad may say without changing its copper, hole, mask or paste. Anything unknown is reported, not skipped: KiCad adds new things here, like padstacks.
const HARMLESS = "net uuid tstamp locked pinfunction pintype property clearance zone_connect thermal_width thermal_gap thermal_bridge_width thermal_bridge_angle remove_unused_layers remove_unused_layer keep_end_layers zone_layer_connections die_length die_delay teardrops".split(" ");
const READ = "at size drill layers options primitives rect_delta roundrect_rratio chamfer_ratio chamfer solder_mask_margin solder_paste_margin solder_paste_margin_ratio solder_paste_ratio".split(" ");

/** Reads a footprint into its own axes, seen from the side it is on. `mirror` turns a source over to the back, `defaults` are the board's own mask and paste margins. */
const readPart = (f: Sexp[], mirror: boolean, defaults: Sexp): Part => {
  const [fx = 0, fy = 0, angle = 0] = args(f, "at").map(Number);
  const flip = (p: Point): Point => (mirror ? { x: p.x, y: -p.y } : p);
  const side = (l: string) => (mirror ? l.replace(/^[FB]\./, (s) => (s === "F." ? "B." : "F.")) : l);
  const matters = (l: string) => /\.(Cu|Mask|Paste)$/.test(l);
  const setup = lists(defaults, "setup")[0] ?? [];
  const mask = number(f, "solder_mask_margin") ?? number(setup, "pad_to_mask_clearance") ?? 0;
  const paste = [number(f, "solder_paste_margin") ?? number(setup, "pad_to_paste_clearance") ?? 0, number(f, "solder_paste_margin_ratio") ?? number(f, "solder_paste_ratio") ?? number(setup, "pad_to_paste_clearance_ratio") ?? 0];
  const pads = lists(f, "pad").map((pad): Pad => {
    const [name, type, kind] = pad.slice(1) as string[];
    const [x, y, a = 0] = args(pad, "at").map(Number);
    // In a board file the pad's angle includes the part's.
    const own = a - angle;
    const place = (s: Shape, by: Point): Shape => ({ ...s, points: s.points.map((p) => flip(add({ x, y }, turn(add(p, by), own)))) });
    const drill = lists(pad, "drill")[0] ?? [];
    const [ox = 0, oy = 0] = args(drill, "offset").map(Number);
    const [w, h = w] = drill.slice(1).filter((d): d is string => typeof d === "string" && d !== "oval").map(Number);
    const layers = [...new Set(args(pad, "layers").flatMap((l) => (/^(F&B|\*)\.(Mask|Paste)$/.test(l) || l === "F&B.Cu" ? ["F", "B"].map((s) => s + l.slice(l.indexOf("."))) : [l])).filter(matters).map(side))].sort();
    const copper = outline(pad, kind);
    const odd = pad.slice(4).filter((c): c is Sexp[] => Array.isArray(c)).map((c) => c[0] as string).filter((c) => !HARMLESS.includes(c) && !READ.includes(c));
    return {
      name, type, layers, at: flip({ x, y }), looks: `${kind} ${args(pad, "size").map((n) => round(+n)).join("x")} turned ${round((((mirror ? -own : own) % 360) + 360) % 360)}`,
      copper: (copper ?? []).map((s) => place(s, { x: ox, y: oy })),
      hole: w ? place(box(w, h, Math.min(w, h) / 2), { x: 0, y: 0 }) : undefined,
      mask: layers.some((l) => l.endsWith(".Mask")) ? number(pad, "solder_mask_margin") ?? mask : undefined,
      paste: layers.some((l) => l.endsWith(".Paste")) ? [number(pad, "solder_paste_margin") ?? paste[0], number(pad, "solder_paste_margin_ratio") ?? number(pad, "solder_paste_ratio") ?? paste[1]] : undefined,
      unread: copper ? odd : [...odd, `shape ${kind}`],
    };
  });
  const unread: string[] = [];
  const drawn = (f.filter((c) => Array.isArray(c) && /^fp_/.test(c[0] as string)) as Sexp[][]).flatMap((item): Drawn[] => {
    const on = [...args(item, "layer"), ...args(item, "layers")].flatMap((l) => (/^(F&B|\*)\./.test(l) ? ["F", "B"].map((s) => s + l.slice(l.indexOf("."))) : [l])).filter(matters);
    const shape = on.length ? drawing(item) : undefined;
    if (on.length && !shape) unread.push(`${item[0]} on ${on.join(", ")}`);
    return shape ? on.map((l) => ({ layer: side(l), shape: { ...shape, points: shape.points.map(flip) }, mask: number(item, "solder_mask_margin") })) : [];
  });
  const layer = args(f, "layer")[0];
  const zones = lists(f, "zone");
  const keepouts = zones.filter((z) => lists(z, "keepout").length).length;
  return { ref: lists(f, "property").find((p) => p[1] === "Reference")?.[2] as string ?? "?", lib: f[1] as string, back: layer === "B.Cu", at: { x: fx, y: fy }, angle, pads, drawn, unread, areas: zones.length - keepouts, keepouts };
};

/** Same points in the same order, from any start and in either direction for an outline, from either end for a path. */
const samePoints = (a: Shape, b: Shape): boolean => {
  const tidy = (s: Shape) => s.points.filter((p, i, all) => all.length === 1 || !(gap(p, all[(i + 1) % all.length]) <= TOL / 2 && (s.kind === "area" || i + 1 < all.length)));
  const [p, q] = [tidy(a), tidy(b)];
  // An outline of no size, such as a round pad, is one point.
  if (!p.length || !q.length) return gap(a.points[0], b.points[0]) <= TOL && p.length === q.length;
  if (p.length !== q.length) return false;
  const starts = a.kind === "area" ? q.map((_, i) => i) : [0];
  return [q, [...q].reverse()].some((r) => starts.some((s) => p.every((x, i) => gap(x, r[(i + s) % r.length]) <= TOL)));
};
const sameShape = (a: Shape, b: Shape) => a.kind === b.kind && a.filled === b.filled && near(a.edge, b.edge) && near(a.radius, b.radius) && samePoints(a, b);
/** Takes out the pairs that match and returns what is left on each side. */
const pair = <T>(a: T[], b: T[], same: (x: T, y: T) => boolean): [T[], T[]] => {
  const rest = [...b];
  const lost = a.filter((x) => {
    const i = rest.findIndex((y) => same(x, y));
    if (i >= 0) rest.splice(i, 1);
    return i < 0;
  });
  return [lost, rest];
};
const middle = (shapes: Shape[]): Point => {
  const [xs, ys] = [shapes.flatMap((s) => s.points.map((p) => p.x)), shapes.flatMap((s) => s.points.map((p) => p.y))];
  return { x: (Math.min(...xs) + Math.max(...xs)) / 2, y: (Math.min(...ys) + Math.max(...ys)) / 2 };
};
const drillText = (h?: Shape) => (h ? `${round(h.edge + gap(h.points[0], h.points[1]))}x${round(h.edge + gap(h.points[1], h.points[2]))} at ${show(middle([h]))}` : "none");

/** How a pad on the board differs from the one in its source. Empty: it doesn't. */
const differences = (want: Pad, got: Pad): string[] => {
  const out: string[] = [];
  const say = (what: string, is: unknown, source: unknown) => out.push(`${what} ${is}, source ${source}`);
  if (want.type !== got.type) say("type", got.type, want.type);
  if (pair(want.copper, got.copper, sameShape).some((l) => l.length)) say("copper", `${got.looks}, middle at ${show(middle(got.copper))}`, `${want.looks}, middle at ${show(middle(want.copper))}`);
  if (want.hole && got.hole ? !sameShape(want.hole, got.hole) : want.hole !== got.hole) say("hole", drillText(got.hole), drillText(want.hole));
  if (want.layers.join() !== got.layers.join()) say("layers", got.layers.join(" ") || "none", want.layers.join(" ") || "none");
  if (want.mask !== undefined && got.mask !== undefined && !near(want.mask, got.mask)) say("mask margin", round(got.mask), round(want.mask));
  if (want.paste && got.paste && !want.paste.every((n, i) => near(n, got.paste![i]))) say("paste margin and ratio", got.paste.map(round).join(" "), want.paste.map(round).join(" "));
  return out;
};

export const check = (boardText: string, source: (lib: string) => Source, loon?: Placed[]) => {
  const pcb = parseSexp(boardText)[0] as Sexp[];
  const rows: Row[] = [];
  const parts = lists(pcb ?? [], "footprint").map((f) => readPart(f, false, pcb));
  const read = new Map<string, Sexp[] | string>();
  const keepouts = new Set<string>();
  let pads = 0;
  let right = 0;
  for (const part of parts) {
    const row = (pad: string, status: Row["status"], why: string) => rows.push({ ref: part.ref, lib: part.lib, pad, status, why });
    pads += part.pads.length;
    if (!read.has(part.lib)) {
      const s = source(part.lib);
      const tree = "text" in s ? (parseSexp(s.text)[0] as Sexp[]) : undefined;
      read.set(part.lib, "problem" in s ? s.problem : tree && ["footprint", "module"].includes(tree[0] as string) ? tree : "its source isn't a KiCad footprint");
    }
    const tree = read.get(part.lib)!;
    if (typeof tree === "string") {
      row("all", "not checked", tree);
      continue;
    }
    const want = readPart(tree, part.back !== (args(tree, "layer")[0] === "B.Cu"), pcb);
    if (want.areas || part.areas) row("area", "not checked", `copper area inside the footprint: ${part.areas} on the board, ${want.areas} in the source`);
    if (want.keepouts !== part.keepouts) row("keepout", "wrong", `${part.keepouts} on the board, ${want.keepouts} in the source`);
    else if (want.keepouts) keepouts.add(part.lib);
    const same = (a: Pad, b: Pad) => a.name === b.name && !a.unread.length && !b.unread.length && !differences(a, b).length;
    const [lost, extra] = pair(want.pads, part.pads, same);
    right += part.pads.length - extra.length;
    for (const pad of lost) {
      const others = extra.filter((e) => e.name === pad.name).sort((a, b) => gap(a.at, pad.at) - gap(b.at, pad.at));
      const name = pad.name || "(no number)";
      if (!others.length) {
        row(name, "wrong", `not on the board. Source: ${pad.looks} at ${show(pad.at)}`);
        continue;
      }
      extra.splice(extra.indexOf(others[0]), 1);
      const [unread, diff] = [[...new Set([...pad.unread, ...others[0].unread])], differences(pad, others[0])];
      if (diff.length) row(name, "wrong", diff.join("; "));
      if (unread.length) row(name, "not checked", `can't read ${unread.join(", ")}`);
    }
    for (const pad of extra) row(pad.name || "(no number)", "wrong", `not in the source: ${pad.looks} at ${show(pad.at)}`);
    const [gone, added] = pair(want.drawn, part.drawn, (a, b) => a.layer === b.layer && near(a.mask, b.mask) && sameShape(a.shape, b.shape));
    for (const [items, text] of [[gone, "not on the board as the source has it"], [added, "not in the source"]] as const) for (const d of items) row("drawn", "wrong", `${d.shape.kind} on ${d.layer} at ${show(middle([d.shape]))}, ${text}`);
    for (const what of new Set([...want.unread, ...part.unread])) row("drawn", "not checked", `can't read ${what}`);
  }
  for (const p of loon ?? []) {
    const on = parts.filter((b) => b.ref === p.ref);
    const say = (why: string) => rows.push({ ref: p.ref, lib: p.footprintName, pad: "part", status: "wrong", why });
    if (on.length !== 1) say(on.length ? `${on.length} times on the board` : "in the Loon, not on the board");
    else {
      const [b] = on;
      if (b.lib !== p.footprintName) say(`footprint ${b.lib}, Loon ${p.footprintName}`);
      if (b.back === p.front) say(`on the ${b.back ? "back" : "front"}, Loon has it on the other side`);
      if (gap(b.at, p.position) > TOL) say(`at ${show(b.at)}, Loon ${show(p.position)}`);
      // The export counts a part's turn clockwise, KiCad the other way.
      if (turned(b.angle, -p.rotation) > TURN) say(`turned ${round(b.angle)}, Loon ${round(-p.rotation)} counted as KiCad does`);
    }
  }
  if (loon) for (const b of parts) if (!loon.some((p) => p.ref === b.ref)) rows.push({ ref: b.ref, lib: b.lib, pad: "part", status: "wrong", why: "on the board, not in the Loon" });
  return { rows, parts: parts.length, pads, right, keepouts: [...keepouts].sort() };
};

/** Looks a footprint up as DIR/library.pretty/name.kicad_mod. Two different files for one name are a problem, not a choice. */
export const library = (dirs: string[]) => (lib: string): Source => {
  const [name, ...rest] = lib.split(":");
  const files = rest.length ? dirs.map((d) => join(d, `${name}.pretty`, `${rest.join(":")}.kicad_mod`)).filter((f) => existsSync(f)) : [];
  const texts = [...new Set(files.map((f) => readFileSync(f, "utf8")))];
  return texts.length === 1 ? { text: texts[0] } : { problem: texts.length ? `different sources: ${files.join(", ")}` : "no source footprint found" };
};

const main = (argv: string[]) => {
  const valued = ["--footprints", "--loon"];
  const after = (name: string) => argv.filter((_, i) => argv[i - 1] === name);
  const unknown = argv.filter((a, i) => a.startsWith("--") && ![...valued, "--json"].includes(a) || (valued.includes(a) && (argv[i + 1] ?? "--").startsWith("--")));
  const files = argv.filter((a, i) => !a.startsWith("--") && !valued.includes(argv[i - 1]));
  if (files.length !== 1 || unknown.length || !after("--footprints").length || after("--loon").length > 1) {
    if (unknown.length) console.error(`${unknown.join(", ")}: no such option, or nothing after it`);
    console.error("usage: node pads.ts board.kicad_pcb --footprints DIR [--footprints DIR]... [--loon board.vcad] [--json]");
    return 64;
  }
  const [loonFile] = after("--loon");
  const loon = loonFile ? (JSON.parse(readFileSync(loonFile, "utf8")).pcb?.footprints as Placed[] | undefined) : undefined;
  const result = check(readFileSync(files[0], "utf8"), library(after("--footprints")), loon);
  if (!result.pads || (loonFile && !loon?.length)) {
    console.error("one of the files has no pads or parts in it, so nothing was compared");
    return 64;
  }
  const of = (s: Row["status"]) => result.rows.filter((r) => r.status === s);
  if (argv.includes("--json")) console.log(JSON.stringify(result, null, 1));
  else {
    for (const r of [...of("wrong"), ...of("not checked")]) console.log(`${r.status.toUpperCase().padEnd(12)}${r.ref.padEnd(7)}pad ${r.pad.padEnd(6)} ${r.why}  [${r.lib}]`);
    console.log(`\nPads: ${result.right} of ${result.pads} on the board match their source, in ${result.parts} parts`);
    console.log(`Findings: ${of("wrong").length} wrong, ${of("not checked").length} not checked. Neither counts as a pass`);
    console.log(`Not covered: nets, the fab files, silkscreen and courtyard${loonFile ? "" : ", each part's footprint, place, side and turn (no --loon)"}${result.keepouts.length ? `, outline and rules of the keepouts inside footprints, only their number (${result.keepouts.join(", ")})` : ""}. Whether the source fits the real part is the pin check's job`);
  }
  return result.rows.length ? 1 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
