// Finds every footprint that isn't an unchanged KiCad 10.0.9 one, and checks that a named person has compared it with the maker's drawing.
// pads.ts can't see a footprint that is wrong at its source: it only compares the board with that source.
//
//   node shared/pad-check/lands.ts board.vcad|board.kicad_pcb --footprints DIR [--footprints DIR]... --kicad DIR [--json]
//
// The comparison is a file beside the footprint, NAME.land.json, tied to the footprint's hash. README.md has the format.
// Exit 0: every such footprint has a valid record that says it fits. 1: one is wrong or not checked. 64: nothing could be checked.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { parseSexp } from "../copper-check/copper.ts";

type Sexp = string | Sexp[];
type Use = { ref: string; lib: string };
type Files = { own: { path: string; text: string; record?: string }[]; stock?: string };
export type Row = { lib: string; refs: string[]; status: "fits" | "wrong" | "not checked"; why: string };

/** sha256 of `sha256sum` over all 15472 footprints of kicad/kicad:10.0.9, sorted by path. */
const KICAD = "72166bd72233c7d0b6ae1052d853a4107d5c43d02c0fc4397c43d5d4aae7e971";
const FITS = ["position", "size", "pin_numbers", "pin_1_mark"];
const TEXTS = ["part", "drawing", "drawn_by", "checked_by"];

const lists = (s: Sexp[], name: string) => s.filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name);
export const sha256 = (data: string | Uint8Array) => createHash("sha256").update(data).digest("hex");

/** Has a pad, or anything on copper, mask or paste. A keepout has none. */
const touchesBoard = (text: string) => {
  const tree = parseSexp(text)[0];
  if (!Array.isArray(tree) || !["footprint", "module"].includes(tree[0] as string)) return true;
  const onBoard = (s: Sexp): boolean => (Array.isArray(s) ? s.some(onBoard) : /\.(Cu|Mask|Paste)$/.test(s));
  return tree.slice(1).some((c) => Array.isArray(c) && c[0] !== "layer" && (c[0] === "pad" || (!(c[0] === "zone" && lists(c, "keepout").length) && onBoard(c))));
};

/** What is wrong with a record. Empty: it is valid and says the footprint fits. */
const judge = (record: string, footprint: string): Pick<Row, "status" | "why"> => {
  const no = (why: string) => ({ status: "not checked" as const, why });
  let r: Record<string, unknown>;
  try {
    r = JSON.parse(record);
  } catch {
    return no("its record isn't valid JSON");
  }
  if (!r || typeof r !== "object") return no("its record isn't valid JSON");
  if (r.footprint_sha256 !== sha256(footprint)) return no("the footprint has changed since it was compared, or the record is for another file");
  const text = (k: string) => (typeof r[k] === "string" ? (r[k] as string).trim() : "");
  const empty = TEXTS.filter((k) => !text(k));
  if (empty.length) return no(`its record has no ${empty.join(", ")}`);
  if (!/^\d{4}-\d\d-\d\d$/.test(text("date")) || Number.isNaN(Date.parse(text("date")))) return no("its record has no date as yyyy-mm-dd");
  if (text("drawn_by").toLowerCase() === text("checked_by").toLowerCase()) return no(`${text("checked_by")} drew it too. Somebody else has to compare it`);
  if (r.seen_from !== "top") return no('its record doesn\'t say "seen_from": "top"');
  const fits = (r.fits ?? {}) as Record<string, unknown>;
  const bad = FITS.filter((k) => fits[k] === false);
  if (bad.length) return { status: "wrong", why: `doesn't fit ${text("drawing")}: ${bad.join(", ")}` };
  const open = FITS.filter((k) => fits[k] !== true && !(k === "pin_1_mark" && /^not needed: \S/.test(String(fits[k]))));
  if (open.length) return no(`not compared: ${open.join(", ")}`);
  return { status: "fits", why: `${text("part")}, ${text("drawing")}, by ${text("checked_by")} on ${text("date")}` };
};

export const check = (uses: Use[], files: (lib: string) => Files) => {
  const refs = new Map<string, string[]>();
  for (const u of uses) refs.set(u.lib, [...(refs.get(u.lib) ?? []), u.ref]);
  const [rows, unchanged, bare]: [Row[], string[], string[]] = [[], [], []];
  for (const lib of [...refs.keys()].sort()) {
    const { own, stock } = files(lib);
    const row = (status: Row["status"], why: string) => rows.push({ lib, refs: refs.get(lib)!, status, why });
    const texts = new Set(own.map((o) => o.text));
    if (!own.length && stock === undefined) row("not checked", "no source footprint found, in KiCad 10.0.9 neither");
    else if (texts.size > 1) row("not checked", `different sources: ${own.map((o) => o.path).join(", ")}`);
    else if (!own.length || own[0].text === stock) unchanged.push(lib);
    else if (!touchesBoard(own[0].text)) bare.push(lib);
    else {
      const records = [...new Set(own.flatMap((o) => o.record ?? []))];
      if (records.length === 1) {
        const { status, why } = judge(records[0], own[0].text);
        row(status, why);
      } else row("not checked", records.length ? "different records for the same footprint" : `${stock === undefined ? "" : "differs from KiCad's own. "}no record beside it. Its sha256 is ${sha256(own[0].text)}`);
    }
  }
  return { rows, unchanged, bare };
};

/** The parts of a Loon export or of a KiCad board. */
export const uses = (text: string): Use[] => {
  if (text.trimStart().startsWith("{")) return ((JSON.parse(text).pcb?.footprints ?? []) as { ref: string; footprintName: string }[]).map((f) => ({ ref: f.ref, lib: f.footprintName }));
  return lists((parseSexp(text)[0] ?? []) as Sexp[], "footprint").map((f) => ({ ref: (lists(f, "property").find((p) => p[1] === "Reference")?.[2] as string) ?? "?", lib: f[1] as string }));
};

const finder = (dirs: string[], kicad: string) => (lib: string): Files => {
  const [name, ...rest] = lib.split(":");
  const file = (dir: string) => join(dir, `${name}.pretty`, `${rest.join(":")}.kicad_mod`);
  const read = (path: string) => (rest.length && existsSync(path) ? readFileSync(path, "utf8") : undefined);
  const own = dirs.map(file).flatMap((path) => {
    const text = read(path);
    return text === undefined ? [] : [{ path, text, record: read(path.replace(/\.kicad_mod$/, ".land.json")) }];
  });
  return { own, stock: read(file(kicad)) };
};

const libraryHash = (dir: string) => {
  const names = existsSync(dir) ? readdirSync(dir, { recursive: true, encoding: "utf8" }).filter((n) => n.endsWith(".kicad_mod")) : [];
  return sha256(names.sort().map((n) => `${sha256(readFileSync(join(dir, n)))}  ./${n}\n`).join(""));
};

const main = (argv: string[]) => {
  const valued = ["--footprints", "--kicad"];
  const after = (name: string) => argv.filter((_, i) => argv[i - 1] === name);
  const unknown = argv.filter((a, i) => (a.startsWith("--") && ![...valued, "--json"].includes(a)) || (valued.includes(a) && (argv[i + 1] ?? "--").startsWith("--")));
  const boards = argv.filter((a, i) => !a.startsWith("--") && !valued.includes(argv[i - 1]));
  if (boards.length !== 1 || unknown.length || after("--kicad").length !== 1) {
    if (unknown.length) console.error(`${unknown.join(", ")}: no such option, or nothing after it`);
    console.error("usage: node lands.ts board.vcad|board.kicad_pcb --footprints DIR [--footprints DIR]... --kicad DIR [--json]");
    return 64;
  }
  const [kicad] = after("--kicad");
  if (libraryHash(kicad) !== KICAD) {
    console.error(`${kicad} isn't the complete, unchanged footprint folder of KiCad 10.0.9`);
    return 64;
  }
  const parts = uses(readFileSync(boards[0], "utf8"));
  if (!parts.length) {
    console.error("no parts in that file, so nothing was checked");
    return 64;
  }
  const result = check(parts, finder(after("--footprints"), kicad));
  const count = (s: Row["status"]) => result.rows.filter((r) => r.status === s).length;
  if (argv.includes("--json")) console.log(JSON.stringify(result, null, 1));
  else {
    for (const s of ["wrong", "not checked", "fits"] as const)
      for (const r of result.rows.filter((x) => x.status === s)) console.log(`${s.toUpperCase().padEnd(12)}${r.lib}  (${r.refs.join(", ")})\n            ${r.why}`);
    console.log(`\nFootprints: ${result.unchanged.length} unchanged from KiCad 10.0.9, ${result.rows.length} others with pads or copper`);
    console.log(`Of those: ${count("fits")} fit, ${count("wrong")} wrong, ${count("not checked")} not checked. The last two block the order`);
    if (result.bare.length) console.log(`No pads, copper, mask or paste, so no record needed: ${result.bare.join(", ")}`);
    console.log("Not covered: whether an unchanged KiCad footprint is the right one for its part");
  }
  return count("wrong") + count("not checked") ? 1 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
