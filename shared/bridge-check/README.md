# Bridge check

Lists every part that sits between a pack-voltage net and a logic net. Each needs a person's written result for one question: **what happens if this part fails as a dead short?** The check fails until every listed part has one.

On nerv, a dead breaker chip, one shorted resistor or a shorted 5 V converter could each have put pack voltage on both STOP latches. Several readings had missed it, because nobody had listed these parts.

```
vcad export board.loon board.vcad --no-cache
node shared/bridge-check/bridge.ts board.vcad --high NET... [--low NET]... [--logic NET]... [--read FILE] [--json]
node --test shared/bridge-check/bridge.test.ts
```

Needs Node 22.18 or later. It has no dependencies.

- **`--high`** names the nets where a voltage enters, such as `VIN_RAW`, and every other net whose voltage would destroy logic. The check follows them through fuses, coils, switches, conducting diodes and resistors up to 100 ohms. **It doesn't follow them through chips.** If a listed chip has an output that carries the voltage on (`OUT`, `SW`), name that net too and run it again.
- **`--low`** names a ground that isn't called ground, such as `B_NEG`.
- **`--logic`** names a net that must not count as high. Nets named after a voltage, such as `+5V`, never do, unless you give them with `--high`.

Read the line "Counted as high" first. If a pack-voltage net is missing there, parts are missing from the list. Parts on a high net that reach no logic net are named too.

| Result | Meaning |
|---|---|
| Open | No result written, or the part or its nets have changed since |
| Unsafe | Someone wrote that the fault isn't covered |
| Safe | Someone wrote why the fault is covered |

Exit code 0: every part is safe. 1: something is open or unsafe. 64: nothing was checked, which isn't a pass.

Results go in a JSON file next to the board, passed with `--read`. `ends` is the text the check printed. The order of a net's pins may differ. An unnamed pin may be written `~` only for resistors, ceramic capacitors and coils with two pins, because those work the same both ways round.

```json
{ "R11": { "value": "237k 1%", "ends": "VIN (1) | HS_ENM (2)", "by": "loon-sot", "safe": true, "why": "R189 (232k) is in series, so HS_EN stays at 4.3 V behind 230k" } }
```

**How to read one part.** Take the full high voltage to every logic net it touches, through a dead short. Then ask, net by net: which chips die, can they pass the voltage on to a supply such as +3V3, and does the board still stop? One such fault must never disable both STOP latches.

**What it doesn't cover:** shorts between neighbouring tracks, pins or connector contacts, and everything after the first logic net. That's for the person reading it.
