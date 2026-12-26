// Finds the pads of a power net that only a thin track connects. KiCad's DRC doesn't see them: a thin track connects too.
//
//   node shared/thin-check/thin.ts board.kicad_pcb board.thin.json [--json]
//
// It takes every track thinner than `wide` out of each power net and looks which pads are cut off from the rest.
// Each of those must be in the file, with the reason why little current flows there. The board must have its areas filled.
// Exit 0: all cut-off pads are in the file, and the file names no others. 1: not so. 64: nothing compared.
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { pathToFileURL } from "node:url";
import { readBoard, type Copper } from "../copper-check/copper.ts";
import { readNet, type Net } from "../via-check/vias.ts";

/** `wide`: mm. `nets`: every pad counts. `partly`: only the pads of these parts count. `thin`: pads ("U5.2") that may hang on a thin track. */
export type ThinFile = { by: string; wide: number; nets: string[]; partly: { net: string; parts: string[]; why: string }[]; thin: { net: string; pads: string[]; why: string }[] };
/** `cut`: cut off and not in the file. `extra`: in the file, but not cut off. `gone`: parts in `partly` without a pad on the net. */
export type Row = { net: string; pads: number; cut: string[]; extra: string[]; gone: string[]; agreed: number };

/** Pads that aren't in the largest group once the vias join the groups. */
const cutOff = ({ pads, vias }: Net & { pads: Map<string, number> }): string[] => {
  const up = new Map<number, number>();
  const find = (g: number): number => (up.has(g) ? find(up.get(g) as number) : g);
  for (const [first, ...others] of vias) for (const g of others) if (find(g) !== find(first)) up.set(find(g), find(first));
  const groups = new Map<number, string[]>();
  for (const [name, g] of pads) groups.set(find(g), [...(groups.get(find(g)) ?? []), name]);
  return [...groups.values()].sort((a, b) => b.length - a.length).slice(1).flat();
};

export const check = (board: Copper, file: ThinFile): Row[] =>
  [...file.nets.map((net) => ({ net, parts: undefined as string[] | undefined })), ...file.partly].map(({ net, parts }) => {
    const read = readNet(board, net, file.wide);
    const ref = (pad: string) => pad.split(" pad ")[0];
    const names = (pads: string[]) => pads.filter((p) => !parts || parts.includes(ref(p))).map((p) => p.replace(" pad ", ".")).sort();
    const [cut, all] = [names(cutOff(read)), names([...read.pads.keys()])];
    const agreed = file.thin.filter((t) => t.net === net).flatMap((t) => t.pads);
    const gone = (parts ?? []).filter((r) => ![...read.pads.keys()].some((p) => ref(p) === r));
    return { net, pads: all.length, cut: cut.filter((p) => !agreed.includes(p)), extra: agreed.filter((p) => !cut.includes(p)), gone, agreed: agreed.length };
  });

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [pcb, list] = process.argv.slice(2);
  const board = readBoard(readFileSync(pcb, "utf8"));
  const rows = check(board, JSON.parse(readFileSync(list, "utf8")));
  const empty = rows.filter((r) => !r.pads);
  if (!rows.length || !board.zones.some((z) => z.copper?.length)) { console.error(`${basename(pcb)}: nothing compared, no filled areas or no nets`); process.exit(64); }
  const bad = rows.filter((r) => !r.pads || r.cut.length || r.extra.length || r.gone.length);
  if (process.argv.includes("--json")) console.log(JSON.stringify(rows, null, 1));
  else {
    for (const r of empty) console.log(`BAD ${r.net}: no pad on the board`);
    for (const r of bad) {
      if (r.cut.length) console.log(`BAD ${r.net}: only thin tracks lead to ${r.cut.join(", ")}`);
      if (r.extra.length) console.log(`BAD ${r.net}: in the file, but not cut off: ${r.extra.join(", ")}`);
      if (r.gone.length) console.log(`BAD ${r.net}: in the file, but not on this net: ${r.gone.join(", ")}`);
    }
    console.log(`thin tracks: ${rows.length} power nets, ${rows.reduce((n, r) => n + r.pads, 0)} pads, ${bad.length} nets wrong, ${rows.reduce((n, r) => n + r.agreed, 0)} pads agreed as thin`);
  }
  process.exit(bad.length ? 1 : 0);
}
