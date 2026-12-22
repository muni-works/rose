import assert from "node:assert/strict";
import { test } from "node:test";
import { check, tvsDirection, type Part, type Reading } from "./polarity.ts";

const NAMES: Record<string, string[]> = { "Device:D_TVS": ["A1", "A2"], "Device:C_Polarized": ["", ""] };
const report = (symbol: string, value: string, one: string, two: string, low: string[] = [], readings: Record<string, Reading> = {}) => {
  const names = NAMES[symbol] ?? ["K", "A"];
  const part: Part = { ref: "D1", value, pins: names.map((name, i) => ({ number: String(i + 1), name })), properties: { lib_id: symbol } };
  const nets = one === two ? { [one]: ["D1.1", "D1.2"] } : { [one]: ["D1.1"], [two]: ["D1.2"] };
  return check({ components: [part], nets }, low, readings);
};
const run = (...a: Parameters<typeof report>) => report(...a).rows[0]?.status;

test("a one-way part on a two-way symbol fails, either way round", () => {
  assert.equal(run("Device:D_TVS", "SMBJ15A", "GND", "VBAT"), "symbol");
  assert.equal(run("Device:D_TVS", "SMBJ58A (bus)", "VBUS48", "GND"), "symbol");
  assert.equal(run("Device:D_TVS", "5.0SMDJ51A 51V 5kW TVS", "B_FUSED", "B_NEG"), "symbol");
});
test("a two-way part is fine on a two-way symbol only", () => {
  assert.equal(run("Device:D_TVS", "SMBJ58CA", "GND", "VIN"), "ok");
  assert.equal(run("Device:D_Zener", "SMBJ58CA", "VIN", "GND"), "symbol");
});
test("a TVS whose number doesn't give the direction is undecided", () => assert.equal(run("Device:D_TVS", "PESD5V0S1BL", "WAKE", "GND"), "undecided"));
test("a diode to ground is left to the clamp tool; one between signals needs a reader", () => {
  assert.deepEqual(report("Device:D_Zener", "SMBJ15A", "VBAT", "GND").clampTool, ["D1"]);
  assert.deepEqual(report("Device:D_Zener", "BZX384-C68", "AFE_LD", "B_NEG", ["B_NEG"]).clampTool, ["D1"]);
  assert.equal(run("Device:D_Zener", "BZX384-C68", "AFE_LD", "B_NEG"), "undecided");
  assert.equal(run("Device:D", "1N4148", "A_NET", "B_NET"), "undecided");
  assert.equal(run("Device:D_Schottky", "SS14", "+3V3", "SIG"), "undecided");
});
test("an LED's cathode belongs on the low side", () => {
  assert.equal(run("Device:LED", "red", "GND", "LED_R"), "ok");
  assert.equal(run("Device:LED", "green 25%", "B_NEG", "LED1_R", ["B_NEG"]), "ok");
  assert.equal(run("Device:LED", "red", "LED_K", "GND"), "backwards");
  assert.equal(run("Device:LED", "red", "+3V3", "LED_A"), "backwards");
  assert.equal(run("Device:LED", "red", "+3V3", "GND"), "backwards");
  assert.equal(run("Device:LED", "red", "X", "Y"), "undecided"); // and not taken for an inductor, Device:L
});
test("polarised capacitors: plus on the high side, on a symbol with polarity", () => {
  assert.equal(run("Device:C_Polarized", "47u 100V alu", "VBUS48", "GND"), "ok");
  assert.equal(run("Device:C_Polarized", "47u 100V alu", "GND", "VBUS48"), "backwards");
  assert.equal(run("Device:C_Polarized", "47u", "+3V3", "+5V"), "backwards");
  assert.equal(run("Device:C", "100u tantalum", "+5V", "GND"), "symbol");
});
test("clamp chips: ground pins on ground, supply pins off it", () => {
  const chip = (nets: Record<string, string[]>, names = ["GND", "EP", "IN"]) =>
    check({ components: [{ ref: "D12", value: "TVS2200DRVR", pins: names.map((name, i) => ({ number: String(i + 1), name })), properties: { lib_id: "x:TVS2200" } }], nets }).rows[0].status;
  assert.equal(chip({ GND: ["D12.1", "D12.2"], VBUS_C: ["D12.3"] }), "ok");
  assert.equal(chip({ VBUS_C: ["D12.1", "D12.2"], GND: ["D12.3"] }), "backwards");
  assert.equal(chip({ GND: ["D12.1"], VBUS_C: ["D12.2", "D12.3"] }), "backwards");
  assert.equal(chip({ GND: ["D12.1"], VBUS_C: ["D12.3"] }, ["1", "2", "3"]), "undecided");
  assert.equal(chip({ GND: ["D12.1", "D12.2"], SDA: ["D12.3"] }, ["GND", "D2-", "D1+"]), "ok"); // badj's U6: one unused line grounded
});
test("a reading counts only while the part and its nets stay the same, and never hides a fault", () => {
  const reading = { D1: { value: "1N4148", ends: "depends on the circuit: anode B_NET, cathode A_NET", by: "someone", why: "B feeds A" } };
  assert.equal(run("Device:D", "1N4148", "A_NET", "B_NET", [], reading), "ok");
  assert.equal(run("Device:D", "1N4148", "B_NET", "A_NET", [], reading), "undecided");
  assert.equal(run("Device:D", "BAT54", "A_NET", "B_NET", [], reading), "undecided");
  assert.equal(run("Device:LED", "1N4148", "A_NET", "GND", [], reading), "backwards");
});
test("every part is accounted for", () => {
  const p = (ref: string, lib_id: string, value = ""): Part => ({ ref, value, pins: [], properties: { lib_id } });
  const r = check({ components: [p("R1", "Device:R"), p("U1", "x:TPS1"), p("D9", "x:odd"), p("X1", "x:y", "SMBJ15A")], nets: {} });
  assert.deepEqual([r.unpolarised, r.notCovered, r.rows.map((x) => x.status), r.total], [["R1"], ["U1"], ["undecided", "undecided"], 4]);
});
test("TVS numbers", () => {
  const cases = { SMBJ15A: "one-way", SMBJ58CA: "two-way", "5.0SMDJ51A": "one-way", SMF54A: "one-way", P6KE200CA: "two-way", SMBJ58: undefined, BAT54: undefined };
  for (const [k, v] of Object.entries(cases)) assert.equal(tvsDirection(k), v, k);
});
