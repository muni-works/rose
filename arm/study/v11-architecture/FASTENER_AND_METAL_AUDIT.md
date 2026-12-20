# lymb v11 — Folded Sheet-Metal & Fastener Audit

**Native Loon model:** `arm/lymb_v11_folded.loon` (replaces the 25-plate tab-and-slot kitplate design).

## 1. Architecture Summary (Before vs. After)

| Metric | Legacy Kitplates (6061-T6) | Folded C-Channel Baseline (5052-H32) | Delta |
| --- | --- | --- | --- |
| Sheet-metal parts | 25 flat plates (3 gauges: 6.35 / 4.83 / 3.17 mm) | **7 bent parts** (1 gauge: 3.175 mm 5052-H32) + 1 CNC J7 flange | **-17 parts** |
| Plate-to-plate joints | 12 tab-and-slot joints (48 T-slot screws + DIN 562 nuts) | **0** (continuous bent sheet, zero welds) | **-48 fasteners** |
| Structural aluminum mass | 1,622 g total (667 g moving) | **~690 g total (~345 g moving)** | **-932 g (-322 g moving)** |
| Actuators | RS04 / RS04 / RS03 / RS03 / RS02 / RS02 / RS00 (5.67 kg) | **RS03 / RS04 / RS03 / RS03 / RS00 / RS02 / RS00 (5.06 kg)** | **-610 g (-70 g moving)** |
| Fastener BOM | 191 pcs (363 g total / 255 g moving) | **114 pcs (~195 g total / ~145 g moving)** | **-77 pcs (-110 g moving)** |
| Total arm mass (w/ PA12 shell) | 7.93 kg (5.44 kg moving) | **6.22 kg (4.93 kg moving)** | **-1.71 kg (-510 g moving)** |
| Min continuous horizontal payload (620 mm) | 1.64 kg | **1.89 kg** | **+0.25 kg** |

## 2. Why 5052-H32 & Press-Brake Specs

- **Alloy:** **3.175 mm (0.125") 5052-H32 aluminum** (6061-T6 cracks on tight 90° bends; 5052-H32 bends cleanly at standard press-brake tooling).
- **Bend parameters (SendCutSend / OSHCut):** Inside bend radius `R_in = 3.175 mm` (1t), outside radius `R_out = 6.35 mm`, K-factor `0.44`.
- **C-channel stiffening flanges:** Every L-bracket cheek (`upper`, `upperd`, `fore`, `yoke`, `wrist`) carries 8–10 mm inward-bent return flanges along its top and bottom edges, boosting out-of-plane and torsional stiffness by ~10x at ~12–18 g per link while staying inside the PA12 clamshell envelope.
- **Only CNC part:** J7 ISO-50 tool flange (`6.5 mm` 6061-T6 disc, countersunk for 6x M3 FHCS + 4x M6 ISO-50).

## 3. Metal Parts List (8 Parts Total)

| # | Part | Material / Gauge | Bends | Est. Mass | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | Base hat-channel | 3.175 mm 5052-H32 | 4x 90° | 205 g | 116x116 mm deck (J1 RS03 Ø98 BCD), 45 mm legs, 4x M6 desk feet, Ø60 cable bore |
| 2 | J1->J2 Turret U-bracket | 3.175 mm 5052-H32 | 2x 90° | 140 g | 48 mm wide base (J1 RS03 Ø30.36 BCD), bent up into J2 RS04 Ø106 & rear cheeks |
| 3 | J2->J3 Upper proximal C-channel | 3.175 mm 5052-H32 | 3x 90° | 105 g | J2 Ø36 output cheek + 10 mm return flanges + lightened Ø64-bore J3 Ø98 bulkhead |
| 4 | J3->J4 Upper distal C-channel | 3.175 mm 5052-H32 | 3x 90° | 92 g | J3 Ø30.36 output tab + 10 mm return flanges + J4 Ø98 elbow cheek |
| 5 | J4->J5 Forearm C-channel | 3.175 mm 5052-H32 | 3x 90° | 68 g | J4 Ø30.36 output cheek + 10 mm return flanges + J5 RS00 Ø38 back plate |
| 6 | J5->J6 Yoke C-channel | 3.175 mm 5052-H32 | 3x 90° | 44 g | J5 RS00 Ø27 output tab + 9 mm return flanges + J6 RS02 Ø52 cheek (no `#38` plate) |
| 7 | J6->J7 Wrist C-channel | 3.175 mm 5052-H32 | 3x 90° | 36 g | J6 RS02 Ø24 output cheek + 8 mm return flanges + J7 RS00 Ø38 back plate |
| 8 | J7 ISO-50 tool flange | 6.5 mm 6061-T6 CNC | 0 | 51 g | Countersunk 6x M3 FHCS (Ø27 BCD) + 4x M6 tapped ISO-50 (Ø50 BCD) |

## 4. Actuator Sizing & Step-Down Analysis

Stepped down every actuator where the thermal-derated continuous torque budget at 620 mm horizontal reach stays above 1.8 kg:

- **J1 (`RS04 -> RS03`):** Pure yaw on desk mount (zero gravity load). Saves **540 g** and ~$100 with zero payload loss. Note: verify RS03 bearing overturning moment (~18 N·m continuous) for wall/torso mounts.
- **J5 (`RS02 -> RS00`):** Forearm roll sees minimal gravity moment. Saves **70 g** moving mass at `x = 365 mm`, adding ~40 g continuous J2 payload.
- **J2 (RS04), J3 (RS03), J4 (RS03), J6 (RS02), J7 (RS00):** Kept at current sizes; stepping J2 to RS03 or J3/J4 to RS02 drops 620 mm continuous payload below 0.40 kg because actuator mass (82% of moving mass) dominates the torque budget.

## 5. Screw-Level Connections & Fastener BOM

Every structural screw threads directly into a RobStride motor body/output or the desk (Class 12.9 or A2-70 stainless + Loctite 243):

| Conn | Joint / Interface | Fastener | Qty | BCD | Engagement | Torque |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | Base hat-channel -> desk | M6x16 SHCS | 4 | 148x84 rect | 12.8 mm | 9.0 N·m |
| C2 | J1 RS03 stator -> base deck | M4x10 SHCS | 8 | Ø98 mm | 6.8 mm | 2.8 N·m |
| C3 | J1 RS03 output -> turret U-bracket | M4x10 SHCS | 6 | Ø30.36 mm | 6.8 mm | 2.8 N·m |
| C4 | J2 RS04 stator -> turret -Y cheek | M4x10 SHCS | 10 | Ø106 mm | 6.8 mm | 2.8 N·m |
| C5 | J2 rear support -> turret +Y cheek | M4x10 SHCS | 4 | Ø32 mm | 6.8 mm | 2.5 N·m |
| C6 | J2 RS04 output -> upper proximal | M5x12 SHCS | 8 | Ø36 mm | 8.8 mm | 5.5 N·m |
| C7 | J3 RS03 front lugs -> upper proximal | M4x10 SHCS | 8 | Ø98 mm | 6.8 mm | 2.8 N·m |
| C8 | J3 RS03 output -> upper distal | M4x10 SHCS | 6 | Ø30.36 mm | 6.8 mm | 2.8 N·m |
| C9 | J4 RS03 front lugs -> upper distal | M4x10 SHCS | 8 | Ø98 mm | 6.8 mm | 2.8 N·m |
| C10 | J4 RS03 output -> forearm | M4x10 SHCS | 6 | Ø30.36 mm | 6.8 mm | 2.8 N·m |
| C11 | J5 RS00 back -> forearm | M3x8 SHCS | 4 | Ø38 mm | 4.8 mm | 1.2 N·m |
| C12 | J5 RS00 output -> yoke | M3x8 SHCS | 6 | Ø27 mm | 4.8 mm | 1.2 N·m |
| C13 | J6 RS02 back -> yoke | M4x10 SHCS | 4 | Ø52 mm | 6.8 mm | 2.8 N·m |
| C14 | J6 RS02 output -> wrist | M4x10 SHCS | 6 | Ø24 mm | 6.8 mm | 2.8 N·m |
| C15 | J7 RS00 back -> wrist | M3x8 SHCS | 4 | Ø38 mm | 4.8 mm | 1.2 N·m |
| C16 | J7 RS00 output -> ISO-50 flange | M3x10 FHCS | 6 | Ø27 mm | 6.0 mm | 1.2 N·m |
| C17 | Tool -> ISO-50 flange | M6x12 SHCS | 4 | Ø50 mm | 6.5 mm | 8.0 N·m |
| C18 | Base PA12 collar -> base hat legs | M3x8 BHCS + M3 PEM clinch nuts | 4 + 4 | 2x/leg (`z=18, 34`) | 4.8 mm | 0.8 N·m |
| C19 | Link clamshells -> 5052 C-channel webs | M2.5x14 SHCS + brass heat-set inserts | 10 + 10 | 2x/web (Ø4.5 mm neutral-axis holes) | 5.5 mm | 0.5 N·m |

**Consolidated BOM (only 5 screw sizes, 118 total hardware pieces, ~205 g):**
- `M6x16 SHCS` (4) + `M6x12 SHCS` (4)
- `M5x12 SHCS` (8)
- `M4x10 SHCS` (66) — single common length across J1–J4 & J6
- `M3x8 SHCS` (14) + `M3x10 FHCS` (6) + `M3x8 BHCS` (4) + `M3 PEM clinch nuts` (4)
- `M2.5x14 SHCS` (10) + `M2.5x4.6 brass heat-set inserts` (10)

## 6. Shell-to-Frame Attachment & Assembly Sequence

Every PA12 clamshell half (`-Y` hero shell + `+Y` service shell) clamps directly across the 5052-H32 C-channel web with **zero extra mounting brackets and zero visible fasteners on the hero (`-Y`) side**:

- **Through-web boss capture (all 5 moving link shells — upper prox, upper dist, forearm, yoke, wrist):** Each 5052-H32 C-channel web has 2 laser-cut `Ø4.5 mm` locating holes on its neutral axis (zero bending-stress penalty). Integral `Ø8 mm` PA12 standoff bosses grown on the inside of the `-Y` hero shell carry `M2.5x4.6 mm` brass heat-set inserts (`M2.5` Ruthex/CNC Kitchen) and register cleanly into the `Ø4.5 mm` web holes. Matching counterbored bosses on the `+Y` service shell close over the web and clamp both halves to the aluminum frame via `M2.5x14 SHCS` screws entering only from the `+Y` service side.
- **Base collar:** 4x `M3` PEM/clinch nuts (`CLS-M3-2`) pressed into the two vertical legs of the base hat-channel (2 per leg at `z = 18, 34 mm`). The base PA12 skirt slips over the legs and fastens with 4x `M3x8 BHCS`.
- **Serviceability & order of operations:** Because the PA12 shells are strictly non-structural, the entire arm is assembled, wired, powered, and CAN-tested as an open skeleton before any shell goes on, and any single link shell comes off with 2 screws for field service:
  1. **Press PEM nuts & heat-set inserts** (bench prep): press 4x M3 PEM nuts into base hat legs; press 10x M2.5 brass heat-set inserts into the 5 `-Y` hero PA12 shell halves.
  2. **Assemble structural skeleton (base -> tip):**
     - Bolt J1 RS03 stator to base hat-channel (`C2`, 8x M4x10).
     - Bolt J1->J2 turret U-bracket to J1 output (`C3`, 6x M4x10); drop J2 RS04 into turret (`C4`, 10x M4x10 + `C5`, 4x M4x10).
     - Chain `upper_prox` (`C6/C7`) -> J3 -> `upper_dist` (`C8/C9`) -> J4 -> `fore_prox` (`C10/C11`) -> J5 -> `fore_yoke` (`C12/C13`) -> J6 -> `wrist` (`C14/C15`) -> J7 -> ISO-50 tool flange (`C16`, 6x M3x10 FHCS). All motor bolts have full open hex-key access before shells are installed.
  3. **Route CAN + 48V harness & bench test:** Snake power/CAN harness up through the `Ø60 mm` base bore and along the inside of the C-channel troughs (zip-tie slots laser-cut in web), leaving 1-turn service loops across roll joints J1/J3/J5/J7. Power on, enumerate all 7 CAN IDs, and verify zero offsets and full-range motion.
  4. **Close PA12 clamshells:** Place each `-Y` hero shell half so its bosses locate in the `Ø4.5 mm` web holes, close the matching `+Y` service half, and tighten 2x `M2.5x14 SHCS` per link (10 screws total) + 4x `M3x8 BHCS` on the base collar.
