import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { check, sha256, uses } from "./lands.ts";

const PART = '(footprint "x" (layer "F.Cu") (pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu" "F.Mask")))';
const RECORD = {
  footprint_sha256: sha256(PART), part: "Maker ABC-1", drawing: "Maker 123/A, page 4", date: "2026-12-22", drawn_by: "one", checked_by: "two", seen_from: "top",
  fits: { position: true, size: true, pin_numbers: true, pin_1_mark: true } as Record<string, unknown>,
};
const run = (record?: unknown, text = PART, stock?: string) =>
  check([{ ref: "U1", lib: "t:x" }], () => ({ own: [{ path: "x", text, record: record === undefined ? undefined : typeof record === "string" ? record : JSON.stringify(record) }], stock }));
const says = (r: ReturnType<typeof run>, status: string, why: RegExp) => {
  assert.deepEqual(r.rows.map((x) => x.status), [status]);
  assert.match(r.rows[0].why, why);
};

test("a complete record fits, and names the drawing and the person", () => says(run(RECORD), "fits", /^Maker ABC-1, Maker 123\/A, page 4, by two on 2026-12-22$/));
test("no record: not checked, and it gives the hash", () => says(run(), "not checked", new RegExp(`no record.*${sha256(PART)}`)));
test("any change of the footprint makes the record invalid", () => says(run(RECORD, PART.replace("(size 1 1)", "(size 1 1.01)")), "not checked", /has changed/));
test("whoever drew it can't be the one who compared it", () => says(run({ ...RECORD, checked_by: "One " }), "not checked", /drew it too/));
test("a record that leaves something out isn't a pass", () => {
  for (const k of ["part", "drawing", "drawn_by", "checked_by"]) says(run({ ...RECORD, [k]: " " }), "not checked", new RegExp(`no ${k}`));
  for (const date of ["22 Dec", "2026-13-40", undefined]) says(run({ ...RECORD, date }), "not checked", /no date/);
  for (const seen_from of ["bottom", undefined]) says(run({ ...RECORD, seen_from }), "not checked", /seen_from/);
  for (const k of Object.keys(RECORD.fits)) for (const v of [undefined, "yes", 1]) says(run({ ...RECORD, fits: { ...RECORD.fits, [k]: v } }), "not checked", new RegExp(`not compared: ${k}`));
  says(run({ ...RECORD, fits: undefined }), "not checked", /position, size, pin_numbers, pin_1_mark/);
  for (const broken of ["{", "null", "3"]) says(run(broken), "not checked", /valid JSON/);
});
test("a comparison that found a mistake is wrong", () => says(run({ ...RECORD, fits: { ...RECORD.fits, position: false } }), "wrong", /doesn't fit Maker 123\/A, page 4: position/));
test("only the pin 1 mark may be not needed, with a reason", () => {
  const with_ = (k: string, v: string) => run({ ...RECORD, fits: { ...RECORD.fits, [k]: v } });
  says(with_("pin_1_mark", "not needed: two equal pads"), "fits", /./);
  says(with_("pin_1_mark", "not needed: "), "not checked", /pin_1_mark/);
  says(with_("size", "not needed: small"), "not checked", /size/);
});
test("an unchanged KiCad footprint needs no record, an edited copy does", () => {
  assert.deepEqual([run(undefined, PART, PART).rows, run(undefined, PART, PART).unchanged], [[], ["t:x"]]);
  says(run(undefined, PART, PART + "\n"), "not checked", /differs from KiCad's own/);
});
test("a footprint nobody has, or two different ones for one name", () => {
  says(check([{ ref: "U1", lib: "t:x" }], () => ({ own: [] })), "not checked", /no source/);
  says(check([{ ref: "U1", lib: "t:x" }], () => ({ own: [{ path: "a", text: PART }, { path: "b", text: PART + " " }] })), "not checked", /different sources: a, b/);
});
test("art and keepouts need no record. Copper, mask or paste without a pad does", () => {
  const foot = (inside: string) => run(undefined, `(footprint "x" (layer "F.Cu") ${inside})`);
  for (const inside of ['(fp_line (start 0 0) (end 1 1) (layer "F.SilkS"))', '(zone (layers "F.Cu" "B.Cu") (keepout (tracks not_allowed)) (polygon (pts (xy 0 0))))']) assert.deepEqual([foot(inside).rows, foot(inside).bare], [[], ["t:x"]]);
  for (const inside of ['(fp_line (start 0 0) (end 1 1) (layer "F.Mask"))', '(zone (layer "F.Cu") (polygon (pts (xy 0 0))))', '(fp_poly (pts (xy 0 0)) (layer "B.Paste"))', '(pad "" np_thru_hole circle (at 0 0) (size 3 3) (drill 3))']) says(foot(inside), "not checked", /no record/);
});
test("reads the parts of a Loon export and of a KiCad board", () => {
  const want = [{ ref: "U1", lib: "t:x" }];
  assert.deepEqual(uses(JSON.stringify({ pcb: { footprints: [{ ref: "U1", footprintName: "t:x" }] } })), want);
  assert.deepEqual(uses('(kicad_pcb (footprint "t:x" (layer "F.Cu") (property "Value" "A") (property "Reference" "U1")))'), want);
});
test("a folder that isn't KiCad 10.0.9's own stops the check", () => {
  const dir = mkdtempSync(join(tmpdir(), "lands-"));
  writeFileSync(join(dir, "b.vcad"), JSON.stringify({ pcb: { footprints: [{ ref: "U1", footprintName: "t:x" }] } }));
  const r = spawnSync(process.execPath, [fileURLToPath(new URL("lands.ts", import.meta.url)), join(dir, "b.vcad"), "--kicad", dir], { encoding: "utf8" });
  assert.equal(r.status, 64);
  assert.match(r.stderr, /isn't the complete, unchanged footprint folder/);
});
