# U5: ISO1042DWVR, pin record

- **Datasheet:** TI SLLSF09F (revised August 2026), figure 4-2 with its pin table, and the DWV0008A land, drawing 4218796/A.
- **Symbol:** `hart_bms_hv:ISO1042DWVR`. **Footprint:** `hart_bms_hv:TI_DWV0008A_SOIC-8W_9.1mm`, top view, pin 1 top left, 1–4 down the left side and 5–8 up the right.
- **Drawn by:** hart worker, 2026-12-22, land from KiCad's `SOIC-8_7.5x5.85mm_P1.27mm`: pads and courtyard changed, body and silk kept.
- **Checked by:** loon-sot, 2026-12-22, at `9ca51d1f`, against TI's sheet and the exported netlist: all pins, names, nets and the land.

**Land:** 8 pads of 1.8 × 0.6 mm, 0.05 mm corners, 1.27 mm pitch, row centres 10.9 mm apart. That leaves 9.1 mm between the rows, TI's figure.

| pin and pad | name | function in the datasheet | our net |
|---|---|---|---|
| 1 | VCC1 | digital side supply | `+3V3` |
| 2 | TXD | CAN data in | `CAN_TX` |
| 3 | RXD | CAN data out | `CAN_RX` |
| 4 | GND1 | digital side ground | `B_NEG` |
| 5 | GND2 | bus side ground | `CAN_GND` |
| 6 | CANL | CAN low | `CAN_L` |
| 7 | CANH | CAN high | `CAN_H` |
| 8 | VCC2 | bus side supply, 4.5 to 5.5 V | `+5V_ISO` |
