import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { check, library } from "./pads.ts";

// A made-up footprint: 1 and 2 have copper offset from the hole, 3 is chamfered, 4 is drawn from pieces.
const SOURCE = `(footprint "odd" (version 20241229) (generator "hand") (layer "F.Cu")
  (fp_line (start 0 5) (end 3 6) (stroke (width 0.4) (type solid)) (layer "F.Cu"))
  (fp_arc (start 5 5) (mid 6 5.5) (end 7 5) (stroke (width 0.3) (type solid)) (layer "F.Mask"))
  (pad "1" thru_hole rect (at 0 0) (size 3 1.5) (drill 0.8 (offset 0.7 0.2)) (layers "*.Cu" "*.Mask"))
  (pad "2" thru_hole oval (at 5 0 30) (size 2.4 1.6) (drill oval 1.2 0.8 (offset 0.3 -0.1)) (layers "*.Cu" "*.Mask"))
  (pad "3" smd roundrect (at 0 3 45) (size 2 1) (layers "F.Cu" "F.Mask" "F.Paste") (roundrect_rratio 0.1) (chamfer_ratio 0.3) (chamfer top_left bottom_right) (solder_mask_margin 0.07))
  (pad "4" smd custom (at 4 3 20) (size 0.6 0.6) (layers "F.Cu" "F.Mask") (options (clearance outline) (anchor circle)) (primitives (gr_poly (pts (xy 0 0) (xy 2 0.2) (xy 1 1.1)) (width 0.1) (fill yes)) (gr_arc (start 0 0) (mid 0.5 -0.5) (end 1 0) (width 0.2)) (gr_line (start 0 0) (end -1 0) (width 0.2)) (gr_circle (center -1 0) (end -0.8 0) (width 0) (fill yes))))
  (pad "5" smd trapezoid (at 8 3) (size 2 1) (rect_delta 0 0.4) (layers "F.Cu" "F.Paste"))
  (pad "" np_thru_hole circle (at 8 0) (size 1.1 1.1) (drill 1.1) (layers "*.Cu" "*.Mask")))`;

// The same footprint placed by KiCad 10.0.9 itself (pcbnew), at 30 degrees on the front and at 200 on the back. Not computed by this check.
const FRONT = `(footprint "t:odd" (layer "F.Cu") (at 50 20 30) (property "Reference" "U2" (at 0 0 30))
  (fp_line (start 0 5) (end 3 6) (stroke (width 0.4) (type solid)) (layer "F.Cu"))
  (fp_arc (start 7 5) (mid 5.999999 5.5) (end 5 5) (stroke (width 0.3) (type solid)) (layer "F.Mask"))
  (pad "" np_thru_hole circle (at 8 0 30) (size 1.1 1.1) (drill 1.1) (layers "*.Cu" "*.Mask"))
  (pad "1" thru_hole rect (at 0 0 30) (size 3 1.5) (drill 0.8 (offset 0.7 0.2)) (layers "*.Cu" "*.Mask") (remove_unused_layers no))
  (pad "2" thru_hole oval (at 5 0 60) (size 2.4 1.6) (drill oval 1.2 0.8 (offset 0.3 -0.1)) (layers "*.Cu" "*.Mask") (remove_unused_layers no))
  (pad "3" smd roundrect (at 0 3 75) (size 2 1) (layers "F.Cu" "F.Mask" "F.Paste") (roundrect_rratio 0.1) (chamfer_ratio 0.3) (chamfer top_left bottom_right) (solder_mask_margin 0.07))
  (pad "4" smd custom (at 4 3 50) (size 0.6 0.6) (layers "F.Cu" "F.Mask") (options (clearance outline) (anchor circle)) (primitives (gr_poly (pts (xy 0 0) (xy 2 0.2) (xy 1 1.1)) (width 0.1) (fill yes)) (gr_arc (start 0 0) (mid 0.5 -0.5) (end 1 0) (width 0.2)) (gr_line (start 0 0) (end -1 0) (width 0.2)) (gr_circle (center -1 0) (end -0.8 0) (width 0) (fill yes))))
  (pad "5" smd trapezoid (at 8 3 30) (size 2 1) (rect_delta 0 0.4) (layers "F.Cu" "F.Paste")))`;
const BACK = `(footprint "t:odd" (layer "B.Cu") (at 110 20 -160) (property "Reference" "U4" (at 0 0 20))
  (fp_line (start 0 -5) (end 3 -6) (stroke (width 0.4) (type solid)) (layer "B.Cu"))
  (fp_arc (start 5 -5) (mid 6 -5.5) (end 7 -5) (stroke (width 0.3) (type solid)) (layer "B.Mask"))
  (pad "" np_thru_hole circle (at 8 0 200) (size 1.1 1.1) (drill 1.1) (layers "*.Cu" "*.Mask"))
  (pad "1" thru_hole rect (at 0 0 200) (size 3 1.5) (drill 0.8 (offset 0.7 -0.2)) (layers "*.Cu" "*.Mask") (remove_unused_layers no))
  (pad "2" thru_hole oval (at 5 0 170) (size 2.4 1.6) (drill oval 1.2 0.8 (offset 0.3 0.1)) (layers "*.Cu" "*.Mask") (remove_unused_layers no))
  (pad "3" smd roundrect (at 0 -3 155) (size 2 1) (layers "B.Cu" "B.Mask" "B.Paste") (roundrect_rratio 0.1) (chamfer_ratio 0.3) (chamfer top_right bottom_left) (solder_mask_margin 0.07))
  (pad "4" smd custom (at 4 -3 180) (size 0.6 0.6) (layers "B.Cu" "B.Mask") (options (clearance outline) (anchor circle)) (primitives (gr_poly (pts (xy 0 0) (xy 2 -0.2) (xy 1 -1.1)) (width 0.1) (fill yes)) (gr_arc (start 1 0) (mid 0.5 0.5) (end 0 0) (width 0.2)) (gr_line (start 0 0) (end -1 0) (width 0.2)) (gr_circle (center -1 0) (end -0.8 0) (width 0) (fill yes))))
  (pad "5" smd trapezoid (at 8 -3 200) (size 2 1) (rect_delta 0 -0.4) (layers "B.Cu" "B.Paste")))`;

const run = (parts: string, source = SOURCE) => check(`(kicad_pcb (setup (pad_to_mask_clearance 0)) ${parts})`, () => ({ text: source })).rows;
/** Changes the board and returns what the check says, as "pad status: why". */
const after = (part: string, from: string, to: string) => {
  assert.ok(part.includes(from), `${from} isn't in the board`);
  return run(part.replace(from, to)).map((r) => `${r.pad} ${r.status}: ${r.why}`);
};
const one = (rows: string[], pattern: RegExp) => {
  assert.equal(rows.length, 1, rows.join("\n"));
  assert.match(rows[0], pattern);
};

test("a board made by KiCad matches, turned and on the back", () => assert.deepEqual(run(FRONT + BACK), []));

test("MUST FAIL: the copper of an offset pad is drawn around its hole", () => {
  one(after(FRONT, "(drill 0.8 (offset 0.7 0.2))", "(drill 0.8)"), /^1 wrong: copper .*middle at 0,0, source .*middle at 0.7,0.2$/);
  one(after(BACK, "(drill oval 1.2 0.8 (offset 0.3 0.1))", "(drill oval 1.2 0.8)"), /^2 wrong: copper/);
});
test("MUST FAIL: the hole of an offset pad is moved to the middle of its copper", () =>
  one(after(FRONT, "(at 0 0 30) (size 3 1.5) (drill 0.8 (offset 0.7 0.2))", "(at 0.7 0.2 30) (size 3 1.5) (drill 0.8)"), /^1 wrong: hole 0.8x0.8 at 0.7,0.2, source 0.8x0.8 at 0,0$/));
test("MUST FAIL: an offset that isn't mirrored on the back", () => one(after(BACK, "(offset 0.7 -0.2)", "(offset 0.7 0.2)"), /^1 wrong: copper/));

test("MUST FAIL: a drawn pad has lost a piece", () => {
  for (const piece of ["(gr_line (start 0 0) (end -1 0) (width 0.2))", "(gr_circle (center -1 0) (end -0.8 0) (width 0) (fill yes))", "(gr_arc (start 0 0) (mid 0.5 -0.5) (end 1 0) (width 0.2))", "(gr_poly (pts (xy 0 0) (xy 2 0.2) (xy 1 1.1)) (width 0.1) (fill yes))"])
    one(after(FRONT, piece, ""), /^4 wrong: copper/);
});
test("MUST FAIL: only the anchor of a drawn pad is left", () => {
  const from = FRONT.indexOf('(pad "4"');
  const to = FRONT.indexOf('(pad "5"');
  one(run(FRONT.slice(0, from) + '(pad "4" smd circle (at 4 3 50) (size 0.6 0.6) (layers "F.Cu" "F.Mask"))' + FRONT.slice(to)).map((r) => `${r.pad} ${r.status}: ${r.why}`), /^4 wrong: copper circle 0.6x0.6/);
});
test("a piece with another width, corner or fill is wrong", () => {
  one(after(FRONT, "(end -1 0) (width 0.2)", "(end -1 0) (width 0.1)"), /^4 wrong/);
  one(after(FRONT, "(xy 1 1.1)", "(xy 1 1.2)"), /^4 wrong/);
  one(after(FRONT, "(width 0.1) (fill yes)", "(width 0.1) (fill none)"), /^4 wrong/);
});
test("copper or mask drawn in the footprint itself is compared too", () => {
  one(after(FRONT, '(fp_line (start 0 5) (end 3 6) (stroke (width 0.4) (type solid)) (layer "F.Cu"))', ""), /^drawn wrong: path on F.Cu .*not on the board/);
  one(after(BACK, '(fp_arc (start 5 -5) (mid 6 -5.5) (end 7 -5) (stroke (width 0.3) (type solid)) (layer "B.Mask"))', ""), /^drawn wrong: path on B.Mask/);
  one(after(FRONT, '(pad "5"', '(fp_circle (center 1 1) (end 2 1) (width 0.1) (layer "F.Cu")) (pad "5"'), /^drawn wrong: ring on F.Cu .*not in the source/);
});

test("place, size, turn, hole, layers, mask and paste", () => {
  one(after(FRONT, "(at 0 3 75)", "(at 0 3.01 75)"), /^3 wrong/);
  one(after(FRONT, "(at 0 3 75)", "(at 0 3 45)"), /^3 wrong: copper .*turned 15.*source .*turned 45/);
  one(after(FRONT, "(size 2 1) (layers", "(size 2 0.99) (layers"), /^3 wrong/);
  one(after(FRONT, "(roundrect_rratio 0.1)", "(roundrect_rratio 0.25)"), /^3 wrong/);
  one(after(FRONT, "(chamfer top_left bottom_right)", "(chamfer top_left)"), /^3 wrong/);
  one(after(FRONT, "(rect_delta 0 0.4)", "(rect_delta 0 -0.4)"), /^5 wrong/);
  one(after(FRONT, "(drill 1.1)", "(drill 1)"), /^\(no number\) wrong: hole 1x1/);
  one(after(FRONT, "np_thru_hole", "thru_hole"), /^\(no number\) wrong: type/);
  one(after(FRONT, '"F.Cu" "F.Mask" "F.Paste"', '"F.Cu" "F.Paste"'), /^3 wrong: layers/);
  one(after(FRONT, "(solder_mask_margin 0.07)", ""), /^3 wrong: mask margin 0, source 0.07$/);
  one(after(FRONT, "(solder_mask_margin 0.07)", "(solder_mask_margin 0.07) (solder_paste_margin -0.1)"), /^3 wrong: paste/);
});
test("a pad may be turned by half a turn, or written with its sides swapped", () => {
  const rect = (at: string, size: string) => `(pad "1" smd rect (at ${at}) (size ${size}) (layers "F.Cu"))`;
  const source = `(footprint "r" (layer "F.Cu") ${rect("1 0", "2 1")})`;
  const board = (pad: string) => `(footprint "t:r" (layer "F.Cu") (at 5 5) ${pad})`;
  assert.deepEqual(run(board(rect("1 0 180", "2 1")), source), []);
  assert.deepEqual(run(board(rect("1 0 90", "1 2")), source), []);
  assert.equal(run(board(rect("1 0 90", "2 1")), source).length, 1);
});
test("a missing, extra or renumbered pad", () => {
  one(after(FRONT, '(pad "" np_thru_hole circle (at 8 0 30) (size 1.1 1.1) (drill 1.1) (layers "*.Cu" "*.Mask"))', ""), /not on the board/);
  assert.equal(after(FRONT, '(pad "1"', '(pad "9"').length, 2);
});
test("something the check can't read is never a pass", () => {
  one(after(FRONT, "(rect_delta 0 0.4)", "(rect_delta 0 0.4) (padstack (mode custom))"), /^5 not checked: can't read padstack$/);
  one(after(FRONT, '(pad "5"', '(fp_text user "A" (at 0 0) (layer "F.Cu")) (pad "5"'), /^drawn not checked: can't read fp_text on F.Cu$/);
});

const AREA = '(zone (net 0) (net_name "") (layer "F.Cu") (polygon (pts (xy 0 0) (xy 1 0) (xy 1 1))))';
const KEEPOUT = AREA.replace("(polygon", "(keepout (tracks not_allowed) (vias not_allowed) (pads allowed) (copperpour not_allowed) (footprints allowed)) (polygon");
const inside = (part: string, zone: string) => part.replace('(pad "5"', `${zone} (pad "5"`);
test("a copper area inside a footprint is never a pass, on either side or both", () => {
  for (const [board, source] of [[inside(FRONT, AREA), SOURCE], [FRONT, inside(SOURCE, AREA)], [inside(FRONT, AREA), inside(SOURCE, AREA)]])
    one(run(board, source).map((r) => `${r.pad} ${r.status}: ${r.why}`), /^area not checked: copper area inside the footprint/);
});
test("keepouts inside a footprint: the same number is a note, another number is wrong", () => {
  const both = check(`(kicad_pcb ${inside(FRONT, KEEPOUT)})`, () => ({ text: inside(SOURCE, KEEPOUT) }));
  assert.deepEqual([both.rows, both.keepouts], [[], ["t:odd"]]);
  one(run(FRONT, inside(SOURCE, KEEPOUT)).map((r) => `${r.pad} ${r.status}: ${r.why}`), /^keepout wrong: 0 on the board, 1 in the source$/);
  one(run(inside(FRONT, KEEPOUT)).map((r) => `${r.pad} ${r.status}: ${r.why}`), /^keepout wrong: 1 on the board, 0 in the source$/);
});

test("the footprint's name, place, side and turn come from the Loon", () => {
  const loon = (more = {}) => [{ ref: "U4", footprintName: "t:odd", position: { x: 110, y: 20 }, rotation: 160, front: false, ...more }];
  const rows = (parts: ReturnType<typeof loon>) => check(`(kicad_pcb ${BACK})`, () => ({ text: SOURCE }), parts).rows.map((r) => r.why);
  assert.deepEqual(rows(loon()), []);
  one(rows(loon({ rotation: 200 })), /^turned -160, Loon -200 /);
  one(rows(loon({ front: true })), /other side/);
  one(rows(loon({ position: { x: 110.1, y: 20 } })), /^at 110,20/);
  one(rows(loon({ footprintName: "t:even" })), /^footprint t:odd, Loon t:even$/);
  assert.equal(rows(loon({ ref: "U5" })).length, 2);
});

test("0, 90, 180 and 270 degrees, front and back: KiCad counts against the clock, the Loon with it", () => {
  const source = '(footprint "bar" (layer "F.Cu") (pad "1" smd rect (at 3 1 20) (size 2 0.4) (layers "F.Cu")))';
  for (const front of [true, false]) for (const angle of [0, 90, 180, 270]) {
    const [side, y, own] = front ? ["F", 1, 20] : ["B", -1, -20];
    const part = `(footprint "t:bar" (layer "${side}.Cu") (at 10 2 ${angle}) (property "Reference" "U9" (at 0 0)) (pad "1" smd rect (at 3 ${y} ${angle + own}) (size 2 0.4) (layers "${side}.Cu")))`;
    const rows = (rotation: number) => check(`(kicad_pcb ${part})`, () => ({ text: source }), [{ ref: "U9", footprintName: "t:bar", position: { x: 10, y: 2 }, rotation, front }]).rows.map((r) => r.why);
    assert.deepEqual(rows((360 - angle) % 360), [], `${side}, ${angle} degrees`);
    // The same number on both sides is the mistake this test is for. At 0 and 180 degrees it can't be seen.
    assert.equal(rows(angle).length, angle % 180 ? 1 : 0, `${side}, ${angle} degrees, counted the wrong way`);
  }
});

const dir = mkdtempSync(join(tmpdir(), "pads-"));
for (const [folder, text] of [["a", SOURCE], ["b", SOURCE], ["c", SOURCE.replace("(size 3 1.5)", "(size 3 1.6)")]]) {
  mkdirSync(join(dir, folder, "t.pretty"), { recursive: true });
  writeFileSync(join(dir, folder, "t.pretty", "odd.kicad_mod"), text);
}
test("a source that is missing, or there twice with different content, is a problem", () => {
  assert.ok("text" in library([join(dir, "a"), join(dir, "b")])("t:odd"));
  assert.match(JSON.stringify(library([join(dir, "a"), join(dir, "c")])("t:odd")), /different sources/);
  for (const name of ["t:even", "odd"]) assert.match(JSON.stringify(library([join(dir, "a")])(name)), /no source footprint found/);
});
test("exit codes", () => {
  const file = (name: string, text: string) => (writeFileSync(join(dir, name), text), join(dir, name));
  const status = (...args: string[]) => spawnSync(process.execPath, [fileURLToPath(new URL("pads.ts", import.meta.url)), ...args]).status;
  const from = ["--footprints", join(dir, "a")];
  assert.equal(status(file("good.kicad_pcb", `(kicad_pcb ${FRONT})`), ...from), 0);
  assert.equal(status(file("bad.kicad_pcb", `(kicad_pcb ${FRONT.replace("(offset 0.7 0.2)", "")})`), ...from), 1);
  assert.equal(status(file("nosource.kicad_pcb", `(kicad_pcb ${FRONT.replace("t:odd", "t:even")})`), ...from), 1);
  assert.equal(status(file("empty.kicad_pcb", "(kicad_pcb)"), ...from), 64);
  assert.equal(status(join(dir, "good.kicad_pcb")), 64);
});
