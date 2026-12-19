# rose's arms are Lymb Pros

Cam, 2026-12-18: rose adopts the Lymb Pro as her arms. Full body first; the mini gets numbers only (below).

## What the full body builds now

`k1_structure.VARIANTS['full']` has `arms='lymb'`. With it:

- `k1_design.design()` and `structure()` drop the body's own arm parts (everything tagged `.la` / `.ra`: the four RS04s, the yoke, elbow and forearm plates, the wrist, the hand, the arm covers).
- `structure()` adds two Lymb Pros from the arm model, link by link, tagged `.la` / `.ra` again so `arm/humanoid_export.py` still strips them.
- `vcad_export.py full` appends the arm model's own loon (structure and skin) to the assembly. `LYMB_POSE` picks the pose: `rest` (default for the export), `reach`, `carry`, `zero`.

The arm is `arm/rose_fork.py` at `ROSE_ARM=v10` with its defaults: kit frame, RS04 at J1, J2, J3 and J4, RS02 at J6, RS00 at J7, the B' sleeve skin, the nub (`ROSE_ARM_TOOL=nub`). `lymb_arms.py` builds it in a child process, because the arm model reads its configuration from the environment and works in metres. Results are cached in `body/.lymb/`.

Placement is the one `arm/render_v10.scene_body2` used for the render Cam approved:

| | |
|---|---|
| J1 axis | the body's shoulder-pitch axis (x 0, z 434.3 in the body frame) |
| J1 output face | flush on the flank, \|y\| 145.6 |
| Chest adapter | none: J1's foot bolts straight to the torso side plate (\|y\| 87). Was 41.1 mm (flank 186.6) until 2026-12-18 |
| J2 axis | \|y\| 219.0 |
| Reach | 625 mm from J2 to the chuk flange |

`upper_layout()` and `KS.ARM()` are unchanged, so the arm session's exporter keeps reading the same shoulder points.

## Numbers (`lymb_check.py`, output in `checks/lymb.txt`)

Per arm, skinned, nub: **9.52 kg** on the body, 19.0 kg for the pair. The desk pedestal is not counted. The arm's 0.30 kg foot plate is still in `base`: on rose it bolts J1 to the torso side plate.

| Link | kg | Centre of mass below J2 |
|---|---:|---:|
| base (J1 RS04 and its foot plate on the side plate) | 1.87 | at the shoulder |
| turret | 0.77 | at the shoulder |
| upper (J2 + J3 RS04) | 3.25 | 64 mm |
| upperd (J4 RS04) | 1.84 | 277 mm |
| fore | 0.43 | 334 mm |
| yoke (J6 RS02) | 0.49 | 494 mm |
| wrist (J7 RS00) | 0.56 | 558 mm |
| tool (nub) | 0.12 | 617 mm |
| harness | 0.20 | 365 mm |

- **Against the body's own arm:** that arm was 4 RS04 + 1 RS00 and about 7.25 kg without skin. The Pro adds about 2.3 kg per arm, 4.6 kg for the pair.
- **Motors per arm:** 4 RS04 + 1 RS00 before; 4 RS04 + 1 RS02 + 1 RS00 now. The full body has no BOM file yet (`fab/BOM.csv` is the mini's), so nothing was edited there.
- **Shoulder (J1, RS04, 25 N·m continuous):** arm straight out forward takes 15.3 N·m empty, 21.4 N·m with 1.0 kg, 25.0 N·m at the arm's rated 1.58 kg.
- **Waist (RS04 per axis), the arms' share only:**
  - Pitch, both arms straight out forward: 30.6 N·m empty, 50.0 N·m with 1.58 kg in each hand. That is 122 % and 200 % of one RS04's continuous rating, 26 % and 42 % of its peak. The chest and head come on top.
  - Roll, one arm straight out sideways: 15.3 N·m empty, 29.0 N·m with 1.58 kg (61 % and 116 % of continuous).
  - So rose cannot hold both arms straight out for long without leaning back to balance them. The body's own arms had nearly the same problem (7.25 kg each); this was never checked before.

Range of motion against the body is in `checks/lymb-rom.txt` (`lymb_rom.py`): each arm joint swept alone from the rest pose, both sides, against the body and the other arm. Both sides give the same result:

| Joint | Swept | Free on rose | First contact |
|---|---|---|---|
| J1 shoulder pitch | ±180 | ±180 | none |
| J2 shoulder roll | −130..10 | −130..0 | upper-arm sleeve into the chest at +10 |
| J3 upper-arm roll | ±180 | 300° of 360° | with the elbow bent 25°, the wrist swings into the hip cover |
| J4 elbow | ±110 | ±110 | none |
| J6 wrist pitch | ±100 | ±100 | none |
| J7 tool roll | ±180 | ±180 | none |

The swept ranges are `arm/soft_limits.py`'s at the kit frame's predecessor; the arm's current skinned ranges are narrower at J4 (±100) and J6 (±70). The J2 limit matches the arm's own skinned range (−175..0). The J3 contact depends on the elbow; it belongs in the arm's combined-pose limits (`arm/soft_limits.py`, whose body table predates this build). Arm parts are convex hulls here, so these are on the safe side.

## Fit at the shoulder

The arm's J1 carries a fixed drum skin of r 70 over \|y\| 134..173. The chest's J1 opening was r 67.5 all the way in, 2.5 mm too small (41 cc of overlap per side). The chest now has a r 71 bore behind the flank for it; the r 67.5 opening and its bezel at the flank are unchanged. The arm session's call: the drum skin is the same on every lymb, so the chest gives.

Standing overlaps at the zero, rest and carry poses, both sides, are in `checks/lymb-overlap.txt` (`lymb_overlap.py`): only a 0.1 cc touch between the turret skin and the flank bezel.

## Shoulders in (2026-12-18)

The desk pedestal's 41 mm adapter tube is gone: J1 bolts to the side plate, the flank comes in from 186.6 to 145.6
and the shoulder span from 38 % to 33 % of height (T2 is about 29 %). J1 conducts straight into the side plate.
Range of motion against the body (checks/lymb-rom.txt): J2 still free to 0; J3 upper-arm roll gives up 20 deg each way
(left -110..160, was -130..170), the hand meeting the hip and pelvis covers sooner. Standing overlaps unchanged.
Side plate ear (k1_structure.torso, lymb only): a r 88 disc on the shoulder axis with the foot's 8 x M5 on r 72 at
45 deg, so every foot bolt lands on plate (lymb: one foot SKU, desk and body). Chest: column_chest, the T2 study's
wide column (sides 3 % in from the flank, U hem, domed top, a collar round each J1). J2 still free to 0; at +10 deg
the upper arm now meets the chest harder (60 cc, was 13).

J1's foot plate (r 85, 6.35 mm, |y| 87..93) is not in the check hulls: by hand it pokes 16 cc out of the chest, mostly a
1 mm sliver past the back wall (x -85 vs -84); and with the side plate topping out at z 467, 3 of its 8 r 72 bolts
(the upper ones) have no plate under them -- the same footprint the adapter tube had. The side plate needs an ear, or
the foot a re-cut. Not swept: waist roll and yaw, and hip abduction, against the arms now 41 mm closer.
arm/TORSO-INTERFACE.md, arm/DESIGN-LANGUAGE.md and render_v10.scene_body2 (the arm's side) still say 186.6.

## Not done

- The arms export as posed static geometry: the vcad assembly has no arm joints.
- Waist motion against the arms is not swept (the wrist already reaches the hip cover in the J3 sweep).
- No whole-body mass model exists at full size, so there is no leg or balance check with the heavier arms.
- `body/vcad/full` in the repo is not regenerated.

## The mini: numbers only, nothing changed

The Pro does not fit the mini (1 m, `mini` variant). Figures are from the mini model with nerv in the right flank bay.

| | Mini has | Pro needs |
|---|---|---|
| Chest at the shoulder | 131 mm deep (x −60..71), top at z 242, shoulder axis at z 196 | J1 adapter is 170 mm across its corners: z 111..281, x ±85. It sticks 39 mm out of the crown, 14 mm out the front, 25 mm out the back |
| Right flank bay | nerv, z 80..165 | the adapter's lower corner overlaps nerv's top 54 mm |
| Arm length | 418 mm shoulder to fingertip | 625 mm J2 to flange; the flange hangs 158 mm off the floor |
| Width | 412 mm over the arms | about 580 mm |
| Arm mass | about 1.9 kg each (4 RS00, estimate) | 9.52 kg each |

- **Mass:** two Pros add about 15 kg to a robot of roughly 15 kg (estimate: motors 8.8 kg, pack, structure). No leg torque check was run for that.
- **Alternative:** the lymb mini arm (4.55 kg skinned, 0.66 kg payload, 370 mm reach) is the arm in the mini's size. A pair adds about 5 kg. Its J1 is the EL05, which the mini's torso has no mount for.
- All mini mass figures here are estimates; only the arm masses come from a model.
