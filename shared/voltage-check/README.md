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

### Damage after a dead chip

A chip that fails can put a high voltage on its own pins. The damage there doesn't matter if the chip is dead anyway. Such a row can be accepted, one chip and net at a time:

```json
"stop": ["STOP_A", "WD_OK"],
"deadChips": [{
  "chip": "U3", "net": "INA_P", "parts": ["U3", "C12"],
  "upTo": 58, "otherwise": 3.6,
  "safe": "latch 2 still opens every port, it doesn't use U3",
  "limit": { "by": "R250", "heats": "R250", "watts": 0.05, "rated": 0.25 },
  "noticed": { "yes": false, "how": "the current reads 0; only the bench check finds it" },
  "by": "loon-sot"
}]
```

It only counts when all of this holds, otherwise the row stays over and says why:

1. **The voltage reaches only the chip's own pins and parts that are on nothing else.** A transistor or a plug on the net: over. Another chip too, unless its maker's sheet says every pin it has there takes the voltage in `upTo`. A resistor may lead on to a net with its own written voltage, whose parts get their own rows.
2. **No stop, brake, motor-off or watchdog net,** and `safe` says how the robot still stops. `stop` lists all those nets. The check can't tell if one is missing.
3. **The current is limited:** `limit` names the part that does it, the part that takes the heat, and its watts.
4. **`noticed`** says how the fault shows, or that it doesn't.
5. **Signed by someone other than the board's owner,** up to the voltage in `upTo`.

`otherwise` is the highest voltage on the net in every other fault. The parts have to take that, and the voltage in normal use. The rows stay listed, and the summary counts them.

### Zeners that conduct on purpose

A Zener that holds a rail or passes a level on sits above its lowest Zener voltage all the time. Without an entry it's over. With one it gets its own result, `CONDUCTS`, once someone else has signed:

```json
"conducts": [{
  "ref": "D71", "limitedBy": ["R1151", "R1152"],
  "mA": { "normal": 5.2, "shorted": 10.4 },
  "hottest": 85,
  "why": "holds the 10 V rail",
  "signed": { "by": "loon-sot", "print": "0123456789ab" }
}]
```

- **`limitedBy`** names the resistors that hold its current down, at least one of them on the Zener itself. `shorted` is the current with the worst one of them shorted. The check doesn't work out either current: whoever signs reads them.
- **`hottest`** is the hottest board temperature there. The check works out the heat at the highest Zener voltage and compares it with what the sheet allows at that temperature **on a normal board**, not with the leads held at 75 °C.
- **The voltage on its net has to be written at the Zener's highest or above.** That's the sheet's figure at 25 °C. A warm Zener over about 6 V sits higher still.
- **`signed`** is left out until someone other than the board's owner signs. The check prints the `print` to sign. It stands for the entry, the values, footprints and nets of the Zener and its resistors, and the voltages on those nets. **Change any of them and it fails again.**

### Chips that float

A chip's limits normally count from ground. One whose own ground pin rides on a moving net, such as a comparator on the bus, looks far over that way. An entry makes them count from that pin:

```json
"floats": { "U73": { "from": "V-", "why": "5 V supply of the fast trip, rides on the bus" } }
```

- **`from`** is the chip's own ground pin: `V-`, `VEE`, `VSS` or `GND`. It has to be on one net, and that net can't be ground.
- **Every other net on the chip needs its difference to that pin in `between`,** a pin on ground too. Without it the pin isn't checked.
- Inputs are compared with the chip's supply as well, where the rating has that limit. **It doesn't check inputs that go below the chip's own ground pin.**

## The ratings

[`ratings.ts`](ratings.ts) holds them, each with the maker's document and revision. Add a part only with the sheet open. A shop page isn't enough.

| Part | Normal voltage against | Fault voltage against |
|---|---|---|
| Chip, FET | recommended maximum, or the absolute one if the sheet gives no other | absolute maximum |
| Ceramic capacitor | 80 % of the rating in its value | the same, or 100 % in a signed fault of at most 1 s |
| Polymer or electrolytic capacitor | the rating in its value | the same |
| Connector | 80 % of its rating, contact to ground | the same |
| Clamp | its standoff voltage | not compared, because it's meant to conduct |
| Zener | the voltage its leakage is given at, or up to its lowest Zener voltage with a note in `leaks`, or above it with a signed entry in `conducts` | not compared |

A Zener's sheet gives its leakage at one low voltage only, 2 V for a 5.1 V type. Between that and its lowest Zener voltage nobody promises how much it draws, only that it's less than the current the Zener voltage is measured at. So the owner writes what happens if it draws that much: `"leaks": { "D94": "latch 2 loses its supply and stops" }`.

A capacitor's rating is read from its value in the Loon, such as `22u 25V X5R`. A plain `100n` has none, so it isn't checked: write the rating into the value.

## Results

| Result | Meaning |
|---|---|
| Over | The voltage can go above the rating |
| Not checked | No rating, no voltage, two live nets without a written difference, a rating whose pin names don't match the part, or nothing connected to measure to |
| Over 80 % in a short fault | A ceramic capacitor between 80 and 100 % of its rating, only in a fault of at most 1 s signed by the owner. Allowed, but always listed |
| Dead chip | Over, but only when that chip is dead anyway, signed by someone else. Always listed and counted |
| Conducts | A Zener that conducts on purpose, cool enough and signed by someone else. Always listed and counted |
| Within by the draft only | Within, but nobody has signed the voltages |
| Within | Within, by the owner's voltages and the maker's sheet |

**No part disappears.** Each one gets a result, or is counted: parts of a kind it doesn't look at by kind, low-voltage chip pins without a rating by number, and parts with only ground connected by name.

Exit code 0: everything it looks at is within, over 80 % only in a short fault, signed as damage after a dead chip, or signed as a Zener that conducts on purpose. 1: something isn't. 64: nothing was checked, which isn't a pass. `--json` lists the parts that are within, too.

**What it doesn't cover:**
- resistors, coils, fuses, crystals and test points. It prints how many
- chip pins that have no rating here and sit on a net below 6 V. It prints how many
- negative voltages, and spikes nobody wrote down
- the distance between copper areas or contacts
- whether the written voltages, times, watts and reasons are true, or really the worst case. A person has to read those
