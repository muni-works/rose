# U5: ISOW1044DFMR, pin record

- **Datasheet:** TI SLLSFF7B (revised August 2026), table 5-1 and the DFM0020A-C01 land, drawing 4226217/A, page 41.
- **Symbol:** KiCad `Interface_CAN_LIN:ISOW1044`. **Footprint:** `hart_bms_hv:TI_DFM0020A_SOIC-20W_8.1mm`, top view, pin 1 top left, 1–10 down the left side and 11–20 up the right.
- **Drawn by:** hart worker, 2026-12-22, from KiCad's `SOIC-20W_7.5x12.8mm_P1.27mm`: pads and courtyard changed, body and silk kept.
- **Checked by:** loon-sot, 2026-12-22, against SLLSFF7B p.41. The same document has a second DFM0020A land on p.48 with only 7.6 mm between the rows; p.41 is used for the gap. Still to check on the redrawn board: that no other copper crosses it.

**Land:** 20 pads of 1.65 × 0.6 mm, 0.05 mm corners, 1.27 mm pitch, row centres 9.75 mm apart. That leaves 8.1 mm between the rows, TI's clearance and creepage figure. KiCad's land left 7.25 mm.

| pin and pad | name | function in the datasheet | our net |
|---|---|---|---|
| 1 | VIO | side 1 logic supply | `+3V3` |
| 2 | IN | spare logic input, pulled down inside | `B_NEG` |
| 3 | TXD | CAN data in | `CAN_TX` |
| 4 | STB | standby when high or open | `B_NEG` (normal mode) |
| 5 | RXD | CAN data out | `CAN_RX` |
| 6 | GNDIO | ground for VIO | `B_NEG` |
| 7 | NC | not connected inside | open |
| 8 | EN/FLT | converter enable, pulled up inside | open (enabled) |
| 9 | VDD | converter supply | `+5V_CAN` |
| 10 | GND1 | ground for VDD | `B_NEG` |
| 11 | GND2 | ground for VISOOUT | `CAN_GND` |
| 12 | VISOOUT | isolated supply out | `+5V_ISO` |
| 13 | VSIN | converter input, to be tied to pin 12 | `+5V_ISO` |
| 14 | OUT | spare logic output | open |
| 15, 16, 17 | GISOIN | ground for VISOIN | `CAN_GND` |
| 18 | CANL | CAN low | `CAN_L` |
| 19 | CANH | CAN high | `CAN_H` |
| 20 | VISOIN | transceiver supply, to be tied to pin 12 | `+5V_ISO` |
