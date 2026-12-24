# U24: TPS259830ONRGER, pin record

- **Datasheet:** TI SLVSHH5C (revised May 2026), table 5-1, and land drawing 4223975/B.
- **Symbol:** `nxhat:TPS25983`, ours. **Footprint:** `nxhat:Texas_RGE0024M_VQFN-24_4x4mm_P0.5mm_2EP`, ours, top view, pin 1 top left.
- **Drawn by:** nogn worker.
- **Checked by:** loon-sot worker, 2026-12-22, against the datasheet, on `nogn.loon` at 1346d05; U24 is unchanged at a47f64b, and at 66e4ce28 except that pin 6 now sits on `EN_MOD` (47k from `SYS_EN`), reread there. The record is void if the symbol, footprint, part number or a net below changes.

**Result:** all 26 pins match, counting the two thermal pads as 25 (IN) and 26 (GND).

**Land:** pads and stencil match TI's drawing. TI also draws nine 0.2 mm vias, six in pad 25 and three in pad 26. The footprint has none: add them in the layout.

**Order code:** the O means circuit breaker. Latch-off after a fault comes from pin 10 to GND, not from the code. We found nothing that explains the N.

**Not covered here:** placement, copper and heat.

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | IN | power input (25 is thermal pad 1) | IN | `VSYS_OR` |
| 2 | IN | power input (25 is thermal pad 1) | IN | `VSYS_OR` |
| 3 | IN | power input (25 is thermal pad 1) | IN | `VSYS_OR` |
| 4 | GND | ground (26 is thermal pad 2) | GND | `GND` |
| 5 | GND | ground (26 is thermal pad 2) | GND | `GND` |
| 6 | EN/UVLO | enable, active high; adjustable undervoltage lockout; must not float | EN/UVLO | `EN_MOD` |
| 7 | ITIMER | capacitor to GND sets how long an overcurrent is allowed | ITIMER | `MOD_ITMR` |
| 8 | ILIM | resistor to GND sets the current limit; must not float | ILIM | `MOD_ILIM` |
| 9 | IMON | current monitor output, resistor to GND | IMON | `MOD_IMON` |
| 10 | RETRY_DLY | retry delay capacitor; to GND = latch off after a fault | RETRY_DLY | `GND` |
| 11 | NRETRY | number of retries; to GND = retry without end | NRETRY | `GND` |
| 12 | OVLO | overvoltage lockout input; must not float | OVLO | `MOD_OVLO` |
| 13 | PG | power good, open drain, active high | PG | `POWER_EN` |
| 14 | GND | ground (26 is thermal pad 2) | GND | `GND` |
| 15 | dVdt/BGATE | capacitor to GND sets the output slope | dVdt/BGATE | `MOD_DVDT` |
| 16 | IN | power input (25 is thermal pad 1) | IN | `VSYS_OR` |
| 17 | OUT | power output | OUT | `VMOD_SW` |
| 18 | OUT | power output | OUT | `VMOD_SW` |
| 19 | OUT | power output | OUT | `VMOD_SW` |
| 20 | OUT | power output | OUT | `VMOD_SW` |
| 21 | OUT | power output | OUT | `VMOD_SW` |
| 22 | OUT | power output | OUT | `VMOD_SW` |
| 23 | OUT | power output | OUT | `VMOD_SW` |
| 24 | OUT | power output | OUT | `VMOD_SW` |
| 25 | IN (Pad 1) | power input (25 is thermal pad 1) | IN (Pad 1) | `VSYS_OR` |
| 26 | GND (Pad 2) | ground (26 is thermal pad 2) | GND (Pad 2) | `GND` |
