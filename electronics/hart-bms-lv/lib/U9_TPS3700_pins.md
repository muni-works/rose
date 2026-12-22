# U9: TPS3700DDCR, pin record

- **Datasheet:** TI SBVS187G (February 2012, revised February 2019), section 5, DDC package, top view.
- **Symbol:** `hart_bms:TPS3700`, ours. **Footprint:** KiCad `Package_TO_SOT_SMD:TSOT-23-6`.
- **Drawn by:** hart worker, 2026-12-22.
- **Checked by:** loon-sot, 2026-12-22, at `a244fdd2`. The land against TI's DDC drawing 4214841/E too: pads 3.6 mm outside to outside instead of 3.8, leads 3.05 mm at most.

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | OUTA | open drain, low while INA+ is below the threshold | OUTA | `SUP_HD` |
| 2 | GND | ground | GND | `GND` |
| 3 | INA+ | input of the first comparator | INA+ | `GOK_IN` |
| 4 | INB– | input of the second comparator | INB- | `SUP_HD` |
| 5 | VDD | supply, 1.8 to 18 V, 20 V at most | VDD | `SUP_VDD` |
| 6 | OUTB | open drain, low while INB– is above the threshold; open below 1.3 to 1.7 V of supply | OUTB | `SUP_G` |
