import assert from "node:assert/strict";
import { test } from "node:test";
import { check, type Options, type Part, type Reading } from "./bridge.ts";

type Pins = [number: string, name: string, net: string][];
const board = (...parts: [ref: string, value: string, symbol: string, pins: Pins][]) => {
  const nets: Record<string, string[]> = {};
  const components = parts.map(([ref, value, lib_id, pins]): Part => {
    for (const [number, , net] of pins) (nets[net] ??= []).push(`${ref}.${number}`);
    return { ref, value, pins: pins.map(([number, name]) => ({ number, name })), properties: { lib_id } };
  });
  return { components, nets };
};
const two = (ref: string, value: string, symbol: string, a: string, b: string, names = ["", ""]): [string, string, string, Pins] => [ref, value, symbol, [["1", names[0], a], ["2", names[1], b]]];
const fet = (ref: string, d: string, g: string, s: string, symbol = "Transistor_FET:X"): [string, string, string, Pins] => [ref, "FET", symbol, [["1", "G", g], ["2", "S", s], ["3", "D", d]]];
const refs = (b: ReturnType<typeof board>, o: Partial<Options> = {}) => check(b, { high: ["VIN"], ...o }).rows.map((r) => r.ref);

// The faults found on nerv 161f6d5f and 4677de7e.
test("a breaker chip with its enable, input and fault pins on logic is listed, with every pin", () => {
  const b = board(["U11", "TPS4811", "x", [["1", "EN", "HS_EN"], ["3", "INP", "+3V3"], ["5", "FLT_I", "PORT_FLT"], ["20", "VS", "VIN"], ["6", "GND", "GND"]]]);
  assert.equal(check(b, { high: ["VIN"] }).rows[0].ends, "VIN (VS) | +3V3 (INP), HS_EN (EN), PORT_FLT (FLT_I)");
});
test("a single resistor from pack voltage is listed; one that ends on ground isn't", () => {
  assert.deepEqual(refs(board(two("R11", "470k", "Device:R", "VIN", "HS_EN"), two("R9", "10k", "Device:R", "VIN", "GND"))), ["R11"]);
});
test("a converter is listed, and its named output never counts as high", () => {
  const b = board(["U5", "LM5164", "x", [["1", "VIN", "VIN"], ["2", "SW", "SW"]]], two("L1", "47u", "Device:L", "SW", "+5V_BK"), two("R1", "10k", "Device:R", "+5V_BK", "PG"));
  assert.deepEqual(refs(b), ["U5"]);
  assert.deepEqual(refs(b, { high: ["VIN", "SW"] }), ["L1"]);
});
test("the voltage is followed through fuses, coils, shunts, switches and diodes", () => {
  const b = board(two("F1", "40A", "Device:Fuse", "VIN", "A"), two("L1", "1u", "Device:L", "A", "B"), two("R1", "1m 4-term", "Device:R_Shunt", "B", "C"),
    fet("Q11", "C", "GND", "D", "nerv:NMOS_LFPAK56"), two("D1", "SS110", "Device:D_Schottky", "D", "E", ["A", "K"]), two("R101", "22k 1206", "Device:R", "E", "P5_VS"));
  assert.deepEqual(refs(b), ["R101"]);
});
test("a diode that blocks is a bridge; one without pin names passes both ways", () => {
  assert.deepEqual(refs(board(two("D9", "BAV21", "Device:D", "VIN", "STOP_KILL", ["K", "A"]))), ["D9"]);
  assert.deepEqual(refs(board(two("D9", "BAT54C", "Diode:BAT54C", "VIN", "X"), two("R1", "1k", "Device:R", "X", "SIG"))), ["R1"]);
});
test("two separate diodes in one part: each passes the voltage on to its own cathode only", () => {
  // The part itself is listed as soon as one half has the voltage and the other doesn't: melted, it joins them.
  const dual = (nets: [string, string, string, string]): [string, string, string, Pins] => ["D131", "BAS21DW", "nerv:BAS21DW", [["1", "A1", nets[0]], ["6", "K1", nets[1]], ["4", "A2", nets[2]], ["3", "K2", nets[3]]]];
  const after = [two("R1", "1k", "Device:R", "M1", "SIG"), two("R2", "1k", "Device:R", "M2", "SIG")];
  assert.deepEqual(refs(board(dual(["VIN", "M1", "VIN", "M2"]), ...after)), ["R1", "R2"]);
  assert.deepEqual(refs(board(dual(["VIN", "M1", "GND", "M2"]), ...after)), ["D131", "R1"]);
  assert.deepEqual(refs(board(dual(["M1", "VIN", "M2", "VIN"]), ...after)), ["D131"]);
});
test("a switch's gate is a logic net: a shorted gate puts the drain's voltage on it", () => assert.deepEqual(refs(board(fet("Q46", "VIN", "RUN_OK", "GND"))), ["Q46"]));
test("a resistor whose value can't be read passes the voltage on", () => {
  assert.deepEqual(refs(board(two("R1", "see note", "Device:R", "VIN", "X"), two("R2", "1k", "Device:R", "X", "SIG"))), ["R2"]);
});
test("nets named as logic, and grounds with other names, stop the trail", () => {
  const b = board(two("L1", "1u", "Device:L", "VIN", "VDDA"), two("R1", "1k", "Device:R", "VDDA", "SIG"), two("R2", "1k", "Device:R", "VIN", "B_NEG"));
  assert.deepEqual(refs(b, { logic: ["VDDA"], low: ["B_NEG"] }), ["L1"]);
});

const one = board(two("R11", "470k", "Device:R", "VIN", "HS_EN"));
const good: Reading = { value: "470k", ends: "VIN (1) | HS_EN (2)", by: "loon-sot", safe: true, why: "R189 is in series" };
const status = (r?: Partial<Reading>) => check(one, { high: ["VIN"] }, r ? { R11: { ...good, ...r } } : {}).rows[0].status;
test("without a valid written result a bridge stays open", () => {
  assert.equal(status(), "open");
  assert.equal(status({ value: "47k" }), "open");
  assert.equal(status({ ends: "VIN (1) | STOP (2)" }), "open");
  assert.equal(status({ by: "" }), "open");
  assert.equal(status({ why: "" }), "open");
  assert.equal(status({}), "safe");
});
test("a result that says unsafe, or doesn't say, fails", () => {
  assert.equal(status({ safe: false }), "unsafe");
  assert.equal(status({ safe: undefined }), "unsafe");
});
test("a result for a part that isn't a bridge any more is named", () => assert.deepEqual(check(one, { high: ["VIN"] }, { R12: good }).unused, ["R12"]));
test("a part that reaches only ground or other high nets is named", () => {
  assert.deepEqual(check(board(two("C1", "1u", "Device:C", "VIN", "GND"), two("R1", "1k", "Device:R", "SIG", "GND")), { high: ["VIN"] }).noLogic, ["C1"]);
});
test("a net that names a pin the part doesn't have stays open", () => {
  const b = board(two("C1", "1u", "Device:C", "VIN", "GND"));
  b.nets.VIN.push("J3.S1");
  assert.deepEqual(check(b, { high: ["VIN"] }).rows.map((r) => [r.ref, r.status]), [["J3", "open"]]);
});
/** Status of a result for a part on VIN whose file says `ends`. */
const filed = (ends: string, pins: Pins, symbol = "X:SW", value = "SW") => check(board(["U1", value, symbol, pins]), { high: ["VIN"] }, { U1: { ...good, value, ends } }).rows[0].status;
test("a result still counts when only the order of the pins differs", () => {
  const pins: Pins = [["1", "OUT", "VIN"], ["2", "QOD", "VIN"], ["3", "EN", "EN_A"]];
  assert.equal(filed("VIN (QOD, OUT) | EN_A (EN)", pins), "safe");
  for (const ends of ["VIN (QOD) | EN_A (EN)", "VIN (OUT, OUT) | EN_A (EN)", "VIN (QOD, OUT) | EN_A (EN), X (Y)", "VIN (QOD, OUT) | EN_A (EN) and more", "VIN (QOD, OUT)", "foo | bar", ""]) assert.equal(filed(ends, pins), "open", ends);
  assert.equal(filed("foo | bar", [["1", "IN", "VIN"], ["3", "EN", "EN_A"]]), "open");
});
test("a pin name with brackets or a comma doesn't hide the pins after it", () => {
  const pins: Pins = [["1", "IN (PAD)", "VIN"], ["2", "OUT", "VIN"], ["3", "EN", "EN_A"]];
  assert.equal(filed("VIN (IN (PAD), OUT) | EN_A (EN)", pins), "safe");
  assert.equal(filed("VIN (OUT, IN (PAD)) | EN_A (EN)", pins), "safe");
  assert.equal(filed("VIN (IN (PAD), GATE) | EN_A (EN)", pins), "open");
  assert.equal(filed("VIN (IN (PAD)) | EN_A (EN)", pins), "open");
  assert.equal(filed("VIN (A, B) | EN_A (EN)", [["1", "A, B", "VIN"], ["2", "C", "VIN"], ["3", "EN", "EN_A"]]), "open");
});
test("~ on file stands for an unnamed pin of a resistor, ceramic capacitor or coil only", () => {
  const pins: Pins = [["1", "~", "VIN"], ["2", "~", "+3V3"]];
  const old = "VIN (~) | +3V3 (~)";
  for (const symbol of ["Device:R", "Device:C", "Device:L"]) assert.equal(filed(old, pins, symbol), "safe", symbol);
  for (const symbol of ["Device:C_Polarized", "Device:CP", "Device:Fuse", "Device:D", "X:SW"]) assert.equal(filed(old, pins, symbol), "open", symbol);
  assert.equal(filed(old, pins, "Device:C", "100u 16V polymer"), "open");
  assert.equal(filed("VIN (~) | STOP (~)", pins, "Device:R"), "open");
  assert.equal(filed("VIN (2) | +3V3 (1)", pins, "Device:R"), "open");
  assert.equal(filed(old, [["3", "~", "VIN"], ["1", "~", "+3V3"], ["2", "~", "GND"]], "Device:R"), "open", "three pins");
  for (const symbol of ["Device:D", "Diode:SS110", "Device:D_Zener"]) assert.equal(filed(old, [["1", "K", "VIN"], ["2", "A", "+3V3"]], symbol), "open", symbol);
  assert.equal(filed("VIN (1) | +3V3 (2)", pins), "safe", "numbers count for every part");
});
