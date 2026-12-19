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
