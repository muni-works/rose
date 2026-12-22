# U2: BQ771800DPJR, pin and land record

- **Datasheet:** TI SLUSAX1L: figure 6-1 and table 6-1 (pins), drawing 4218853/A, DPJ0008A (package, land, paste).
- **Symbol:** `hart_bms:BQ7718`, ours. **Footprint:** `hart_bms:TI_DPJ0008A_WSON-8-1EP_4x3mm_P0.65mm`, ours, top view, pin 1 top left, counting anticlockwise.
- **Drawn by:** hart worker, 2026-12-22.
- **Checked by:** loon-sot, 2026-12-22, at 76422723. Pins, land and pad 9 right. The paste openings were not compared with the stencil page.

**Land from TI:** eight pads 0.7 × 0.25 mm, 0.65 mm pitch, rows 3.7 mm apart, thermal pad 2.3 × 2.3 mm. Paste under the pad: four squares of 1.02 mm, 0.61 mm from the middle. No vias drawn; TI calls them optional.

| pin and pad | datasheet name | function | our net | pad centre, mm |
|---|---|---|---|---|
| 1 | VDD | supply | `OVP_VDD` | −1.85, −0.975 |
| 2 | V5 | fifth cell, tied to the top cell | `OVP_V3` | −1.85, −0.325 |
| 3 | V4 | fourth cell, tied to the top cell | `OVP_V3` | −1.85, 0.325 |
| 4 | V3 | third cell | `OVP_V3` | −1.85, 0.975 |
| 5 | V2 | second cell | `OVP_V2` | 1.85, 0.975 |
| 6 | V1 | lowest cell | `OVP_V1` | 1.85, 0.325 |
| 7 | VSS | ground, lowest cell minus | `B_NEG` | 1.85, −0.325 |
| 8 | OUT | overvoltage output, active high | `OVP_OUT` | 1.85, −0.975 |
| 9 | thermal pad | must be soldered. TI doesn't name its net; we tie it to `VSS` | `B_NEG` | 0, 0 |
