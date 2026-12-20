# rose mini v2 — Fastener, Sheet-Metal & Joint-Range Audit

Native parametric Loon build (`body/loon/mini/*.loon`, zero Python / zero STL intermediaries). K1-class **~1,027 mm** humanoid sized around real **RobStride RS06 / RS03 / RS02 / RS00** actuator envelopes, synced to **`skul mini`** (`head/desk/SKUL.md`) and **`lymb mini`** (`lymb_mini_folded.loon`).

## Headline Numbers (`vcad eval-json` at 2026-12-20)

| Group | Parts | Material / Process | Measured Mass |
| --- | ---: | --- | ---: |
| Folded chassis / skeleton | 12 | `3.175 mm` (`1/8"`) **5052-H32** (`ρ = 2.68 g/cm³`, `R_in = 1t`, `K = 0.44`) | **1,781.2 g** |
| CNC billet hubs + cranks + collars | 9 | **6061-T6** CNC (`ρ = 2.70 g/cm³`) | **392.3 g** |
| Ankle pushrods (4×) | 2 pairs | **7075-T6** Ø6.4 rod (`ρ = 2.81 g/cm³`) | **48.4 g** |
| Total structural aluminum | 23 | — | **2,221.9 g** *(vs `4,206.7 g` on `rose full`)* |
| M6 heim joints (8×) | 2 sets | **Steel** (`ρ = 7.85 g/cm³`) | **40.7 g** |

All **23/23** shell parts (`full_trunk.loon`) and **70/70** cutaway parts (`full_mech.loon`) pass `vcad eval-json` with zero degenerate solids.

## Part-by-Part Mass Breakdown

| # | Part | Process / Stock | Vol (cm³) | Mass (g) | Notes |
| ---: | --- | --- | ---: | ---: | --- |
| 1 | `al-pelvis-chassis` | 3.175 mm 5052-H32 | 69.37 | 185.9 | Dual RS06 hip-roll bulkhead + split deck bend relief |
| 2 | `al-pelvis-yaw-cap` | 3.175 mm 5052-H32 | 41.40 | 111.0 | Inverted U-cap carrying RS02 waist-yaw |
| 3 | `al-torso-rail-l/r` | 3.175 mm 5052-H32 | 62.99 ea | 168.8 ea | Folded C-channel spine (`112 mm` clear `hart`/`nerv` bay) |
| 4 | `al-torso-lower-deck` | 3.175 mm 5052-H32 | 35.69 | 95.7 | Folded waist-yaw mount deck (`z = 84.0`) |
| 5 | `al-torso-upper-deck` | 3.175 mm 5052-H32 | 28.61 | 76.7 | Folded neck bridge deck (`z = 260.0`) |
| 6 | `al-thigh-l/r` | 3.175 mm 5052-H32 | 67.26 ea | 180.3 ea | Upper + lower folded thigh C-channels (`HP → HY → KN`) |
| 7 | `al-shin-l/r` | 3.175 mm 5052-H32 | 83.48 ea | 223.7 ea | Tucked calf C-channel (knee RS06 → dual RS00 → ankle) |
| 8 | `al-foot-l/r` | 3.175 mm 5052-H32 | 31.05 ea | 83.2 ea | Sole plate + twin ankle clevis gussets (`z = -586..-562`) |
| 9 | `cnc-hip-arm-l/r` | 9 mm 6061-T6 CNC | 28.22 ea | 76.2 ea | Sweeps inside `x ∈ [-35.5, -26.5]` (keeps Option D rear unbroken) |
| 10 | `cnc-neck-flange` | 6 mm 6061-T6 CNC | 9.77 | 26.4 | Open `Ø46` bore + 4 spider tabs (`±45°/±135°`) for `torc mini` |
| 11 | `cnc-ankle-yoke-l/r` | 6061-T6 CNC pocketed | 34.37 ea | 92.8 ea | Weight-relieved cross-yoke (`pocket_x` + `pocket_y`) |
| 12 | `cranks-l/r` (2 ea) | 5 mm 6061-T6 CNC | 4.16 ea | 11.2 ea | 22 mm c-to-c RS00 calf crank arms |
| 13 | `jam-l/r` (2 ea) | 6061-T6 CNC | 1.02 ea | 2.7 ea | Pushrod jam collars |
| 14 | `pushrods-l/r` (2 ea) | 7075-T6 Ø6.4 | 8.61 ea | 24.2 ea | Dual differential ankle pushrods |
| 15 | `heims-l/r` (4 ea) | M6 steel | 2.59 ea | 20.4 ea | Top crank + bottom foot spherical bearings |

Press-brake standard (shared with `rose full` & `lymb mini`): `t = 3.175 mm`, `R_in = 3.175 mm (1t)`, `R_out = 6.350 mm (2t)`, `K = 0.44`, `BA = 7.182 mm`, `BD = 5.518 mm`.

## Actuator & `torc` Controller Fleet (Body-Only)

| Zone | Joint | Actuator | Qty | Controller | Mount |
| --- | --- | --- | ---: | --- | --- |
| Pelvis | Hip roll L/R | RS06 (`Ø88×64`, 36 N·m, 8 A cont) | 2 | `torc pro` ×2 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` brass standoffs) |
| Pelvis | Waist yaw | RS02 (`Ø78.5×41.5`, 17 N·m, 4.4 A cont) | 1 | `torc pro` ×1 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` brass standoffs) |
| Torso | Shoulder J1 L/R (`lymb mini`) | RS03 (`Ø107×56.6`, external arm) | 2 | *(owned by `lymb mini`)* | `10°` canted flank sockets (`FLANK_Y = ±116 mm`) |
| Torso | Neck / `skul mini` | — (in `skul mini`) | — | `torc mini` ×1 (`$79`) | 4× M2.5 @ `Ø32` provisional BCD (`8 mm` standoffs) under `cnc-neck-flange` |
| Legs | Hip pitch L/R | RS06 (`Ø88×64`) | 2 | `torc pro` ×2 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` standoffs) |
| Legs | Hip yaw L/R | RS02 (`Ø78.5×41.5`) | 2 | *(paired w/ hip pitch)* | — |
| Legs | Knee pitch L/R | RS06 (`Ø88×64`) | 2 | `torc pro` ×2 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` standoffs) |
| Legs | Ankle diff L/R | RS00 (`Ø57×51`, 3.6 A cont) | 4 | `torc mini` ×2 (`$79`) | 4× M2.5 @ `Ø32` provisional BCD (`6 mm` standoffs) |

Total body-only `torc` fleet modeled in `full_mech.loon`: **7× `torc pro` (`$973`) + 3× `torc mini` (`$237`) = `$1,210`** *(10 boards total: `hr-l/r`, `wy`, `hp-l/r`, `kn-l/r` on `torc pro`; `neck`, `ank-l/r` on `torc mini`; `RS06` is 8 A cont / `RS00` is 3.6 A cont so `torc pro` 35 A and `torc mini` 15 A give >4× headroom with no `torc max` needed).*

## `skul mini` & `lymb mini` Interfaces

- **`skul mini`** (`head/desk/SKUL.md`): `127.2 × 106.0 × 146.6 mm`, `44.0 mm` IPD, unified PA12 collar `Ø64 → Ø59.6 → Ø64 mm`, `torc mini` (`$79`). Torso matches `CHEST_NECK_Z = 288.0 mm`, `NECK_X = +4.0 mm`, open `Ø46 mm` bore on `cnc-neck-flange`.
- **`lymb mini`** (`lymb_mini_folded.loon`): note `lymb_mini_folded.loon` header comment says `Ø100 × 55 mm` for `J1 = RS03`, while `lymb_v11_folded.loon` / `mech_helpers.loon` datasheet envelope is **`Ø107 × 56.6 mm`**. `rose mini` sizes the flank bezel (`J1_BEZEL_R = 54.0 mm`, `J1_BORE_R = 54.5 mm`) for the larger **`Ø107 × 56.6 mm`** envelope so it fits safely either way.

## 13-DOF Kinematic Sweep (`vcad check-joint-range --chain --step 5 --resolution 2`)

| Joint | Limits (deg) | Free Range (deg) | Status |
| --- | :---: | :---: | --- |
| `waist_yaw` | `-90 .. +90` | `-90 .. +90` | PASS |
| `l_hip_roll` | `-24 .. +48` | **`-10 .. +48`** | `331 mm³` solid `hip_cov`/pelvis graze at `-15°` |
| `r_hip_roll` | `-48 .. +24` | **`-48 .. +10`** | `331 mm³` solid `hip_cov`/pelvis graze at `+15°` |
| `l_hip_yaw` | `-45 .. +45` | `-45 .. +45` | PASS |
| `r_hip_yaw` | `-45 .. +45` | `-45 .. +45` | PASS |
| `l_ankle_pitch` | `-35 .. +35` | `-35 .. +35` | PASS |
| `r_ankle_pitch` | `-35 .. +35` | `-35 .. +35` | PASS |
| `l_ankle_roll` | `-20 .. +20` | **`-15 .. +15`** | `267 mm³` yoke/shin graze at `±20°` |
| `r_ankle_roll` | `-20 .. +20` | **`-15 .. +15`** | `267 mm³` yoke/shin graze at `±20°` |
| `l/r_knee` | `0 .. +128` | **`0 .. +70`** | `266 mm³` hamstring/calf graze at `+75°` |
| `l/r_hip_pitch` | `-110 .. +50` | **`-70 .. 0`** | `208–243 mm³` solid upper-thigh graze on `hr_cov`/pelvis |

## Open Items Before Cutting Metal

1. **Hollow upper-thigh shell slot:** Replace solid upper-thigh loft with a hollow `3 mm` shell + inboard entry slot to clear `l/r_hip_pitch` across full `-110..+50°` and `l/r_hip_roll` adduction to `-24°`.
2. **Ankle roll yoke relief:** Chamfer the upper-lateral edge of `cnc-ankle-yoke-l/r` by `2 mm` to recover `±15° → ±20°`.
3. **Knee flexion `+70° → +95°+`:** Trim lower-thigh rear hamstring loft or deepen calf rear tuck if deeper squat is needed (coaxial `r = 47 mm × 84 mm` barrel already encloses `RS06` `Ø88×64` completely).
4. **Provisional `torc mini` hole pattern:** Lock exact BCD once `torc mini` PCB exits concept layout.
5. **Confirm `lymb mini` J1 OD:** Reconcile `lymb_mini_folded.loon` (`Ø100×55`) vs `RS03` datasheet (`Ø107×56.6`).
