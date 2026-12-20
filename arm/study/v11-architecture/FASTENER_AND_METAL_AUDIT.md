# lymb v11 — Folded Sheet-Metal & Fastener Audit (540 mm Humanoid Envelope)

**Native Loon models:** `arm/lymb_v11.loon` (sculpted 540 mm shell, merged in `e82c47b`) and `arm/lymb_v11_folded.loon` (synced 1:1 folded `3.175 mm` 5052-H32 internal skeleton).

## 1. Architecture Summary (Legacy vs. 620 mm Folded vs. 540 mm Humanoid)

| Metric | Legacy Kitplates (6061-T6, 620 mm) | Prior Folded Baseline (5052-H32, 620 mm) | Current Folded Humanoid (5052-H32, 540 mm) |
| --- | --- | --- | --- |
| Sheet-metal parts | 25 flat plates (3 gauges) | 7 bent parts + 1 CNC flange | **7 bent parts** (1 gauge: 3.175 mm 5052-H32) + 1 CNC J7 flange |
| Plate-to-plate joints | 12 tab-and-slot (48 fasteners) | 0 (continuous bent sheet) | **0** (continuous bent sheet, zero welds) |
| Structural aluminum mass | 1,622 g (667 g moving) | ~690 g (~345 g moving) | **~640 g (~310 g moving)** |
| Actuators (7 cans) | RS04/RS04/RS03/RS03/RS02/RS02/RS00 (5.67 kg) | RS03/RS04/RS03/RS03/RS00/RS02/RS00 (5.06 kg) | **RS03/RS03/RS02/RS02/RS00/RS00/EL05 (3.38 kg)** |
| Hardware BOM | 191 pcs (363 g) | 118 pcs (~205 g) | **118 pcs (~185 g, zero M5)** |
| Total arm mass (desk-mounted w/ PA12 shell) | 7.93 kg (5.44 kg moving) | 6.22 kg (4.93 kg moving) | **~4.35 kg (~3.14 kg moving)** |
| Cont. / peak horizontal payload | 1.64 kg @ 620 mm | 1.89 kg @ 620 mm | **~0.91 kg cont / ~5.50 kg peak @ 540 mm** |

## 2. Press-Brake Spec & `rose` Compatibility

- **Alloy:** **3.175 mm (0.125") 5052-H32 aluminum** — inside bend radius `R_in = 3.175 mm` (1t), outside radius `R_out = 6.35 mm`, K-factor `0.44`. Matches `rose` Option D pelvis/legs (`532764f` on `claude/body-loon-port`) so torso, legs, and arms share one press-brake tooling spec.
- **C-channel stiffening flanges:** Every L-bracket cheek (`upper`, `upperd`, `fore`, `yoke`) carries `6–9 mm` inward return flanges along its top and bottom edges while staying inside the slimmed PA12 clamshell envelope.
- **J3->J4 clocking:** `xf-j3` rotates `-90°` about `+X` at `xs3 = 130.0 mm`, matching `arm/lymb_v11.loon` (`e82c47b`): rounded elbow knob points back (`+Y` local / `-X` world on `rose`), concave elbow pit faces forward (`-Y` local / `+X` world), and `+q-j4` flexes forward into the pit.
- **`rose` flank datum & 1.6 mm recess:** `lymb` J1 bezel OD is `Ø106 mm` (`R = 53.0 mm`), matching `rose` `J1_DRUM_R` / `J1_BEZEL_R = 53.0 mm` (`FLANK_Y = ±145.6 mm`, 10° downward cant). `rose` `torso_mech.loon` stacks RS03 at `56.6 mm` (`54.1 mm` can + `2.5 mm` output boss) vs `lymb`'s `55.0 mm` stalk — a **1.6 mm nominal recess** on the torso shoulder cheek.
- **Only CNC part:** J7 ISO-50 tool flange (`6.5 mm` 6061-T6 disc, `Ø58 mm`, `x = 533.5..540.0 mm`, matching `arm/lymb_v11.loon`).

## 3. Metal Parts List (8 Parts Total)

| # | Part | Material / Gauge | Bends | Est. Mass | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | Base hat-channel | 3.175 mm 5052-H32 | 4x 90° | 205 g | 116x116 mm deck (J1 RS03 Ø98 BCD), 45 mm legs, 4x M6 feet, Ø60 cable bore; omit on `rose` body |
| 2 | J1->J2 Turret U-bracket | 3.175 mm 5052-H32 | 2x 90° | 125 g | 48 mm wide floor (J1 RS03 Ø30.36 BCD), bent up into J2 RS03 Ø98 lug & rear cheeks |
| 3 | J2->J3 Upper proximal C-channel | 3.175 mm 5052-H32 | 3x 90° | 78 g | J2 RS03 Ø30.36 output cheek + 9 mm return flanges + J3 RS02 Ø52 back plate |
| 4 | J3->J4 Upper distal C-channel | 3.175 mm 5052-H32 | 3x 90° | 66 g | J3 RS02 Ø24 output tab + 8 mm return flanges (upper lobe, clears pit) + J4 RS02 Ø52 cheek |
| 5 | J4->J5 Forearm C-channel | 3.175 mm 5052-H32 | 3x 90° | 54 g | J4 RS02 Ø24 output cheek + 8 mm return flanges + J5 RS00 Ø38 back plate |
| 6 | J5->J6 Yoke C-channel | 3.175 mm 5052-H32 | 3x 90° | 34 g | J5 RS00 Ø27 output tab + 6 mm return flanges (upper lobe, clears pit) + J6 RS00 Ø38 cheek |
| 7 | J6->J7 Wrist C-channel | 3.175 mm 5052-H32 | 1x 90° | 28 g | J6 RS00 Ø27 output cheek -> bent into J7 EL05 Ø38.5 asymmetric back plate |
| 8 | J7 ISO-50 tool flange | 6.5 mm 6061-T6 CNC | 0 | 46 g | Ø58 mm disc, countersunk 6x M4 FHCS (Ø24 BCD) + 4x M6 ISO-50 (Ø50 BCD) |

## 4. Actuator Sizing, J1 Bearing Flag & `torc` Controller Alignment

Masses and stall-continuous torque estimates are from `arm/size_actuators.py` and `arm/rose_fork.py`:

| Joint | Envelope (`arm/lymb_v11.loon`) | Actuator | Body / Stack | Mass | Stall-Cont / Peak | `torc` Tier ($/ea) |
| --- | --- | --- | --- | --- | --- | --- |
| J1 yaw / flank | `0..55 mm`, Ø106 mm | RS03 | Ø107 x 56.6 mm | 880 g | 13.0 / 60 N·m | `torc pro` ($139) |
| J2 shoulder pitch | `(0, 0, 135)`, Ø108x88 mm | RS03 | Ø107 x 56.6 mm | 880 g | 13.0 / 60 N·m | `torc pro` ($139) |
| J3 upper roll | `x = 130.0`, Ø90 mm seam | RS02 | Ø78.5 x 45.5 mm | 380 g | 4.4* / 17 N·m | `torc pro` ($139) |
| J4 elbow pitch | `x = 260.0`, Ø88x86 mm | RS02 | Ø78.5 x 41.5 mm | 380 g | 4.4* / 17 N·m | `torc pro` ($139) |
| J5 fore roll | `x = 395.0`, Ø70 mm seam | RS00 | Ø57 x 51.05 mm | 310 g | 3.6* / 14 N·m | `torc mini` ($79) |
| J6 wrist pitch | `x = 455.0`, Ø68x68 mm | RS00 | Ø57 x 51.05 mm | 310 g | 3.6* / 14 N·m | `torc mini` ($79) |
| J7 tool roll | `x = 540.0`, Ø60 mm chuk | EL05 | Ø46 x 44.0 mm | 242 g | 1.1 / 6 N·m | `torc mini` ($79) |

`*` RS02 / RS00 stall-continuous ratings are scaled estimates from RS06 (8/11 of rated rotational torque).

Key sizing flags:

- **J7 switched to EL05 (`Ø46 x 44 mm`, 242 g):** Inside the slimmed `85 mm` J6->flange span (`455..540 mm`), an RS00 (`51 mm` long) overlaps J6 RS00 (`455 + 28.5 = 483.5 mm`). Switching J7 to EL05 (matching `lymb mini`) leaves **2.83 mm clean gap** to J6 and **7 mm radial margin** inside the `Ø60 mm` chuk.
- **J2 RS03 radial fit:** RS03 lug circle (`Ø107 mm`, `r = 53.5 mm`) is tight inside the `Ø108 mm` (`r = 54.0 mm`) J2 knob; confirm stator-can clearance in physical prototype (`j2-can` drawn at `r = 52.0 mm` nominal cutaway fit).
- **Torso-mounted J1 RS03 bearing overturning moment (must bench-qualify):** Unlike desk mount (pure yaw, zero overturning load), `rose`'s torso-mounted J1 carries the full arm gravity cantilever:
  - Hanging straight down (`~80 mm` lever): **~2.56 N·m** continuous
  - Straight out horizontal (`540 mm`, 0 payload): **~7.19 N·m** continuous
  - Straight out horizontal (`540 mm`, **0.91 kg** J4-limited continuous payload): **~12.01 N·m** continuous
  - RobStride publishes no output-bearing overturning moment rating for RS03; run a bench moment test (1.25x+ target, `>= 15 N·m`) before full-load humanoid testing.
- **Payload at 540 mm horizontal reach:** J2 RS03 allows `1.15 kg` cont (`10.03 kg` peak), J4 RS02 limits the arm to **`0.91 kg` cont** (`5.50 kg` peak), and J6 RS00 allows `4.11 kg` cont (`16.58 kg` peak).
- **Electronics alignment (`torc` family, 48 V / 14S shared CAN-FD / USB-C stack):** `torc pro` (60 mm, 35 A cont / 80 A peak, $139) for shoulders/elbows (`J1–J4`); `torc mini` (40 mm, 15 A cont / 30 A peak, $79) for wrists/hands (`J5–J7` + gripper).

## 5. Screw-Level Connections & Fastener BOM

Every structural screw threads directly into a RobStride actuator body/output or the desk (Class 12.9 or A2-70 stainless + Loctite 243):

| Conn | Joint / Interface | Fastener | Qty | BCD | Engagement | Torque |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | Base hat-channel -> desk | M6x16 SHCS | 4 | 148x84 rect | 12.8 mm | 9.0 N·m |
| C2 | J1 RS03 stator -> base deck | M4x10 SHCS | 8 | Ø98 mm | 6.8 mm | 2.8 N·m |
| C3 | J1 RS03 output -> turret U-bracket | M4x10 SHCS | 6 | Ø30.36 mm | 6.8 mm | 2.8 N·m |
| C4 | J2 RS03 stator lugs -> turret -Y cheek | M4x10 SHCS | 8 | Ø98 mm | 6.8 mm | 2.8 N·m |
| C5 | J2 rear support -> turret +Y cheek | M4x10 SHCS | 4 | Ø32 mm | 6.8 mm | 2.5 N·m |
| C6 | J2 RS03 output -> upper proximal | M4x10 SHCS | 6 | Ø30.36 mm | 6.8 mm | 2.8 N·m |
| C7 | J3 RS02 back -> upper proximal | M4x10 SHCS | 4 | Ø52 mm | 6.8 mm | 2.8 N·m |
| C8 | J3 RS02 output -> upper distal | M4x10 SHCS | 6 | Ø24 mm | 6.8 mm | 2.8 N·m |
| C9 | J4 RS02 back -> upper distal | M4x10 SHCS | 4 | Ø52 mm | 6.8 mm | 2.8 N·m |
| C10 | J4 RS02 output -> forearm | M4x10 SHCS | 6 | Ø24 mm | 6.8 mm | 2.8 N·m |
| C11 | J5 RS00 back -> forearm | M3x8 SHCS | 4 | Ø38 mm | 4.8 mm | 1.2 N·m |
| C12 | J5 RS00 output -> yoke | M3x8 SHCS | 6 | Ø27 mm | 4.8 mm | 1.2 N·m |
| C13 | J6 RS00 back -> yoke | M3x8 SHCS | 4 | Ø38 mm | 4.8 mm | 1.2 N·m |
| C14 | J6 RS00 output -> wrist | M3x8 SHCS | 6 | Ø27 mm | 4.8 mm | 1.2 N·m |
| C15 | J7 EL05 back -> wrist | M3x8 SHCS | 4 | Ø38.5 mm (`53/127/233/307°`) | 4.8 mm | 1.2 N·m |
| C16 | J7 EL05 output -> ISO-50 flange | M4x10 FHCS | 6 | Ø24 mm | 3.0 mm (EL05 tap) | 2.5 N·m |
| C17 | Tool -> ISO-50 flange | M6x12 SHCS | 4 | Ø50 mm | 6.5 mm | 8.0 N·m |
| C18 | Base PA12 collar -> base hat legs | M3x8 BHCS + M3 PEM clinch nuts | 4 + 4 | 2x/leg (`z=-22, y=±36`) | 4.8 mm | 0.8 N·m |
| C19 | Link clamshells -> 5052 C-channel webs | M2.5x14 SHCS + brass heat-set inserts | 10 + 10 | 2x/web (`Ø4.5 mm` neutral-axis holes) | 5.5 mm | 0.5 N·m |

**Consolidated BOM (only 4 screw diameters, zero M5, 118 total hardware pieces, ~185 g):**
- `M6x16 SHCS` (4) + `M6x12 SHCS` (4)
- `M4x10 SHCS` (52) + `M4x10 FHCS` (6)
- `M3x8 SHCS` (24) + `M3x8 BHCS` (4) + `M3 PEM clinch nuts` (4)
- `M2.5x14 SHCS` (10) + `M2.5x4.6 brass heat-set inserts` (10)

## 6. Shell-to-Frame Boss Positions & Assembly Sequence

Each PA12 clamshell half (`-Y` hero shell + `+Y` service shell) clamps across its `3.175 mm` 5052-H32 web via 2x `Ø8 mm` PA12 standoff bosses with `M2.5` brass heat-set inserts and `M2.5x14 SHCS` entering from the service side (zero visible screws on the hero side):

- **`upper_prox`:** `x = 61.0, 73.0 mm`, `z = 135.0 mm` (clears J2 RS03 can & `x = 78.15` bend heel)
- **`upper_dist`:** `x = 196.0, 212.0 mm`, `z = 160.5 mm` (upper lobe; clears J4 RS02 by `4.75 mm`)
- **`fore_prox`:** `x = 310.0, 328.0 mm`, `z = 135.0 mm` (clears J4 RS02 by `6.75 mm` & bend heel by `5.6 mm`)
- **`fore_yoke`:** `x = 410.0, 419.0 mm`, `z = 153.0 mm` (upper lobe; clears J6 RS00 by `3.5 mm`)
- **`wrist`:** `x = 486.0 mm`, `z = 111.5, 158.5 mm` (straddles top/bottom edges of EL05 back plate; clears both J6 RS00 @ `483.5` and J7 EL05 @ `489.5`)
- **`base`:** 4x `M3` PEM/clinch nuts (`CLS-M3-2`) pressed into the vertical legs of the base hat-channel (omit on `rose` torso mount).

**Order of operations:**
1. Press 4x M3 PEM nuts into base hat legs and 10x M2.5 brass heat-set inserts into the 5 hero PA12 shell halves.
2. Bolt open structural skeleton base -> tip: J1 (`C2`) -> turret (`C3`) -> J2 (`C4/C5`) -> `upper_prox` (`C6/C7`) -> J3 -> `upper_dist` (`C8/C9`) -> J4 -> `fore_prox` (`C10/C11`) -> J5 -> `fore_yoke` (`C12/C13`) -> J6 -> `wrist` (`C14/C15`) -> J7 EL05 -> ISO-50 flange (`C16`).
3. Route 48 V + CAN-FD harness through the `Ø60 mm` base bore along the C-channel troughs with 1-turn service loops at J1/J3/J5/J7; connect `torc pro` (J1–J4) / `torc mini` (J5–J7) and bench-test zero offsets (`q-j3=0` elbow pit forward).
4. Close the 5 PA12 clamshell pairs with 2x `M2.5x14 SHCS` per link and 4x `M3x8 BHCS` on the base collar.
