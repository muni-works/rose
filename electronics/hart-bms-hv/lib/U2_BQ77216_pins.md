# U2: BQ7721603PWR, pin record

- **Datasheet:** TI SLUSE36L (revised September 2025), table 5-1, and the PW0024A land.
- **Symbol:** `hart_bms_hv:BQ77216`, ours. **Footprint:** KiCad `Package_SO:TSSOP-24_4.4x7.8mm_P0.65mm`, top view, pin 1 top left, 1 to 12 down the left side and 13 to 24 up the right.
- **Drawn by:** hart worker. An earlier version had invented pin numbers; this is the corrected one from 672a942.
- **Checked by:** loon-sot worker, 2026-12-22, against the datasheet, on `hart_bms_hv.loon` at 74adcec. The record is void if the symbol, footprint, part number or a net below changes.

**Result:** all 24 pins match.

**Land:** close to TI's and accepted. KiCad has 1.475 × 0.4 mm pads with rows 5.725 mm apart. TI has 1.5 × 0.45 mm pads, 5.8 mm apart.

**12 cells:** V13 to V16 join V12. DOUT is unused and open, which TI allows. TS has its 10 k to VSS (R73).

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | NC | not connected, may float | NC | open |
| 2 | VDD | supply | VDD | `SEC_VDD` |
| 3 | V16 | sense input, sixteenth cell from the bottom | V16 | `SEC_V12` |
| 4 | V15 | sense input, fifteenth cell from the bottom | V15 | `SEC_V12` |
| 5 | V14 | sense input, fourteenth cell from the bottom | V14 | `SEC_V12` |
| 6 | V13 | sense input, thirteenth cell from the bottom | V13 | `SEC_V12` |
| 7 | V12 | sense input, twelfth cell from the bottom | V12 | `SEC_V12` |
| 8 | V11 | sense input, eleventh cell from the bottom | V11 | `SEC_V11` |
| 9 | V10 | sense input, tenth cell from the bottom | V10 | `SEC_V10` |
| 10 | V9 | sense input, ninth cell from the bottom | V9 | `SEC_V9` |
| 11 | V8 | sense input, eighth cell from the bottom | V8 | `SEC_V8` |
| 12 | V7 | sense input, seventh cell from the bottom | V7 | `SEC_V7` |
| 13 | V6 | sense input, sixth cell from the bottom | V6 | `SEC_V6` |
| 14 | V5 | sense input, fifth cell from the bottom | V5 | `SEC_V5` |
| 15 | NC | not connected, may float | NC | open |
| 16 | NC | not connected, may float | NC | open |
| 17 | V4 | sense input, fourth cell from the bottom | V4 | `SEC_V4` |
| 18 | V3 | sense input, third cell from the bottom | V3 | `SEC_V3` |
| 19 | V2 | sense input, second cell from the bottom | V2 | `SEC_V2` |
| 20 | V1 | sense input, first cell from the bottom | V1 | `SEC_V1` |
| 21 | VSS | ground, bottom of the stack | VSS | `B_NEG` |
| 22 | COUT | output for overvoltage, open wire and temperature | COUT | `SEC_COUT` |
| 23 | DOUT | output for undervoltage, open wire and temperature; may float | DOUT | open |
| 24 | TS | temperature input; 10 k to VSS if unused | TS | `SEC_TS` |
