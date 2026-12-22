# RP2350A core coil: AOTA-B201610S3R3-101-T, land record (HV `L1`, LV `L2`)

- **Datasheets:** Abracon AOTA-B201610S3R3-101-T, revision A, 9/13/2024 (land, dot); RP2350 datasheet, section 6.3.8, figures 25, 26 and 28.
- **Footprint:** `hart_bms:L_Abracon_AOTA-B201610`, ours. Two pads 1.0 × 1.6 mm, 1.0 mm apart.
- **Drawn by:** hart worker, 2026-12-22.
- **Checked by:** loon-sot, 2026-12-22, at 76422723. Land and dot right.

| pad | net | mark |
|---|---|---|
| 1 | `VREG_LX` | – |
| 2 | `+1V1` | the part's white dot, and the dot on our silkscreen |

**The two makers' drawings disagree.** Raspberry Pi shows the current leaving at the dot (figure 28), Abracon shows it entering there. We follow Raspberry Pi's schematic and layout (figures 25 and 26), which put the dot at the output capacitor.

- 3.3 µH ±20 %, 140 mΩ at most (250 allowed), 2.4 A saturation at most in Abracon's table (1.5 asked for).
