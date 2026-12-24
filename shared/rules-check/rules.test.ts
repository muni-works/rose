import assert from "node:assert/strict";
import { test } from "node:test";
import { compare, proofBoards, readBoard, readProof, type LoonRules, type Project, widths } from "./rules.ts";

const cls = (name: string, clearance: number) => ({ name, clearance, traceWidth: 0.2, viaDiameter: 0.45, viaDrill: 0.2 });
const loon: LoonRules = { defaultRules: { ...cls("Default", 0.1), traceWidth: 0.1 }, classRules: [cls("HV", 0.2)], netClassAssignments: { HV: ["VIN", "P1_OUT"] }, edgeClearance: 0.3, holeToHole: 0.25, minAnnularRing: 0.1, minDrill: 0.2 };
const limits = { min_clearance: 0.1, min_track_width: 0.1, min_copper_edge_clearance: 0.3, min_hole_to_hole: 0.25, min_through_hole_diameter: 0.2, min_via_annular_width: 0.1 };
const project = (more: { rules?: object; settings?: object; design?: object } = {}): Project => ({
  board: { design_settings: { rules: { ...limits, ...more.rules }, ...more.design } },
  net_settings: { classes: [{ name: "Default", clearance: 0.1, track_width: 0.1, priority: 9 }, { name: "HV", clearance: 0.2, track_width: 0.2, priority: 0 }], netclass_patterns: [{ netclass: "HV", pattern: "VIN" }, { netclass: "HV", pattern: "P?_OUT" }], ...more.settings },
});
const board = (extra = "", nets = ["VIN", "P1_OUT", "GND"]) => `(kicad_pcb ${extra} ${nets.map((n, i) => `(net ${i + 1} "${n}")`).join(" ")})`;
const wrong = (...args: Parameters<typeof compare>) => compare(...args).wrong.join("\n");

test("same classes and limits: nothing wrong, and every net is counted once", () => {
  const r = compare(loon, board(), project());
  assert.deepEqual(r.wrong, []);
  assert.deepEqual(r.classes.map((c) => [c.name, c.nets]), [["Default", ["GND"]], ["HV", ["VIN", "P1_OUT"]]]);
});

test("hart HV and nogn: the Loon has classes, KiCad only the default one", () => {
  const only = { settings: { classes: [{ name: "Default", clearance: 0.1, track_width: 0.1 }], netclass_patterns: [] } };
  assert.match(wrong(loon, board(), project(only)), /project file: class HV, 0.2 mm: less on 2 of 2: VIN 0.1 mm, P1_OUT 0.1 mm/);
});

test("classes in the board file win over the project's, as in KiCad 10.0.9", () => {
  const block = '(net_class "Default" "" (clearance 0.1) (trace_width 0.1) (add_net "GND"))';
  const r = compare(loon, board(block), project());
  assert.equal(r.inBoardFile, true);
  assert.match(r.wrong.join(), /board file: class HV, 0.2 mm: less on 2 of 2/);
  const both = `${block} (net_class "HV" "" (clearance 0.2) (trace_width 0.8) (add_net "VIN") (add_net "P1_OUT"))`;
  assert.deepEqual(compare(loon, board(both), project()).wrong, []);
  // Right in the board file only: gone as soon as KiCad saves the board.
  assert.match(wrong(loon, board(both), project({ settings: { netclass_patterns: [] } })), /^project file: class HV.*less on 2 of 2/);
  assert.match(wrong(loon, board(both.replace('(add_net "GND")', "").replace('(add_net "VIN")', '(add_net "VIN") (add_net "GND")')), project()), /board file: in another class than in the Loon: GND$/);
  assert.match(wrong(loon, board(both.replace("(clearance 0.2)", "(clearance 0.3)")), project()), /board file: class HV 0.3 mm, Loon 0.2 mm/);
});

test("one net missing from a class, or a class with too little clearance", () => {
  assert.match(wrong(loon, board(), project({ settings: { netclass_patterns: [{ netclass: "HV", pattern: "VIN" }] } })), /less on 1 of 2: P1_OUT/);
  assert.match(wrong(loon, board(), project({ settings: { classes: [{ name: "Default", clearance: 0.1, track_width: 0.1 }, { name: "HV", clearance: 0.15, track_width: 0.2 }] } })), /VIN 0.15 mm/);
  assert.match(wrong(loon, board("", ["VIN", "GND"]), project()), /not on the board: P1_OUT/);
});

test("every limit that's looser or missing is wrong, a stricter one is only a note", () => {
  for (const key of Object.keys(limits)) {
    assert.equal(compare(loon, board(), project({ rules: { [key]: 0.05 } })).wrong.length, 1, key);
    assert.equal(compare(loon, board(), project({ rules: { [key]: undefined } })).wrong.length, 1, key);
    const strict = compare(loon, board(), project({ rules: { [key]: 0.5 } }));
    assert.deepEqual([strict.wrong.length, strict.notes.length], [0, 1], key);
  }
  assert.match(wrong(loon, board(), project({ settings: { classes: [{ name: "Default", clearance: 0.05, track_width: 0.1 }, { name: "HV", clearance: 0.2, track_width: 0.2 }] } })), /default clearance 0.05/);
});

test("switched-off checks and hidden violations are wrong until they're signed", () => {
  const off = project({ design: { rule_severities: { hole_to_hole: "ignore", shorting_items: "ignore", silk_overlap: "ignore", clearance: "warning" } } });
  const sign = { by: "name", why: "reason" };
  assert.match(wrong(loon, board(), off), /^checks switched off: shorting_items, hole_to_hole$/);
  const r = compare(loon, board(), off, {}, "", { ignored: { hole_to_hole: sign, shorting_items: sign } });
  assert.deepEqual(r.wrong, ["checks switched off: shorting_items"]);
  assert.match(r.notes.join("\n"), /hole_to_hole is switched off, name: reason\nonly a warning.*: clearance$/);
  const hidden = project({ design: { drc_exclusions: ["x"] } });
  assert.match(wrong(loon, board(), hidden), /1 single violations are hidden/);
  assert.match(wrong(loon, board(), hidden, {}, "", { excluded: { ...sign, count: 2 } }), /1 single violations are hidden/);
  assert.equal(wrong(loon, board(), hidden, {}, "", { excluded: { ...sign, count: 1 } }), "");
});

test("the board's own DRC counts warnings and excluded ones like errors", () => {
  const drc = (type: string, n: number, more = {}, unconnected = 0) => ({ kicad_version: "10.0.9", violations: Array.from({ length: n }, () => ({ type, severity: "warning", items: [], ...more })), unconnected_items: Array(unconnected).fill({}) });
  const sign = (count: number) => ({ count, by: "name", why: "reason" });
  assert.deepEqual(readBoard(drc("silk_overlap", 3)).wrong, []);
  assert.deepEqual(readBoard(drc("hole_to_hole", 3)).wrong, ["on the board: 3 hole_to_hole (warning)"]);
  assert.deepEqual(readBoard(drc("clearance", 1, { excluded: true })).wrong, ["on the board: 1 clearance (excluded)"]);
  assert.deepEqual(readBoard(drc("clearance", 5), { found: { clearance: sign(5) } }).wrong, []);
  assert.match(readBoard(drc("clearance", 6), { found: { clearance: sign(5) } }).wrong.join(), /6 clearance .*signed for 5/);
  assert.match(readBoard(drc("clearance", 199), { found: { clearance: sign(199) } }).wrong.join(), /at least 199/);
  assert.match(readBoard(drc("clearance", 499), { found: { clearance: sign(499) } }).wrong.join(), /at least 499/);
  assert.deepEqual(readBoard(drc("clearance", 250), { found: { clearance: sign(250) } }).wrong, []);
  assert.match(readBoard(drc("shorting_items", 1), { found: { shorting_items: sign(1) } }).wrong.join(), /1 shorting_items/);
  assert.match(readBoard(drc("x", 0, {}, 2)).wrong.join(), /2 unconnected_items/);
});

test("a net at 30 V or more in no class is wrong, one in a class or below isn't", () => {
  const v = (fault: number) => ({ high: fault, fault });
  assert.match(wrong(loon, board("", ["VIN", "P1_OUT", "P1_BST", "GND"]), project(), { P1_BST: v(62), VIN: v(58), GND: v(0) }), /in no class in the Loon: P1_BST 62 V$/m);
  assert.equal(wrong(loon, board("", ["VIN", "P1_OUT", "P1_BST"]), project(), { P1_BST: v(29) }), "");
});

test("no voltage and no class is open, and so is a distance nobody signed", () => {
  const v = (fault: number) => ({ high: fault, fault });
  const open = (volts?: Parameters<typeof compare>[3], d?: NonNullable<Parameters<typeof compare>[5]>["distances"]) => compare(loon, board(), project(), volts, "", { distances: d }).open.join("\n");
  assert.match(open(), /^no voltages/);
  // Ground is what voltages are measured against, so it needs none. Any other net does.
  const more = compare(loon, board("", ["VIN", "P1_OUT", "GND", "SDA"]), project(), { VIN: v(58), P1_OUT: v(58) }, "", {}).open.join("\n");
  assert.match(more, /no class and no voltage, so not checked: SDA$/m);
  const volts = { VIN: v(58), P1_OUT: v(58) };
  assert.match(open(volts), /^class HV: 0.2 mm for 58 V: nobody has written why/);
  const signed = { clearance: 0.2, upTo: 60, by: "name", why: "standard" };
  assert.equal(open(volts, { HV: signed }), "");
  assert.match(open(volts, { HV: { ...signed, by: "" } }), /isn't signed/);
  assert.match(open(volts, { HV: { ...signed, upTo: 50 } }), /signed up to 50 V/);
  assert.match(open(volts, { HV: { ...signed, clearance: 0.3 } }), /signed for 0.3 mm/);
  // Under the rule it stays wrong, signed or not.
  assert.match(wrong(loon, board(), project(), volts, "", { distances: { HV: signed } }), /class HV: 0.2 mm for 58 V, the rule for outer layers is 0.3 mm/);
  const wide = { ...loon, classRules: [cls("HV", 0.3)] };
  assert.equal(wrong(wide, board(), project({ settings: { classes: [{ name: "Default", clearance: 0.1, track_width: 0.1 }, { name: "HV", clearance: 0.3, track_width: 0.2 }] } }), volts), "");
});

test("own rules: one that switches a distance off is wrong, one that allows less is open", () => {
  const dru = (rule: string) => compare(loon, board(), project(), {}, `(version 1) ${rule}`);
  const fine = dru('(rule "via A 1.5 2.5" (severity ignore) (constraint disallow via)) (rule "bus side" (constraint clearance (min 1.4mm)))');
  assert.deepEqual(fine.wrong, []);
  assert.match(fine.notes.join(), /2 own rules.*via A; bus side/);
  assert.ok(!fine.open.some((o) => o.includes("kicad_dru")));
  assert.match(dru('(rule "x" (severity ignore) (constraint clearance (min 1mm)))').wrong.join(), /switches a distance off: x/);
  assert.match(dru('(rule "x" (constraint clearance (min 0.1mm)))').open.join(), /allows less.*: x/);
  const read = compare(loon, board(), project(), {}, '(version 1) (rule "x" (constraint clearance (min 0.1mm)))', { less: { x: { by: "name", why: "inner layers" } } });
  assert.ok(!read.open.some((o) => o.includes("allows less")));
  assert.match(read.notes.join(), /allows less in "x", name: inner layers/);
});

test("a rule for one chip's pads is open when it's under the distance for bare pads, even over the class's", () => {
  const v = (fault: number) => ({ high: fault, fault });
  const wide = { ...loon, classRules: [cls("HV", 0.3)] };
  const open = (min: string, volts: Record<string, { high: number; fault: number }>, signed = {}, kind = "clearance") =>
    compare(wide, board(), project(), volts, `(version 1) (rule "U3 pads" (condition "A.Reference == 'U3'") (constraint ${kind} (min ${min})))`, signed).open.filter((o) => o.includes("kicad_dru")).join();
  assert.match(open("0.35mm", { VIN: v(58) }), /allows less than 0.5 mm.*: U3 pads/);
  assert.match(open("0.4mm", { VIN: v(58) }), /U3 pads/);
  assert.equal(open("0.5mm", { VIN: v(58) }), "");
  assert.match(open("0.35mm", { VIN: v(48) }), /allows less than 0.4 mm.*: U3 pads/);
  assert.equal(open("0.4mm", { VIN: v(48) }), "");
  assert.equal(open("0.35mm", { VIN: v(5) }), "");
  assert.match(open("0.35mm", { VIN: v(58) }, {}, "physical_clearance"), /U3 pads/);
  assert.match(open("14mil", { VIN: v(58) }), /U3 pads/);
  assert.equal(open("20mil", { VIN: v(58) }), "");
  assert.equal(open("0.35mm", { VIN: v(58) }, { less: { "U3 pads": { by: "name", why: "rating and land" } } }), "");
});

test("the proof: every class net gets a gap that's too narrow and one that isn't", () => {
  const [{ text, pairs, limits: sizes }] = proofBoards(loon, board('(footprint "x" (pad "1" (net 1 "VIN")))', ["VIN", "P1_OUT", "GND", "SDA"]));
  assert.ok(!text.includes("footprint"));
  assert.deepEqual(pairs.filter((p) => p.tooClose).map((p) => [p.name, p.net]), [["Default", "SDA"], ["HV", "VIN"], ["HV", "P1_OUT"]]);
  const split = proofBoards(loon, board("", ["VIN", "P1_OUT", "GND", "SDA"]), 2);
  assert.deepEqual(split.map((b) => b.pairs.length), [4, 2]);
  assert.equal(new Set(split.flatMap((b) => b.pairs.flatMap((p) => p.ids))).size, 12);
  const drc = (hits: typeof pairs, kicad_version = "10.0.9") => ({ kicad_version, violations: hits.map((p) => ({ type: "clearance", severity: "error", items: p.ids.map((uuid) => ({ uuid })) })) });
  const narrow = pairs.filter((p) => p.tooClose);
  assert.deepEqual(readProof(pairs, drc(narrow)), { failed: [], proven: ["Default on 1 nets", "HV on 2 nets"], limits: [] });
  assert.match(readProof(pairs, drc(narrow.slice(0, 2))).failed.join(), /^class HV, P1_OUT: a gap of 0.18 mm isn't reported/);
  assert.match(readProof(pairs, drc(pairs)).failed.join(), /is reported, though/);
  assert.deepEqual(sizes.map((l) => l.type), ["track_width", "drill_out_of_range", "annular_width", "hole_to_hole", "copper_edge_clearance"]);
  assert.equal(readProof(pairs, drc(narrow), sizes).failed.length, 5);
  const all = { ...drc(narrow), violations: [...drc(narrow).violations, ...sizes.map((l) => ({ type: l.type, severity: "warning", items: l.ids.map((uuid) => ({ uuid })) }))] };
  assert.deepEqual(readProof(pairs, all, sizes).failed, []);
  assert.match(readProof(pairs, drc(narrow, "9.0.3")).failed.join(), /KiCad 9.0.3/);
});

test("tracks narrower than their class are wrong, KiCad doesn't report them", () => {
  const track = (net: number, width: number, x1: number, x2: number, y = 0) => `(segment (start ${x1} ${y}) (end ${x2} ${y}) (width ${width}) (layer "F.Cu") (net ${net}))`;
  const pcb = (copper: string) => board(copper);
  assert.deepEqual(widths(loon, pcb(track(1, 0.2, 0, 5) + track(3, 0.1, 0, 5))), { wrong: [], open: [], notes: [] });
  const narrow = pcb(track(1, 0.2, 0, 5) + track(1, 0.1, 5, 7) + track(1, 0.12, 7, 8) + track(1, 0.1, 20, 21));
  assert.deepEqual(widths(loon, narrow).wrong, ["VIN, class HV 0.2 mm: down to 0.1 mm, 4.0 of 9.0 mm of its tracks too narrow, longest piece 3.0 mm"]);
  const sign = { narrowest: 0.1, length: 4, by: "name", why: "at a pad" };
  assert.equal(widths(loon, narrow, { necks: { VIN: sign } }).notes.length, 1);
  assert.match(widths(loon, narrow, { necks: { VIN: { ...sign, length: 3 } } }).wrong.join(), /doesn't cover/);
  assert.match(widths(loon, narrow, { necks: { VIN: { ...sign, narrowest: 0.12 } } }).wrong.join(), /doesn't cover/);
  assert.equal(widths(loon, narrow, { necks: { VIN: { ...sign, by: "" } } }).wrong.length, 1);
  const zone = (kind: string) => `(zone (net 1) (net_name "VIN") (layer "F.Cu") (${kind} (pts (xy 0 0) (xy 10 0) (xy 10 10) (xy 0 10))))`;
  assert.match(widths(loon, pcb(track(1, 0.1, 0, 5) + zone("polygon"))).open.join(), /100 mm² .*not all are filled/);
  const poured = pcb(track(1, 0.1, 0, 5) + zone("filled_polygon"));
  const r = widths(loon, poured);
  assert.deepEqual([r.wrong.length, r.open.length], [0, 1]);
  assert.match(r.open[0], /mostly in copper areas, 100 mm²/);
});

test("an arc has its real length, and nets by name are read too", () => {
  const pcb = '(kicad_pcb (net_class "Default" "" (clearance 0.1)) (arc (start 1 0) (mid 0 1) (end -1 0) (width 0.1) (layer "F.Cu") (net "VIN")))';
  assert.match(widths(loon, pcb).wrong.join(), /3\.1 of 3\.1 mm/);
  const long = '(kicad_pcb (arc (start 1 0) (mid -1 0) (end 0 -1) (width 0.1) (layer "F.Cu") (net "VIN")))';
  assert.match(widths(loon, long).wrong.join(), /4\.7 of 4\.7 mm/);
});

test("a forgotten net shows up on the parts it shares with the high-voltage side", () => {
  const v = (fault: number) => ({ high: fault, fault });
  const pins = { VIN: ["R1.1", "J2.1"], SENSE: ["R1.2"], CABLE: ["J2.2"], GND: ["C1.2"] };
  const run = (volts: Parameters<typeof compare>[3]) => compare(loon, board("", ["VIN", "P1_OUT", "SENSE", "CABLE", "GND"]), project(), volts, "", {}, pins);
  const r = run({ VIN: v(58) });
  assert.match(r.open.join("\n"), /but without a voltage: P1_OUT\nno voltage, but on a part with a high-voltage net: SENSE \(R1\)\nno class and no voltage, so not checked: CABLE$/m);
  assert.ok(!run({ VIN: v(58), SENSE: v(3) }).open.some((o) => o.includes("on a part with")));
  assert.match(run({ VIN: v(58), OLD: v(5) }).wrong.join(), /has a voltage, but isn't on the board: OLD/);
  assert.match(run({ VIN: v(58), P1_OUT: v(12) }).notes.join(), /under 30 V: P1_OUT/);
});

test("old limits in the board's setup are wrong: KiCad then ignores the project's", () => {
  assert.match(wrong(loon, board("(setup (pad_to_mask_clearance 0) (trace_min 0.09) (hole_to_hole_min 0.15))"), project()), /own smallest sizes.*: trace_min 0.09, hole_to_hole_min 0.15$/);
  assert.equal(wrong(loon, board("(setup (pad_to_mask_clearance 0))"), project()), "");
});

test("bare pads of a high-voltage net are tried too, 0.5 mm over 50 V and 0.4 below", () => {
  const v = (fault: number) => ({ high: fault, fault });
  const [{ text, pairs }] = proofBoards(loon, board("", ["VIN", "P1_OUT", "GND", "SDA"]), 90, { VIN: v(58), P1_OUT: v(48), SDA: v(3) });
  const pads = pairs.filter((p) => p.pads);
  assert.deepEqual(pads.map((p) => [p.net, p.clearance]), [["VIN", 0.5], ["P1_OUT", 0.4]]);
  assert.equal(text.match(/proof:pads/g)?.length, 2);
  assert.equal(new Set(pairs.flatMap((p) => p.ids)).size, pairs.length * 2);
  const found = pairs.filter((p) => p.tooClose && p.net !== "VIN" || (p.tooClose && !p.pads));
  const drc = { kicad_version: "10.0.9", violations: found.map((p) => ({ type: "clearance", severity: "error", items: p.ids.map((uuid) => ({ uuid })) })) };
  assert.deepEqual(readProof(pairs, drc).failed, ["VIN: bare pads 0.48 mm apart aren't reported, the rule is 0.5 mm"]);
});

test("a net's number on a track isn't a second net", () => {
  const track = '(segment (start 0 0) (end 5 0) (width 0.2) (layer "F.Cu") (net 3))';
  assert.deepEqual(compare(loon, board(track), project()).classes.map((c) => c.nets), [["GND"], ["VIN", "P1_OUT"]]);
  assert.deepEqual(compare(loon, '(kicad_pcb (segment (net "GND")) (segment (net "VIN")) (segment (net "P1_OUT")))', project()).classes.map((c) => c.nets), [["GND"], ["VIN", "P1_OUT"]]);
});
