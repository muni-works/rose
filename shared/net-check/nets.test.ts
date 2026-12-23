import assert from "node:assert/strict";
import { test } from "node:test";
import { check, type Reading, type Schematic } from "./nets.ts";

const part = (ref: string, pins: string[], lib_id = "Device:X", types: Record<string, string> = {}) => ({ ref, value: ref, pins: pins.map((number) => ({ number, name: `N${number}`, pin_type: types[number] ?? "Passive" })), properties: { lib_id } });
// A made-up board: a chip, a resistor and a plug with two pads that share one number. Pin 3 of the chip is open on purpose.
const LOON: Schematic = {
  components: [part("U1", ["1", "2", "3", "4"], "x:chip", { "4": "NoConnect" }), part("R1", ["1", "2"]), part("J1", ["1", "2", "SH"]), part("PF1", ["1"], "power:PWR_FLAG")],
  nets: { VIN: ["U1.1", "J1.1", "PF1.1"], OUT: ["U1.2", "R1.1"], GND: ["R1.2", "J1.2", "J1.SH"] },
};
const pad = (number: string, net: string, kind = "smd rect", layers = '"F.Cu" "F.Mask"') => `(pad "${number}" ${kind} (at 0 0) (size 1 1) (layers ${layers})${net && ` (net ${net})`})`;
const footprint = (ref: string, ...pads: string[]) => `(footprint "x:y" (layer "F.Cu") (at 0 0) (property "Reference" "${ref}" (at 0 0)) ${pads.join(" ")})`;
const U1 = footprint("U1", pad("1", '1 "VIN"'), pad("2", '2 "OUT"'), pad("3", '4 "unconnected-(U1-N3-Pad3)"'), pad("4", ""));
const R1 = footprint("R1", pad("1", '2 "OUT"'), pad("2", '3 "GND"'));
// The plug as KiCad 10 writes nets, without the number.
const J1 = footprint("J1", pad("1", '"VIN"'), pad("2", '"GND"'), pad("SH", '"GND"'), pad("SH", '"GND"'), pad("", "", "np_thru_hole circle", '"*.Cu"'), pad("", "", "smd rect", '"F.Paste"'));
const REASON: Record<string, Reading> = { U1: { ends: "without a net: 3 (N3)", by: "a person", why: "unused output" } };
const run = (loon = LOON, board = U1 + R1 + J1, readings = REASON) => check(loon, `(kicad_pcb ${board})`, readings).rows.filter((r) => r.status !== "reason").map((r) => `${r.status} ${r.name}: ${r.ends}`);
const with_ = (text: string, from: string, to: string) => {
  assert.ok(text.includes(from), `${from} isn't in the board`);
  return text.replace(from, to);
};

test("every connection arrives, and the open pin has its reason", () => {
  assert.deepEqual(run(), []);
  const r = check(LOON, `(kicad_pcb ${U1 + R1 + J1})`, REASON);
  assert.deepEqual([r.right, r.pins, r.parts, r.flags, r.unused], [7, 7, 3, 1, 1]);
});
test("MUST FAIL: a pin was renamed in the Loon, so it fits no pad, and the pad it had is empty", () => {
  const renamed = { ...LOON, nets: { ...LOON.nets, OUT: ["U1.OUT", "R1.1"] } };
  assert.deepEqual(run(renamed, with_(U1, '(net 2 "OUT")', "") + R1 + J1), ["wrong U1.OUT: OUT in the Loon, but the part has no pad with that number", "open U1: without a net: 2 (N2), 3 (N3)"]);
});
test("MUST FAIL: a pad lost its net, or has another one", () => {
  assert.deepEqual(run(LOON, U1 + with_(R1, '(net 2 "OUT")', "") + J1), ["wrong R1.1: OUT in the Loon, no net on the board"]);
  assert.deepEqual(run(LOON, U1 + with_(R1, '(net 2 "OUT")', '(net 3 "GND")') + J1), ["wrong R1.1: OUT in the Loon, GND on the board"]);
});
test("MUST FAIL: only one of two pads with the same number has the net", () =>
  assert.deepEqual(run(LOON, U1 + R1 + with_(J1, pad("SH", '"GND"'), pad("SH", ""))), ["wrong J1.SH: GND in the Loon, no net and GND on the board"]));
test("MUST FAIL: a net on the board that the Loon doesn't have there", () => {
  assert.deepEqual(run(LOON, with_(U1, '4 "unconnected-(U1-N3-Pad3)"', '1 "VIN"') + R1 + J1), ["wrong U1.3: no net in the Loon, VIN on the board"]);
  assert.deepEqual(run(LOON, U1 + R1 + J1 + footprint("R9", pad("1", '1 "VIN"'))), ["wrong R9.1: no net in the Loon, VIN on the board"]);
});
test("MUST FAIL: a part is missing or there twice, or a pin is on two nets", () => {
  assert.deepEqual(run(LOON, U1 + J1), ["wrong R1: in the Loon, not on the board"]);
  assert.deepEqual(run(LOON, U1 + R1 + R1 + J1), ["wrong R1: twice on the board"]);
  assert.match(run({ ...LOON, nets: { ...LOON.nets, X: ["R1.1", "U1.3"] } })[0], /^wrong R1.1: on two nets in the Loon, OUT and X$/);
});
test("an open pin needs a complete reason, and loses it when the pins change", () => {
  const open = ["open U1: without a net: 3 (N3)"];
  assert.deepEqual(run(LOON, undefined, {}), open);
  for (const change of [{ by: " " }, { why: "" }, { ends: "without a net: 2 (N2)" }]) assert.deepEqual(run(LOON, undefined, { U1: { ...REASON.U1, ...change } }), open);
});
test("a part of which nothing is connected is named as such, also one that isn't in the Loon", () =>
  assert.deepEqual(run(LOON, U1 + R1 + J1 + footprint("R9", pad("1", ""), pad("2", ""))), ["open R9: no pin has a net: 1, 2"]));
test("a net on one pin needs a reason; a power flag doesn't make it two", () => {
  const lonely = { ...LOON, nets: { ...LOON.nets, NC_3: ["U1.3", "PF1.1"] } };
  const board = with_(U1, '4 "unconnected-(U1-N3-Pad3)"', '4 "NC_3"') + R1 + J1;
  assert.deepEqual(run(lonely, board, {}), ["open NC_3: only on U1.3"]);
  assert.deepEqual(run(lonely, board, { NC_3: { ends: "only on U1.3", by: "a person", why: "not used" } }), []);
  assert.deepEqual(check(lonely, `(kicad_pcb ${board})`, REASON).stale, ["U1"]);
});
