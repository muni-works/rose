import assert from "node:assert/strict";
import { test } from "node:test";
import type { Part, Schematic } from "../polarity-check/polarity.ts";
import { check, micro, ohms, type Reading } from "./supply.ts";

type Two = [ref: string, value: string, a: string, b: string];
/** One chip, given as pin name → net, and its two-pin parts. */
const board = (value: string, pins: Record<string, string>, parts: Two[]): Schematic => {
  const names = Object.keys(pins);
  const chip: Part = { ref: "U1", value, pins: names.map((name, i) => ({ number: String(i + 1), name })) };
  const small = parts.map(([ref, v]): Part => ({ ref, value: v, pins: [{ number: "1" }, { number: "2" }], properties: { lib_id: `Device:${ref[0]}` } }));
  const nets: Record<string, string[]> = {};
  names.forEach((n, i) => (nets[pins[n]] ??= []).push(`U1.${i + 1}`));
  for (const [ref, , a, b] of parts) {
    (nets[a] ??= []).push(`${ref}.1`);
    (nets[b] ??= []).push(`${ref}.2`);
  }
  return { components: [chip, ...small], nets };
};
const lines = (sch: Schematic, status: string, low: string[] = [], read: Record<string, Reading[]> = {}) =>
  check(sch, low, read).rows.filter((r) => r.status === status).map((r) => r.why);

const RP = { VREG_AVDD: "VREG_AVDD", VREG_VIN: "+3V3", VREG_LX: "VREG_LX", VREG_FB: "+1V1" };
const RP_GOOD: Two[] = [
  ["R57", "33", "+3V3", "VREG_AVDD"],
  ["C58", "4.7u 6.3V", "VREG_AVDD", "GND"],
  ["C23", "10u 10V X5R (CIN, at pins 49/47)", "+3V3", "GND"],
  ["C19", "4.7u 10V 10% X7R", "+1V1", "GND"],
  ["C59", "4.7u 6.3V (at pin 23)", "+1V1", "GND"],
  ["L2", "AOTA-B201610S3R3-101-T 3.3u (dot at +1V1)", "VREG_LX", "+1V1"],
];

test("sizes and resistances are read from the value text, or not at all", () => {
  assert.equal(micro("GCM21BD70J226ME36L 22u 6.3V X7T"), 22);
  assert.equal(micro("100n 100V (U12 VS)"), 0.1);
  assert.equal(micro("4u7"), 4.7);
  assert.equal(micro("TBD"), undefined);
  assert.equal(ohms("4.7k (pull-down)"), 4700);
  assert.equal(ohms("2k2"), 2200);
  assert.equal(ohms("TBD"), undefined);
});

test("hart's RP2350A as first drawn fails on every fault it had, and passes as fixed", () => {
  const first = board("RP2350A", { ...RP, VREG_AVDD: "+3V3" }, [
    ["C23", "1u", "+3V3", "GND"],
    ["C19", "22u 6.3V", "+1V1", "GND"],
    ["L2", "3.3u 1A (core buck)", "VREG_LX", "+1V1"],
  ]);
  assert.equal(lines(first, "wrong").length, 5);
  assert.deepEqual(lines(board("RP2350A", RP, RP_GOOD), "wrong"), []);
  assert.deepEqual(lines(board("RP2350A", RP, RP_GOOD), "partly"), []);
});

test("nogn's 0.47 uH coil on the TPS629210 fails, and so does too much output capacitance", () => {
  const pins = { SW: "L33_SW", VOS: "+3V3" };
  assert.match(lines(board("TPS629210DRLR", pins, [["L5", "0.47u 2A", "L33_SW", "+3V3"], ["C61", "22u", "+3V3", "GND"]]), "wrong").join(), /L5/);
  assert.match(lines(board("TPS629210DRLR", pins, [["L5", "2.2u", "L33_SW", "+3V3"], ["C61", "100u", "+3V3", "GND"]]), "wrong").join(), /at most/);
  assert.equal(lines(board("TPS629210DRLR", pins, [["L5", "2.2u", "L33_SW", "+3V3"], ["C61", "47u", "+3V3", "GND"]]), "ok").length, 2);
});

test("a capacitor that may fall short at voltage is partly checked until someone reads its curve", () => {
  const small = board("LM74700QDBVRQ1", { VCAP: "OR_CAP", ANODE: "V12" }, [["C24", "100n", "OR_CAP", "V12"]]);
  const [line] = lines(small, "partly");
  assert.match(line, /read the part's curve/);
  const read = (value: string) => ({ U1: [{ value, line, by: "someone", why: "104 nF at 12 V" }] });
  assert.equal(lines(small, "ok", [], read("LM74700QDBVRQ1")).length, 1);
  assert.equal(lines(small, "ok", [], read("another part")).length, 0);
  assert.equal(lines(board("LM74700QDBVRQ1", { VCAP: "OR_CAP", ANODE: "V12" }, [["C24", "220n", "OR_CAP", "V12"]]), "ok").length, 1);
  assert.equal(lines(board("LM74700QDBVRQ1", { VCAP: "OR_CAP", ANODE: "V12" }, [["C24", "220n", "OR_CAP", "GND"]]), "wrong").length, 1);
});

test("a missing, unfitted or unreadable part never passes", () => {
  const pins = { IN: "VBAT", OUT: "+3V0" };
  assert.equal(lines(board("TPS70933DBVR", pins, []), "wrong").length, 1);
  assert.equal(lines(board("TPS70933DBVR", pins, [["C1", "4.7u DNP", "+3V0", "GND"]]), "partly").length, 1);
  assert.equal(lines(board("TPS70933DBVR", pins, [["C1", "TBD", "+3V0", "GND"]]), "partly").length, 1);
  assert.equal(lines(board("TPS70933DBVR", { VO: "+3V0" }, [["C1", "4.7u", "+3V0", "GND"]]), "partly").length, 1);
});

test("a ground with another name counts only when it is named with --low", () => {
  const sch = board("TPS70933DBVR", { OUT: "+3V0" }, [["C1", "4.7u", "+3V0", "B_NEG"]]);
  assert.equal(lines(sch, "wrong").length, 1);
  assert.equal(lines(sch, "ok", ["B_NEG"]).length, 1);
});

test("every part is accounted for, and a chip without a rule is not checked", () => {
  const r = check(board("SOMECHIP", { VDD: "+3V3" }, RP_GOOD));
  assert.equal(new Set(r.rows.map((x) => x.ref)).size + r.notChips.length, r.total);
  assert.equal(r.rows[0].status, "unchecked");
});

test("a chip that needs no supply parts is still listed", () => {
  const r = check(board("TPD4E05U06DQAR", { "D1+": "SDA", GND: "GND" }, []));
  assert.deepEqual(r.rows.map((x) => [x.ref, x.status]), [["U1", "ok"]]);
});
