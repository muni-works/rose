// U811's input has two feeds that must never both be fitted: R1089 from +1V8, R1090 from U51.
// Both fitted and U51 shorted puts 5 V on +1V8, which touches the module.
//   node tools/fit_check.ts nogn.loon [parts-list.csv]
import { readFileSync } from "node:fs";

const own = ["U51", "L6", "R1091", "R1092", "R1093", "C981", "C982"];

const fittedInLoon = (text: string): Set<string> =>
  new Set(
    [...text.matchAll(/^\[(r|c|cfp|part) "([A-Z]+\d+)"([^\n]*)/gm)]
      .filter(([, kind, , rest]) => {
        const strings = [...rest.matchAll(/"([^"]*)"/g)].map((m) => m[1]);
        return !/\bDNP\b/.test(strings[kind === "part" ? 1 : 0] ?? "");
      })
      .map((m) => m[2]),
  );

// "R1088-R1091" names all four
const range = (all: string, letters: string, from: string, to: string): string =>
  +to < +from || +to - +from > 999 ? all : Array.from({ length: +to - +from + 1 }, (_, i) => letters + (+from + i)).join(" ");

// A line with a DNP mark counts as not fitted. Lines may name several parts.
const fittedInList = (text: string): Set<string> =>
  new Set(
    text
      .split(/\r?\n/)
      .filter((l) => !/\b(DNP|DNF|do not (fit|place))\b/i.test(l))
      .flatMap((l) => l.replace(/\b([A-Z]{1,3})(\d+)\s*(?:-|–|\.\.|to)\s*\1(\d+)\b/g, range).match(/\b[A-Z]{1,3}\d+\b/g) ?? []),
  );

export const faults = (fitted: Set<string>): string[] => {
  const a = fitted.has("R1089");
  const b = fitted.has("R1090");
  const there = own.filter((r) => fitted.has(r));
  if (a && b) return ["R1089 and R1090 both fitted: U51 shorted would put 5 V on +1V8"];
  if (!a && !b) return ["neither R1089 nor R1090 fitted: the cameras have no 1.2 V"];
  if (b && there.length < own.length) return [`R1090 fitted, but missing: ${own.filter((r) => !fitted.has(r)).join(" ")}`];
  if (a && there.length) return [`R1089 fitted, so these must stay off: ${there.join(" ")}`];
  return [];
};

if (import.meta.main) {
  const [loon, list] = process.argv.slice(2);
  if (!loon) {
    console.error("usage: node tools/fit_check.ts nogn.loon [parts-list.csv]");
    process.exit(2);
  }
  const bad = [
    ...faults(fittedInLoon(readFileSync(loon, "utf8"))).map((f) => `${loon}: ${f}`),
    ...(list ? faults(fittedInList(readFileSync(list, "utf8"))).map((f) => `${list}: ${f}`) : []),
  ];
  bad.forEach((f) => console.log(`WRONG  ${f}`));
  if (bad.length) process.exit(1);
  console.log(`U811's input: one feed fitted${list ? ", in the source and in the parts list" : " in the source. No parts list given"}`);
}
