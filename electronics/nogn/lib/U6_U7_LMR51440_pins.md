# U6, U7: LMR51440SDRRR, pin record

- **Datasheet:** TI SLUSEP7 (December 2022), table 6-1, sections 7.1, 7.2 and 7.5, table 9-1, and land and stencil drawings 4227052/A (DRR0012G).
- **Symbol:** `nxhat:LMR51440`. **Footprint:** `nxhat:Texas_DRR0012G_WSON-12_3x3mm`. Both drawn by the nogn worker.
- **Checked by:** loon-sot worker, 2026-12-22, against the datasheet, on `nogn.loon` at e15d6571, and again at 17b879f0. The record is void if the symbol, footprint, part number or a net below changes.

**Result:** all 12 pins and the thermal pad match, on both chips.

**Land and stencil:** pads 0.62 x 0.25 mm at 2.78 mm spacing and 0.5 mm pitch, thermal pad 1.3 x 2.5 mm and two paste windows of 1.21 x 1.1 mm all match TI's drawing. TI also draws three 0.2 mm vias in the thermal pad and calls them optional. Ours has none.

**Coils:** `L3` (XAL6030-332, 12.2 A) and `L4` (XAL6030-222, 15.9 A) saturate above the chip's highest current limit of 7.5 A, as TI asks. They are also above the 9.6 A of the LMR51450, which has the same pins and can be the second source. Coilcraft 887-1, typical, 25 °C, 30 % drop.

**Not covered here:** placement, copper, heat, the real capacitance of the output capacitors, and `EN` against `VIN` while the supply falls (`EN` may be at most 0.3 V above `VIN`).

| pin and pad | datasheet name | function in the datasheet | our symbol | U6 net | U7 net |
|---|---|---|---|---|---|
| 1 | SW | converter output, to the coil | SW | `P5_SW` | `M2_SW` |
| 2 | SW | converter output, to the coil | SW | `P5_SW` | `M2_SW` |
| 3 | SW | converter output, to the coil | SW | `P5_SW` | `M2_SW` |
| 4 | BOOT | 100 nF to SW | BOOT | `P5_BOOT` | `M2_BOOT` |
| 5 | PG | open drain, power good; may stay open | PG | open | open |
| 6 | RT | sets the frequency; to ground = 1 MHz | RT | `GND` | `GND` |
| 7 | FB | feedback from the output divider, 0.8 V | FB | `P5_FB` | `M2_FB` |
| 8 | AGND | analog ground | AGND | `GND` | `GND` |
| 9 | EN | enable, not to be left floating | EN | `EN_P5` | `EN_M2` |
| 10 | VIN | supply, 4 to 36 V, 38 V at most | VIN | `VSYS_OR` | `VSYS_OR` |
| 11 | VIN | supply | VIN | `VSYS_OR` | `VSYS_OR` |
| 12 | VIN | supply | VIN | `VSYS_OR` | `VSYS_OR` |
| 13 | PGND | power ground, thermal pad | PGND | `GND` | `GND` |
