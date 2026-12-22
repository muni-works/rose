# U12: TPS3700DDCR, pin record

- **Datasheet:** TI SBVS187G (February 2012, revised February 2019), section 5, DDC package, top view.
- **Symbol:** `hart_bms:TPS3700`, ours. **Footprint:** KiCad `Package_TO_SOT_SMD:TSOT-23-6`. Both the same as LV's `U9`, checked by loon-sot on 2026-12-22 (`../../hart-bms-lv/lib/U9_TPS3700_pins.md`).
- **Drawn by:** hart worker, 2026-12-22.
- **Checked by:** loon-sot, 2026-12-22, all six pins and nets, at `eba2d8d5`.

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | OUTA | open drain, low while INA+ is below the threshold, and below 1.3 to 1.7 V of supply | OUTA | `SUP_H` |
| 2 | GND | ground | GND | `B_NEG` |
| 3 | INA+ | input of the first comparator | INA+ | `SUP_LOW` |
| 4 | INB– | input of the second comparator | INB- | `OVL_IN` |
| 5 | VDD | supply, 1.8 to 18 V, 20 V at most | VDD | `+5V` |
| 6 | OUTB | open drain | OUTB | `OVL_OUT`, through `R165` to `SUP_H` |

**`U16`, 3.3 V watch, same part, symbol and footprint (2026-12-22).** Nets not checked by anyone else yet: 1 `SUP_H`, 2 `B_NEG`, 3 `V33_LOW`, 4 `B_NEG` (second comparator unused), 5 `+5V`, 6 open.
