# Q1, Q2, Q11: Infineon BSC007N04LS6, pin and land record

- **Datasheet:** Infineon BSC007N04LS6, rev 2.3, 2022-08-29: page 1 (pins), figure 1 (package PG-TDSON-8-U04, "TDSON-8 FL"), figure 2 (land and paste).
- **Symbol:** KiCad `Transistor_FET:CSD17578Q5A` (1 to 3 source, 4 gate, 5 drain). **Footprint:** `hart_bms:Infineon_PG-TDSON-8_FL`, ours, top view, pin 1 top left.
- **Drawn by:** hart worker, 2026-12-22.
- **Checked by:** loon-sot (audit), 2026-12-22, every dimension and paste opening against figures 1 and 2 of rev 2.3, and pin 1. All right.

**Land from Infineon:** source bar 3.20 x 1.10 mm with three 0.50 mm teeth, gate 0.50 x 1.10 mm, 0.77 mm between them, drain 4.41 x 4.55 mm with four 0.60 mm teeth, 1.00 mm from source to drain, 6.65 mm over all. KiCad's `TDSON-8-1` has three separate source pads, 0.85 mm long, so it doesn't fit this part's joined lead.

| pin and pad | datasheet name | `Q1` | `Q2` | `Q11` (used as a diode) | pad centre, mm |
|---|---|---|---|---|---|
| 1, 2, 3 | source | `B_PROT` | `VBAT_OUT` | `GND` | -2.775, -1.905 / -0.635 / 0.635 |
| 4 | gate | `CHG_G` | `DSG_G` | `GND` | -2.775, 1.905 |
| 5 to 8, one pad "5" | drain | `FET_MID` | `FET_MID` | `VBAT_OUT` | 0.65, 0 |
