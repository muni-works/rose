# lymb v11 Engineering & DFM Closeout

Verified geometry, interference, thermal, structural, and manufacturing decisions for moving lymb v11 from solid massing shell to buildable hardware on the Muni (`vcad` / Loon / Rust) stack.

## 1. Fit, Interference & Visual Glitch Fixes (Verified)

- **Elbow & J5 wall protrusions fixed (`arm/rose_fork.py`):**
  - Moving the forearm underside crease lift inside the superellipse loft exposed the bottom corners of the `upperd` riser/wall (`#24/#25`, 4.1 mm) and `yoke` riser/wall (`#36/#37/#38`, 7.1 mm).
  - Updated `V11_EL_WALL = 0.205` (riser A/B `x = -90.2`), `V11_WR_WALL = 0.443` (riser A/B `x = -52.2`, `z_lo = -0.0105`).
  - Combined-skin protrusion check (`cov2`) dropped from **62 points back to 8** (only the 8 expected turret-tower points crossing the 5 mm shoulder saddle gap).
- **Yoke neck T-nut interference fixed (`arm/rose_fork.py`):**
  - `arm/audit.py` flagged a 0.8 mm overlap between `fore actuator #35` and `yoke kitplate #38` caused by a 12 mm T-nut slot inside a 2.4 mm neck span.
  - Guarded the neck T-nut cut with `abs(x1 - xo) >= 0.014`. Re-running `arm/audit.py` across all **207 poses** now reports **0 interferences** (minimum crush gap: 8.0 mm at `J2 = +20 deg`).
- **Motor-to-skin radial margins (all pass >= 1.2 mm):**
  - J1: +12.2 mm | J2: +7.6 mm | J3: +1.51 mm | J4: +1.51 mm | J5: +1.21 mm | J6: +2.29 mm (J7 opens intentionally at the orange ring).

## 2. Thermal Solution (`arm/thermal_v11.json`)

A closed PA12 MJF mono-shell severely insulates the high-torque pitch actuators (J2 continuous hold drops from 1.90 kg bare to **0.61 kg**; even 29% hex vents only recover J2 to 0.76 kg).

- **Design of record:** Flush **black-anodized 6061-T6 knob caps** on both cheeks (`±y`) of J2 (`r = 46 mm`), J4 (`r = 38 mm`), and J6 (`r = 29 mm`), plus flush 6061 **collar bands** around J3 (`x = 108..142`) and J5 (`x = 405..425`), coupled to the stator cans via **0.25 mm silicone thermal gap pads** (3 W/m·K).
- **Verified derates (`arm/thermal_v11.json`):**
  - `J2: 0.860`, `J3: 0.873`, `J4: 0.844`, `J5: 0.904`, `J6: 0.849`, `J7: 0.713`.
- **Verified continuous horizontal hold (`arm/fork_checks.py` with `LYMB_V11=1`):**
  - Bare flange: **J2 1.41 kg**, **J4 1.88 kg**, **J6 1.49 kg**, **J3 1.96 kg**.
  - With gripper v2 (485 g, tips at 789 mm): **J2 0.93 kg**, **J4 1.32 kg**, **J6 0.95 kg**, **J3 1.40 kg**, **J5 0.99 kg**.

## 3. Structural & Mechanical Closeout

- **Riser plate stiffness (4.83 mm 6061-T6):**
  - J4 riser: peak in-plane bending stress **110 MPa** (2.5x safety factor vs 276 MPa yield), 0.30 mm tip deflection under 25 N lateral load.
  - J6 riser: peak stress **44 MPa** (6.3x SF), 0.06 mm deflection.
  - Structural sag budget: **0.43 mm sag / 0.15 mm twist** (both inside 0.5 / 0.5 mm spec).
- **Shoulder saddle tower slot:**
  - Turret neck (`NECK_B = 50 mm`) encloses the twin 4.83 mm 6061-T6 tower plates at `y = ±35 mm`. Mill two 5.2 mm x 18 mm pass-through slots into the saddle floor so the towers bolt cleanly to the J1 turret plate with 0.2 mm radial clearance and zero skin contact.
- **RS03 front-mount lugs (J3 / J4):**
  - Use the RS03 front lug face (8x M4 on 68 mm BCD) directly against the 4.83 mm kitplate with 1.5 mm counterbored locating bosses; eliminates the legacy rear adapter ring and keeps total link length within the 300 mm upper / 200 mm forearm budget.
- **Humanoid body-mount clearance (`Z_SH + 18 mm` & chest J2):**
  - Desk `Z_SH = 150 mm` clears the tulip base across `J2 = -160..+15 deg`. On the humanoid torso, raising the shoulder mount by `+18 mm` (or canting the chest side plate 8 deg inboard) unlocks full forward/downward reach (`J2` down to `-165 deg`) with > 10 mm torso skin clearance.
- **Cable routing & roll soft stops:**
  - Internal harness clears the J3 cartridge by **1.7 mm** and J7 by **2.3 mm** over `±180 deg` (`fork_checks.py`).
  - Enforce firmware soft stops at **`±170 deg`** on J1, J3, J5, and J7 (with a 10 deg hard-bumper margin on the internal service loop) so standard 24 V + CAN silicone-jacketed harnesses run without slip rings.

## 4. Buildable Shell & End-Effector Interface

- **Clamshell split & walling:**
  - Split `upper-prox`, `upper-dist`, `fore-prox`, `fore-yoke`, and `wrist-shell` along the **`y = 0` midplane** into left/right MJF PA12 shells (**1.2 mm nominal wall**, 2.0 mm local boss surround).
  - **Fastening:** 2x M2.5 heat-set inserts (OD 3.5 mm) per seam half on the underside (`-z`) + 2x 2.0 mm molded alignment pins + 1x snap lip along the top ridge (`+z`), hidden inside the 0.8 mm x 0.6 mm parting shadow line.
  - **Thermal cap retention:** Each 6061 knob cap seats in a 1.5 mm stepped rebate in the PA12 shell and threads directly into 2x M2.5 tapped holes on the internal kitplate (clamping the 0.25 mm gap pad at ~15% compression).
- **J7 end-effector interface (`arm/lymb_v11.loon`):**
  - **ISO 9409-1-50-4-M6** machined 6061-T6 tool flange (`OD 63 mm`, 8 mm thick, 4x M6 on 50 mm BCD + 1x 6 mm dowel pin) directly distal of the orange accent ring (`x = 609.43..617.43 mm`).
  - **Recessed 4-pin CAN + 24 V pass-through pocket** (`18 x 10 x 6 mm` centered on the flange face) for blind-mate gripper power and CAN bus with zero external pigtail.

## 5. Native Loon / `vcad` Port (`arm/lymb_v11.loon`)

- Authored **`arm/lymb_v11.loon`** as a standalone, zero-Python `vcad` Loon module (matching `head/cortex.loon` conventions: superellipse `n=3` lofts, cosine/superellipse lookup tables, native `[loft ...]`, `[difference ...]`, `[assembly ...]`).
- Includes all 7 links, J1 tulip base, turret saddle, lifted underside creases, J3/J5 3 mm seams, orange J7 ring, flush 6061 thermal knob caps + collar bands, and the ISO-50 J7 tool flange + recessed CAN/24 V pocket.
- **Remaining migration items off legacy Python:**
  - Port the internal 6061 kitplate/riser structural skeleton (`arm/rose_fork.py`) into `arm/lymb_v11_frame.loon` so `lymb_v11.loon` composes skin + frame in one Loon assembly.
  - Port the 207-pose collision/interference sweep (`arm/audit.py`) and thermal/gravity solver (`arm/fork_checks.py`) into a small Rust binary using `vcad` + `phyz`.
