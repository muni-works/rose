import assert from "node:assert/strict";
import { test } from "node:test";
import { check, checkFab, loonBoard, onlyOnBoard, origin, readBoard, readDrill, readGerber, touching, type Trace, type Via, type Zone } from "./copper.ts";

const board = (items: string) => readBoard(`(kicad_pcb (layers (0 "F.Cu" signal) (4 "In1.Cu" signal) (2 "B.Cu" signal)) (net 0 "") (net 1 "GND") (net 2 "VBUS (48V)")
  (footprint "R" (layer "F.Cu") (at 5 5 90) (property "Reference" "R1" (at 0 0))) ${items})`);
const via = (x: number, net = "GND", more: Partial<Via> = {}): Via => ({ position: { x, y: 2 }, diameter: 0.6, drill: 0.3, startLayer: "FCu", endLayer: "BCu", net, ...more });
const trace = (x1: number, x2: number, more: Partial<Trace> = {}): Trace => ({ start: { x: x1, y: 0 }, end: { x: x2, y: 0 }, width: 0.2, layer: "FCu", net: "GND", ...more });
const VIA = (x: number, net: string | number = 1, size = 0.6, layers = '"F.Cu" "B.Cu"') => `(via (at ${x} 2) (size ${size}) (drill 0.3) (layers ${layers}) (net ${net}))`;
const SEG = (x1: number, x2: number, width = 0.2, layer = "F.Cu", net = 1) => `(segment (start ${x1} 0) (end ${x2} 0) (width ${width}) (layer "${layer}") (net ${net}))`;
const status = (loon: { vias?: Via[]; traces?: Trace[] }, items: string) => check({ vias: loon.vias ?? [], traces: loon.traces ?? [] }, board(items)).map((r) => r.status);

test("a deleted via is missing, even when its net still has another", () =>
  assert.deepEqual(status({ vias: [via(1), via(3)] }, VIA(1)), ["kept", "missing"]));
test("a via with another net, size or layer span is changed", () => {
  assert.deepEqual(status({ vias: [via(1)] }, VIA(1, 2)), ["changed"]);
  assert.deepEqual(status({ vias: [via(1)] }, VIA(1, 1, 0.45)), ["changed"]);
  assert.deepEqual(status({ vias: [via(1)] }, VIA(1, 1, 0.6, '"F.Cu" "In1.Cu"')), ["changed"]);
});
test("a via moved by more than 0.01 mm is missing", () => assert.deepEqual(status({ vias: [via(1)] }, VIA(1.02)), ["missing"]));
test("the same via written twice in the Loon counts once", () => assert.deepEqual(status({ vias: [via(1), via(1)] }, VIA(1)), ["kept"]));
test("KiCad 10 writes the net's name", () => assert.deepEqual(status({ vias: [via(1, "VBUS (48V)")] }, VIA(1, '"VBUS (48V)"')), ["kept"]));
test("a trace may be split, joined or turned round", () => {
  assert.deepEqual(status({ traces: [trace(0, 4)] }, SEG(0, 1) + SEG(4, 1)), ["kept"]);
  assert.deepEqual(status({ traces: [trace(1, 2)] }, SEG(0, 4)), ["kept"]);
});
test("a trace with an end or its middle gone is shortened", () => {
  assert.deepEqual(status({ traces: [trace(0, 4)] }, SEG(0, 3)), ["shortened"]);
  assert.deepEqual(status({ traces: [trace(0, 4)] }, SEG(0, 1) + SEG(2, 4) + SEG(2, 4)), ["shortened"]);
});
test("another width is changed; another layer or net is missing", () => {
  assert.deepEqual(status({ traces: [trace(0, 4)] }, SEG(0, 4, 0.1)), ["changed"]);
  assert.deepEqual(status({ traces: [trace(0, 4)] }, SEG(0, 4, 0.2, "B.Cu")), ["missing"]);
  assert.deepEqual(status({ traces: [trace(0, 4)] }, SEG(0, 4, 0.2, "F.Cu", 2)), ["missing"]);
});
test("a trace too short to measure still has to be there", () => {
  assert.deepEqual(status({ traces: [trace(1, 1.01)] }, ""), ["missing"]);
  assert.deepEqual(status({ traces: [trace(1, 1.01)] }, SEG(3, 4)), ["missing"]);
  assert.deepEqual(status({ traces: [trace(1, 1.01)] }, SEG(0, 4)), ["kept"]);
});

const DRILL = "M48\nMETRIC\nT1C0.300\n%\nT1\nX1.0Y-2.0\nX3.0Y-2.0\nM30\n";
const gerber = (layer: string, draw: string) => `%TF.FileFunction,Copper,${layer}*%\n%FSLAX46Y46*%\n%MOMM*%\n%ADD10C,0.200000*%\nD10*\n${draw}\n`;
const LAYERS = ["FCu", "In1Cu", "BCu"];
test("fab files: a hole or a stroke that isn't there is reported", () => {
  const b = board(VIA(1) + VIA(3) + VIA(7) + SEG(0, 4) + SEG(6, 8) + SEG(0, 4, 0.2, "B.Cu"));
  const strokes = readGerber(gerber("L1,Top", "X0Y0D02*\nX4000000Y0D01*\nG36*\nX6000000Y0D02*\nX8000000Y0D01*\nG37*"), LAYERS)!;
  const lost = checkFab(b, readDrill(DRILL), strokes);
  assert.deepEqual(lost.vias.map((v) => v.position.x), [7]);
  assert.deepEqual(lost.traces.map((t) => [t.layer, t.start.x]), [["FCu", 6], ["BCu", 0]]);
});
test("fab files: the layer comes from the header, or else from the name", () => {
  const draw = "X0Y0D02*\nX4000000Y0D01*";
  assert.equal(readGerber(gerber("L3,Bot", draw), LAYERS)?.[0].layer, "BCu");
  assert.equal(readGerber(gerber("L3,Bot", draw).replace(/^.*\n/, ""), LAYERS, "x-In1_Cu.g2l")?.[0].layer, "In1Cu");
  assert.equal(readGerber(gerber("L3,Bot", draw).replace(/^.*\n/, ""), LAYERS, "x-F_Mask.gts"), undefined);
});
test("fab files: another origin is found from the vias", () => {
  const holes = readDrill(DRILL).map((h) => ({ ...h, x: h.x + 10, y: h.y - 20 }));
  assert.deepEqual(origin([via(1), via(3)], holes), { x: 10, y: -20 });
});

const SQUARE = [[0, 0], [10, 0], [10, 5], [0, 5]];
const area = (more: Partial<Zone> = {}): Zone => ({ outline: SQUARE.map(([x, y]) => ({ x, y })), layer: "FCu", net: "GND", ...more });
const ZONE = ({ points = SQUARE, layer = '(layer "F.Cu")', net = '(net 1) (net_name "GND")', extra = "", fill = "F.Cu" } = {}) =>
  `(zone ${net} ${layer} ${extra} (polygon (pts ${points.map(([x, y]) => `(xy ${x} ${y})`).join(" ")})) ${fill && `(filled_polygon (layer "${fill}") (pts (xy 0 0) (xy 1 0) (xy 1 1)))`})`;
const areas = (zones: Zone[], items: string) => check({ vias: [], traces: [], zones }, board(items)).map((r) => `${r.status} ${r.why}`.trim());

test("an area is kept with its corners in any order round the outline", () => {
  assert.deepEqual(areas([area()], ZONE()), ["kept"]);
  assert.deepEqual(areas([area()], ZONE({ points: [[10, 5], [10, 0], [0, 0], [0, 5]] })), ["kept"]);
  assert.deepEqual(areas([area()], ZONE({ net: '(net "GND")' })), ["kept"]);
  assert.deepEqual(areas([area(), area({ layer: "BCu" })], ZONE({ layer: '(layers "F.Cu" "B.Cu")' })), ["kept", "unfilled right outline, but no copper in it"]);
});
test("an area that's gone, on another layer or only a keepout is missing", () => {
  assert.deepEqual(areas([area()], ""), ["missing no area there"]);
  assert.deepEqual(areas([area()], ZONE({ layer: '(layer "B.Cu")', fill: "B.Cu" })), ["missing no area there"]);
  assert.deepEqual(areas([area()], ZONE({ extra: "(keepout (tracks allowed))" })), ["missing no area there"]);
});
test("another outline, net or priority is changed; one without copper is unfilled", () => {
  assert.deepEqual(areas([area()], ZONE({ points: [[0, 0], [9, 0], [9, 5], [0, 5]] })), ["changed another outline: 0,0 to 9,5"]);
  assert.deepEqual(areas([area()], ZONE({ net: '(net 2) (net_name "VBUS (48V)")' })), ["changed net VBUS (48V)"]);
  assert.deepEqual(areas([area({ priority: 3 })], ZONE({ extra: "(priority 1)" })), ["changed priority 1 instead of 3"]);
  assert.deepEqual(areas([area()], ZONE({ fill: "" })), ["unfilled right outline, but no copper in it"]);
});
test("a self-crossing order of the same corners isn't the same outline", () =>
  assert.deepEqual(areas([area()], ZONE({ points: [[0, 0], [10, 5], [10, 0], [0, 5]] })), ["changed another outline: 0,0 to 10,5"]));

test("an area that's only on the board is found, also beside one of the same net", () => {
  const extra = (zones: Zone[], items: string) => onlyOnBoard(zones, board(items)).map((z) => `${z.net} ${z.layer}`);
  const small = ZONE({ points: [[1, 1], [2, 1], [2, 2]] });
  assert.deepEqual(extra([], ZONE()), ["GND FCu"]);
  assert.deepEqual(extra([area()], ZONE() + small), ["GND FCu"]);
  assert.deepEqual(extra([area()], ZONE()), []);
  assert.deepEqual(extra([area()], small), [], "it replaces the Loon's area, which is reported as changed");
});

// Pads are 1 x 1 mm on VBUS (48V) unless named otherwise, the vias 0.6 mm on GND in the Loon. The board says VBUS, as KiCad saves it.
const PAD = (kind: string, { at = "0 0", part = "10 2", size = "1 1", layers = '"F.Cu" "F.Mask"', more = "", net = 2 } = {}) =>
  `(footprint "P" (layer "F.Cu") (at ${part}) (property "Reference" "P1" (at 0 0)) (pad "1" ${kind} (at ${at}) (size ${size}) (layers ${layers}) ${more} (net ${net})))`;
const touch = (loon: Via[], items: string) => touching(loon, board(items)).map((t) => `${t.via.net} on ${t.other} ${t.net}`);
const HIT = ["GND on P1 pad 1 VBUS (48V)"];
test("a via inside a pad of another net is a short, whatever net KiCad gave it", () => {
  for (const kind of ["smd rect", "smd circle", "smd roundrect", "smd oval"]) {
    assert.deepEqual(touch([via(10)], PAD(kind) + VIA(10, 2)), HIT, kind);
    assert.deepEqual(touch([via(10)], PAD(kind) + VIA(10, 1)), HIT, `${kind}, board not saved by KiCad`);
    assert.deepEqual(touch([via(10)], PAD(kind, { net: 1 }) + VIA(10, 1)), [], `${kind}, same net`);
  }
});
test("a via that only overlaps the pad's edge is a short, one beside it isn't", () => {
  for (const kind of ["smd rect", "smd circle", "smd roundrect", "smd oval"]) {
    assert.deepEqual(touch([via(10.79)], PAD(kind)), HIT, kind);
    assert.deepEqual(touch([via(10.81)], PAD(kind)), [], kind);
  }
});
test("a corner counts as it is: square, or round", () => {
  const corner = [via(10.7, "GND", { position: { x: 10.7, y: 2.7 } })];
  assert.deepEqual(touch(corner, PAD("smd rect")), HIT);
  assert.deepEqual(touch(corner, PAD("smd circle")), []);
});
test("a turned part and a pad with its own angle are placed right", () => {
  // Part turned by 90 degrees: the pad 1 mm to its right lies 1 mm above it, and is 0.4 wide and 2 high in its own axes.
  const turned = PAD("smd rect", { part: "10 2 90", at: "1 0 90", size: "0.4 2" });
  const above = (x: number, y: number) => [via(x, "GND", { position: { x, y } })];
  assert.deepEqual(touch(above(10.9, 1), turned), HIT);
  assert.deepEqual(touch(above(10, 0.45), turned), []);
  assert.deepEqual(touch(above(10, 3), turned), []);
});
// Written by hand, not computed: where a pad 3 mm to the right of and 1 mm below its part's middle lies, and which way its long side runs.
// KiCad counts a turn against the clock, vcad's export with it. A part on the back is already mirrored in both files.
const TURNS: [kicad: number, x: number, y: number, long: "x" | "y"][] = [[0, 13, 3, "y"], [90, 11, -1, "x"], [180, 7, 1, "y"], [270, 9, 5, "x"]];
test("0, 90, 180 and 270 degrees, front and back, in KiCad's file and in the Loon", () => {
  for (const side of ["F", "B"]) for (const [angle, x, y, long] of TURNS) {
    const [dx, dy] = long === "x" ? [0.9, 0] : [0, 0.9];
    const kicad = board(PAD("smd rect", { part: `10 2 ${angle}`, at: `3 1 ${angle}`, size: "0.4 2", layers: `"${side}.Cu"` }));
    const pad = { number: "1", padType: "SMD", shape: { type: "Rect", width: 0.4, height: 2 }, position: { x: 3, y: 1 }, rotation: 0, net: "VBUS", layers: [`${side}Cu`] };
    const loon = loonBoard({ footprints: [{ ref: "P1", position: { x: 10, y: 2 }, rotation: (360 - angle) % 360, pads: [pad] }], vias: [], traces: [], stackup: { layers: [] } });
    for (const [name, copper] of [["KiCad", kicad], ["Loon", loon]] as const) {
      const hits = (px: number, py: number) => touching([via(0, "GND", { position: { x: px, y: py } })], copper).length;
      assert.deepEqual([hits(x + dx, y + dy), hits(x - dx, y - dy), hits(x + dy, y + dx)], [1, 1, 0], `${name}, ${side}, ${angle} degrees`);
    }
  }
});
test("a custom pad counts with its polygon, and what can't be read is named", () => {
  const custom = PAD("smd custom", { size: "0.2 0.2", more: '(options (clearance outline) (anchor rect)) (primitives (gr_poly (pts (xy 2 -1) (xy 3 -1) (xy 3 1) (xy 2 1)) (width 0) (fill yes)) (gr_arc (start 0 0) (mid 1 1) (end 2 0) (width 0.1)))' });
  assert.deepEqual(touch([via(12.5)], custom), HIT);
  assert.deepEqual(touch([via(11.2)], custom), []);
  assert.deepEqual(board(custom).pads[0].unread, ["gr_arc"]);
});
test("only shared copper layers count", () => {
  const blind = via(10, "GND", { endLayer: "In1Cu" });
  assert.deepEqual(touch([blind], PAD("smd rect", { layers: '"B.Cu"' })), []);
  assert.deepEqual(touch([blind], PAD("thru_hole circle", { layers: '"*.Cu" "*.Mask"', more: "(drill 0.5)" })), HIT);
  assert.deepEqual(touch([via(10)], PAD("smd rect", { layers: '"F.Paste"' })), []);
});
test("a via on a trace or a via of another net is a short too", () => {
  assert.deepEqual(touch([via(2)], VIA(2, 2) + SEG(0, 4, 0.2, "B.Cu", 2)), []);
  assert.deepEqual(touch([via(2, "GND", { position: { x: 2, y: 0.39 } })], SEG(0, 4, 0.2, "B.Cu", 2)), ["GND on trace 0,0 to 4,0 BCu VBUS (48V)"]);
  assert.deepEqual(touch([via(2), via(2.5, "VBUS (48V)")], ""), ["GND on via 2.5,2 VBUS (48V)"]);
});
test("a via that's only on the board is checked with the board's net", () => assert.deepEqual(touch([], PAD("smd rect") + VIA(10, 1)), HIT));
test("the Loon's own pads are placed like the board's, on both sides and turned", () => {
  const pad = (shape: object, layers = ["BCu", "BMask"]) => ({ number: "1", padType: "SMD", shape: shape as { type: string }, position: { x: 1, y: 0 }, rotation: 0, net: "VBUS", layers });
  const loon = (p: ReturnType<typeof pad>) => loonBoard({ footprints: [{ ref: "L2", position: { x: 10, y: 2 }, rotation: 90, pads: [p] }], vias: [], traces: [], stackup: { layers: [] } });
  const at = (x: number, y: number) => [via(0, "GND", { position: { x, y } })];
  const bar = pad({ type: "RoundRect", width: 0.4, height: 2, cornerRatio: 0.2 });
  assert.equal(touching(at(10.9, 3), loon(bar)).length, 1);
  assert.equal(touching(at(10.9, 1), loon(bar)).length, 0);
  assert.equal(touching(at(10, 3), loon(pad({ type: "Circle", diameter: 1 }, ["FMask"]))).length, 0);
  assert.deepEqual(loon(pad({ type: "Star", width: 1, height: 1 })).pads[0].unread, ["Star"]);
});
