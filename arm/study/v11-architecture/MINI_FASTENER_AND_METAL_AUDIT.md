# lymb mini — Folded Sheet-Metal & Fastener Audit

> **Out of date since 2026-12-22.** It describes the frame before the front-mounted redesign, and its RS02 and RS00 screw data is wrong. Use `../../../mini/arm/build/MINI-READINESS.md`.

**Native Loon models:** `arm/lymb_mini.loon` (sculpted PA12 shell) and `arm/lymb_mini_folded.loon` (folded 5052-H32 C-channel skeleton + screw-level shell mounts).

## 1. Architecture Summary (Before vs. After)

"There should only be one mini. The body mini is the mini" — 5-DOF (`175 mm` upper + `186 mm` forearm = `361 mm` reach, no J6 wrist pitch), used both on a desk pedestal and on `rose`'s shoulder bulkhead (omit Part 1 base hat-channel on `rose`).

| Metric | Legacy Kitplates (`fab-kit/lymb-mini`) | Folded C-Channel Baseline (5052-H32) | Delta |
| --- | --- | --- | --- |
| Sheet-metal + tube parts | 28 flat plates + 1 laser tube (3 gauges) | **5 bent parts** (`3.175 mm` 5052-H32) + 1 CNC J7 flange | **-23 parts** |
| Plate-to-plate / tube joints | Tab-and-slot + 5 T-nuts + 4 tube cross-bolts | **0** (continuous bent sheet, zero welds, zero tube) | **-9 joints** |
| Structural metal mass | 1,600 g total (642 g past J2) | **~524 g total (~214 g past J2)** | **-1,076 g (-428 g moving)** |
| Actuators (6 cans, 5 DOF) | RS03 / Twin RS02 / RS02 / RS00 / EL05 (2.57 kg) | **RS02 / Twin RS02 / RS02 / RS00 / EL05 (2.07 kg)** | -0.50 kg (J1 RS03→RS02; J3 RS02 parked) |
| Fastener & insert BOM | ~110 pcs + 8 magnets | **82 pcs (~110 g total / ~80 g moving)** | **-28 pcs, 0 magnets** |
| Total desk-mounted mass (skinned) | 4.66 kg | **~3.00 kg (~1.29 kg moving past J2)** | **-1.66 kg** |
| Min continuous horizontal payload (361 mm) | 0.50 kg | **~1.28 kg (J4 RS00 limited; J2 1.92 kg, J3 2.15 kg)** | **+0.78 kg** |

## 2. Metal Parts List (6 Parts Total)

- **Alloy:** `3.175 mm` (1/8") 5052-H32 aluminum (`R_in = 3.175 mm`, `R_out = 6.35 mm`, K-factor `0.44`) for all 5 bent parts; `6.5 mm` 6061-T6 CNC for the J7 tool flange.
- **J1 RS02 mount (`Ø78.5 × 41.5 mm`):** `4× M4` Ø52 back / `6× M4` Ø24 output, matching rose mini `FLANK_Y = ±99.5 mm`, `J1_DRUM_R = 39.3 mm`, `J1_BORE_R = 40.3 mm`, `J1_OPEN_R = 36.3 mm`, `J1_BEZEL_R = 39.8 mm` (10° cant).

| # | Part | Material / Gauge | Bends | Est. Mass | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | Base hat-channel | 3.175 mm 5052-H32 | 4x 90° | 195 g | 116x116 deck (J1 RS02 Ø52 BCD, Ø60 bore), 45 mm legs, 4x M6 feet, 4x M3 PEM nuts (omit on `rose`) |
| 2 | J1->J2 Turret U-bracket | 3.175 mm 5052-H32 | 2x 90° | 115 g | 48 mm floor (J1 RS02 Ø24 BCD), bent up at `y = ±44.7 mm` into symmetric Twin-RS02 output cheeks |
| 3 | J2->J3 Upper proximal T/C-channel | 3.175 mm 5052-H32 | 3x 90° | 72 g | Central web clamped between Twin-RS02 backs (`4x M4` Ø52), 8 mm return flanges, J3 RS02 back bulkhead |
| 4 | J3->J4 Upper distal C-channel | 3.175 mm 5052-H32 | 3x 90° | 52 g | J3 RS02 output tab (`6x M4` Ø24), 8 mm flanges shifted into upper shell lobe, J4 RS00 back cheek |
| 5 | J4->J7 Forearm C-channel | 3.175 mm 5052-H32 | 3x 90° | 58 g | Single continuous piece from J4 RS00 output (`6x M3` Ø27) straight to J7 EL05 back (`4x M3` Ø38.5) |
| 6 | J7 Tool flange | 6.5 mm 6061-T6 CNC | 0 | 32 g | Ø46 mm disc, countersunk `6x M4 FHCS` (Ø24 BCD) + `4x M5` tool mount (Ø34 BCD) + 4-pin CAN/24V pocket |

## 3. Screw-Level Connections & Fastener BOM

| Conn | Joint / Interface | Fastener | Qty | BCD | Torque |
| --- | --- | --- | --- | --- | --- |
| C1 | Base hat-channel -> desk | M6x16 SHCS | 4 | 144x80 rect | 9.0 N·m |
| C2 | J1 RS02 back -> base deck | M4x10 SHCS | 4 | Ø52 mm | 2.8 N·m |
| C3 | J1 RS02 output -> turret floor | M4x10 SHCS | 6 | Ø24 mm | 2.8 N·m |
| C4 | Twin-RS02 outputs -> turret cheeks | M4x10 SHCS | 12 | 2x Ø24 mm | 2.8 N·m |
| C5 | Twin-RS02 backs -> central web | M4x10 SHCS | 4 | Ø52 mm | 2.8 N·m |
| C6 | J3 RS02 back -> upper prox bulkhead | M4x10 SHCS | 4 | Ø52 mm | 2.8 N·m |
| C7 | J3 RS02 output -> upper dist tab | M4x10 SHCS | 6 | Ø24 mm | 2.8 N·m |
| C8 | J4 RS00 back -> upper dist cheek | M3x8 SHCS | 4 | Ø38 mm | 1.2 N·m |
| C9 | J4 RS00 output -> forearm cheek | M3x8 SHCS | 6 | Ø27 mm | 1.2 N·m |
| C10 | J7 EL05 back -> forearm back plate | M3x8 SHCS | 4 | Ø38.5 mm (53/127/233/307°) | 1.2 N·m |
| C11 | J7 EL05 output -> tool flange | M4x10 FHCS | 6 | Ø24 mm | 2.5 N·m |
| C12 | Tool -> tool flange | M5x10 SHCS | 4 | Ø34 mm | 5.0 N·m |
| C13 | Base PA12 collar -> base hat legs | M3x8 BHCS + M3 PEM nuts | 4 + 4 | 2x/leg (`y=±28, z=-24`) | 0.8 N·m |
| C14 | Link clamshells -> 5052 C-channel webs | M2.5x14 SHCS + brass inserts | 6 + 6 | 2x/web (`upper_prox`, `upper_dist`, `forearm`) | 0.5 N·m |

**Consolidated BOM (82 total pieces, ~110 g):**
- `M6x16 SHCS` (4), `M5x10 SHCS` (4)
- `M4x10 SHCS` (36) + `M4x10 FHCS` (6)
- `M3x8 SHCS` (14) + `M3x8 BHCS` (4) + `M3 PEM clinch nuts` (4)
- `M2.5x14 SHCS` (6) + `M2.5x4.6 brass heat-set inserts` (6)

## 4. Assembly Sequence

1. **Bench prep:** Press 4x M3 PEM nuts into base hat legs and 6x M2.5 brass heat-set inserts into the 3 `-Y` hero PA12 link shells (`upper_prox`, `upper_dist`, `forearm`).
2. **Assemble open skeleton (base -> tip):** Bolt J1 RS02 to base hat (`C2`) -> turret U-bracket (`C3`) -> clamp Twin-RS02 backs onto Part 3 central web (`C5`) and drop into turret cheeks (`C4`) -> J3 RS02 (`C6/C7`) -> Part 4 -> J4 RS00 (`C8/C9`) -> Part 5 forearm -> J7 EL05 (`C10`) -> tool flange (`C11`).
3. **Wire & bench-test:** Route 48V + CAN up the `Ø60 mm` base bore and inside the C-channel troughs with 1-turn service loops across J1/J3/J7; power on and verify all 6 CAN IDs (Twin-J2 synchronized torque command) and zero offsets.
4. **Close PA12 clamshells:** Seat each `-Y` hero shell onto its 2 neutral-axis `Ø4.5 mm` web holes, close the `+Y` service half, and tighten 2x `M2.5x14 SHCS` per link (6 screws) + 4x `M3x8 BHCS` on the base skirt.
