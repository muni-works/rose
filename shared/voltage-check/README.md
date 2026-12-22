# Voltage check

Compares the highest voltage of each net with what every part on it takes. It fails until every part it looks at is within its rating.

Two faults on one day led to it. nogn had a 5 V clamp chip on the 20 V USB-C supply, and nerv had sized a plug for 42 V on a bus that reaches 50.4 V.

```
vcad export board.loon board.vcad --no-cache
node shared/voltage-check/voltage.ts board.vcad --volts FILE [--low NET]... [--json]
node --test shared/voltage-check/voltage.test.ts
```

Needs Node 22.18 or later. It has no dependencies.

## The board's voltages

**The board's owner writes them**, in a JSON file next to the board:

```json
{
  "by": "nerv",
  "nets": {
    "VBUS48": { "high": 50.4, "fault": 58, "why": "full 12S pack; above 58 V the bus clamps conduct" },
    "P1_BST": { "high": 62, "fault": 70, "why": "the gate supply sits 12 V above P1_SRC" }
  },
  "between": [{ "a": "P1_BST", "b": "P1_SRC", "high": 12, "fault": 14, "why": "charge pump, TPS4811 sheet" }]
}
```

- **`high`** is the highest voltage to ground in normal use, **`fault`** the highest in any single fault, including a shorted chip or converter. `low` is the lowest it can be meanwhile, 0 when left out.
- **`between`** is for two nets that move together: the most `a` can be above `b`. Without it the check can't tell a real fault from two nets that rise together, and reports the part as not checked.
- **`short`** is for a fault that's over quickly, such as a clamp conducting: `"short": { "seconds": 0.001, "lasting": 60, "worst": "SMBJ58A at its full pulse current, highest tolerance, hot" }`. `seconds` is how long the fault voltage lasts at most, `lasting` the highest fault voltage that lasts longer. `worst` says how the clamp's tolerance and temperature are in the number: a typical clamp voltage doesn't count. It also works in `between`.
- **`by` is empty in a draft.** A draft can show that a part is over its rating. It never passes.
- Nets called ground are 0 V, unless a voltage is written for them. **`--low`** names a ground with another name, such as `B_NEG`.

## The ratings

[`ratings.ts`](ratings.ts) holds them, each with the maker's document and revision. Add a part only with the sheet open. A shop page isn't enough.

| Part | Normal voltage against | Fault voltage against |
|---|---|---|
| Chip, FET | recommended maximum, or the absolute one if the sheet gives no other | absolute maximum |
| Ceramic capacitor | 80 % of the rating in its value | the same, or 100 % in a signed fault of at most 1 s |
| Polymer or electrolytic capacitor | the rating in its value | the same |
| Connector | 80 % of its rating, contact to ground | the same |
| Clamp | its standoff voltage | not compared, because it's meant to conduct |

A capacitor's rating is read from its value in the Loon, such as `22u 25V X5R`. A plain `100n` has none, so it isn't checked: write the rating into the value.

## Results

| Result | Meaning |
|---|---|
| Over | The voltage can go above the rating |
| Not checked | No rating, no voltage, two live nets without a written difference, a rating whose pin names don't match the part, or nothing connected to measure to |
| Over 80 % in a short fault | A ceramic capacitor between 80 and 100 % of its rating, only in a fault of at most 1 s signed by the owner. Allowed, but always listed |
| Within by the draft only | Within, but nobody has signed the voltages |
| Within | Within, by the owner's voltages and the maker's sheet |

**No part disappears.** Each one gets a result, or is counted: parts of a kind it doesn't look at by kind, low-voltage chip pins without a rating by number, and parts with only ground connected by name.

Exit code 0: everything it looks at is within, or over 80 % only in a short fault. 1: something isn't. 64: nothing was checked, which isn't a pass. `--json` lists the parts that are within, too.

**What it doesn't cover:**
- resistors, coils, fuses, crystals and test points. It prints how many
- chip pins that have no rating here and sit on a net below 6 V. It prints how many
- negative voltages, and spikes nobody wrote down
- the distance between copper areas or contacts
- whether the written voltages and times are true, or really the worst case. A person has to read those
