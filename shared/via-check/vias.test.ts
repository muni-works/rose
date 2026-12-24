import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { readBoard } from "../copper-check/copper.ts";
import { between, check, type CurrentFile, type Net } from "./vias.ts";

const part = (ref: string, x: number, layer = "F.Cu", net = "P") => `(footprint "lib:F" (layer "${layer}") (at ${x} 5) (property "Reference" "${ref}") (attr smd) (pad "1" smd rect (at 0 0) (size 1 1) (layers "${layer}") (net "${net}")))`;
const area = (x0: number, x1: number, layer: string, net = "P") => `(zone (net "${net}") (layer "${layer}") (filled_polygon (layer "${layer}") (pts (xy ${x0} 0) (xy ${x1} 0) (xy ${x1} 10) (xy ${x0} 10))))`;
const via = (x: number, y: number, net = "P", to = "B.Cu") => `(via (at ${x} ${y}) (size 0.45) (drill 0.25) (layers "F.Cu" "${to}") (net "${net}"))`;
const track = (x0: number, x1: number, width: number) => `(segment (start ${x0} 5) (end ${x1} 5) (width ${width}) (layer "F.Cu") (net "P"))`;
const file = (amps: number, fewest = 1): CurrentFile => ({ by: "test", each: 3, fewest, why: "", paths: [{ net: "P", from: ["A"], to: ["B"], amps }] });
const run = (items: string[], amps = 6, fewest = 1) => check(readBoard(`(kicad_pcb (layers (0 "F.Cu" signal) (4 "In1.Cu" signal) (2 "B.Cu" signal)) ${items.join("\n")})`), file(amps, fewest))[0];

const down = [part("A", 2), area(0, 10, "F.Cu"), area(0, 30, "B.Cu"), part("B", 28, "B.Cu")];
test("vias side by side share the current", () => {
  const two = [...down, via(5, 2), via(5, 8)];
  assert.deepEqual([run(two).vias, run(two).least, run(two).ok], [2, 2, true]);
  assert.deepEqual([run(two, 6.1).least, run(two, 6.1).ok], [3, false]);
  assert.equal(run(two, 1, 4).ok, false);
});
test("the narrowest place counts, not the sum", () => {
  // Down through three, up again through one.
  const board = [part("A", 2), area(0, 10, "F.Cu"), via(5, 2), via(5, 5), via(5, 8), area(0, 30, "B.Cu"), via(25, 5), area(20, 30, "F.Cu"), part("B", 28)];
  assert.equal(run(board).vias, 1);
});
test("the same copper needs no via, no copper isn't connected", () => {
  assert.equal(run([part("A", 2), part("B", 28), area(0, 30, "F.Cu")]).vias, Infinity);
  assert.deepEqual([run(down).vias, run(down).ok], [0, false]);
});
test("a wide track carries the current, a thin one doesn't", () => {
  const ends = [part("A", 2), part("B", 28)];
  assert.equal(run([...ends, track(2, 28, 1)]).ok, true);
  assert.equal(run([...ends, track(2, 28, 0.9)]).ok, false);
});
test("vias of another net, or that don't reach the layer, don't count", () => {
  assert.equal(run([...down, via(5, 2, "Q"), via(5, 5, "P", "In1.Cu"), via(5, 8)]).vias, 1);
});
test("counting agrees with taking vias out by trial", () => {
  // Small random nets, some vias joining three groups.
  let seed = 7;
  const random = (n: number) => (seed = (seed * 1103515245 + 12345) % 2147483648) >> 8 & 0xffff ? (seed >> 8) % n : 0;
  for (let round = 0; round < 1500; round++) {
    const groups = 3 + random(4);
    const vias = Array.from({ length: 1 + random(8) }, () => [...new Set(Array.from({ length: 2 + random(2) }, () => random(groups)))]).filter((g) => g.length > 1);
    const net: Net = { ends: ([r]) => new Set([r === "A" ? 0 : 1]), vias };
    const joined = (out: number) => {
      const seen = new Set([0]);
      for (let grew = true; grew;) {
        grew = false;
        vias.forEach((g, v) => { if (!(out >> v & 1) && g.some((x) => seen.has(x))) for (const x of g) if (!seen.has(x)) { seen.add(x); grew = true; } });
      }
      return seen.has(1);
    };
    const bits = (n: number) => n.toString(2).replaceAll("0", "").length;
    const cuts = Array.from({ length: 2 ** vias.length }, (_, out) => out).filter((out) => !joined(out)).map(bits);
    assert.equal(between(net, ["A"], ["B"]), Math.min(...cuts), JSON.stringify(vias));
  }
});

const nerv = new URL("../../electronics/nerv/", import.meta.url);
// The committed board has no filled areas. The filled one is only there while drc.sh runs, and drc.sh runs this check on it.
test("nerv: every path names parts that are on the board, and none is there twice", { skip: !existsSync(new URL("nerv.current.json", nerv)) }, () => {
  const read = (name: string) => readFileSync(new URL(name, nerv), "utf8");
  const current: CurrentFile = JSON.parse(read("nerv.current.json"));
  const pads = readBoard(read("nerv.kicad_pcb")).pads.map((p) => `${p.name.split(" pad ")[0]} ${p.net}`);
  assert.ok(current.paths.length > 30);
  for (const p of current.paths) for (const ref of [...p.from, ...p.to]) assert.ok(pads.includes(`${ref} ${p.net}`), `${ref} has no pad on ${p.net}`);
  const names = current.paths.map((p) => `${p.net} ${p.from} ${p.to}`);
  assert.equal(new Set(names).size, names.length);
  assert.match(read("drc.sh"), /via-check\/vias\.ts/);
});
