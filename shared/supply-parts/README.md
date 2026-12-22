# Supply-parts check

Checks each chip's supply capacitors, coils and filters against its maker's sheet, and says what it did not check.

```
vcad export board.loon board.vcad --no-cache
node shared/supply-parts/supply.ts board.vcad [--low NET]... [--read FILE] [--json]
node --test shared/supply-parts/supply.test.ts
```

Needs Node 22.18 or later. It has no dependencies. `--low` names a ground that isn't called ground, such as `B_NEG`. Exit code 0 means every chip has a rule and meets it, 1 means a part is wrong, 2 means some chips are partly checked or not checked.

| Result | Meaning |
|---|---|
| Wrong | A part is missing, or its printed value is outside what the sheet allows |
| Not checked | Nobody has written a rule for this chip. **Not a pass** |
| Partly | A person has to look. **Not a pass** |
| Ok | The printed value fits |

**Capacitance at the working voltage.** Where the sheet asks for real capacitance, a part passes only if half its printed value is still enough. That's the loss TI allows for. Otherwise it's "partly", until someone reads the curve of the exact part.

**What it can't see:**
- **Placement.** It counts everything on a net. A shared 3.3 V rail always has enough in total, so "one close to each pin" is left to a person.
- **Voltage ratings, ESR and coil currents.**
- **Anything without a rule.** The rules are in `rules.ts`. Add one only from the maker's own sheet.

A person's reading goes in a JSON file, passed with `--read`. `line` is the text the check printed. If the chip or the line changes, the reading is void.

```json
{ "U15": [{ "value": "LM74700QDBVRQ1", "line": "VCAP on OR_CAP: 100 nF (C24), 100 nF needed ...", "by": "loon-sot", "why": "104 nF left at 12 V, from the maker's curve" }] }
```
