# frog

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../electronics/BEFORE_FIRST_SESSION.md).

> **Do not cut or order frog's plates: `wall-front`, `wall-rear` and `yoke-f2` bolt to the backs of the motors (mini, pro and max).** The hole patterns match RobStride's manuals, but they are the front patterns, drawn on plates that sit against the back.
> - max (RS04): the back holes sit 13.2 mm in front of the end of the motor, behind a Ø94 cover, so a flat plate can't reach them.
> - mini (RS02) and pro (RS03, RS06): the manuals show no mount on the back.
> - `yoke-f1` and the output patterns match the manuals. `leg_r8.loon` still has the RS06 at 64 mm; it is 49 mm + 1.5 mm.
>
> The mounts need a redesign before any quote, including the pro package that section 6b calls fab-ready.

frog is a line of 12-DoF hopping quadrupeds (mini / pro / max) built from rose's parts: the cortex head, nerv
limb controllers, rose's plate-and-skin language, and RobStride motors now, with muni's own actuators (rana)
later. It is a design study. Nothing has been ordered, cut or built, every image is a render, and every number
is a model output or an estimate unless its tag says otherwise. v2, written 2026-12-16. It replaces v1, which
used rose's inline limb module (see git history, commit 72e505b).

**v2 is frozen (2026-12-22).** The Python generators behind v2 (`frog.py`, `legu.py`, `sizing.py`, `linkage.py`, `clash.py`, `bom.py`, `charts.py`, `fab/make.py`, `concepts/blockout.py`, `sim/fk.py`, `sim/make_anim.py`) were deleted under the no-new-Python rule; they are in git history before this change. Their committed outputs (`out/`, `fab/<v>/`, `BOM.csv`, `renders/`, `concepts/*.png`, `sim/out/`) stay as frozen v2 artifacts and can no longer be regenerated. Script names below say where a number came from, not a command to run. r8 replaces the CAD in Loon (`leg_r8.loon`, see `REDESIGN-r8.md`); sizing, linkage, BOM and the walk-animation builder are ported to Rust in `frog/sim` (see "Analysis in Rust" below).

**Analysis in Rust (`frog/sim`).** `cargo run --bin sizing`, `--bin linkage`, `--bin bom`, `--bin make-anim` print the v2 reports; add `-- --write` to regenerate `out/sizing.json`, `out/linkage.json`, `BOM.csv` + `out/bom.json`, `sim/out/timeline.json` (+ `frog-pro-anim.loon` where the gitignored `out/pro/frog-pro.loon` and STLs exist). `cargo run --release` is the phyz walk sim (`sim/out/traj.json`). `cargo test` checks every port against the frozen v2 outputs. Known staleness, left as is: `sizing.json`, `bom.json` and `BOM.csv` were made before the last `frog.py` run (dcc0619), so the committed `out/<v>/mass.json` is heavier by 0.03 to 0.05 kg; the tests feed sizing the mass it recorded. Regenerating with `--write` would move mini/pro/max payload and cost figures slightly.

Tags: **[manual]** RobStride RS spec book 2026-10-09 (`~/Developer/robstride_assets`). **[kp]** a kinepedia
record (path given, under `~/Developer/actuator.wiki/data/robots/`). **[lymb]** the lymb line's cost notes
(lymb-line-spec.md). **[model]** output of a script in this folder. **[est]** my estimate, no source.

| ![](renders/frog-pro-34.png) | ![](renders/frog-pro-side.png) |
|---|---|
| frog pro, 3/4 (render) | frog pro, side (render) |
| ![](renders/frog-pro-front.png) | ![](renders/frog-pro-back-34.png) |
| frog pro, front (render) | frog pro, rear 3/4 (render) |
| ![](renders/frog-mini-34.png) | ![](renders/frog-max-34.png) |
| frog mini (render) | frog max (render) |

![](renders/frog-lineup-34.png)

## 1. What changed from v1 (Cam's review, 2026-12-16)

- **Leg.** v1's inline module couldn't swing the thigh through a stride without the knee motor hitting the
  body. v2 uses the Unitree layout (`frog/legu.py`):
  - the hip and knee motors sit coaxially on the hip axis
  - the knee is driven through a four-bar: a crank, a pushrod inside the thigh box, and a shin lobe
  - the ab/ad motors sit in the body corners, axis fore-aft
  - all knees point backwards
- **Skin.** The body is a closed printed shell:
  - wide above the ab/ad cans, narrow belly between the thighs
  - an accent band, side vents and ab/ad hub ports
  - covers and caps on the thighs and motors
- **Hop.** Every variant hops. The hop model is in section 3.
- **Line.** mini / pro / max, one design scaled, with different motors.
- **Payment 100 % up front** once priced. The shop takes no reservations (Cam, 2026-12-16): frog shows as not for sale yet.

## 2. The line

| | mini | pro | max |
|---|---|---|---|
| motors (ab/ad, hip, knee) | RS02, RS02, RS02 | RS03, RS06, RS06 | RS04, RS04, RS04 |
| thigh = shin | 150 mm | 200 mm | 300 mm |
| knee linkage (ratio at stance) | 1.18:1 | 1.78:1 | 1.18:1 |
| mass with battery and head [model] | 12.0 kg | 17.5 kg | 31.3 kg |
| length × width, standing [model] | 597 × 364 mm | 752 × 423 mm | 1082 × 493 mm |
| head top / back height [model] | 513 / 330 mm | 602 / 419 mm | 801 / 619 mm |
| battery (hart brick, rose battery/fab @ 2e00cae) | hart pro 216 Wh | hart pro 216 Wh | hart max 432 Wh (12S2P upright; Class 9 by ground) |

## 3. Sizing ([model], `frog/sizing.py`; thermal method from `arm/thermal_v10.py`)

Load cases, each checked against its own limit:
- **Stand** is a hold, checked against stall-continuous (0.63 × rated × f).
- **Trot and walk** are checked as RMS against rotating-rated × f, with a 1.25× floor for a published payload.
- **Peak** (trot peak × 1.5) is checked against the vendor peak.

| | mini | pro | max |
|---|---|---|---|
| binding joint, trot ×rotating (no payload) | ab/ad 1.42 | knee 1.81 | knee 1.41 |
| payload, trot at 1.25× | 1.5 kg | **7.7 kg** | 4.0 kg |
| payload, walk at 1.25× | 4.5 kg | 13.3 kg | 11.7 kg |
| hop ceiling, energy | 27 cm | 49 cm | 80 cm |
| hop ceiling, power (half no-load speed) | 19 cm | 26 cm | 18 cm |
| **hop (lower of the two)** | **19 cm** | **26 cm** | **18 cm** |
| runtime, standing / walking 0.5 m/s [est] | 3.1 / 1.7 h | 3.1 / 1.5 h | 4.3 / 1.7 h |

Hop model:
- All four knees extend together, from a 50° crouch to the best take-off angle in 90–135°.
- The stroke is limited to where the linkage ratio stays between 0.8 and 2.5. Pro's four-bar toggles past about 118°.
- Energy ceiling: peak torque × 0.7 through the linkage.
- Power ceiling: take-off at half the no-load speed.
- These are ceilings, the same method as rose's `family.jump`. A real jump also needs a controller and landing loads.

Findings:
- The RS04 is slow (200 rpm), so max's hop is speed-bound even though it has plenty of energy.
- pro's ab/ad needed the RS03. With an RS06 it carried 0.3 kg.
- max's hip runs at only 7× its trot load. An RS03 hip would save about $100 and 2 kg (decision 4).

Interference (`frog/clash.py`, every leg part against every body part, front vs rear, left vs right):
- **Swept:** thigh ±35° about stance, knee 50–140°, ab/ad ±15°, combined at the corners.
- **mini and pro:** clear, except pro at full back-swing with −10° ab/ad, where the inner thigh plate touches the front wall (10 mm³).
- **max:** at full back-swing it touches at ±10° ab/ad. The limit is somewhere below that; it wasn't swept finer.
- **Controller:** must limit ab/ad when the thigh is swung fully back.

## 4. Unitree comparison (kinepedia, `frog/charts.py`)

![](renders/frog-pareto.png)

| robot | price | payload (claimed) | record |
|---|---|---|---|
| Go2 Air | $1,600 | 7 kg | `unitree/go2-air.yaml` |
| Go2 Pro | $2,800 | 8 kg | `unitree/go2-pro.yaml` |
| Lite3 | $4,250 | 5 kg | `deep-robotics/lite3.yaml` |
| A2 | $31,900 | 25 kg | `unitree/a2.yaml` |
| X30 Pro | $63,000 | 20 kg | `deep-robotics/x30-pro.yaml` |
| Spot | $74,500 | 14 kg | `boston-dynamics/spot.yaml` |
| B2 | $76,900 | 40 kg | `unitree/b2.yaml` |
| Mini Pupper 2 | $649 | 0.2 kg | `mangdang/mini-pupper-2.yaml` |

**Every frog sits below Unitree's price-for-payload frontier.** frog pro carries about what Go2 Air does
at about 5.6× the price. Retail RobStride motors alone ($2,884 landed for pro) cost more than a Go2 Air.

frog can't win on price until the motors are its own (rana). Until then it competes on what Unitree doesn't offer:
- open hardware and open firmware
- US-built and repairable, with the same parts as rose
- sold headless, as a research platform

frog max ($12,999, 30 kg) sits in the empty gap between Lite3 and A2, but its modelled trot payload (4 kg) is well short of A2's claimed 25 kg.

## 5. Cost and price (`frog/bom.py`, lymb method: landed retail motors, 3 % fees + 3 % warranty, $50/h)

![](renders/frog-margin.png)

| | mini | pro | max |
|---|---|---|---|
| motors, landed | $2,280 | $2,884 | $3,300 |
| cost at q1 / q10 | $5,886 / $4,788 | $6,728 / $5,525 | $8,129 / $6,555 |
| proposed price | **$6,999** | **$8,999** | **$12,999** |
| margin at q1 / q10 | 10 % / 26 % | 19 % / 33 % | 31 % / 44 % |
| headless price (−$1,500) | $5,499 | $7,499 | $11,499 |
| headless margin at q1 | 10 % | 21 % | 34 % |

Notes:
- The full BOM is in `BOM.csv`.
- Below about $6,500, mini loses money at q1.
- Payment is 100 % up front once frog is priced, so there is no financing cost. No reservations meanwhile.

## 6. What blocks a first build

1. **No gait or jump controller.** Locomotion is the product, so the first step is a policy in sim (MuJoCo / Isaac on this geometry), before any order.
2. **Unverified motor dimensions:**
   - The RS06 envelope and bolt patterns (`quad.MOTORS`: 88 × 64, ASSUMED) disagree with the spec book (82 × 49) and the STEP file (82.6).
   - The RS03 patterns in `legu.MOT` are assumed.
   - Read both off the STEP files before any plate is cut.
3. **Four-bar not built.** Rod-end loads at a hop landing aren't sized. The pro linkage toggles near 118°, so it needs a hard stop before that.
4. **Thermal margins rest on estimates:**
   - the 0.63 stall factor
   - plate areas
   - ab/ad lateral load
   - Bench-test RS02 / RS06 / RS03 on a yoke before publishing any payload.
5. **Prices are estimates.** nerv PCBA, cortex (NOT PRICED in `body/fab/BOM.csv`), battery and plates all need quotes.
6. **nerv for legs:**
   - XT30 / GH1.25 connectors
   - brake resistor sized for landing regen
   - IMU placement
7. **Masses not weighed.** Head, nerv, harness and battery are estimates. Plates and skin come from CAD volumes.
8. **Unused broken code.** `body/quad.py` `dog()` is broken (`LT` undefined). frog doesn't use it.

## 6b. Fab package (pro is fab-ready, pending Cam's go to quote)

Frozen v2 output (generated by the deleted `frog/fab/make.py`): `frog/fab/<v>/` holds: one DXF per plate + `cutlist.csv` (5052-H32 3.2 mm, SendCutSend class), printed parts split to a 250 mm bed (`print/`, STLs gitignored and no longer regenerable) and `mechanical.csv` (pushrods, rod ends, shoulder-bolt pins and axles, bushings, angle brackets, e-stop).
- motor bolt patterns from the RobStride spec book; F1/TI bores clear the turning output boss
- interference: zero, all parts, every variant, across the swept range (`frog/clash.py`)
- linkage (`frog/linkage.py`): peak torque x2 with a firmware torque cap near the stops; lowest SF 1.68 (max pin bending). Rod-end static ratings are [est]: check the datasheet of the chosen part
- payload after the rod-end linkage: mini 0.7 kg, pro 7.4 kg, max 2.2 kg (trot)
- open: firmware knee torque cap (not coded), MuJoCo stand/hop check (not run), skin heat-set bosses not modelled

## 7. Must not claim on the shop page

- that frog exists, walks, hops or has been tested. Say "in design" and "render"
- a hop height above the published rounded-down figures (mini 15, pro 20, max 15 cm), or any hop without "modelled"
- any top speed, stair, slope or terrain figure (none modelled)
- a payload above the published figure, or any payload without "modelled"
- a runtime not labelled as an estimate
- weatherproofing, an IP rating, or outdoor / street use
- a ship date or lead time
- that the motors are muni-made. They're RobStride now, and rana later is a plan, not a date
- "better than Go2" on any number. On price and payload it isn't
- vendor rated torque as joint torque

## 8. Decisions for Cam

1. **Prices:** mini $6,999 / pro $8,999 / max $12,999, with headless at −$1,500. Or drop mini, which earns 10 % at q1 and carries 1.6 kg.
2. **When to price:** frog stays not for sale until priced; price it before or after a sim gait and jump exist?
3. **Unitree positioning:** frog can't match on price with retail RobStride. Publish as an open research platform, or hold until rana?
4. **max hip:** switch to RS03 (cheaper, lighter, faster for hopping).
6. **max battery:** one hart max (432 Wh, ships as full Class 9 hazmat by ground) or 2× hart pro. Modelled as hart max.
5. **Name:** the coding agent at `~/Developer/frog` is being retired (Cam), so `frog` is free.
