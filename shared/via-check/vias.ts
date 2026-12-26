// Finds the places where a high current has to change layers through too few vias. KiCad's DRC doesn't see them: one via connects.
//
//   node shared/via-check/vias.ts board.kicad_pcb board.current.json [--json]
//
// For each path in the file it counts the smallest number of vias that the whole current has to pass between the two parts,
// side by side. Taking out that many would cut the path. The board must have its areas filled.
// Areas, pads and tracks from 1 mm wide count as conductors, thinner tracks don't. How wide an area is isn't looked at.
// Exit 0: every path has enough. 1: one has too few, or isn't connected. 64: nothing compared.
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { pathToFileURL } from "node:url";
import { readBoard, type Copper, type Point, type Shape } from "../copper-check/copper.ts";

/** `amps`: lasting, all together. `from`, `to`: parts whose pads on this net give and take the current. */
export type Path = { net: string; from: string[]; to: string[]; amps: number; why?: string };
/** `each`: most amps one via may carry if all share equally. `fewest`: never fewer than this, so that a broken one isn't the end. */
export type CurrentFile = { by: string; each: number; fewest: number; why: string; paths: Path[] };
/** `vias`: Infinity if the path never needs one, 0 if it isn't connected. */
export type Row = Path & { vias: number; least: number; ok: boolean };

const TOUCH = 0.005; // mm
const WIDE = 1; // mm

const edges = (o: Point[]) => o.map((a, i) => [a, o[(i + 1) % o.length]] as const);
const cross = (a: Point, b: Point, p: Point) => (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
const toLine = (p: Point, a: Point, b: Point) => {
  const square = (b.x - a.x) ** 2 + (b.y - a.y) ** 2;
  const t = square ? Math.max(0, Math.min(1, ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / square)) : 0;
  return Math.hypot(p.x - a.x - t * (b.x - a.x), p.y - a.y - t * (b.y - a.y));
};
const inside = (p: Point, o: Point[]) => edges(o).reduce((is, [a, b]) => (a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x ? !is : is), false);
const apart = (a: Point, b: Point, c: Point, d: Point) =>
  cross(a, b, c) * cross(a, b, d) < 0 && cross(c, d, a) * cross(c, d, b) < 0 ? 0 : Math.min(toLine(a, c, d), toLine(b, c, d), toLine(c, a, b), toLine(d, a, b));
const reach = ({ points, grow }: Shape) => {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const p of points) [x0, y0, x1, y1] = [Math.min(x0, p.x), Math.min(y0, p.y), Math.max(x1, p.x), Math.max(y1, p.y)];
  return [x0 - grow, y0 - grow, x1 + grow, y1 + grow];
};
type Piece = { shape: Shape; box: number[] };
const piece = (shape: Shape): Piece => ({ shape, box: reach(shape) });
/** Whether two pieces of copper on one layer meet. */
const meet = ({ shape: a, box: p }: Piece, { shape: b, box: q }: Piece): boolean => {
  if (p[0] > q[2] + TOUCH || q[0] > p[2] + TOUCH || p[1] > q[3] + TOUCH || q[1] > p[3] + TOUCH) return false;
  const far = a.grow + b.grow + TOUCH;
  // Only the edges near the other piece can touch it.
  const near = (o: Point[], [x0, y0, x1, y1]: number[]) => edges(o).filter(([c, d]) =>
    Math.min(c.x, d.x) <= x1 + far && Math.max(c.x, d.x) >= x0 - far && Math.min(c.y, d.y) <= y1 + far && Math.max(c.y, d.y) >= y0 - far);
  const [m, n] = [near(a.points, q), near(b.points, p)];
  if (m.some(([c, d]) => n.some(([e, f]) => apart(c, d, e, f) <= far))) return true;
  return (a.filled && inside(b.points[0], a.points)) || (b.filled && inside(a.points[0], b.points));
};

/** A net's copper in groups that meet without a via, and the groups each via joins. */
export type Net = { ends: (refs: string[]) => Set<number>; vias: number[][] };
/** `pads`: the group of each pad, by its name. `thinnest`: thinner tracks don't count. */
export const readNet = (board: Copper, net: string, thinnest = WIDE): Net & { pads: Map<string, number> } => {
  const pads = board.pads.filter((p) => p.net === net).flatMap((p) => p.shapes.map((shape) => ({ ...piece(shape), layers: p.layers, ref: p.name.split(" pad ")[0], name: p.name, id: p as object })));
  const fills = board.zones.filter((z) => z.net === net).flatMap((z) => (z.copper ?? []).map((points) => ({ ...piece({ points, filled: true, grow: 0 }), layers: [z.layer], ref: "", name: "", id: {} })));
  const wide = board.traces.filter((t) => t.net === net && t.width >= thinnest).map((t) => ({ ...piece({ points: [t.start, t.end], filled: false, grow: t.width / 2 }), layers: [t.layer], ref: "", name: "", id: {} }));
  const pieces = [...pads, ...fills, ...wide];
  // A pin through the board joins its layers.
  const root = pieces.map((_, i) => i);
  const find = (i: number): number => (root[i] === i ? i : (root[i] = find(root[i])));
  pieces.forEach((a, i) => pieces.slice(0, i).forEach((b, j) => {
    if (find(i) !== find(j) && (a.id === b.id || (a.layers.some((l) => b.layers.includes(l)) && meet(a, b)))) root[find(i)] = find(j);
  }));
  const joins = (v: Copper["vias"][number]) => {
    const [a, b] = [board.layers.indexOf(v.startLayer), board.layers.indexOf(v.endLayer)];
    const layers = board.layers.slice(Math.min(a, b), Math.max(a, b) + 1);
    const dot = piece({ points: [v.position], filled: false, grow: v.diameter / 2 });
    return [...new Set(pieces.flatMap((p, i) => (p.layers.some((l) => layers.includes(l)) && meet(p, dot) ? [find(i)] : [])))];
  };
  return {
    pads: new Map(pieces.flatMap((p, i) => (p.name ? [[p.name, find(i)] as const] : []))),
    ends: (refs) => new Set(pieces.flatMap((p, i) => (refs.includes(p.ref) ? [find(i)] : []))),
    vias: board.vias.filter((v) => v.net === net).map(joins).filter((g) => g.length > 1),
  };
};

/** Smallest number of vias between two parts on a net. */
export const between = ({ ends, vias }: Net, from: string[], to: string[]): number => {
  const [source, sink] = [ends(from), ends(to)];
  if (!source.size || !sink.size) return 0;
  if ([...source].some((g) => sink.has(g))) return Infinity;
  // Paths that share no via, one at a time; `used`: the groups a via leads from and to.
  const used: ([number, number] | undefined)[] = vias.map(() => undefined);
  for (let count = 0; ; count++) {
    type Step = { group: number; via?: number; before?: Step };
    const seen = new Set<string>();
    const queue: Step[] = [...source].map((group) => ({ group }));
    queue.forEach((s) => seen.add(`g${s.group}`));
    let end: Step | undefined;
    for (let i = 0; i < queue.length && !end; i++) {
      const s = queue[i];
      vias.forEach((groups, v) => {
        if (end || !groups.includes(s.group)) return;
        const u = used[v];
        const push = (group: number) => {
          if (seen.has(`g${group}`)) return;
          seen.add(`g${group}`);
          const step = { group, via: v, before: s };
          queue.push(step);
          if (sink.has(group)) end = step;
        };
        // Free, or arriving where the earlier path leaves it: that path can leave to another group instead.
        if (!u || u[1] === s.group) groups.forEach(push);
        // Arriving anywhere else: this path takes over the via, and the earlier one goes on from where it entered.
        else push(u[0]);
      });
    }
    if (!end) return count;
    for (let s: Step | undefined = end; s?.before; s = s.before) {
      const [v, a, b] = [s.via as number, s.before.group, s.group];
      const u = used[v];
      if (!u) used[v] = [a, b];
      else if (a !== u[1]) used[v] = [a, u[1]];
      else used[v] = b === u[0] ? undefined : [u[0], b];
    }
  }
};

export const check = (board: Copper, file: CurrentFile): Row[] => {
  const nets = new Map([...new Set(file.paths.map((p) => p.net))].map((n) => [n, readNet(board, n)]));
  return file.paths.map((p) => {
    const vias = between(nets.get(p.net) as Net, p.from, p.to);
    const least = Math.max(file.fewest, Math.ceil(p.amps / file.each));
    return { ...p, vias, least, ok: vias >= least };
  });
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [pcb, current] = process.argv.slice(2).filter((a) => !a.startsWith("--"));
  if (!pcb || !current) { console.error("usage: vias.ts board.kicad_pcb board.current.json [--json]"); process.exit(64); }
  const board = readBoard(readFileSync(pcb, "utf8"));
  const file: CurrentFile = JSON.parse(readFileSync(current, "utf8"));
  if (!file.paths.length || !board.zones.some((z) => z.copper?.length)) { console.error(`${basename(pcb)}: nothing compared, no filled areas or no paths`); process.exit(64); }
  const rows = check(board, file);
  if (process.argv.includes("--json")) console.log(JSON.stringify(rows.map((r) => ({ ...r, vias: r.vias === Infinity ? "none needed" : r.vias })), null, 1));
  else for (const r of rows) {
    const have = r.vias === Infinity ? "same copper, no via needed" : r.vias ? `${r.vias} vias, ${(r.amps / r.vias).toFixed(1)} A each` : "NOT CONNECTED through areas";
    console.log(`${r.ok ? "ok " : "BAD"} ${r.net}: ${r.from.join("+")} to ${r.to.join("+")}, ${r.amps} A: ${have}${r.ok ? "" : `, at least ${r.least} needed`}`);
  }
  process.exit(rows.every((r) => r.ok) ? 0 : 1);
}
