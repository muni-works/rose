# U6: UCC12050DVER, pin record

- **Datasheet:** TI SNVSB38D (revised January 2021), table 5-1, and the DVE0016A land, drawing 4224275/D, "HV / isolation option".
- **Symbol:** `hart_bms_hv:UCC12050`. **Footprint:** `hart_bms_hv:TI_DVE0016A_SOIC-16W_8.1mm`, top view, pin 1 top left, 1–8 down the left side and 9–16 up the right.
- **Drawn by:** hart worker, 2026-12-22, land from KiCad's `SOIC-16W_7.5x10.3mm_P1.27mm`: pads and courtyard changed, body and silk kept.
- **Checked by:** loon-sot, 2026-12-22, at `9ca51d1f`, against TI's sheet and the exported netlist: all pins, names, nets and the land.

**Land:** 16 pads of 1.65 × 0.6 mm, 0.05 mm corners, 1.27 mm pitch, row centres 9.75 mm apart. That leaves 8.1 mm between the rows. TI's other land leaves 7.3.

| pin and pad | name | function in the datasheet | our net |
|---|---|---|---|
| 1 | EN | high = on, up to VINP + 0.3 V | `+5V_CAN` |
| 2 | GNDP | input ground | `B_NEG` |
| 3 | VINP | input, 4.5 to 5.5 V | `+5V_CAN` |
| 4 | SYNC | clock in, to ground for its own clock | `B_NEG` |
| 5 | SYNC_OK | open drain, low without an outside clock | open |
| 6, 7, 8 | NC | joined inside, to be tied to GNDP | `B_NEG` |
| 9, 16 | GNDS | output ground, not as the only one | `CAN_GND` |
| 10, 11, 12 | NC | not connected inside, to be tied to GNDS | `CAN_GND` |
| 13 | SEL | on VISO: 5.0 V | `+5V_ISO` |
| 14 | VISO | output, 4.7 to 5.3 V at 55 mA | `+5V_ISO` |
| 15 | GNDS | output ground, for the output capacitor | `CAN_GND` |
