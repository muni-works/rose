# rose mini v2 — Fastener, Sheet-Metal & Joint-Range Audit

> **Do not make any metal part or buy motor screws from this file: the motor mounts are wrong.** RS02 and RS06 bolt circles, mounting side and RS06 length don't match the RobStride manuals. Details are at the top of the `*_mech.loon` files.

> **Do not make the torso / chest shell (`cover-chest`): wrong geometry in export.** vcad exports it as an open mesh without an error. Don't slice, quote or order it until vcad is fixed and the re-export passes the checks at the top of `body/loon/mini/torso.loon`.

Native parametric Loon build (`body/loon/mini/*.loon`, zero Python / zero STL intermediaries). K1-class **1,058.6 mm** humanoid (`7.12` heads tall w/ real `skul mini` height) sized around real **RobStride RS06 / RS02 / RS00** actuator envelopes, synced to **`skul mini`** (`head/desk/SKUL.md`) and **`lymb mini`** (`lymb_mini_folded.loon`).

## Proportion Summary (Before → Re-proportioned)

| Ratio | Previous (`v4`) | Re-proportioned (`v6`) | Notes |
| --- | ---: | ---: | --- |
| Total height (`H`) | `1,005.0 mm` | **`1,058.6 mm`** | Real `148.6 mm` `skul mini` ovoid (`7.12` heads) |
| Chest W × D × H | `250.6 × 144.9 × 208.4` | **`258.4 × 144.9 × 214.4`** | `FLANK_Y = 99.5`, `CHEST_WCOL = 0.76`, `J1_DRUM_R = 39.3` |
| Waist W × D (`waist/chest`) | `114.0 × 94.0` (`0.45`) | **`158.0 × 100.0` (`0.61`)** | Flush superellipse Muni orange reveal ring |
| Pelvis W × D × H (`pelvis/waist`) | `191.0 × 111.0 × 143.0` (`1.68`) | **`185.0 × 111.0 × 143.0` (`1.17`)** | Removed `-10%` top pinch; no pear flare |
| Thigh : Shin (`thigh/shin`) | `166 : 260 mm` (`0.64`) | **`218 : 228 mm` (`0.96`)** | `LEG_KNEE_Z = -344`, `LEG_ANKLE_Z = -572`, `LEG_SOLE_Z = -618` |
| Thigh W/L | `0.62` | **`0.47`** | Longer sculpted lower thigh (`+52 mm`) |
| Stance outer / Chest W | `1.08` | **`1.04`** | Balanced athletic stance |
| Foot L × W (`foot/H`) | `190.0 × 84.0` (`0.189`) | **`162.0 × 76.0` (`0.153`)** | Sole plate trimmed to `x ∈ [-34, 86]` |

## Headline Numbers (`vcad eval-json` at 2026-12-20)

| Group | Parts | Material / Process | Measured Mass |
| --- | ---: | --- | ---: |
| Folded chassis / skeleton | 12 | `3.175 mm` (`1/8"`) **5052-H32** (`ρ = 2.68 g/cm³`, `R_in = 1t`, `K = 0.44`) | **1,752.1 g** |
| CNC billet hubs + cranks | 7 | **6061-T6** CNC (`ρ = 2.70 g/cm³`) | **382.6 g** |
| Ankle pushrods + jam collars | 2 sets | **7075-T6** Ø6.0 rod + collars (`ρ = 2.81 g/cm³`) | **40.5 g** |
| Total structural aluminum | 21 | — | **2,175.2 g** *(vs `4,206.7 g` on `rose full`, `-63.3 g` vs `v6`)* |
| M6 heim joints (8×) | 2 sets | **Steel** (`ρ = 7.85 g/cm³`) | **33.8 g** *(`-6.9 g` vs `v6`)* |

All **23/23** shell parts (`full_trunk.loon`), **70/70** cutaway parts (`full_mech.loon`), and **47/47** kinematic parts (`full_mech_kin.loon`) pass `vcad eval-json` with zero failures or warnings. Option B calf packaging (`RS00` tightened to `z = -424 / -486 mm`, front-face X-normal `torc mini` at `x = +27.5 mm`) trims the calf outer envelope from `102.4 × 108.3 mm` (`91.0%` of `rose full` `112.5 mm`) to **`80.2 × 85.5 mm`** (`71.3%` of `rose full`), clears the knee cutout cleanly, and verifies **`0.0 mm³`** poke-through and motor/`torc` overlap on both left and right legs.

## Part-by-Part Mass Breakdown

| # | Part | Process / Stock | Vol (cm³) | Mass (g) | Notes |
| ---: | --- | --- | ---: | ---: | --- |
| 1 | `al-pelvis-chassis` | 3.175 mm 5052-H32 | 69.37 | 185.9 | Dual RS06 hip-roll bulkhead + split deck bend relief |
| 2 | `al-pelvis-yaw-cap` | 3.175 mm 5052-H32 | 41.40 | 111.0 | Inverted U-cap carrying RS02 waist-yaw |
| 3 | `al-torso-rail-l/r` | 3.175 mm 5052-H32 | 62.99 ea | 168.8 ea | Folded C-channel spine (`112 mm` clear `hart`/`nerv` bay) |
| 4 | `al-torso-lower-deck` | 3.175 mm 5052-H32 | 35.69 | 95.7 | Folded waist-yaw mount deck (`z = 84.0`) |
| 5 | `al-torso-upper-deck` | 3.175 mm 5052-H32 | 28.61 | 76.7 | Folded neck bridge deck (`z = 260.0`) |
| 6 | `al-thigh-l/r` | 3.175 mm 5052-H32 | 87.80 ea | 235.3 ea | Upper + lower folded thigh C-channels (`HP → HY → KN`) |
| 7 | `al-shin-l/r` | 3.175 mm 5052-H32 | 62.46 ea | 167.4 ea | Tightened Option B C-channel (`x ∈ [-19, 19]`, `z ≥ -552.0`) |
| 8 | `al-foot-l/r` | 3.175 mm 5052-H32 | 26.10 ea | 69.9 ea | Sole plate (`x ∈ [-34, 86]`) + twin ankle clevis gussets |
| 9 | `cnc-hip-arm-l/r` | 9 mm 6061-T6 CNC | 28.22 ea | 76.2 ea | Sweeps inside `x ∈ [-35.5, -26.5]` (keeps Option D rear unbroken) |
| 10 | `cnc-neck-flange` | 6 mm 6061-T6 CNC | 9.77 | 26.4 | Open `Ø46` bore + 4 spider tabs (`±45°/±135°`) for `torc mini` |
| 11 | `cnc-ankle-yoke-l/r` | 6061-T6 CNC pocketed | 34.37 ea | 92.8 ea | Weight-relieved cross-yoke (`pocket_x` + `pocket_y`) |
| 12 | `cranks-l/r` (2 ea) | 4.5 mm 6061-T6 CNC | 3.37 ea | 9.1 ea | RS00 calf crank arms (`z = -424 / -486`, knee-cleared) |
| 13 | `jam-l/r` (2 ea) | 7075-T6 CNC | 0.94 ea | 2.6 ea | Pushrod jam collars (`r = 5.0`) |
| 14 | `pushrods-l/r` (2 ea) | 7075-T6 Ø6.0 | 6.27 ea | 17.6 ea | Dual differential ankle pushrods (`x = -22.0`) |
| 15 | `heims-l/r` (4 ea) | M6 steel | 2.15 ea | 16.9 ea | Top crank + bottom foot spherical bearings (`y = ±26..31.5`) |

Press-brake standard (shared with `rose full` & `lymb mini`): `t = 3.175 mm`, `R_in = 3.175 mm (1t)`, `R_out = 6.350 mm (2t)`, `K = 0.44`, `BA = 7.182 mm`, `BD = 5.518 mm`.

## Actuator & `torc` Controller Fleet (Body-Only)

| Zone | Joint | Actuator | Qty | Controller | Mount |
| --- | --- | --- | ---: | --- | --- |
| Pelvis | Hip roll L/R | RS06 (`Ø88×64`, 36 N·m, 8 A cont) | 2 | `torc pro` ×2 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` brass standoffs) |
| Pelvis | Waist yaw | RS02 (`Ø78.5×41.5`, 17 N·m, 4.4 A cont) | 1 | `torc pro` ×1 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` brass standoffs) |
| Torso | Shoulder J1 L/R (`lymb mini`) | RS02 (`Ø78.5×41.5`, external arm) | 2 | *(owned by `lymb mini`)* | `10°` canted flank sockets (`FLANK_Y = ±99.5 mm`; `J1_DRUM_R = 39.3`, `J1_BORE_R = 40.3`, `J1_OPEN_R = 36.3`, `J1_BEZEL_R = 39.8`) |
| Torso | Neck / `skul mini` | — (in `skul mini`) | — | `torc mini` ×1 (`$79`) | 4× M2.5 @ `Ø32` provisional BCD (`8 mm` standoffs) under `cnc-neck-flange` |
| Legs | Hip pitch L/R | RS06 (`Ø88×64`) | 2 | `torc pro` ×2 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` standoffs) |
| Legs | Hip yaw L/R | RS02 (`Ø78.5×41.5`) | 2 | *(paired w/ hip pitch)* | — |
| Legs | Knee pitch L/R | RS06 (`Ø88×64`) | 2 | `torc pro` ×2 (`$139`) | 4× M2.5 @ `Ø48` A2.4 BCD (`6 mm` standoffs) |
| Legs | Ankle diff L/R | RS00 (`Ø57×51`, 3.6 A cont) | 4 | `torc mini` ×2 (`$79`) | Front-face X-normal (`x = +27.5`), 4× M2.5 @ `Ø32` BCD (`5.325 mm` standoffs) |

Total body-only `torc` fleet modeled in `full_mech.loon`: **7× `torc pro` (`$973`) + 3× `torc mini` (`$237`) = `$1,210`** *(10 boards total: `hr-l/r`, `wy`, `hp-l/r`, `kn-l/r` on `torc pro`; `neck`, `ank-l/r` on `torc mini`; `RS06` is 8 A cont / `RS00` is 3.6 A cont so `torc pro` 35 A and `torc mini` 15 A give >4× headroom with no `torc max` needed).*

## `skul mini` & `lymb mini` Interfaces

- **`skul mini`** (`head/desk/SKUL.md`): `127.2 × 106.0 × 146.6 mm`, `44.0 mm` IPD, unified PA12 collar `Ø64 → Ø59.6 → Ø64 mm`, `torc mini` (`$79`). Torso matches `CHEST_NECK_Z = 294.0 mm`, `NECK_X = +4.0 mm`, open `Ø46 mm` bore on `cnc-neck-flange`.
- **`lymb mini`** (`lymb_mini_folded.loon`): `J1 = RS02` (`Ø78.5 × 41.5 mm`; `4× M4` Ø52 back, `6× M4` Ø24 output). Matches the rose mini J1 flank socket: `FLANK_Y = ±99.5 mm`, `10°` cant, `J1_DRUM_R = 39.3 mm`, `J1_BORE_R = 40.3 mm`, `J1_OPEN_R = 36.3 mm`, `J1_BEZEL_R = 39.8 mm`.

## 13-DOF Kinematic Sweep (`vcad check-joint-range --chain --step 5 --resolution 2`)

| Joint | Limits (deg) | Free Range (deg) | Status |
| --- | :---: | :---: | --- |
| `waist_yaw` | `-90 .. +90` | `-90 .. +90` | PASS |
| `l_hip_roll` | `-24 .. +48` | **`-5 .. +48`** | Solid `hip_cov`/pelvis graze at `-10°` |
| `r_hip_roll` | `-48 .. +24` | **`-48 .. +5`** | Solid `hip_cov`/pelvis graze at `+10°` |
| `l_hip_yaw` | `-45 .. +45` | `-45 .. +45` | PASS |
| `r_hip_yaw` | `-45 .. +45` | `-45 .. +45` | PASS |
| `l_ankle_pitch` | `-35 .. +35` | `-35 .. +35` | PASS |
| `r_ankle_pitch` | `-35 .. +35` | `-35 .. +35` | PASS |
| `l_ankle_roll` | `-20 .. +20` | `-20 .. +20` | PASS *(recovered via `shin_ch` `z ≥ -552.0`)* |
| `r_ankle_roll` | `-20 .. +20` | `-20 .. +20` | PASS *(recovered via `shin_ch` `z ≥ -552.0`)* |
| `l/r_knee` | `0 .. +128` | **`0 .. +80`** | Hamstring/calf graze at `+85°` (`+10°` vs `v4`) |
| `l/r_hip_pitch` | `-110 .. +50` | **`-70 .. 0`** | Solid upper-thigh graze on `hr_cov`/pelvis |

## Open Items Before Cutting Metal

1. **Hollow upper-thigh shell slot:** Replace solid upper-thigh loft with a hollow `3 mm` shell + inboard entry slot to clear `l/r_hip_pitch` across full `-110..+50°` and `l/r_hip_roll` adduction to `-24°`. Also add `~1.5 mm` relief inside the front corner of `thigh_u` to remove the two hairline `RS06` slivers visible in the cutaway render.
2. **Knee flexion `+80° → +95°+`:** Trim lower-thigh rear hamstring loft or deepen calf rear tuck if deeper squat is needed (coaxial `r = 47 mm × 82 mm` barrel encloses `RS06` `Ø88×64`, and dual `RS00` calf motors clear both the knee cutout and white shell with `0.0 mm³` overlap).
3. **Provisional `torc mini` hole pattern:** Lock exact BCD once `torc mini` PCB exits concept layout.
