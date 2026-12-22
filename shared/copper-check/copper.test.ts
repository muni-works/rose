import assert from "node:assert/strict";
import { test } from "node:test";
import { check, checkFab, onlyOnBoard, origin, readBoard, readDrill, readGerber, type Trace, type Via, type Zone } from "./copper.ts";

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
