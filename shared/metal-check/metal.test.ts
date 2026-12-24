import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { boxes, check, type MetalFile } from "./metal.ts";

const file: MetalFile = {
  by: "test", misplaced: 0.15, ground: "GND",
  danger: { apart: 0.3, from: 5.5, fault: 10, nets: ["STOP_*"], parts: ["D1"], why: "" }, other: { apart: 0.15, why: "" },
  light: { misplaced: 0.1, danger: 0.13, other: 0.01, metals: ["small"], why: "" },
  // The ends are 1 mm wide and reach 0.5 mm past the pads towards the middle.
  metals: { ends: [{ lead: [0.5, 2.5], half: 0.5, at: [0], mirror: true }], small: [{ lead: [0.5, 2.5], half: 0.5, at: [0], mirror: true }], lying: [{ box: [1, -0.5, 2.5, 0.5] }] },
  types: [{ mpn: ["X1"], footprint: "F", metal: "ends", sheet: "maker, p. 1" }, { mpn: ["S1"], footprint: "F", metal: "small", open: "no drawing" }, { mpn: ["L1"], footprint: "F", metal: "lying" }],
};
const parts = [{ value: "10m", footprint: "F", mpn: "X1" }, { value: "1k", footprint: "lib:F", mpn: "S1" }, { value: "1u", footprint: "F", mpn: "L1" }, { value: "new", footprint: "F", mpn: "N1" }];
const volts = { HOT: { high: 48, fault: 57 }, A: { high: 3.3, fault: 5 }, B: { high: 3.3, fault: 5 }, DEAD: { high: 3.3, fault: 95 }, GND: { high: 0, fault: 0 }, STOP_X: { high: 3.3, fault: 5 } };
const part = ({ value = "10m (remark)", ref = "R1", left = "A", right = "B", at = "10 10", layer = "F.Cu", attr = "smd" } = {}) => `
  (footprint "lib:F" (layer "${layer}") (at ${at}) (property "Reference" "${ref}") (property "Value" "${value}") (attr ${attr})
    (pad "1" smd rect (at -2 0) (size 2 1.2) (layers "${layer}") (net "${left}"))
    (pad "2" smd rect (at 2 0) (size 2 1.2) (layers "${layer}") (net "${right}")))`;
const pcb = (...items: string[]) => `(kicad_pcb (layers (0 "F.Cu" signal) (2 "B.Cu" signal)) ${items.join("\n")})`;
const via = (at: string, net: string) => `(via (at ${at}) (size 0.4) (drill 0.2) (layers "F.Cu" "B.Cu") (net "${net}"))`;
const track = (from: string, to: string, net: string, layer = "F.Cu") => `(segment (start ${from}) (end ${to}) (width 0.2) (layer "${layer}") (net "${net}"))`;
const run = (...items: string[]) => check(pcb(...items), file, parts, volts);

test("a via under metal that reaches past its pad is found, with its distance", () => {
  // Metal of pad 2 starts at 10.5, out of place at 10.35. The via ends at 10.2.
  const [c, ...rest] = run(part(), via("10 10", "HOT")).close.filter((c) => c.own === "B");
  assert.deepEqual([c.net, c.kind, c.apart, c.least, c.danger, rest.length], ["HOT", "via", 0.15, 0.3, true, 0]);
});
test("two low nets need less, and the part's own net none", () => {
  assert.equal(run(part({ left: "B" }), via("10 10", "A")).close.length, 0);
  assert.equal(run(part(), via("10.1 10", "A")).close.length, 1);
  assert.equal(run(part({ left: "B" }), via("10.4 10", "B")).close.length, 0);
});
test("the stop chain, a net that gets high in a fault, one without a voltage and a named part count as dangerous", () => {
  for (const net of ["STOP_X", "DEAD", "UNKNOWN"]) assert.equal(run(part(), via("10 10", net)).close[0]?.danger, true, net);
  assert.equal(run(part({ ref: "D1" }), via("10 10", "GND")).close[0]?.danger, true);
  assert.equal(run(part(), via("10 10", "GND")).close.length, 0);
});
test("only copper on the part's own side counts", () => {
  const along = (layer: string) => track("10.6 8", "10.6 12", "HOT", layer);
  assert.equal(run(part(), along("B.Cu")).close.length, 0);
  assert.ok(run(part(), along("F.Cu")).close.some((c) => c.apart === 0 && c.kind === "track"));
});
test("turned parts and parts on the back", () => {
  // `lying` has metal at +x only. Turned by 90 degrees that is up on the board, y - 1 to y - 2.5.
  assert.equal(run(part({ value: "1u", at: "10 10 90", left: "B" }), via("10 9.2", "HOT")).close.length, 1);
  assert.equal(run(part({ value: "1u", at: "10 10 90", left: "B" }), via("10 10.8", "HOT")).close.length, 0);
  assert.equal(run(part({ value: "1u", at: "10 10 90", left: "B", layer: "B.Cu" }), via("10 9.2", "HOT")).close.length, 1);
});
test("filled areas: one around the metal, and one that keeps away", () => {
  const area = (edge: number, fill = true) => `(zone (net "HOT") (layer "F.Cu") (polygon (pts (xy 0 0) (xy 20 0) (xy 20 9) (xy 0 9)))${fill ? ` (filled_polygon (layer "F.Cu") (pts (xy 0 0) (xy 20 0) (xy 20 ${edge}) (xy 0 ${edge})))` : ""})`;
  assert.ok(run(part(), area(9.2)).close.every((c) => c.kind === "area" && c.apart === 0.15));
  assert.equal(run(part(), area(9.2)).close.length, 2);
  assert.equal(run(part(), area(9)).close.length, 0);
  assert.equal(run(part(), area(9.2, false)).filled, false);
  // Metal wholly inside an area
  assert.equal(run(part(), `(zone (net "HOT") (layer "F.Cu") (filled_polygon (layer "F.Cu") (pts (xy 0 0) (xy 20 0) (xy 20 20) (xy 0 20))))`).close[0].apart, 0);
});
test("a light part gets its own numbers", () => {
  assert.equal(run(part({ value: "1k" }), via("10.15 10", "HOT")).close[0].least, 0.13);
  assert.equal(run(part({ value: "1k" }), via("10 10", "HOT")).close.length, 0);
});
test("a part type without metal fails, one without a drawing is named, drawings and holes are left out", () => {
  assert.deepEqual(run(part({ value: "new" })).unknown, ["N1 on F (R1)"]);
  assert.match(run(part({ value: "other" })).unknown[0], /no order number/);
  assert.deepEqual(run(part({ value: "1k" })).open, ["S1: no drawing"]);
  assert.equal(run(part({ value: "other", attr: "smd exclude_from_bom" })).unknown.length, 0);
});
test("the three classes: a large part, a small one, and a lead on its own pad", () => {
  // Metal of pad 2 out of place starts at 10.35 (large) or 10.4 (small). The via's edge is 0.2 mm from its middle.
  const near = (value: string, gap: number, net: string) => run(part({ value, left: net }), via(`${(value === "1k" ? 10.4 : 10.35) - 0.2 - gap} 10`, net)).close.some((c) => c.own === "B" && Math.abs(c.apart - gap) < 0.002);
  for (const [value, net, ok, bad] of [["10m", "HOT", 0.31, 0.29], ["10m", "A", 0.16, 0.14], ["1k", "HOT", 0.14, 0.12], ["1k", "A", 0.02, 0.005]] as const) {
    assert.equal(near(value, ok, net), false, `${value} ${net} ${ok}`);
    assert.equal(near(value, bad, net), true, `${value} ${net} ${bad}`);
  }
  // Pads that cover the leads: a track right beside the pad is the pad's business.
  const covered = pcb(part({ left: "B" }).replaceAll("(size 2 1.2)", "(size 4 1.2)"), track("9.5 10.77", "12.5 10.77", "HOT"));
  assert.equal(check(covered, file, parts, volts).close.length, 0);
});
test("a named exception lets one via pass, as long as it's needed, there and no closer", () => {
  const yes = { ref: "R1", net: "HOT", at: [10, 10] as [number, number], least: 0.15, by: "x", why: "y", until: "z" };
  const with_ = (e: Partial<typeof yes>, at = "10 10") => check(pcb(part(), via(at, "HOT")), { ...file, accepted: [{ ...yes, ...e }] }, parts, volts);
  assert.deepEqual([with_({}).close.length, with_({}).accepted.length, with_({}).unknown.length], [0, 1, 0]);
  assert.equal(with_({ least: 0.2 }).close.length, 2);
  assert.equal(with_({ net: "A" }).close.length, 2);
  assert.ok(with_({}, "10.1 10").close.length > 0);
  assert.match(with_({}, "10 5").unknown[0], /isn't needed any more/);
});
test("the table has every part type once, with how far its metal reaches past the pads", () => {
  const { rows } = run(part(), part({ ref: "R2", at: "30 10" }), part({ ref: "R3", value: "1k", at: "50 10" }));
  assert.deepEqual(rows.map((r) => [r.mpn, r.refs.join("+"), +r.past.toFixed(2)]), [["X1", "R1+R2", 0.5], ["S1", "R3", 0.5]]);
});
test("leads of all four sides", () => {
  assert.equal(boxes([{ lead: [1, 2], half: 0.1, at: [-1, 0, 1], mirror: true, turned: true }]).length, 12);
});

// Every product's board, as committed. Without filled areas only vias, tracks and pads count here; the order script looks at the areas too.
const nerv = new URL("../../electronics/nerv/", import.meta.url);
test("nerv: no foreign via, track or pad at a part's metal", { skip: !existsSync(new URL("nerv.metal.json", nerv)) }, () => {
  const read = (name: string) => readFileSync(new URL(name, nerv), "utf8");
  const report = check(read("nerv.kicad_pcb"), JSON.parse(read("nerv.metal.json")), JSON.parse(read("nerv.parts.json")), JSON.parse(read("nerv.volts.json")).nets);
  assert.deepEqual(report.unknown, []);
  assert.ok(report.looked > 250);
  assert.deepEqual(report.close.map((c) => `${c.ref} ${c.own} <-> ${c.net} ${c.kind} ${c.apart} at ${c.at.x},${c.at.y}`), []);
});
