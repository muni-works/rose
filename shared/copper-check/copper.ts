// Checks that every via, trace and copper area laid by hand in the Loon is in the final board file, and that the fab files
// hold the board's vias and traces. `vcad route` and `vcad fab-prep` can delete hand-laid copper, and KiCad's DRC doesn't notice
// while the net stays connected.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/copper-check/copper.ts board.vcad board.kicad_pcb [--fab DIR] [--signal NET]... [--finished] [--json]
//
// Exit 0: all there. 1: something is missing, shortened or changed. 64: nothing could be compared.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

export type Point = { x: number; y: number };
export type Via = { position: Point; diameter: number; drill: number; startLayer: string; endLayer: string; net: string };
export type Trace = { start: Point; end: Point; width: number; layer: string; net: string };
export type Zone = { outline: Point[]; layer: string; net: string; priority?: number };
export type Copper = { vias: Via[]; traces: Trace[]; zones: (Zone & { filled: boolean })[]; parts: Map<string, Point>; layers: string[]; arcs: number };
/** changed: in the right place with another size, layer, net or outline. shortened: only part of the trace is left. unfilled: the area is right but has no copper in it. */
export type Status = "missing" | "shortened" | "changed" | "unfilled" | "kept";
export type Row = { kind: "via" | "trace" | "area"; net: string; at: string; status: Status; why: string };
export type Hole = Point & { size: number };
export type Stroke = { layer: string; width: number; start: Point; end: Point };

const PLACE = 0.01; // mm
const SIZE = 0.005; // mm

type Sexp = string | Sexp[];
export const parseSexp = (text: string): Sexp[] => {
  const root: Sexp[] = [];
  const stack = [root];
  for (const [token, quoted] of text.matchAll(/"((?:[^"\\]|\\.)*)"|[()]|[^\s()"]+/g)) {
    const top = stack[stack.length - 1];
    if (token === "(") {
      const list: Sexp[] = [];
      top.push(list);
      stack.push(list);
    } else if (token === ")") stack.pop();
    else top.push(quoted === undefined ? token : quoted.replace(/\\(.)/g, "$1"));
  }
  return root;
};
const lists = (s: Sexp, name: string) => (s as Sexp[]).filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name);
const args = (s: Sexp, name: string) => (lists(s, name)[0] ?? []).slice(1) as string[];
const point = (s: Sexp, name: string): Point => {
  const [x, y] = args(s, name).map(Number);
  return { x, y };
};
const plain = (layer: string) => layer.replace(".", "");

export const readBoard = (text: string): Copper => {
  const pcb = parseSexp(text)[0];
  const names = new Map(lists(pcb, "net").map((n) => [n[1], n[2]] as [string, string]));
  // KiCad 9 writes a net's number, KiCad 10 its name.
  const net = (s: Sexp) => names.get(args(s, "net")[0]) ?? args(s, "net")[0] ?? "";
  const ref = (f: Sexp) => lists(f, "property").find((p) => p[1] === "Reference")?.[2] as string;
  const copper = (lists(pcb, "layers")[0] ?? []).filter((l): l is string[] => Array.isArray(l) && /\.Cu$/.test(l[1] as string));
  const inner = copper.map((l) => l[1]).filter((l) => l.startsWith("In")).sort((a, b) => parseInt(a.slice(2)) - parseInt(b.slice(2)));
  return {
    vias: lists(pcb, "via").map((v) => {
      const [startLayer, endLayer] = args(v, "layers").map(plain);
      return { position: point(v, "at"), diameter: +args(v, "size")[0], drill: +args(v, "drill")[0], startLayer, endLayer, net: net(v) };
    }),
    traces: lists(pcb, "segment").map((s) => ({ start: point(s, "start"), end: point(s, "end"), width: +args(s, "width")[0], layer: plain(args(s, "layer")[0]), net: net(s) })),
    // Zones inside footprints and keepouts aren't copper areas of the Loon.
    zones: lists(pcb, "zone").filter((z) => !lists(z, "keepout").length).flatMap((z) => {
      const outline = lists(lists(lists(z, "polygon")[0] ?? [], "pts")[0] ?? [], "xy").map((p) => ({ x: +p[1], y: +p[2] }));
      const on = [...args(z, "layer"), ...args(z, "layers")].flatMap((l) => (l === "F&B.Cu" ? ["F.Cu", "B.Cu"] : l === "*.Cu" ? copper.map((c) => c[1]) : [l]));
      const fills = lists(z, "filled_polygon");
      return on.map((l) => ({ outline, layer: plain(l), net: args(z, "net_name")[0] ?? net(z), priority: +(args(z, "priority")[0] ?? 0), filled: fills.some((f) => args(f, "layer")[0] === l) }));
    }),
    parts: new Map(lists(pcb, "footprint").map((f) => [ref(f), point(f, "at")])),
    layers: ["FCu", ...inner.map(plain), "BCu"],
    arcs: lists(pcb, "arc").length,
  };
};

const gap = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);
const same = (a: number, b: number) => Math.abs(a - b) <= SIZE;
const show = (p: Point) => `${+p.x.toFixed(3)},${+p.y.toFixed(3)}`;

/** How much of a trace the others cover, in mm. The router may split or join traces, so pieces add up. Undefined: nothing touches it. */
export const covered = (t: { start: Point; end: Point }, others: { start: Point; end: Point }[]): number | undefined => {
  const length = gap(t.start, t.end);
  const [ux, uy] = length ? [(t.end.x - t.start.x) / length, (t.end.y - t.start.y) / length] : [1, 0];
  const along = (p: Point) => (p.x - t.start.x) * ux + (p.y - t.start.y) * uy;
  const off = (p: Point) => Math.abs((p.y - t.start.y) * ux - (p.x - t.start.x) * uy);
  const spans = others
    .filter((o) => off(o.start) <= PLACE && off(o.end) <= PLACE)
    .map((o) => [along(o.start), along(o.end)].sort((a, b) => a - b))
    .filter(([a, b]) => b >= -PLACE && a <= length + PLACE)
    .map(([a, b]) => [Math.max(0, a), Math.min(length, b)])
    .sort((a, b) => a[0] - b[0]);
  if (!spans.length) return undefined;
  let [sum, reach] = [0, 0];
  for (const [a, b] of spans) {
    sum += Math.max(0, b - Math.max(a, reach));
    reach = Math.max(reach, b);
  }
  return sum;
};
const whole = (t: { start: Point; end: Point }, cover: number | undefined) => cover !== undefined && cover >= gap(t.start, t.end) - 2 * PLACE;

const judgeVia = (v: Via, board: Copper): [Status, string] => {
  const here = board.vias.filter((b) => gap(b.position, v.position) <= PLACE);
  const layers = (x: Via) => [x.startLayer, x.endLayer].sort().join("-");
  const wrong = (b: Via) => [
    ...(b.net === v.net ? [] : [`net ${b.net || "none"}`]),
    ...(same(b.diameter, v.diameter) && same(b.drill, v.drill) ? [] : [`${b.diameter}/${b.drill} instead of ${v.diameter}/${v.drill}`]),
    ...(layers(b) === layers(v) ? [] : [`${layers(b)} instead of ${layers(v)}`]),
  ];
  if (!here.length) return ["missing", "no via there"];
  const best = here.map(wrong).sort((a, b) => a.length - b.length)[0];
  return best.length ? ["changed", best.join(", ")] : ["kept", ""];
};

const judgeTrace = (t: Trace, board: Copper): [Status, string] => {
  const near = board.traces.filter((b) => b.layer === t.layer && b.net === t.net);
  const cover = covered(t, near.filter((b) => same(b.width, t.width)));
  if (whole(t, cover)) return ["kept", ""];
  if (whole(t, covered(t, near))) return ["changed", "there with another width"];
  if (cover && cover > PLACE) return ["shortened", `${cover.toFixed(2)} of ${gap(t.start, t.end).toFixed(2)} mm left`];
  return ["missing", "no trace there"];
};

/** The same corners in the same order, whichever comes first and whichever way round. */
export const sameOutline = (a: Point[], b: Point[]) =>
  a.length === b.length && [b, [...b].reverse()].some((c) => c.some((_, k) => a.every((p, i) => gap(p, c[(i + k) % c.length]) <= PLACE)));
const box = (o: Point[]) => {
  const [x, y] = [o.map((p) => p.x), o.map((p) => p.y)];
  return { x0: Math.min(...x), y0: Math.min(...y), x1: Math.max(...x), y1: Math.max(...y) };
};
const extent = (o: Point[]) => (({ x0, y0, x1, y1 }) => `${show({ x: x0, y: y0 })} to ${show({ x: x1, y: y1 })}`)(box(o));
const overlap = (a: Point[], b: Point[]) => (([p, q]) => p.x0 < q.x1 && q.x0 < p.x1 && p.y0 < q.y1 && q.y0 < p.y1)([box(a), box(b)]);

const judgeZone = (z: Zone, board: Copper): [Status, string] => {
  const layer = board.zones.filter((b) => b.layer === z.layer);
  const here = layer.filter((b) => sameOutline(z.outline, b.outline));
  const wrong = (b: Copper["zones"][number]) => [
    ...(b.net === z.net ? [] : [`net ${b.net || "none"}`]),
    ...((b.priority ?? 0) === (z.priority ?? 0) ? [] : [`priority ${b.priority ?? 0} instead of ${z.priority ?? 0}`]),
  ];
  if (here.length) {
    const best = here.map((b) => ({ b, why: wrong(b) })).sort((p, q) => p.why.length - q.why.length)[0];
    if (best.why.length) return ["changed", best.why.join(", ")];
    return best.b.filled ? ["kept", ""] : ["unfilled", "right outline, but no copper in it"];
  }
  const near = layer.filter((b) => b.net === z.net && overlap(z.outline, b.outline));
  return near.length ? ["changed", `another outline: ${near.map((b) => extent(b.outline)).join("; ")}`] : ["missing", "no area there"];
};

/** The board's areas that aren't in the Loon. One that stands in for a changed area of the Loon is reported there. */
export const onlyOnBoard = (loon: Zone[], board: Copper) => {
  const alike = (a: Zone, b: Zone) => a.layer === b.layer && a.net === b.net;
  const lost = loon.filter((z) => !board.zones.some((b) => alike(z, b) && sameOutline(z.outline, b.outline)));
  return board.zones.filter((b) => !loon.some((z) => z.layer === b.layer && sameOutline(z.outline, b.outline)) && !lost.some((z) => alike(z, b) && overlap(z.outline, b.outline)));
};

/** The same via or trace written twice in the Loon counts once. */
const once = <T,>(items: T[], key: (t: T) => string) => [...new Map(items.map((i) => [key(i), i])).values()];

export const check = (loon: { vias: Via[]; traces: Trace[]; zones?: Zone[] }, board: Copper): Row[] => [
  ...once(loon.vias, (v) => `${show(v.position)} ${v.net} ${v.diameter} ${v.drill} ${v.startLayer} ${v.endLayer}`).map((v): Row => {
    const [status, why] = judgeVia(v, board);
    return { kind: "via", net: v.net, at: show(v.position), status, why };
  }),
  ...once(loon.traces, (t) => `${[show(t.start), show(t.end)].sort()} ${t.net} ${t.width} ${t.layer}`).map((t): Row => {
    const [status, why] = judgeTrace(t, board);
    return { kind: "trace", net: t.net, at: `${show(t.start)} to ${show(t.end)} ${t.layer}`, status, why };
  }),
  ...once(loon.zones ?? [], (z) => `${z.outline.map(show)} ${z.net} ${z.layer} ${z.priority}`).map((z): Row => {
    const [status, why] = judgeZone(z, board);
    return { kind: "area", net: z.net, at: `${extent(z.outline)} ${z.layer}`, status, why };
  }),
];

/** Holes of an Excellon file as KiCad writes it: decimal, y upwards. */
export const readDrill = (text: string): Hole[] => {
  const scale = /^INCH/m.test(text) ? 25.4 : 1;
  const tools = new Map([...text.matchAll(/^T(\d+)C([\d.]+)/gm)].map((m) => [+m[1], +m[2] * scale]));
  const holes: Hole[] = [];
  let size = 0;
  for (const line of text.split(/\r?\n/)) {
    const tool = /^T(\d+)$/.exec(line);
    if (tool) size = tools.get(+tool[1]) ?? 0;
    const at = /^X(-?[\d.]+)Y(-?[\d.]+)$/.exec(line);
    if (at) holes.push({ x: +at[1] * scale, y: -at[2] * scale, size });
  }
  return holes;
};

/** Straight strokes of a copper Gerber. Undefined when neither its header nor its name says it's a copper layer. */
export const readGerber = (text: string, layers: string[], name = ""): Stroke[] | undefined => {
  const number = /TF\.FileFunction,Copper,L(\d+)/.exec(text)?.[1];
  const layer = number ? layers[+number - 1] : layers.find((l) => name.includes(`-${l.replace("Cu", "_Cu")}.`));
  if (!layer) return undefined;
  const digits = /%FSLAX\d(\d)Y/.exec(text);
  if (!digits || !/%MOMM\*%/.test(text)) throw new Error("a Gerber in a format this check doesn't read");
  const unit = 10 ** -digits[1];
  const round = new Map([...text.matchAll(/%ADD(\d+)C,([\d.]+)/g)].map((m) => [m[1], +m[2]]));
  const strokes: Stroke[] = [];
  let [here, width, region]: [Point, number | undefined, boolean] = [{ x: 0, y: 0 }, undefined, false];
  for (const line of text.split(/\r?\n/)) {
    if (line === "G36*") region = true;
    if (line === "G37*") region = false;
    const select = /^D(\d{2,})\*$/.exec(line);
    if (select) width = round.get(select[1]);
    const move = /^(?:G01)?(?:X(-?\d+))?(?:Y(-?\d+))?D0([123])\*$/.exec(line);
    if (!move) continue;
    const next = { x: move[1] === undefined ? here.x : +move[1] * unit, y: move[2] === undefined ? here.y : -move[2] * unit };
    if (move[3] === "1" && !region && width !== undefined) strokes.push({ layer, width, start: here, end: next });
    here = next;
  }
  return strokes;
};

/** The fab files may use another origin. The offset is the one that puts most of the board's vias on a hole. */
export const origin = (vias: Via[], holes: Hole[]): Point => {
  const some = vias.filter((_, i) => i % Math.ceil(vias.length / 25) === 0);
  const score = (o: Point) => some.filter((v) => holes.some((h) => same(h.size, v.drill) && gap({ x: h.x - o.x, y: h.y - o.y }, v.position) <= PLACE)).length;
  const offsets = [{ x: 0, y: 0 }, ...some.slice(0, 3).flatMap((v) => holes.filter((h) => same(h.size, v.drill)).map((h) => ({ x: h.x - v.position.x, y: h.y - v.position.y })))];
  return offsets.map((o) => ({ o, n: score(o) })).reduce((a, b) => (b.n > a.n ? b : a)).o;
};
const shift = (p: Point, o: Point): Point => ({ x: p.x - o.x, y: p.y - o.y });

/** The board's vias and traces that the fab files lack. The files name no nets, so place, size and layer count. */
export const checkFab = (board: Copper, holes: Hole[], strokes: Stroke[]) => ({
  vias: board.vias.filter((v) => !holes.some((h) => gap(h, v.position) <= PLACE && same(h.size, v.drill))),
  traces: board.traces.filter((t) => !whole(t, covered(t, strokes.filter((s) => s.layer === t.layer && same(s.width, t.width))))),
});

const main = (argv: string[]) => {
  const fab = argv.find((_, i) => argv[i - 1] === "--fab");
  const signal = argv.filter((_, i) => argv[i - 1] === "--signal");
  const finished = argv.includes("--finished");
  const [loonFile, boardFile] = argv.filter((a, i) => !a.startsWith("--") && !["--fab", "--signal"].includes(argv[i - 1]));
  const unknown = argv.filter((a, i) => a.startsWith("--") && !["--fab", "--signal", "--finished", "--json"].includes(a) || (["--fab", "--signal"].includes(a) && (argv[i + 1] ?? "--").startsWith("--")));
  if (!loonFile || !boardFile || unknown.length) {
    if (unknown.length) console.error(`${unknown.join(", ")}: no such option, or nothing after it`);
    console.error("usage: node copper.ts board.vcad board.kicad_pcb [--fab DIR] [--signal NET]... [--finished] [--json]");
    return 64;
  }
  const loon = JSON.parse(readFileSync(loonFile, "utf8")).pcb;
  const board = readBoard(readFileSync(boardFile, "utf8"));
  if (!loon?.footprints?.length || !board.parts.size) {
    console.error("one of the files has no parts in it, so nothing was compared");
    return 64;
  }
  const hand = { vias: loon.vias.filter((v: { source: string }) => v.source === "manual"), traces: loon.traces.filter((t: { source: string }) => t.source === "manual"), zones: loon.zones ?? [] };
  const rows = check(hand, board);
  const moved = loon.footprints.filter((f: { ref: string; position: Point }) => !board.parts.has(f.ref) || gap(board.parts.get(f.ref)!, f.position) > PLACE).map((f: { ref: string }) => f.ref);
  const files = fab ? readdirSync(fab, { recursive: true }).map((f) => join(fab, String(f))) : [];
  const drills = files.filter((f) => /\.drl$/i.test(f)).map((f) => readFileSync(f, "utf8"));
  const layers = files.filter((f) => /\.(g\w{1,3}|gbr)$/i.test(f)).flatMap((f) => readGerber(readFileSync(f, "utf8"), board.layers, f) ?? []);
  if (fab && (!drills.length || !layers.length)) {
    console.error(`${fab}: no drill files or no copper Gerbers, so the fab files weren't compared`);
    return 64;
  }
  const holes = drills.flatMap(readDrill);
  const from = origin(board.vias, holes);
  const lost = fab ? checkFab(board, holes.map((h) => ({ ...h, ...shift(h, from) })), layers.map((s) => ({ ...s, start: shift(s.start, from), end: shift(s.end, from) }))) : undefined;
  const extra = onlyOnBoard(hand.zones, board);
  const power = finished ? [] : extra.filter((z) => !signal.includes(z.net));
  const bad = rows.filter((r) => r.status !== "kept");
  if (argv.includes("--json")) console.log(JSON.stringify({ rows, moved, extra, power, lost }, null, 1));
  else {
    for (const r of bad) console.log(`${r.status.toUpperCase().padEnd(10)}${r.kind.padEnd(6)}${r.net.padEnd(16)} ${r.at}  ${r.why}`);
    console.log("\nnet              vias kept   traces kept   areas kept");
    for (const net of [...new Set(rows.map((r) => r.net))].sort()) {
      const count = (kind: string) => {
        const of = rows.filter((r) => r.net === net && r.kind === kind);
        return of.length ? `${of.filter((r) => r.status === "kept").length} of ${of.length}` : "-";
      };
      console.log(`${(net || "(no net)").padEnd(16)} ${count("via").padEnd(11)} ${count("trace").padEnd(13)} ${count("area")}`);
    }
    for (const kind of ["via", "trace", "area"]) {
      const of = (s: Status) => rows.filter((r) => r.kind === kind && r.status === s).length;
      console.log(`${kind}s laid by hand: ${rows.filter((r) => r.kind === kind).length}. kept ${of("kept")}, changed ${of("changed")}, shortened ${of("shortened")}, missing ${of("missing")}${kind === "area" ? `, not filled ${of("unfilled")}` : ""}`);
    }
    for (const z of power) console.log(`ONLY ON THE BOARD  ${z.net.padEnd(16)} ${extent(z.outline)} ${z.layer}`);
    if (extra.length) console.log(`Areas only on the board, not in the Loon: ${extra.length}, on ${[...new Set(extra.map((z) => z.net))].sort().join(", ")}. ${power.length ? `${power.length} fail: draw them in the Loon` : `Listed only (${finished ? "--finished" : "all given with --signal"})`}`);
    console.log(`Parts of the Loon that are elsewhere on the board or not on it: ${moved.length} of ${loon.footprints.length}${moved.length ? ". The board wasn't made from this Loon" : ""}`);
    if (lost) console.log(`Fab files: ${lost.vias.length} of the board's ${board.vias.length} vias missing, ${lost.traces.length} of its ${board.traces.length} traces missing (their origin is ${show(from)} on the board)`);
    console.log(`Not covered: how much of each area is really filled, areas in the fab files, keepouts (${loon.keepouts?.length ?? 0} in the Loon), ${board.arcs} curved traces${fab ? "" : ", the fab files (no --fab)"}`);
  }
  return bad.length || power.length || lost?.vias.length || lost?.traces.length ? 1 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
