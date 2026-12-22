import assert from "node:assert/strict";
import { test } from "node:test";
import { RATINGS } from "./ratings.ts";
import { check, wrong, type Between, type Part, type Schematic, type VoltsFile } from "./voltage.ts";

/** Parts as [ref, value, { pin: net }, footprint]. */
const board = (...parts: [string, string, Record<string, string>, string?][]): Schematic => {
  const nets: Record<string, string[]> = {};
  const components = parts.map(([ref, value, pins, footprintId]): Part => {
    for (const [name, net] of Object.entries(pins)) (nets[net] ??= []).push(`${ref}.${name}`);
    return { ref, value, footprintId, pins: Object.keys(pins).map((number) => ({ number, name: number })) };
  });
  return { components, nets };
};
const volts = (nets: Record<string, [number, number, number?]>, by = "owner"): VoltsFile => ({
  by,
  nets: Object.fromEntries(Object.entries(nets).map(([n, [high, fault, low]]) => [n, { high, fault, low, why: "test" }])),
});
const status = (sch: Schematic, v: VoltsFile) => check(sch, v).rows.map((r) => `${r.ref} ${r.status}`);

test("nogn U11: a 5 V clamp chip on the 20 V USB-C supply is over", () => {
  const sch = board(["U11", "USBLC6-2SC6 USB-C data", { VBUS: "VBUS_C", GND: "GND" }]);
  assert.deepEqual(status(sch, volts({ VBUS_C: [20, 22] })), ["U11 over"]);
  assert.deepEqual(status(sch, volts({ VBUS_C: [5.25, 22] })), ["U11 within"], "a clamp may conduct in a fault");
});

test("nerv J18: 50.4 V on a 50 V plug is over, and so is 42 V, at 80 %", () => {
  const sch = board(["J18", "brake signals", { 1: "BRK_S1", 6: "GND", 7: "BRK_OK" }, "Connector_JST:JST_GH_SM10B-GHS-TB_1x10"]);
  for (const v of [50.4, 42]) assert.deepEqual(status(sch, volts({ BRK_S1: [v, v], BRK_OK: [3.4, 3.6] })), ["J18 over", "J18 within"]);
  assert.deepEqual(status(sch, volts({ BRK_S1: [40, 40], BRK_OK: [3.4, 3.6] })), ["J18 within"]);
});

test("normal use is compared with the recommended voltage, a fault with what the part survives", () => {
  const sch = board(["U37", "REF3325AIDBZR 2.5 V", { IN: "+5V" }]);
  assert.deepEqual(status(sch, volts({ "+5V": [5.25, 7] })), ["U37 within"]);
  assert.deepEqual(status(sch, volts({ "+5V": [5.25, 8] })), ["U37 over"]);
  assert.deepEqual(status(sch, volts({ "+5V": [6, 6] })), ["U37 over"]);
});

test("a ceramic capacitor is used to 80 % of its rating, a polymer one to all of it", () => {
  const cap = (value: string, high: number) => status(board(["C1", value, { 1: "V12", 2: "GND" }]), volts({ V12: [high, high] }))[0];
  assert.equal(cap("22u 16V X5R", 12.8), "C1 within");
  assert.equal(cap("22u 16V X5R", 13), "C1 over");
  assert.equal(cap("100u 16V polymer", 16), "C1 within");
  assert.equal(cap("GCM21BD70J226ME36L 22u 6.3V X7T", 6), "C1 over");
});

test("a capacitor without a rating in its value isn't checked, even when the text holds volts", () => {
  for (const value of ["100n", "100n (U8 3V3)", "1u X7R (48V side)"]) assert.deepEqual(status(board(["C1", value, { 1: "A", 2: "GND" }]), volts({ A: [1, 1] })), ["C1 open"], value);
});

test("between two live nets the difference counts, either way round", () => {
  const sch = board(["C1", "1u 25V", { 1: "BST", 2: "SRC" }]);
  const v = volts({ BST: [62, 70], SRC: [50, 58] });
  assert.deepEqual(status(sch, v), ["C1 open"], "they could be 62 V apart, but nobody wrote whether they are");
  const between = (a: string, b: string, n: number) => ({ a, b, high: n, fault: n, why: "test" });
  assert.deepEqual(status(sch, { ...v, between: [between("BST", "SRC", 12), between("SRC", "BST", 0)] }), ["C1 within"]);
  assert.deepEqual(status(sch, { ...v, between: [between("BST", "SRC", 24)] }), ["C1 over"]);
  assert.deepEqual(status(sch, volts({ BST: [62, 70, 50], SRC: [50, 58, 50] })), ["C1 within"], "neither is ever under 50 V");
});

test("a FET is compared drain to source and gate to source", () => {
  const sch = board(["Q41", "FDV301N", { G: "ON", S: "GND", D: "VSYS" }]);
  assert.deepEqual(status(sch, volts({ VSYS: [12.6, 26], ON: [3, 3] })), ["Q41 over", "Q41 within"]);
  assert.deepEqual(status(sch, volts({ VSYS: [12.6, 24], ON: [9, 9] })), ["Q41 within", "Q41 over"]);
});

test("no rating or no voltage is never a pass", () => {
  assert.deepEqual(status(board(["U1", "MYSTERY", { VCC: "+3V3" }]), volts({ "+3V3": [3.4, 3.6] })), ["U1 open"]);
  assert.deepEqual(status(board(["U1", "MYSTERY", { SIG: "BUS" }]), volts({ BUS: [48, 48] })), ["U1 open"], "a high net needs a rating, whatever the pin is called");
  assert.deepEqual(status(board(["U1", "MYSTERY", { SIG: "NEW" }]), volts({})), ["U1 open"]);
  assert.deepEqual(status(board(["U46", "STWD100", { Pin_5: "+3V3" }]), volts({ "+3V3": [3.4, 3.6] })), ["U46 open"], "a supply pin without a name");
  assert.deepEqual(status(board(["D1", "SS110", { K: "VIN", A: "GND" }]), volts({ VIN: [48, 48] })), ["D1 open"]);
  assert.deepEqual(status(board(["J1", "XT90", { 1: "VIN", 2: "GND" }]), volts({ VIN: [48, 48] })), ["J1 open"]);
  assert.deepEqual(status(board(["U37", "REF3325", { IN: "+5V" }]), volts({})), ["U37 open"]);
});

test("a chip's logic pin without a rating is counted, not hidden", () => {
  assert.equal(check(board(["U1", "MYSTERY", { SIG: "SDA" }]), volts({ SDA: [3.4, 3.6] })).low, 1);
});

test("unsigned voltages can show a part is over, never that it's within", () => {
  const sch = board(["U37", "REF3325", { IN: "+5V" }]);
  assert.deepEqual(status(sch, volts({ "+5V": [5, 5] }, "")), ["U37 unsigned"]);
  assert.deepEqual(status(sch, volts({ "+5V": [8, 8] }, "")), ["U37 over"]);
});

test("a rating is matched at the start of the value, so a part named in a note doesn't count", () => {
  assert.deepEqual(status(board(["U1", "NEWPART (was TPS56C215)", { VIN: "V" }]), volts({ V: [12, 12] })), ["U1 open"]);
});

test("resistors and coils are counted as not covered", () => {
  assert.deepEqual(check(board(["R1", "10k", { 1: "A", 2: "GND" }], ["L1", "10u", { 1: "A", 2: "B" }]), volts({})).left, { R: 1, L: 1 });
});

test("a voltage file with a wrong net, order or no reason is refused", () => {
  const sch = board(["R1", "1k", { 1: "A", 2: "GND" }]);
  assert.match(wrong(sch, volts({ B: [1, 1] }))[0], /no such net/);
  assert.match(wrong(sch, volts({ A: [5, 3] }))[0], /low <= high <= fault/);
  assert.match(wrong(sch, volts({ A: [5, undefined as unknown as number] }))[0], /numbers/);
  assert.match(wrong(sch, { by: "x", nets: { A: { high: 1, fault: 1, why: "" } } })[0], /no reason/);
  assert.match(wrong(sch, { by: "x", nets: {}, between: [{ a: "A", b: "Z", high: 1, fault: 1, why: "x" }] })[0], /no such net/);
});

const BUS = volts({ BUS: [58, 90] });
const never = (sch: Schematic, v = BUS) => {
  const rows = check(sch, v).rows;
  assert.ok(rows.length, "the part disappeared");
  assert.ok(rows.every((r) => r.status !== "within"), JSON.stringify(rows));
};

test("no rated part disappears or passes when its pins have other names", () => {
  for (const { value } of RATINGS) {
    const name = value.source.replace(/\[(.)[^\]]*\]/g, "$1").replace(/\\d\+/g, "10");
    assert.match(name, value);
    const ref = value.test("SM10B-GHS") ? "J1" : /^(CSD|FDV)/.test(name) ? "Q1" : "U1";
    for (const pins of [{ X1: "BUS", X2: "BUS" }, { X1: "BUS", X2: "GND" }]) if (ref !== "J1" || pins.X2 === "BUS") never(board([ref, name, pins]));
    // Below 6 V an unknown chip pin is only counted, so the limits themselves have to show up.
    if (ref !== "J1") assert.equal(check(board([ref, name, { X1: "SIG", X2: "GND" }]), volts({ SIG: [3, 3] })).rows.some((r) => r.status === "open"), true, name);
  }
});

test("a rated FET or clamp with numbered or renamed pins isn't checked", () => {
  never(board(["Q1", "FDV301N", { 1: "BUS", 2: "GND", 3: "BUS" }]));
  never(board(["Q1", "FDV301N", { G1: "BUS", S1: "GND", D1: "BUS" }]));
  never(board(["D1", "TVS1400DRVR", { 1: "BUS", 2: "GND" }]));
});

test("a FET pin that no limit touches isn't checked", () => {
  assert.ok(status(board(["Q1", "FDV301N", { G: "ON", S: "GND", D: "GND", SENSE: "BUS" }]), volts({ ON: [3, 3], BUS: [58, 90] })).includes("Q1 open"));
});

test("a FET without a source has nothing to measure to", () => never(board(["Q1", "FDV301N", { G: "BUS", D: "BUS" }])));

test("a chip pin measured to a pin that's missing isn't checked", () => {
  const rows = check(board(["U4", "LM74700QDBVRQ1", { VCAP: "BUS" }]), BUS).rows;
  assert.ok(rows.some((r) => r.status === "open" && /VCAP=BUS/.test(r.pins) && /measured to/.test(r.why)));
});

test("a capacitor with one end open, or none connected, isn't checked", () => {
  never(board(["C1", "1u 100V", { 1: "BUS" }]));
  never({ components: [{ ref: "C1", value: "1u 100V", pins: [{ number: "1" }, { number: "2" }] }], nets: {} });
});

test("a connector with one net and no ground isn't compared with itself", () => {
  never(board(["J1", "SM02B-GHS-TB", { 1: "BUS", 2: "BUS" }]));
  never(board(["J1", "SM02B-GHS-TB", { 1: "BUS", 2: "UNKNOWN" }]));
});

test("a part with nothing but ground connected is named, not dropped", () => {
  assert.deepEqual(check(board(["J1", "SM02B-GHS-TB", { 1: "GND", 2: "GND" }]), BUS).grounded, ["J1"]);
});

test("every part ends with a row or a count", () => {
  const sch = board(["U1", "MYSTERY", { SIG: "SDA" }], ["U2", "MYSTERY", { A: "GND" }], ["Q1", "FDV301N", { X: "SDA" }], ["R1", "1k", { 1: "SDA" }], ["X1", "?", { 1: "SDA" }]);
  sch.components.push({ ref: "U3", value: "MYSTERY", pins: [] });
  const r = check(sch, volts({ SDA: [3, 3] }));
  assert.deepEqual([[...new Set(r.rows.map((x) => x.ref))], r.grounded, r.left, r.low], [["Q1", "U3"], ["U2"], { R: 1, X: 1 }, 1]);
});

test("a net that names a pin the part doesn't have isn't checked", () => {
  const sch = board(["R1", "1k", { 1: "BUS" }]);
  sch.nets.BUS.push("J3.S1");
  assert.deepEqual(status(sch, BUS), ["J3 open"]);
});

test("a voltage written for a net called ground counts", () => {
  const sch = board(["D10", "MYSTERY", { K: "GND", A: "ID_GND" }]);
  assert.deepEqual(check(sch, volts({})).grounded, ["D10"]);
  assert.deepEqual(status(sch, volts({ ID_GND: [1, 58] })), ["D10 open"]);
});

test("nogn Q62 and U6 on a 12 V rail that reaches 26 V in a fault", () => {
  const v = volts({ RAIL: [12.6, 26], TEST: [3.3, 3.6] });
  const q62 = (value: string) => board(["Q62", value, { G: "TEST", S: "GND", D: "RAIL" }]);
  assert.deepEqual(status(q62("FDV301N"), v), ["Q62 over", "Q62 within"]);
  assert.deepEqual(status(q62("DMN62D0U-7"), v), ["Q62 within"]);
  const u6 = board(["U6", "LMR51440SDRRR", { VIN: "RAIL", SW: "RAIL", EN: "GND", RT: "GND", FB: "GND", BOOT: "RAIL", PG: "GND", PGND: "GND" }]);
  assert.ok(!status(u6, v).includes("U6 over"));
  assert.ok(status(u6, volts({ RAIL: [12.6, 39] })).includes("U6 over"));
});

const spike = (change: { high?: number; fault?: number; by?: string; value?: string; seconds?: number; lasting?: number; none?: boolean } = {}) => {
  const { high = 53.2, fault = 93.6, by = "nerv", value = "2.2u 100V X7S", seconds = 0.001, lasting = 60, none } = change;
  const file: VoltsFile = { by, nets: { VBUS48: { high, fault, why: "test", ...(none ? {} : { short: { seconds, lasting, worst: "highest tolerance, hot" } }) } } };
  const sch = board([value.startsWith("SM") ? "J1" : "C8", value, { 1: "VBUS48", 2: "GND" }]);
  assert.deepEqual(wrong(sch, file), []);
  return status(sch, file)[0].split(" ")[1];
};

test("a ceramic capacitor may see its full rating in a signed short fault, and is listed apart", () => {
  assert.equal(spike(), "short");
  assert.equal(spike({ seconds: 1, fault: 100, lasting: 80 }), "short", "exactly at each limit");
  assert.equal(spike({ fault: 80 }), "within", "nothing to list at 80 %");
});

test("without a time, above 1 s or above the full rating, the capacitor is over", () => {
  assert.equal(spike({ none: true }), "over");
  assert.equal(spike({ seconds: 1.1 }), "over");
  assert.equal(spike({ fault: 100.1 }), "over");
});

test("a short fault loosens nothing else", () => {
  assert.equal(spike({ high: 81, lasting: 81 }), "over", "normal use stays at 80 %");
  assert.equal(spike({ lasting: 80.1 }), "over", "so does a lasting fault behind the short one");
  assert.equal(spike({ by: "" }), "over", "a draft isn't signed");
  assert.equal(spike({ value: "SM02B-GHS-TB", high: 38, lasting: 38, fault: 42 }), "over", "a connector stays at 80 %");
  assert.equal(spike({ value: "100u 80V polymer" }), "over");
});

test("a short fault between two live nets counts too", () => {
  const sch = board(["C5", "1u 16V", { 1: "BST", 2: "SRC" }]);
  const short = { seconds: 0.001, lasting: 12, worst: "test" };
  const between = (more: object) => [{ a: "BST", b: "SRC", high: 12, fault: 14, why: "test", ...more }, { a: "SRC", b: "BST", high: 0, fault: 1, why: "test" }];
  const v = volts({ BST: [62, 70], SRC: [50, 58] });
  assert.deepEqual(status(sch, { ...v, between: between({ short }) }), ["C5 short"]);
  assert.deepEqual(status(sch, { ...v, between: between({}) }), ["C5 over"]);
});

test("a short fault that's incomplete is refused", () => {
  const sch = board(["R1", "1k", { 1: "A", 2: "GND" }]);
  const refused = (short: object) => wrong(sch, { by: "x", nets: { A: { high: 50, fault: 90, why: "x", short: short as never } } })[0];
  const good = { seconds: 0.001, lasting: 60, worst: "hot" };
  assert.equal(refused(good), undefined);
  for (const bad of [{ seconds: 0 }, { seconds: -1 }, { seconds: undefined }, { seconds: "1" }, { lasting: undefined }, { lasting: 49 }, { lasting: 91 }]) assert.match(refused({ ...good, ...bad }), /needs seconds/, JSON.stringify(bad));
  assert.match(refused({ ...good, worst: "" }), /worst/);
});

/** U1 at pack voltage, its 5 V pin with a capacitor, and a resistor to the processor's net. */
const dead = (more: object = {}, extra: Parameters<typeof board> = [], file: object = {}) => {
  const sch = board(["U1", "TLV757 test", { IN: "A", OUT: "SIG", EN: "STOP" }], ["C1", "1u 16V", { 1: "A", 2: "GND" }], ["R1", "47k", { 1: "A", 2: "LOGIC" }], ["R2", "1k", { 1: "A", 2: "GND" }], ...extra);
  const entry = { chip: "U1", net: "A", parts: ["U1", "C1"], upTo: 50, otherwise: 5.5, safe: "latch 2", limit: { by: "R1", heats: "R1", watts: 0.05, rated: 0.1 }, noticed: { yes: true, how: "test" }, by: "someone else", ...more };
  const v = { ...volts({ A: [5, 50], SIG: [3, 3], LOGIC: [3.3, 3.6], STOP: [3, 3], PACK: [50, 50] }), stop: ["STOP"], deadChips: [entry], ...file } as VoltsFile;
  return { at: (ref: string) => check(sch, v).rows.find((x) => x.ref === ref && /^(IN=)?A/.test(x.pins))!, bad: () => wrong({ ...sch, nets: { ...sch.nets, PACK: sch.nets.PACK ?? [] } }, v) };
};

test("damage after a dead chip: signed by someone else it's its own result, for the parts named", () => {
  assert.deepEqual(dead().bad(), []);
  assert.deepEqual(["U1", "C1"].map((r) => dead().at(r).status), ["dead", "dead"]);
  assert.match(dead().at("U1").why, /signed by someone else.*latch 2.*0.05 of 0.1 W.*Noticed.*stop nets: STOP/);
  assert.match(dead({ noticed: { yes: false, how: "only by hand" } }).at("U1").why, /NOT NOTICED: only by hand/);
  assert.equal(dead({ parts: ["U1"] }).at("C1").status, "over", "each row is signed on its own");
});

test("damage after a dead chip stays a fail when one condition is missing", () => {
  const fails = (why: RegExp, ...args: Parameters<typeof dead>) => {
    const row = dead(...args).at("U1");
    assert.equal(row.status, "over", String(why));
    assert.match(row.why, why);
  };
  fails(/U9 is on this net too/, {}, [["U9", "other chip", { 1: "A", 2: "GND" }]]);
  fails(/J9 is on this net too/, {}, [["J9", "plug", { 1: "A", 2: "GND" }]]);
  fails(/Q9 is on this net too/, {}, [["Q9", "FET", { G: "A", S: "GND" }]]);
  fails(/D9 leads on to LOGIC/, {}, [["D9", "BAS21", { A: "A", K: "LOGIC" }]]);
  fails(/R9 leads on to NOBODY/, {}, [["R9", "1k", { 1: "A", 2: "NOBODY" }]]);
  fails(/belongs to a stop path/, {}, [], { stop: ["A"] });
  fails(/gets 0.2 W and takes 0.1 W/, { limit: { by: "R1", heats: "R1", watts: 0.2, rated: 0.1 } });
  fails(/signed by the board's owner/, { by: " Owner" });
  fails(/nobody has signed/, { by: "" });
  fails(/draft/, {}, [], { by: "" });
  fails(/signed only up to 49 V/, { upTo: 49 });
  fails(/other faults reach 7 V/, { otherwise: 7 });
});

test("another chip on a dead chip's net is fine when its own sheet says it takes the voltage", () => {
  const [strong, weak] = ["LM5164", "TPS709"];
  assert.equal(dead({}, [["U9", strong, { VIN: "A", GND: "GND" }]]).at("U1").status, "dead");
  for (const part of [["U9", weak, { IN: "A", GND: "GND" }], ["U9", strong, { VIN: "A", FB: "A", GND: "GND" }], ["U9", "TPS4811", { G: "A", SRC: "GND" }], ["Q9", "CSD19532Q5B", { D: "A", S: "GND" }]] as Parameters<typeof board>)
    assert.match(dead({ upTo: part[1] === "TPS4811" ? 112 : 50 }, [part]).at("U1").why, /9 is on this net too/, String(part[1]));
});

test("a dead chip loosens nothing in normal use", () => {
  const nets = volts({ A: [7, 50], SIG: [3, 3], LOGIC: [3.3, 3.6], STOP: [3, 3] }).nets;
  assert.equal(dead({}, [], { nets }).at("U1").status, "over");
});

test("a signature for a dead chip that's incomplete is refused", () => {
  const cases: [RegExp, object, object?][] = [[/no such part: U7/, { chip: "U7" }], [/no such part: F9/, { limit: { by: "F9", heats: "R1", watts: 0, rated: 1 } }], [/no voltage/, { net: "NONE" }], [/needs "parts"/, { parts: [] }], [/"otherwise"/, { otherwise: undefined }], [/"safe"/, { safe: "" }], [/"noticed"/, { noticed: { how: "x" } }], [/needs "stop"/, {}, { stop: [] }], [/no such net/, {}, { stop: ["NIX"] }]];
  for (const [why, more, file] of cases) assert.match(dead(more, [], file).bad().join(), why);
});

test("a Zener: leakage given, leakage unknown, conducting", () => {
  const sch = board(["D94", "BZT52C5V1S (if U54 opens)", { K: "+3V3L", A: "GND" }]);
  const at = (high: number, leaks?: Record<string, string>, by = "owner") => check(sch, { ...volts({ "+3V3L": [high, 20] }, by), leaks }).rows[0];
  assert.equal(at(2).status, "within", "and it may conduct in a fault");
  assert.equal(at(3.4).status, "open");
  assert.match(at(3.4).why, /only given at 2 V.*5 mA from 4.8 V/);
  assert.equal(at(3.4, { D94: "latch 2 stops" }).status, "within");
  assert.equal(at(3.4, { D94: "latch 2 stops" }, "").status, "unsigned");
  assert.equal(at(4.8, { D94: "latch 2 stops" }).status, "over", "no note helps once it conducts");
  assert.match(wrong(sch, { ...volts({}), leaks: { D9: "x" } })[0], /no such part/);
  assert.match(wrong(sch, { ...volts({}), leaks: { D94: "" } })[0], /no reason/);
});

/** A 10 V rail held by D1 behind R1 and R2, with an entry the audit can sign. */
const held = ({ entry = {}, nets = {}, by = "owner", parts = {} as Record<string, string>, sign = "audit", print }: { entry?: object; nets?: Record<string, [number, number, number?]>; by?: string; parts?: Record<string, string>; sign?: string; print?: string } = {}) => {
  const sch = board(["R1", parts.R1 ?? "4.7k 1W", { 1: "BUS", 2: "MID" }], ["R2", parts.R2 ?? "4.7k 1W", { 1: "MID", 2: "RAIL" }], ["D1", parts.D1 ?? "BZT52C10", { K: "RAIL", A: "GND" }], ["R9", "1k", { 1: "FAR", 2: "GND" }]);
  const z = { ref: "D1", limitedBy: ["R1", "R2"], mA: { normal: 5, shorted: 10.3 }, hottest: 85, why: "holds the rail", ...entry };
  const file = (signed?: object): VoltsFile => ({ ...volts({ BUS: [54, 58], MID: [32, 58], RAIL: [10.6, 12], ...nets }, by), conducts: [{ ...z, signed }] }) as VoltsFile;
  const at = (signed?: object) => check(sch, file(signed)).rows.find((x) => x.ref === "D1")!;
  const asked = /"print": "(\w+)"/.exec(at().why)?.[1];
  return { bad: wrong(sch, file()), print: asked, row: at(sign ? { by: sign, print: print ?? asked } : undefined) };
};

test("a Zener that conducts on purpose: its own result once someone else has signed", () => {
  assert.deepEqual(held().bad, []);
  assert.equal(held().row.status, "conducts");
  assert.match(held().row.why, /10.3 mA with one of R1 and R2 shorted: 0.11 W at 10.6 V, takes 0.19 W at 85 °C.*Signed by audit/);
});

test("a Zener that conducts on purpose fails without everything it needs", () => {
  const fails = (why: RegExp, x: Parameters<typeof held>[0]) => {
    assert.equal(held(x).row.status, "over", String(why));
    assert.match(held(x).row.why, why);
  };
  fails(/nobody has signed/, { sign: "" });
  fails(/board's owner/, { sign: "Owner" });
  fails(/draft/, { by: "" });
  fails(/0.19 W at 85/, { entry: { mA: { normal: 5, shorted: 20 } } });
  fails(/takes 0.0 W at 150/, { entry: { hottest: 150 } });
  fails(/may be up to 10.6 V/, { nets: { RAIL: [10, 12] } });
  fails(/may be up to 10.6 V/, { nets: { RAIL: [6, 12] } });
  fails(/none of R9 is on RAIL/, { entry: { limitedBy: ["R9"] } });
});

test("any change after signing voids it", () => {
  const print = held().print!;
  assert.match(print, /^[0-9a-f]{12}$/);
  const changes: Parameters<typeof held>[0][] = [{ parts: { R1: "2.2k 1W" } }, { parts: { R2: "4.7k 0.5W" } }, { parts: { D1: "BZT52C10-7-F" } }, { entry: { hottest: 70 } }, { entry: { mA: { normal: 4, shorted: 10.3 } } }, { entry: { why: "other" } }, { entry: { limitedBy: ["R2"] } }, { nets: { BUS: [54, 60] } }, { nets: { RAIL: [10.6, 13] } }];
  for (const x of changes) {
    const { row } = held({ ...x, print });
    assert.equal(row.status, "over", JSON.stringify(x));
    assert.match(row.why, /something changed since audit signed/);
  }
});

test("an entry for a conducting Zener that's incomplete is refused", () => {
  const cases: [RegExp, object][] = [[/no such part: D7/, { ref: "D7" }], [/no such part: R7/, { limitedBy: ["R7"] }], [/not a Zener/, { ref: "R1" }], [/"limitedBy"/, { limitedBy: [] }], [/"limitedBy"/, { limitedBy: ["D1"] }], [/numbers/, { mA: { normal: 5 } }], [/normal <= shorted/, { mA: { normal: 5, shorted: 4 } }], [/numbers/, { hottest: undefined }], [/no reason/, { why: "" }]];
  for (const [why, entry] of cases) assert.match(held({ entry }).bad.join(), why);
});

/** A comparator on a supply that rides on the 50 V bus, as nerv's U73. */
const riding = ({ floats = { U73: { from: "V-", why: "rides on the bus" } } as VoltsFile["floats"], pins = {}, pairs = {}, by = "owner", extra = [] as Between[] }: { floats?: VoltsFile["floats"]; pins?: Record<string, string>; pairs?: Record<string, [number, number] | undefined>; by?: string; extra?: Between[] } = {}) => {
  const sch = board(["U73", "TLV3201AIDBVR", { 1: "O", "V-": "N", "+": "IP", "-": "TH", "V+": "P", ...pins }]);
  const all = { "P>N": [5.1, 6], "O>N": [5.1, 6], "IP>N": [5.1, 6], "TH>N": [5.1, 6], "IP>P": [0, 0.4], "TH>P": [0, 0.4], ...pairs };
  const between = Object.entries(all).flatMap(([k, v]) => (v ? [{ a: k.split(">")[0], b: k.split(">")[1], high: v[0], fault: v[1], why: "test" }] : []));
  const file: VoltsFile = { ...volts({ O: [50, 95], N: [50, 95], IP: [50, 95], TH: [50, 95], P: [50, 95] }, by), between: [...between, ...extra], floats };
  return { bad: wrong(sch, file), rows: check(sch, file).rows };
};
const states = (x: Parameters<typeof riding>[0]) => [...new Set(riding(x).rows.map((r) => r.status))].sort();

test("nerv U73: a chip that floats is compared with its own ground pin", () => {
  assert.deepEqual(riding().bad, []);
  assert.deepEqual(states({}), ["within"]);
  assert.ok(states({ floats: {} }).includes("over"), "without the entry it counts from ground");
  assert.deepEqual(states({ by: "" }), ["unsigned"], "a draft never passes");
});

test("a chip that floats still fails on its real limits", () => {
  assert.deepEqual(states({ pairs: { "P>N": [5.1, 7.5] } }), ["over", "within"]);
  assert.deepEqual(states({ pairs: { "P>N": [5.6, 6] } }), ["over", "within"]);
  assert.deepEqual(states({ pairs: { "IP>P": [0, 1.5] } }), ["over", "within"], "an input above the supply");
  assert.deepEqual(states({ pairs: { "O>N": [5.1, 8] } }), ["over", "within"]);
});

test("a chip that floats isn't checked without the written difference, or with a pin on ground", () => {
  for (const k of ["P>N", "O>N", "IP>N", "TH>N", "IP>P", "TH>P"]) {
    assert.ok(states({ pairs: { [k]: undefined } }).includes("open"), k);
    assert.match(riding({ pairs: { [k]: undefined } }).rows.map((r) => r.why).join(), k.endsWith("N") ? /floats on N/ : /move apart|written/, k);
  }
  assert.ok(states({ pins: { "-": "GND" } }).includes("open"));
  assert.ok(states({ pins: { NC: "GND" } }).includes("open"), "a pin without a rating too");
});

test("an entry for a floating chip that's wrong is refused", () => {
  const says = (why: RegExp, ref: string, from: string, x: Parameters<typeof riding>[0] = {}) => assert.match(riding({ ...x, floats: { [ref]: { from, why: "test" } } }).bad.join(), why);
  says(/no such part/, "U7", "V-");
  says(/own ground pin/, "U73", "V+");
  says(/own ground pin/, "U73", "VEE");
  says(/is on ground/, "U73", "V-", { pins: { "V-": "GND" } });
  assert.match(riding({ floats: { U73: { from: "V-", why: "" } } }).bad.join(), /no reason/);
  const q = board(["Q1", "BSS123", { G: "A", S: "N", D: "B" }]);
  assert.match(wrong(q, { ...volts({}), floats: { Q1: { from: "S", why: "x" } } }).join(), /only for chips/);
  const sch = board(["U73", "TLV3201", { "V-": "B_NEG", "V+": "P" }]);
  assert.match(wrong(sch, { ...volts({}), floats: { U73: { from: "V-", why: "x" } } }, { low: ["B_NEG"] }).join(), /is on ground/);
});

test("BAV99W goes by its pin numbers, because its symbol names them wrongly", () => {
  const sch = board(["D44", "BAV99W", { 1: "GND", 2: "+3V3", 3: "IN" }]);
  sch.components[0].pins.forEach((p) => (p.name = p.number === "2" ? "A" : "K"));
  assert.deepEqual(new Set(status(sch, volts({ "+3V3": [3.3, 3.6], IN: [3.3, 58] }))), new Set(["D44 within"]));
  assert.ok(status(sch, volts({ "+3V3": [3.3, 3.6], IN: [3.3, 101] })).includes("D44 over"));
});

test("a P-channel FET and two diodes in one package", () => {
  const p = board(["Q60", "ZXMP10A13FTA", { G: "PT_G", S: "VIN", D: "GND" }]);
  const between = (g: number) => [{ a: "VIN", b: "PT_G", high: g, fault: g, why: "test" }, { a: "PT_G", b: "VIN", high: 0, fault: 0, why: "test" }];
  const at = (vin: number, g: number) => check(p, { ...volts({ VIN: [vin, vin], PT_G: [vin, vin] }), between: between(g) }).rows.map((r) => r.status);
  assert.ok(at(58, 13).every((s) => s === "within"));
  assert.ok(at(101, 13).includes("over"));
  assert.ok(at(58, 21).includes("over"));
  const two = board(["D131", "BAS21DW-7", { A1: "GND", K1: "X", A2: "GND", K2: "Y" }]);
  assert.deepEqual(status(two, volts({ X: [58, 200], Y: [58, 201] })).sort(), ["D131 over", "D131 within"]);
});
