import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { readBoard } from "../copper-check/copper.ts";
import type { CurrentFile } from "../via-check/vias.ts";
import { check, type ThinFile } from "./thin.ts";

const part = (ref: string, x: number, layer = "F.Cu") => `(footprint "lib:F" (layer "${layer}") (at ${x} 5) (property "Reference" "${ref}") (attr smd) (pad "1" smd rect (at 0 0) (size 1 1) (layers "${layer}") (net "P")))`;
const area = (x0: number, x1: number, layer = "F.Cu") => `(zone (net "P") (layer "${layer}") (filled_polygon (layer "${layer}") (pts (xy ${x0} 0) (xy ${x1} 0) (xy ${x1} 10) (xy ${x0} 10))))`;
const track = (x0: number, x1: number, width: number) => `(segment (start ${x0} 5) (end ${x1} 5) (width ${width}) (layer "F.Cu") (net "P"))`;
const via = (x: number) => `(via (at ${x} 5) (size 0.45) (drill 0.25) (layers "F.Cu" "B.Cu") (net "P"))`;
const run = (items: string[], file: Partial<ThinFile> = {}) =>
  check(readBoard(`(kicad_pcb (layers (0 "F.Cu" signal) (2 "B.Cu" signal)) ${items.join("\n")})`), { by: "test", wide: 1, nets: ["P"], partly: [], thin: [], ...file })[0];

const board = [area(0, 10), part("A", 2), part("B", 8), part("C", 20)];
test("a pad on a thin track is cut off, one on a wide track isn't", () => {
  assert.deepEqual(run([...board, track(8, 20, 0.9)]).cut, ["C.1"]);
  assert.deepEqual(run([...board, track(8, 20, 1)]).cut, []);
});
test("a via joins two areas", () => {
  const down = [area(0, 10), part("A", 2), part("B", 8), area(0, 30, "B.Cu"), part("C", 20, "B.Cu")];
  assert.deepEqual(run(down).cut, ["C.1"]);
  assert.deepEqual(run([...down, via(5)]).cut, []);
});
test("a pad in the file is agreed, but only while it is cut off", () => {
  const thin = [{ net: "P", pads: ["C.1"], why: "sense" }];
  assert.deepEqual([run(board, { thin }).cut, run(board, { thin }).extra], [[], []]);
  assert.deepEqual(run([...board, track(8, 20, 1)], { thin }).extra, ["C.1"]);
});
test("partly: only the named parts count, and they must be on the net", () => {
  const only = (...parts: string[]) => run(board, { nets: [], partly: [{ net: "P", parts, why: "" }] });
  assert.deepEqual([only("A").cut, only("C").cut, only("A", "X").gone], [[], ["C.1"], ["X"]]);
});

for (const name of ["nerv", "nerv-pro"]) {
  const folder = new URL(`../../electronics/${name}/`, import.meta.url);
  const read = (file: string) => readFileSync(new URL(file, folder), "utf8");
  // The filled board is only there while drc.sh runs, and drc.sh runs this check on it.
  test(`${name}: every net of the via check is in the list`, { skip: !existsSync(new URL(`${name}.thin.json`, folder)) }, () => {
    const [thin, current]: [ThinFile, CurrentFile] = [JSON.parse(read(`${name}.thin.json`)), JSON.parse(read(`${name}.current.json`))];
    for (const { net, from, to } of current.paths) {
      const some = thin.partly.find((p) => p.net === net);
      assert.ok(thin.nets.includes(net) || some, net);
      if (some) for (const ref of [...from, ...to]) assert.ok(some.parts.includes(ref), `${ref} on ${net}`);
    }
    for (const t of [...thin.thin, ...thin.partly]) assert.ok(t.why, t.net);
    assert.match(read("drc.sh"), /thin-check\/thin\.ts/);
  });
}
