# rose (body / compute) — Folded Sheet-Metal & Fastener Audit

> **Do not make any metal part or buy motor screws from this file: the motor mounts are wrong.** RS02, RS03 and RS04 mounting sides, the RS04 output pattern, and fasteners F1-F12 don't match the RobStride manuals. Details are at the top of the `*_mech.loon` files. With 3.175 mm plate, M4x10 into the RS04 rear holes (6 mm deep) and M5x12 into its output (6.5 mm) would also bottom out.
>
> **Partly redrawn (draft, still do not make):** the RS04 mounts at hip yaw and knee, and the RS04 outputs at waist yaw, hip roll, hip pitch, hip yaw and knee (F3, F4, F7-F11). **Still the old, wrong mounts:** `pelvis-chassis` (F1, F2), `torso-spine` (F5), the shoulders (F6), all RS02 joints (F12, F13). The hip-pitch motor's body has no mount at all. The **right** `cnc-hip-arm` and **right** `thigh-lower-c` export as open meshes (25 and 5 open edges), so their STLs are unusable until vcad is fixed. The full-body and leg files now need `VCAD_LOON_PATH=<repo root>:<repo root>/body/loon`.

> **Do not make the torso / chest shell (`cover-chest`): wrong geometry in export.** vcad exports it as an open mesh without an error. Don't slice, quote or order it until vcad is fixed and the re-export passes the checks at the top of `body/loon/torso.loon`.

**Native Loon models:** `body/loon/full_mech.loon` (cutaway skeleton + hardware) and `body/loon/full_mech_kin.loon` (15-DOF kinematic assembly verified with `vcad check-joint-range`).
**Locked shells:** Option D solid rear pelvis + low-clavicle pec-ledge torso + Option C legs (`35b8b86`, untouched).

## 1. Architecture Summary

| Metric | Legacy Flat Plates (`body/fab/`) | Folded C-Channel Skeleton (`body/loon/`) | Delta |
| --- | --- | --- | --- |
| Sheet-metal parts | 31 flat plates (48 pcs, router-cut) | **13 bent parts** (single gauge: `3.175 mm` 5052-H32) + 7 CNC billet/crank parts | **-35 sheet pcs** |
| Plate-to-plate tab/slot joints | T-slot/bracket clusters | **0** (continuous bent sheet, zero welds) | Eliminated |
| Folded 5052-H32 mass (measured) | — | **3,121.8 g** (13 parts) | Single stock sheet |
| CNC 6061-T6 mass (measured) | — | **1,365.1 g** (4 RS04 spacer rings, hip arms, spider-tabbed neck flange, pocketed ankle yokes, 4× crank arms) | Ankle yoke -45.5% |
| 7075-T6 pushrods + jam collars | — | **146.3 g** (4× Ø8 mm rods + collars) | — |
| Total structural aluminum | — | **4,633.2 g** (`rho`: 2.68 / 2.70 / 2.81 g/cm³) | Excl. `lymb` & `skul` |
| M6 steel heim joints (8 pcs) | — | **107.4 g** (`rho`: 7.85 g/cm³) | — |
| `torc` controller fleet (body only) | — | **6× `max` ($1,194) + 2× `pro` ($278) + 1× `mini` ($79) = $1,551** | Confirmed 2026-12-20 map |

## 2. Press-Brake Standard & Bend Allowance (`K = 0.44`)

Matches `lymb/arm/lymb_v11_folded.loon` verbatim (SendCutSend / OSHCut standard tooling):

- **Alloy / gauge:** `3.175 mm` (0.125") **5052-H32** aluminum (`rho = 2.68 g/cm³`).
- **Bend geometry:** `R_in = 3.175 mm` (1t), `R_out = 6.350 mm` (2t), `K = 0.44`.
- **90° bend allowance:** `BA = (π/2) × (R_in + K·t) = (π/2) × 4.572 = 7.182 mm/bend`.
- **90° bend deduction:** `BD = 2 × (R_in + t) - BA = 12.700 - 7.182 = 5.518 mm/bend`.
- **Stiffening flanges:** 14–16 mm inward/outward C-channel return flanges on thighs, shins, and upper torso spine resist buckling and torsion without welds.

## 3. Structural Metal Parts List (Measured `vcad eval-json`)

| # | Part (`full_mech.loon`) | Material / Process | Bends | Volume (cm³) | Mass (g) | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `al-pelvis-chassis` | 3.175 mm 5052-H32 | 2× 90° | 121.01 | **324.3** | 88 mm center bridge (`y ∈ [-44,+44]`) clears hip-roll RS04 crowns at `z=+31.0`; dual `torc max` front face |
| 2 | `al-waist-turret` | 3.175 mm 5052-H32 | 2× 90° | 76.48 | **205.0** | Bolts to waist-yaw RS04 output (9x M5 + 3 pins, turned 15°), carries Ø20 gimbal axle |
| 3 | `al-torso-spine` | 3.175 mm 5052-H32 | 4× 90° | 238.47 | **639.1** | U-channel spanning both waist-lean RS04 stators; 2× Ø38 cable cutouts; 16 mm upper flanges |
| 4 | `al-shoulder-bridge` | 3.175 mm 5052-H32 | 2× 90° | 87.13 | **233.5** | L/R 10°-canted J1 RS03 stator cheeks (`J1_STATOR_Y = ±89.0`, `56.6 mm` stack) |
| 5 | `al-shoulder-xbar` | 3.175 mm 5052-H32 | 1× 90° | 19.63 | **52.6** | Upper spine cross-tie bar under neck chuk |
| 6 | `al-thigh-up-l/r` | 3.175 mm 5052-H32 | 3× 90° ea | 45.66 / 45.62 | **122.4 / 122.3** | Hip-pitch RS04 output → hip-yaw RS04 spacer ring (z −233.1); 14 mm flanges |
| 7 | `al-thigh-lo-l/r` | 3.175 mm 5052-H32 | 3× 90° ea | 77.73 / same assumed | **208.3 / 208.3** | Hip-yaw RS04 output → knee RS04 spacer ring; `torc max` standoffs on web |
| 8 | `al-shin-l/r` | 3.175 mm 5052-H32 | 4× 90° ea | 107.26 / 107.23 | **287.5 / 287.4** | Knee RS04 output → ankle ear; 14 mm flanges; internal RS02 standoffs; `torc max` web |
| 9 | `al-foot-l/r` | 3.175 mm 5052-H32 | 2× 90° ea | 80.41 / 80.41 | **215.5 / 215.5** | Hat-channel on 11 mm TPU sole pad; folded upright pushrod anchor tabs |
| 10 | `cnc-hip-arm-l/r` | 10 mm 6061-T6 CNC | 0 | 70.85 / same assumed | **191.3 / 191.3** | Stays billet inside Option D solid rear wall (`x ≤ -34.5`); aft pocketed web |
| 11 | `cnc-neck-flange` | 6.5 mm 6061-T6 CNC | 0 | 11.24 | **30.3** | `skul pro` (`NECK_X = +4.0`), open `Ø68` bore + 4 spider tabs (`±45°/±135°`); `torc mini` flush on `10.5 mm` standoffs (`z = 511.5`) |
| 12 | `cnc-ankle-yoke-l/r` | 6061-T6 CNC pocketed | 0 | 67.52 / 67.52 | **182.3 / 182.3** | Down from `334.8 g` solid (**-45.5%, -305 g pair**); hollow U-clevis + Ø20 Y / Ø14 X pins + clevis lugs |
| 13 | `cranks-l/r` (2 ea) | 8 mm 6061-T6 CNC | 0 | 17.81 / 17.81 | **48.1 / 48.1** | Identical 28 mm c-to-c mirror crank arms (`x = +22.0` fore / `-24.0` aft) |
| 14 | `rods-l/r` (2 ea) | Ø8 mm 7075-T6 shaft | 0 | 26.01 / 26.01 | **73.1 / 73.1** | Center-to-center pushrods + hex jam collars between upper & lower heims |
| 15 | `heims-l/r` (4 ea) | Steel M6 rod ends | 0 | 6.84 / 6.84 | **53.7 / 53.7** | 8 total across both ankles (`Ø16 × 7 mm` eye, Ø6.35 ball) |

| 16 | `cnc-rs04-rings-l/r` (2 ea) | 13.5 mm 6061 CNC | 0 | 90.99 / 90.99 | **245.7 / 245.7** | Spacer rings behind the hip-yaw and knee RS04 (`rs04_mount.loon`). The other five RS04 will need one each, about 123 g apiece |

**Subtotal structural Al (items 1–14 and 16): `4,633.2 g`** (`3,121.8 g` folded 5052-H32 + `1,365.1 g` CNC 6061-T6 + `146.3 g` 7075-T6 pushrods).

## 4. Actuators & `torc` Controller Allocation

Confirmed `torc` ladder (2026-12-20 CoS directive):
- **`torc mini` ($79):** 40 mm round 4L 2 oz, 15 A cont / 30 A peak — provisional **4× M2.5 `Ø32 mm` BCD** (±45°/±135°).
- **`torc pro` ($139):** 60 mm round 4L 2 oz, 35 A cont / 80 A peak — **A2.4 measured 4× M2.5 `Ø48 mm` BCD** (±28°/±152°).
- **`torc max` ($199):** 66 mm round (60–72 mm class) 4 oz Cu/MCPCB, 75 A cont / 140 A peak — provisional **4× M3 `Ø55 mm` BCD** (±28°/±152°).

| Subsystem | Joint / Actuator | Motor | Qty | Controller | Standoff Mount |
| --- | --- | --- | --- | --- | --- |
| Pelvis | Waist yaw | RS04 (Ø120×52.2) | 1 | `torc max` ×2 (shared pelvis front) | 4× M3 (`4.0 mm` standoffs) on `pelvis-chassis` |
| Pelvis | Hip roll L/R | RS04 | 2 | *(paired above)* | *(4× M3, `Ø55 BCD`)* |
| Waist | Waist lean diff L/R | RS04 | 2 | *(shared pelvis / spine)* | — |
| Torso | Shoulder J1 L/R (`lymb` mount) | RS03 (Ø107×56.6) | 2 | `torc pro` ×2 | 4× M2.5 (`6.825 mm` standoffs) on `torso-spine` (`x = -54.0`) |
| Torso | Neck / `skul pro` | — (in `skul pro`) | — | `torc mini` ×1 | 4× M2.5 (`10.5 mm` standoffs) under `cnc-neck-flange` spider tabs (`NECK_X = +4.0 mm`, `Ø78 → Ø72 → Ø78` collar) |
| Legs | Hip pitch L/R | RS04 | 2 | `torc max` ×2 (thigh web) | 4× M3 (`4.0 mm` standoffs) on `thigh-lower-c` |
| Legs | Hip yaw L/R | RS04 (Ø120×52.2) | 2 | *(paired above)* | — |
| Legs | Knee pitch L/R | RS04 (Ø120×52.2) | 2 | `torc max` ×2 (shin web) | 4× M3 (`3.0 mm` standoffs) on `shin-c` |
| Legs | Ankle diff L/R (calf pair) | RS02 (Ø78.4×41.5) | 4 | *(paired above)* | Internal `rs02_stand` into `shin-c` |

### Knee & Hip-Yaw RS04 Sizing Note (matched to Booster T2)
- **Booster T2 knee reference:** direct coaxial joint (no linkage/reduction), `135 N·m` URDF effort limit (`140 N·m` max joint peak), `20.9 rad/s`, `0..148°` range, ~`Ø152 × 108 mm` knee housing at `1.4 m` / `42 kg`.
- **Knee fit (RS04):** `RS04` (`Ø120×52.2`, `120 N·m` peak / `25 N·m` cont) is the closest RobStride to T2's knee class. It fits the locked Option C `Ø128` thigh with `4.0 mm` radial wall (`r = 64 mm` shell over `r = 60 mm` can) and `r = 65 mm` knee drum (`5 mm` wrap); shin clevis cut `r = 67 mm` gives the `2 mm` reveal.
- **Static squat check (~28–32 kg total humanoid mass, ~15 kg per leg standing / ~24 kg single-leg peak):** at 45° knee bend (`~0.24 m` CoM lever), static holding torque is ~`35 N·m` total (**~`17.5 N·m`/knee** double-leg, **~`35 N·m`** single-leg stance) — within RS04 peak (`120 N·m`) and above RS03 continuous (`13 N·m`); RS04 continuous (`25 N·m`) covers double-leg but not sustained single-leg squat.
- **Hip yaw (RS04):** T2 publishes no per-joint torque, only ±160° hip-yaw range, a `140 N·m` max joint peak and direct cross-roller PMSM joints; `RS04` (`120 N·m` peak, ~`35–40 N·m` rated, `1.42 kg`) is the only RobStride in that class and makes hip roll / pitch / yaw / knee one SKU. Replaces `RS03` (`60 N·m` / ~`21 N·m`, ~`0.88–0.90 kg`): **+~0.53 kg per leg**. Output boss stays on the seam (`z −286.1`); stator top drops `−229.5 → −233.9`. The Ø128 thigh is unchanged: the probe shows ≥ `3.5 mm` from the `r = 60` can to the shell surface (`r = 63.5` gives `0` protrusion, `r = 66` gives `34 cm³`).
- **`lymb` J1 flank datum:** `lymb v11` (`e82c47b`) uses `55.0 mm` stalk (`Ø106 OD`) vs `torso_mech.loon`'s `56.6 mm` RS03 stack (`1.6 mm` nominal recess on the torso shoulder cheek).

## 5. Fastener BOM (Body Skeleton + `torc` Mounts)

| Conn | Interface | Fastener | Qty | BCD / Pattern | Torque |
| --- | --- | --- | --- | --- | --- |
| F1 | Hip-roll RS04 stators → `pelvis-chassis` | M4×10 SHCS | 20 | 2× 10 @ Ø106 | 2.8 N·m |
| F2 | Waist-yaw RS04 stator → `pelvis-chassis` deck | M4×10 SHCS | 10 | 10 @ Ø106 | 2.8 N·m |
| F3 | Waist-yaw RS04 output → `waist-turret` | M5×10 SHCS + 9×1 washer | 9 | 9 @ Ø36 + 3 pins | 5.5 N·m |
| F4 | Hip-roll RS04 outputs → `cnc-hip-arm-l/r` | M5×16 SHCS | 18 | 2× (9 @ Ø36 + 3 pins) | 5.5 N·m |
| F5 | Waist-lean RS04 stators → `torso-spine` | M4×10 SHCS | 20 | 2× 10 @ Ø106 | 2.8 N·m |
| F6 | J1 RS03 stators → `shoulder-bridge` | M4×10 SHCS | 16 | 2× 8 @ Ø98 | 2.8 N·m |
| F7 | Hip-pitch RS04 outputs → `thigh-upper-c` | M5×10 SHCS + 9×1 washer | 18 | 2× (9 @ Ø36 + 3 pins) | 5.5 N·m |
| F8a | Hip-yaw spacer rings → RS04 rear | M4×10 SHCS | 20 | 2× 10 @ Ø106 | 2.8 N·m |
| F8b | `thigh-upper-c` → hip-yaw spacer rings | M4×10 SHCS | 12 | 2× 6 @ Ø106 | 2.8 N·m |
| F9 | Hip-yaw RS04 outputs → `thigh-lower-c` | M5×10 SHCS + 9×1 washer | 18 | 2× (9 @ Ø36 + 3 pins) | 5.5 N·m |
| F10a | Knee spacer rings → RS04 rear | M4×10 SHCS | 20 | 2× 10 @ Ø106 | 2.8 N·m |
| F10b | `thigh-lower-c` → knee spacer rings | M4×10 SHCS | 18 | 2× 9 @ Ø106 | 2.8 N·m |
| F11 | Knee RS04 outputs → `shin-c` | M5×10 SHCS + 9×1 washer | 18 | 2× (9 @ Ø36 + 3 pins) | 5.5 N·m |
| F12 | Calf RS02 stators → `shin-c` standoffs | M4×16 SHCS | 16 | 4× 4 @ Ø52 | 2.8 N·m |
| F13 | Calf RS02 outputs → crank arms | M4×14 SHCS | 24 | 4× 6 @ Ø24 | 2.8 N·m |
| F14 | Heim joints (M6 spherical) → cranks & foot tabs | M6×20 SHCS + nylon locknut | 8 + 8 | 4/leg | 8.0 N·m |
| F15 | `torc max` (6×) → pelvis/thigh/shin webs | M3×10 hex standoff + M3×14 SHCS | 24 + 24 | Ø55 BCD (±28°/±152°) | 1.0 N·m |
| F16 | `torc pro` (2×) → `torso-spine` | M2.5×6.8 standoff + M2.5×14 SHCS | 8 + 8 | Ø48 BCD (±28°/±152°, A2.4) | 0.6 N·m |
| F17 | `torc mini` (1×) → `cnc-neck-flange` | M2.5×10.5 standoff + M2.5×14 SHCS | 4 + 4 | Ø32 BCD (±45°/±135°) | 0.6 N·m |

**Consolidated total (recounted from the rows above):** `309` screws (`M4×10`: 136, `M4×14/16`: 40, `M5×10`: 63, `M5×16`: 18, `M6×20`: 16, `M3`: 24, `M2.5`: 12), `36` standoffs, `63` M5 washers, plus locknuts for F14.

**RS04 ring joints, how much they hold (hand calculation, not tested):** the 9 plate screws at the knee hold about 180 N·m by friction and the 6 at hip yaw about 119 N·m, against the motor's 120 N·m peak. So hip yaw has no margin until it gets dowels or a proven screw-shear path.

## 6. Kinematic Joint-Range Sweep (`vcad check-joint-range --chain`)

Run on `body/loon/full_mech_kin.loon` (folded skeleton + actuators + electronics + full locked PA12 shells; `--step 5..10`, `--resolution 2..3 mm`):

| Joint | Limits (deg) | Free Range (deg) | Status / First Hit |
| --- | --- | --- | --- |
| `waist_yaw` | `-90..+90` | **`-90..+90`** | PASS |
| `waist_roll` | `-25..+25` | **`-25..+25`** | PASS |
| `waist_pitch` | `-25..+45` | **`-25..+45`** | PASS |
| `l_hip_roll` / `r_hip_roll` | `-24..+48` / `-48..+24` | **`-24..+48` / `-48..+24`** | PASS (Option D rear wall clears full roll) |
| `l_hip_yaw` / `r_hip_yaw` | `-45..+45` | **`-45..+45`** | PASS |
| `l_ankle_pitch` / `r_ankle_pitch` | `-35..+35` | **`-35..+35`** | PASS |
| `l_ankle_roll` / `r_ankle_roll` | `-20..+20` | **`-10..+20` (L) / `-20..+20` (R)** | `l_ft_c ↔ l_heim` single-voxel open-chain graze (`276 mm³` at `-15°`); real closed-loop linkage articulates together |
| `l_hip_pitch` / `r_hip_pitch` | `-110..+50` | **`-30..+50` (L) / `-95..+50` (R)** | `l_tu_sh ↔ l_hr_arm` (`228 mm³` solid-loft graze at `-35°`); pelvis shell hit at **`-100°`** (`2.9 cm³`) |
| `l_knee` / `r_knee` | `0..+130` | **`0..+100`** *(was `+65°`)* | **`sh_sh ↔ tl_sh`** shell pinch at `+105°` (`38.2 cm³` pair overlap) with coaxial `r = 65.0` knee drum (RS04 covered, smooth hamstring taper) |

### Open Items Before Cutting Metal
1. **Deep-squat knee range (`+100° → +130°`, T2 is `+148°`):** Smooth hamstring-to-popliteal taper + coaxial `r = 65 mm` knee drum raised free flexion from `+65°` to **`+100°`** with zero exposed RS04 and zero sharp notch; reaching T2's `+148°` (or the `+130°` limit) requires either flattening the calf swell or switching to a two-link knee fairing.
2. **Upper-thigh hollow entry slot & pelvis front lip:** Real hollow `3 mm` PA12 upper thigh shell needs an inboard slot around `cnc-hip-arm` (eliminates the `228 mm³` solid-loft artifact at `l_hip_pitch = -35°`); `-100°` pelvis cup graze (`2.9 cm³`) sits beyond normal deep squat.
3. **Knee thermal duty:** RS04 continuous (`25 N·m`) covers the `17.5 N·m` double-leg static squat but not sustained `35 N·m` single-leg stance; verify duty or add reduction before heavy-dynamic locomotion.
4. **Provisional `torc max` / `torc mini` hole patterns:** Lock exact BCD once `torc max` and `torc mini` PCBs leave concept layout (only `torc pro` A2.4 is measured today).
5. **`skul pro` interface locked (`claude/desk-head @ 6776060`):** `NECK_X = +4.0 mm`, `CHEST_NECK_Z = 536.0 mm`, `Ø78 → Ø72 → Ø78 mm` collar, open `Ø68 mm` pass-through, `CHUK_BORE_R = 30.0 mm` (`Ø60.0 mm`, `1.0 mm` radial clearance over `skul pro`'s `Ø58.0 mm` column), `CHUK_RING_R = 39.8 mm` (`Ø79.6 mm` orange ring kept at `+0.8 mm` proud — not widened to `Ø82 mm`), `cnc-neck-flange` 4-spoke spider tabs, `torc mini` flush on `10.5 mm` standoffs.
