# v11 architecture study: how full-size humanoid arms are built (2026-12-19)

Cam: the v11 skin mocks (bio / tuned / hide / flow / flow+elbow) all look sloppy; the locked v10 is still best.
Zoom out: how do full-size humanoids build their arms, and what does that say about lymb?

Sources: the web gave joint budgets, not packaging. The architecture reads below are from public product imagery
and press, not teardowns - **observed, not verified**. Facts with sources are marked.

## 1. Two families

| family | robots | what you see | how it is built |
|---|---|---|---|
| **joint modules** | Unitree H1 / G1, Booster T1 / T2, Fourier GR-1, (UR, Z1, lymb v10) | the actuators *are* the joints: round faces at shoulder and elbow, links are connectors between them | one pancake per joint, axis across the arm at pitch joints, motor OD >= the link section |
| **limbs** | Optimus, Figure 02 / 03, Apollo, NEO, electric Atlas | one shell per limb segment; the elbow reads as a hinge, not a puck | the link is at least as fat as the joint (or the joint is made small); the actuators sit inside the link, or proximal to it |

Arm budgets (sourced): flagships converge on 7 DoF per arm - shoulder pitch / roll / yaw, elbow, wrist
roll / pitch / yaw ([humanoid.guide](https://humanoid.guide/?p=17826)). Unitree G1 base is 5 (3 shoulder, elbow, wrist
roll); H1 is 4 ([humanoid.guide](https://humanoid.guide/?p=18118), [unitree.com/h1](https://unitree.com/h1)).

## 2. How the "limb" family gets its look

1. **Section >= joint.** The link shell is as wide and deep as the joint inside it, so the joint never stands proud.
   The elbow is then just where the shell bends.
2. **The joint lives inside one link.** The elbow actuator is housed in the upper arm's end, and the forearm
   attaches beside or around it. A patent puts the elbow and wrist drivers inside the bicep
   ([Justia 20250042020](https://patents.justia.com/patent/20250042020)). Another has an upper-arm shell that partly
   houses the drive, plus elbow and forearm shells ([CN118721241A](https://patents.google.com/patent/CN118721241A/en)).
3. **Mass moves proximal.** Optimus Gen 3 moves the hand actuators into the forearm and drives the fingers by tendon
   ([humanoid.guide](https://humanoid.guide/?p=17826)). NEO keeps its motors in the torso and forearms on tendons
   ([corematter](https://corematter.substack.com/p/humanoid-robot-actuators-torque-economics)). Apollo drives its elbow
   with a linear actuator ([Robot Report](https://www.therobotreport.com/apptronik-releases-humanoid-robot-with-bespoke-linear-actuators/)).
   RAIPAL uses a crossed four-bar elbow to put the actuator mass proximal ([arXiv 2611.04334](https://arxiv.org/pdf/2611.04334)).
   A slim distal joint is what lets the elbow and wrist read as hinges.
4. **Roll joints are ring seams mid-link** (upper-arm yaw, forearm roll), never bulges - lymb's J3 already does this.

## 3. Lymb, worked backward

- lymb's pitch drums are J2 137 / J4 126 / J6 96 mm OD (v10.4 taper). A human elbow is about 80 mm across.
  The elbow pancake (RS04) is wider than the arm wants to be, so **with a pancake at the elbow, lymb is in the
  joint-module family by construction.** Lofting a skin between the drums can't change the family. That's why every
  v11 skin mock read as sausages between pucks, and why v10 - which owns the module look honestly - still wins.
- So "smoother and human-like" is an architecture change, not a skin change. Three ways, each modelled cost TBD:

| | change | look | payload | cost / risk |
|---|---|---|---|---|
| **A. fat limbs** | link sections grow to the drum OD (UR / Kinova tube) | one tube with bends, no proud drums | small skin-mass hit (plastic) | bulky, not human; mostly what `tube` v10 already is |
| **B. smaller distal joints** | J4 RS04 -> RS03, J6 RS03 -> RS02 | slimmer elbow and wrist | **loses holds** (J4 / J6 torque) | breaks the locked payload - ruled out by the brief |
| **C. proximal elbow drive** | elbow motor moved up the upper arm (near J3 or the shoulder), driving the elbow by four-bar, belt or rod | a slim hinge elbow (~80-90 mm), the upper arm full at the top, tapering | likely **gains** J2 hold (motor mass moves toward J2) | a new transmission: backlash, stiffness, range (four-bars top out around 150 deg), parts and assembly cost |

- Hand estimate for C (not fig.py): RS04 is 120 mm OD and 1.42 kg. Moving it from the elbow (x 300) to near J3
  (x ~90) takes 1.42 x 0.21 x 9.81 = 2.9 N m off J2. At ~0.6 m reach that is about +0.5 kg of payload. Less ~0.15
  for a linkage at mid-span, that's **+0.3-0.5 kg: J2 hold ~1.9-2.0 vs 1.58**. To be modelled before it is believed.
- C is the only route that both looks like the limb family and keeps payload. It is what Apollo and RAIPAL do,
  and in spirit what Optimus does for the hand.
- The same logic could later move J6 (wrist pitch) into the forearm, but that is a second step.

## 4. Proposal

- Keep v10 locked. The v11 skin flags stay in skin_v10 (default off) as a record. Don't carry them forward.
- If Cam wants v11: model **C** on paper first - a J4 drive placed at the upper arm's J3 end, with a four-bar to
  the elbow, using RS04 torque through the linkage ratio. Then check J4 range, J4 / J2 holds, and the elbow section
  that remains. Only then draw a shell.

## 5. Option C modelled (2026-12-19, Cam: "yes, model C") - `elbow_c.py`, `concept_c2.py`, `c2-massing.png`

The hold model (`elbow_c.py`) patches v10's own mass rows (fork_checks.masses) and reuses its ratings and derates.
It reproduces v10 exactly: 1.58 / 5.65 / 2.68 / 4.77. **Modelled:**

| | J4 motor at | upper roll | mass | J2 (payload) | J4 | J6 | roll | J2 self-moment |
|---|---|---|---|---|---|---|---|---|
| v10 | elbow (x 300) | J3 RS04 in the upper arm | 9.83 kg | 1.58 | 5.65 | 2.68 | 4.77 (J3) | 15.3 N m |
| **C1** | x 228 (as far up the distal upper arm as an RS04 fits) | J3 RS04 | 9.99 kg | 1.67 | 5.65 | 2.68 | 4.77 | 14.7 N m |
| **C2** | on the J2 axis, rods to the elbow | J5 RS02 in the forearm | 9.22 kg | **2.18** | 5.55 | 2.68 | 2.25 (J5) | 11.6 N m |

- **C1 is not worth a transmission** (+0.09 kg). The upper-arm roll J3 sits between the shoulder and the elbow, so the
  elbow motor can only slide 72 mm.
- **C2 = the industrial 6-axis order** (yaw / pitch / pitch / roll / pitch / roll), as in the PUMA arm.
  - J4's RS04 sits beside J2's on the shoulder axis. Two coupler rods on cranks 90 deg apart drive the elbow: no dead
    point, full rotation, and the rods stay parallel to the upper arm.
  - The 4.2 N m the elbow motor put on J2 goes to zero. The upper-arm roll becomes a forearm roll on an RS02 (Max's J5).
  - Result: **+38 % payload (2.18 kg, J2-bound; J5 2.25 next) and 0.6 kg lighter.**
- Rods (12 x 10 carbon, 35 mm cranks): 3.4 kN at the RS04's 120 N m peak with one rod at its dead point. Euler buckling
  is 5.8 kN (x1.7): **go 14 x 12 for x2.8**. Stiffness is 14 kN m/rad, so 0.1 deg at the rated 25 N m. Preloaded rod
  ends for zero backlash.
- Look (massing, `c2-massing.png`, beside v10 in white and black):
  - a big shoulder cluster (2 x RS04, 156 mm wide);
  - a long, clean upper arm (~90 x 110 oval, the rods inside);
  - a small elbow knuckle (r 46 vs v10's 63);
  - a forearm with one roll seam, then v10's wrist.
  - The hierarchy now steps down root to tip, and the elbow reads as a hinge.

### Not checked yet

- Skin range and coverage for C2. The massing is convex rings, not a skin.
- Derates are v10's. J4 at the shoulder should cool better, so this is conservative.
- **Kinematics on Rose:** the arm loses upper-arm (humeral) rotation and gains forearm rotation. For the desk arm that
  is the standard layout. For Rose's humanoid arm, J1 is shoulder pitch, so the elbow can no longer swing about the
  upper arm's axis. That is a behaviour change to weigh.
- Cost and BOM: two cranks, two rods, four rod ends and an elbow bearing replace the J3 RS04 with an RS02. It's
  probably a wash or cheaper.

## 6. C2 elbow join (2026-12-19, Cam: "the links to this joint need to be more elegant") - `elbow_join.py`, `c2-elbow-joins.png`

C2's elbow carries no motor (a bearing and the rod rockers), so the joint can take any shape. Massing, modelled.
Fold range comes from a mesh-intersection sweep (forearm about the elbow axis, 5 deg steps):

| join | look | fold |
|---|---|---|
| drum (first massing) | separate knuckle, both links flat-cut short of it: wedge gaps, three objects | +-110 |
| saddle | knuckle drum the links' own depth and width, both link ends coaxial saddles (constant 1.5 mm gap) | +-40 |
| round | no drum: the upper's end rounded about the axis at its half-depth (tangent), forearm root a coaxial cup | +-25 |
| **crease** (30 deg) | round, plus a human elbow's crease: each link's fold side bevelled back from the axis (~60 mm) | **+120 / -25** |

- The geometry rule: two links of half-depth B that fold to an included angle 180-phi meet at B / tan((180-phi)/2)
  from the axis, whatever the shell does. Full-depth tangent joins can't fold far unless one side gives way.
  The crease gives way on the inside only, so the outside of the elbow stays tangent and unbroken.
- The cost is a one-way elbow: -25..+120 (v10 is +-100). That's standard for humanoid elbows. With J1 yaw the desk
  arm keeps its workspace: it loses the elbow-down postures, not reach.
- The same crease rule would apply at the shoulder and wrist if they get the same treatment.

## 7. H2 direction, locked motors (2026-12-19, Cam: "lets go the H2 direction" ... "Lock RS03/RS03") - `h2_slim.py`

v11 frame direction: H2-style 7 DoF (J1 yaw / J2 pitch / J3 upper-arm roll / J4 elbow / J5 forearm roll / J6 wrist
pitch / J7 tool roll). Every motor sits at its joint, and the upper-arm shell wraps J4 into a rounded elbow cap.
C2's remote elbow drive is shelved. **Locked: J3 = RS03, J4 = RS03** (RobStride only), J5 = RS02, J1/J2 = RS04 as v10.

| J3 / J4 | upper arm depth | mass | payload | limit |
|---|---|---|---|---|
| RS04 / RS04 | ~134 mm | 10.29 kg | 1.31 | J2 |
| **RS03 / RS03** | **~121 mm** | **9.21 kg** | **1.68** | J2 (J3 1.82, J4 2.26, J5 2.25) |
| RS06 / RS06 | ~102 mm | 8.70 kg | 0.79 | J3 |

Modelled with v10's mass rows and derates. The RS03 continuous rating is 12.5 N m (our estimate; the manual's stall
table says 13), and the depth is the motor OD + 14 mm. Next: the frame and skin in the real pipeline, with range and
coverage checks.

## 8. v11 T2 build in the real pipeline (2026-12-19) - `ROSE_ARM=v10 LYMB_V11=1`, `skin_v11.py`, `v11-t2-build.png`

The T2 cup-joint arm (`T2_SPEC.md`) is built behind a flag. Default v10, max, mini and full stay byte-identical. That
was checked against HEAD's `rose_fork.py` under the same envs. The v10 skin mesh hashes are unchanged, and the v10 / max
mass and holds match their baselines (9.83 / 12.41 kg).
**Every number below is modelled.**

**Frame (`rose_fork.py`, `V11`).** This is the v10 kit frame with these changes:
- J3 / J4 RS03, live J5 RS02 (cartridge 115 mm past the elbow), J6 RS02.
- The J3 cartridge is centred at x 128.
- The shoulder axis is at 150 mm (+18). This lets the upper's r 71 knob clear a short neck.
- Single centred J2: no twin, no side turret.
- The turret towers become r 56 discs inside the knob. They sit on a +-14 neck through the knob / saddle gap. The gap is 5 mm on the centreline, but ~13 mm at the towers' planes (y +-33), where the crowned knob is r ~63.

**Shell (`skin_v11.py`).**
- Superellipse lofts, n 3.0, on t2_profiles' depth profiles and the spec's widths.
- The knobs are their x = 0 section revolved about the joint, so they close as discs.
- Cups are one coaxial cylinder cut at r = knob + 3 (elbow 60, wrist 42). The cup keeps only the 120..180 deg back, and the lip tapers to a 1.5 mm tip over 28 mm.
- The flexor side is creased open on the profile's line.
- Roll seams are 3 mm cuts at J3 x 95 and J5 x 115.
- J1 puck r 74. The collar plus neck runs +-42 -> +-17 over 12 mm, with a r 76 saddle (+-13 deg).
- The orange J7 ring is the one accent. The nub is metal.
- Mass file: `skin_mass_v10-v11_plastic_kit.json`, 0.48 kg (1.2 mm PA12 + clips). v10's skin is 1.00 kg.

**Holds (fork_checks).** Payload 1.78 kg at 8.58 kg, against h2_slim's 1.68 / 9.21.

| | J2 | J3 | J4 | J5 | J6 | J1 body | mass |
|---|---|---|---|---|---|---|---|
| h2_slim (v10 rows patched) | 1.68 | 1.82 | 2.26 | 2.25 | 2.68 | - | 9.21 |
| v11 build | **1.78** | 1.80 | 2.24 | 2.25 | 2.68 | 1.78 | **8.58** |

The difference is almost all the skin. v11's shell is 0.52 kg lighter than v10's (Al drums, panels, J3 band), and
its moment about J2 is 0.064 kg m less, which is worth about +0.10 kg at the flange. J3 / J4 drop 0.02 because J5 sits
45 mm further out than h2_slim assumed (U+115 vs U+70). Note that J2 and J3 now limit almost together.
The remaining ~0.11 kg of the 0.63 kg mass gap is the real kit frame. It is lighter than h2_slim's patched v10 rows
(bare 8.10 vs 8.21).
**Caveat:** the derates are still v10's (`thermal_v10.json`: J3 0.728, J4 0.84, J6 0.846). They assume the Al drums,
caps and J3 band that the PA12 shell deletes. A v11 thermal run will likely cut J3 / J4 / J6. J3 sits only 0.02 kg
behind J2, so it may become the limit. Treat 1.78 as optimistic until the thermal run is done.

**Ranges (skin_clash.ranges, each joint alone, skin vs skin).** In fk signs, J2 -180..15, J4 -65..125 and J6 -75..110.
In the 2D sweep's signs (flexion +) these are shoulder -15..180, elbow -125/+65 and wrist -110/+75. The 2D sweep gave
-18..180, -130/+70 and -110/+76, so the 3D shell holds the side-profile ranges within 5 deg (the sweep steps
5 deg). The shoulder's -180 is the sweep's own cap, not a contact. The rolls (J3, J5, J7) are free through the flat
seams and were not swept: J5 isn't in skin_clash's limits.

**Motor fits (margin from the motor to the shell's outer surface; a 1.2 mm wall needs >= +1.2):**

| motor | where | margin | note |
|---|---|---|---|
| J3 RS03 (107 OD) | upper, x 100..154 | **-5.6** | the spec only checked depth. The arm is 97..100 wide there, and the can + back plate are 107 / 112. This needs ~114 wide over J3 |
| J4 RS03 | forearm knob r 57 x 88 | **-2.7** | the can's corner at the knob's crowned edge |
| J5 RS02 | forearm belly 90 x 82 | +0.6 | 0.6 short of the wall |
| J6 RS02 | wrist knob r 40 x 78 | **-1.5** | the tight one, as the spec said. It needs r ~43 or 84 wide |
| J7 RS00 | wrist end 62 x 66 | +0.6 | |

**Coverage (cov2).** 777 frame points sit > 1.5 mm outside the shell. That covers the motor misses above (the J3 can alone is
336) plus the kit frame's forks:
- The J4 parent knuckle and the upper tube end at x 238 are inside the elbow crease, poking up to 12.5 mm. In T2 the upper's spine has to rise into the cup's back.
- The forearm / yoke straddle plates (+-41) are wider than the knobs (up to 9 mm).
- The J7 back plate's square corners poke out (8 mm).
- The tower crosses the shoulder's saddle gap (~13 mm at its planes), so the knob needs slots for it.

**Not modelled yet:**
- The T2 frame proper: child knob holds the motor, single-sided lugs to the output, no forks.
- J3 / J4 RS03 lug-face mounts (they are front-mount only; the kit draws the back pattern).
- The shell's parting and fastening.
- The Z_SH +18 on Rose's body mount.
- Structure-vs-structure range.
- Seams vs the frame's roll interfaces. The J3 shell seam is at x 95, but J3's output is at x 156, so ~60 mm of
  `upperd` shell turns round upper-link structure (the J3 can). The J5 seam cuts the J5 can at mid-length (its output
  is at ~U+136). Either the motors flip or the seams move.
- A v11 thermal table (the derates above).

### 8b. Fits pass (2026-12-19, Cam: "fix the fits so nothing pokes through") - same flag, `v11-t2-build.png` re-rendered

**What changed.** This covers both the shell and the frame. The frame changes are all under `V11`. Default v10, max, mini
and full are still byte-identical to HEAD, the v10 skin hashes are unchanged, and the v10 / max mass and holds match
their baselines.

Shell (`skin_v11.py`). The T2_SPEC values are in brackets:
- **J3 bulge.** The upper arm is 114 wide over x 90..165 [100 -> 93], cosine-eased out over 40 mm each side. The rest of the taper is as before.
- **Forearm knob.** r 59 x 94 [57 x 88], and its crown flattens to n 4 [3]. The crown eases back to 3 by the neck (66 mm).
- **Elbow cup.** rI 62 [60].
- **Wrist knob.** r 44 x 84 [40 x 78], n 4, easing back to 3 just past the waist (55 mm).
- **Wrist cup.** rI 47 [42]. The step-down holds: shoulder 71 > elbow 59 > wrist 44.
- **J5 belly.** 46 x 84 [45 x 82].
- **Wrist end over J7.** 32.5 x 69 [31 x 66].
- **Every cup and the saddle** are cut by the child's knob grown along its crown, not by a cylinder:
  - The cups are knob + 3, so the gap is 3 mm at every y and every angle.
  - The saddle is knob + 5. That is r 76 on the centreline as specced, and 5 mm all across.
- **Neck.** 50 deep [40], so the tower plates (y +-35) stay inside it.

Frame (`rose_fork.py`, V11 only):
- **J4 and J6 flipped (T2: "the child knob holds the joint motor").**
  - The stators now sit in the forearm and wrist knobs.
  - The child's knuckle bolts to the stator's back, inside the knob.
  - Each parent gets one riser plate (`v11_riser`): from a wall above the crease (x 215 / 447) up through the cup's back and the 3 mm gap, to a lobe on the output pattern. No straddle forks are left.
- **Wrist.** One plate from J6's back, through the waist, to a round J7 back flange (it was square).
- **Roll flanges.** Only as big as their bolt circles need. J3 back 54, J3 / J5 out 22, J5 back 31 (they were 41..56).

**Before / after (all modelled).**

| | before (§8) | after |
|---|---|---|
| holds J2 / J3 / J4 / J5 / J6 (kg) | 1.78 / 1.80 / 2.24 / 2.25 / 2.68 | **1.97 / 1.88** / 2.32 / 2.26 / 2.68 |
| payload (limit) | 1.78 (J2) | **1.88 (J3)** |
| arm mass | 8.58 kg | **8.20 kg** |
| shoulder range (2D signs) | -15..180 | -15..180 |
| elbow | -125/+65 | **-130/+70** |
| wrist | -110/+75 | -110/**+85** |
| J3 RS03 margin | -5.6 | **+1.4** |
| J4 RS03 | -2.7 | **+1.5** |
| J5 RS02 | +0.6 | **+1.2** |
| J6 RS02 | -1.5 | **+1.2** |
| J7 RS00 | +0.6 | **+3.5** |
| cov2, points > 1.5 mm outside | 777 | **8** |
| skin mass file (`skin_mass_v10-v11_plastic_kit.json`) | 0.48 kg | 0.51 kg |

Targets: the 2D sweep gave -18..180, -130/+70 and -110/+76.
- No range is lost. The shoulder is within 3 deg, and the elbow hits the sweep.
- The wrist gains 9 deg of extension: the flatter, rounder wrist knob sweeps clear longer.
- The motor margins are measured to the outer surface of the closed shell. Points within 3.5 mm of a roll seam or the J7 ring's slot are skipped: a motor shows through a 3 mm cut by design.
- J5 and J6 sit exactly at +1.2. There is no spare.

Payload goes up 0.10 kg (1.78 -> 1.88). The frame lost 0.40 kg of plate (the smaller flanges, and the risers replacing kit straddle knuckles). J4's stator moved onto the forearm, but it sits on the J4 axis, so J4 sees no change. J3 is now the limit, on v10's derates (the §8 caveat stands: v11 needs its own thermal table, and J3 has the least margin).

**Left over:**
- cov2's 8 points are the turret tower crossing the 5 mm saddle gap (<= 2.9 mm). That is the slot the knob needs for the tower, and it is structural.
- Seams vs roll interfaces are unchanged from §8:
  - At J3, ~60 mm of `upperd` shell turns round the J3 can.
  - The J5 seam cuts its can.
- The risers are drawn as single flat plates. Their tabs, screws and stiffness have not been checked.
- The RS03 lug-face mounts and the Z_SH +18 on the body mount are still open.

### 8c. No right angles (2026-12-19, Cam: "remove all right angles - smooth")

Every edge of every v11 shell part is rounded r 2: the seam faces, the crease, the cup rims and lip tips, the
puck / collar / neck, and the wrist end. The J7 ring is r 0.6, because it is 2.2 mm thick.
- **Method** (`skin_v11.rounded`): a morphological opening then closing by a 2 mm ball on a 0.5 mm distance field.
- **Remesh:** marching cubes, then a Taubin smooth.
- **Snap back:** vertices within 0.15 mm of the original surface go back onto it, so there are no voxel ripples. The
  rounds blend in over the next 0.5 mm.
- **Cost and switch:** about 90 s per build, cached in `~/.cache/lymb-v11`. Set `LYMB_V11_ROUND=0` to turn it off.

Results (all modelled):
- **Volumes** hold to 0.1 %.
- **Motor margins:** J3 +1.4, J4 +1.5, J5 +1.2, J6 +1.2, J7 +3.5. The wrist crown now eases back to 3 over 62 mm (was 55), to keep J6 at +1.2.
- **cov2:** 8 points, unchanged (the tower in the saddle gap).
- **Holds:** 1.88 kg (J3) at 8.19 kg.
- **Skin:** 0.50 kg.
- **Ranges** (2D sweep signs): shoulder -15..180, elbow -130/**+75**, wrist -110/**+95**. The rounded lip tips give 5 and 10 deg more extension.
