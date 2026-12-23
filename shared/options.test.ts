// Every check has to stop with 64 on an option it doesn't know. A mistyped one that is ignored would look like a pass.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const run = (script: string, ...args: string[]) => spawnSync(process.execPath, [fileURLToPath(new URL(script, import.meta.url)), ...args], { encoding: "utf8" });

for (const [script, args] of [
  ["bridge-check/bridge.ts", ["b.vcad", "--high", "VIN"]],
  ["supply-parts/supply.ts", ["b.vcad"]],
  ["polarity-check/polarity.ts", ["b.vcad"]],
  ["voltage-check/voltage.ts", ["b.vcad", "--volts", "v.json"]],
  ["copper-check/copper.ts", ["b.vcad", "b.kicad_pcb"]],
  ["pad-check/pads.ts", ["b.kicad_pcb", "--footprints", "."]],
  ["pad-check/lands.ts", ["b.vcad", "--footprints", "."]],
  ["net-check/nets.ts", ["b.vcad", "b.kicad_pcb"]],
] as const) {
  test(`${script} stops on an unknown option, or one with nothing after it`, () => {
    for (const wrong of [["--logc", "+3V3"], [script.startsWith("copper") ? "--signal" : script.endsWith("pads.ts") ? "--loon" : script.endsWith("lands.ts") ? "--kicad" : script.startsWith("net") ? "--read" : "--low"]]) {
      const r = run(script, ...args, ...wrong);
      assert.equal(r.status, 64);
      assert.match(r.stderr, new RegExp(wrong[0]));
    }
  });
}
