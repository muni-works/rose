// Checks that every connection arrives on the board: each pin with a net in the Loon ends on a pad with exactly that net in the KiCad
// file. Pads without a net, and nets that reach only one pin, need a written reason. DRC can't see any of this, because it only knows
// the board it is given.
//
//   vcad export board.loon board.vcad --no-cache
//   node shared/net-check/nets.ts board.vcad board.kicad_pcb [--read FILE] [--json]
//
// Exit 0: every connection arrives and every open pin has a reason. 1: something is wrong or has no reason. 64: nothing compared.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { parseSexp } from "../copper-check/copper.ts";

type Sexp = string | Sexp[];
type Pin = { number: string; name?: string; pin_type?: string };
export type Schematic = { components: { ref: string; value: string; pins: Pin[]; properties?: { lib_id?: string } }[]; nets: Record<string, string[]> };
/** A person's reason for open pins or a net on one pin. `ends` is the text the check printed; the reason is void when it changes. */
export type Reading = { ends: string; by: string; why: string };
export type Row = { name: string; status: "wrong" | "open" | "reason"; ends: string; why: string };

const lists = (s: Sexp, name: string) => (s as Sexp[]).filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name);
/** KiCad 9 writes (net 5 "VIN"), KiCad 10 (net "VIN"). Its own names for lonely pads aren't nets. */
const netOf = (pad: Sexp) => {
  const net = (lists(pad, "net")[0]?.at(-1) as string | undefined) ?? "";
  return net.startsWith("unconnected-(") ? "" : net;
};
const FLAG = /(^|:)PWR_FLAG$/;

export const check = (sch: Schematic, boardText: string, readings: Record<string, Reading> = {}) => {
  const rows: Row[] = [];
  const wrong = (name: string, ends: string) => rows.push({ name, status: "wrong", ends, why: "" });
  const flags = new Set(sch.components.filter((c) => FLAG.test(c.properties?.lib_id ?? "")).map((c) => c.ref));
  const refOf = (pin: string) => pin.slice(0, pin.lastIndexOf("."));

  const want = new Map<string, string>();
  const single: [string, string][] = [];
  for (const [net, all] of Object.entries(sch.nets)) {
    const pins = [...new Set(all.filter((p) => !flags.has(refOf(p))))];
    if (pins.length === 1) single.push([net, pins[0]]);
    for (const pin of pins) {
      if (want.has(pin)) wrong(pin, `on two nets in the Loon, ${want.get(pin)} and ${net}`);
      want.set(pin, net);
    }
  }

  const board = new Map<string, Map<string, Set<string>>>();
  for (const f of lists((parseSexp(boardText)[0] as Sexp[]) ?? [], "footprint")) {
    const ref = (lists(f, "property").find((p) => p[1] === "Reference")?.[2] as string) ?? "?";
    if (board.has(ref)) wrong(ref, "twice on the board");
    const pads = board.get(ref) ?? new Map<string, Set<string>>();
    for (const pad of lists(f, "pad")) {
      const copper = ((lists(pad, "layers")[0] ?? []) as string[]).some((l) => /\.Cu$/.test(l));
      if (copper && pad[1] !== "" && pad[2] !== "np_thru_hole") pads.set(pad[1] as string, (pads.get(pad[1] as string) ?? new Set()).add(netOf(pad)));
      else if (netOf(pad)) wrong(`${ref}.${pad[1]}`, `${netOf(pad)} on a pad without a number or copper`);
    }
    board.set(ref, pads);
  }

  let right = 0;
  let parts = 0;
  const known = new Map(sch.components.map((c) => [c.ref, c]));
  for (const { ref } of sch.components) if (!flags.has(ref)) board.has(ref) ? parts++ : wrong(ref, "in the Loon, not on the board");
  for (const [pin, net] of want) {
    const ref = refOf(pin);
    const pads = board.get(ref);
    if (!pads) {
      if (!known.has(ref)) wrong(pin, `${net} in the Loon, but the Loon has no such part`);
      continue;
    }
    const got = pads.get(pin.slice(ref.length + 1));
    if (!got) wrong(pin, `${net} in the Loon, but the part has no pad with that number`);
    else if (got.size > 1 || !got.has(net)) wrong(pin, `${net} in the Loon, ${[...got].map((n) => n || "no net").join(" and ")} on the board`);
    else right++;
  }

  const reason = (name: string, ends: string) => {
    const r = readings[name];
    const valid = r?.ends === ends && r.by?.trim() && r.why?.trim();
    rows.push({ name, status: valid ? "reason" : "open", ends, why: valid ? `${r.why} (${r.by})` : r ? "its reason is incomplete, or the pins have changed since" : "no reason written" });
  };
  let unused = 0;
  for (const [ref, pads] of board) {
    const open: string[] = [];
    for (const [number, nets] of pads) {
      if (want.has(`${ref}.${number}`)) continue;
      const nameless = [...nets].filter(Boolean);
      const pin = known.get(ref)?.pins.find((p) => p.number === number);
      if (nameless.length) wrong(`${ref}.${number}`, `no net in the Loon, ${nameless.join(" and ")} on the board`);
      else if (/^no_?connect$/i.test(pin?.pin_type ?? "")) unused++;
      else open.push(pin?.name && pin.name !== number ? `${number} (${pin.name})` : number);
    }
    if (!open.length) continue;
    // A part of which nothing is connected is never just "an open pin".
    const none = ![...pads.keys()].some((n) => want.has(`${ref}.${n}`));
    reason(ref, `${none ? "no pin has a net" : "without a net"}: ${open.sort((a, b) => a.localeCompare(b, "en", { numeric: true })).join(", ")}`);
  }
  for (const [net, pin] of single) reason(net, `only on ${pin}`);
  const used = new Set(rows.map((r) => r.name));
  return { rows, right, pins: want.size, parts, flags: flags.size, unused, stale: Object.keys(readings).filter((k) => !used.has(k)) };
};

const main = (argv: string[]) => {
  const reads = argv.filter((_, i) => argv[i - 1] === "--read");
  const unknown = argv.filter((a, i) => (a.startsWith("--") && !["--read", "--json"].includes(a)) || (a === "--read" && (argv[i + 1] ?? "--").startsWith("--")));
  const files = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--read");
  if (files.length !== 2 || unknown.length || reads.length > 1) {
    if (unknown.length) console.error(`${unknown.join(", ")}: no such option, or nothing after it`);
    console.error("usage: node nets.ts board.vcad board.kicad_pcb [--read FILE] [--json]");
    return 64;
  }
  const sch = JSON.parse(readFileSync(files[0], "utf8")).schematic as Schematic | undefined;
  const result = sch && check(sch, readFileSync(files[1], "utf8"), reads[0] ? JSON.parse(readFileSync(reads[0], "utf8")) : {});
  if (!result?.pins || !result.parts) {
    console.error("one of the files has no nets or parts in it, or they have no part in common, so nothing was compared");
    return 64;
  }
  const of = (s: Row["status"]) => result.rows.filter((r) => r.status === s);
  if (argv.includes("--json")) console.log(JSON.stringify(result, null, 1));
  else {
    for (const r of of("wrong")) console.log(`WRONG   ${r.name}: ${r.ends}`);
    for (const r of of("open")) console.log(`OPEN    ${r.name}: ${r.ends}  [${r.why}]`);
    for (const r of of("reason")) console.log(`reason  ${r.name}: ${r.ends}  [${r.why}]`);
    console.log(`\nConnections: ${result.right} of ${result.pins} pins with a net in the Loon have it on the board, in ${result.parts} parts`);
    console.log(`Findings: ${of("wrong").length} wrong, ${of("open").length} without a reason, ${of("reason").length} with one. Only the last count as a pass`);
    console.log(`Left out: ${result.flags} power flags, ${result.unused} pins that the symbol itself calls "not connected"`);
    if (result.stale.length) console.log(`Reasons that fit nothing any more: ${result.stale.join(", ")}`);
    console.log("Not covered: whether the net in the Loon is the right one (pin check), and whether the pads are joined by copper (DRC)");
  }
  return of("wrong").length || of("open").length ? 1 : 0;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
