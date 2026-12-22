# Q5, Q6: Infineon IAUTN10S7N009, pin and land record

- **Datasheet:** Infineon IAUTN10S7N009, rev 1.0, 2026-03-17: page 1 (pins), page 10 (package PG-HSOF-8-9, land, paste).
- **Symbol:** KiCad `Transistor_FET:Q_NMOS_GSD`. **Footprint:** `hart_bms_hv:Infineon_PG-HSOF-8-9`, ours, top view, leads on the left, pin 1 top left.
- **Drawn by:** hart worker, 2026-12-22, from page 10.
- **Checked by:** pins by loon-sot (audit), 2026-12-22, on KiCad's `Infineon_PG-HSOF-8-1` at ec99f6d6. Our own footprint, copper and all 18 stencil openings, by loon-sot (audit), 2026-12-22, at 6d7ca4eb.

| pin | datasheet | pad here | `Q5` | `Q6` |
|---|---|---|---|---|
| 1 | gate | 1 | `DSG_G1` | `DSG_G2` |
| 2 to 8 | source | 2, one bar with seven teeth | `PACK_POS` | `PACK_POS` |
| tab | drain | 3 | `FET_MID` | `FET_MID` |

**Land, mm** (origin as in Infineon's drawing): leads from -6.285 to -3.885, 0.8 wide, 1.2 pitch, source bar 8.0 long. Tab from -1.41 to 6.285: 9.56 wide for 3.655, 8.6 for 2.84, 9.9 for the last 1.2.

**Paste, for a 0.13 mm stencil:** ten rectangles under the tab, 50.0 mm², seven of 2.3 x 0.7 on the source, one of 2.0 x 0.7 on the gate. KiCad's own footprint prints 42 dots, 33 mm², a third less. Another stencil thickness: ask the audit first.

**For the fab notes:** the solder mask defines the pads (Infineon). The mask opening is exactly the pad size, and the copper around it goes on under the mask.

**Only for this part.** `Q1` to `Q4`, `Q7` and `Q8` (IPT015N10N5) have a smaller tab, about 7.5 x 6.6 mm. They stay on KiCad's footprint, not checked until we have Infineon's drawing for PG-HSOF-8.

**First boards:** X-ray of the tab for voids.
