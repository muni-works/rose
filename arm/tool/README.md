# chuk (tool changer) + knub (ball end) + gryp + gryp mini: design for review

Status: design only. Nothing built, bought, quoted or cut. Names locked by Cam (2026-12-16): the tool changer is **chuk** (as in a drill chuck). The line brief called it "nub",
and earlier commits on this branch called it "knub". **knub** is now the ball end: the arm's default end effector
when no tool is fitted, a round ball like the Booster K1's hands.

Shop names (Cam, 2026-12-16): this doc's "mini / lymb / pro" are the shop's **lymb mini / lymb pro / lymb max**.
gryp fits lymb pro and max; gryp mini fits lymb mini.

- `gen_chuk.py` and `gen_gryp.py` emit loon. Both evaluate with `loon2vcad` and render with `vcad-render`
  (vcad-app @ 1ef2545, built locally).
- `numbers.py` gives mass, force, payload and cost. Masses marked "geometry" are hand-computed from the drawn parts.
  Every cost is an estimate unless labelled.
- `gen_gryp.py` is a copy of `muni-master-plan/hardware/gripper/gen_gripper.py` (gripper v2), changed here.
  The original is untouched.

| render | what |
|---|---|
| `chuk_rs00_locked_iso.png`, `chuk_rs00_open_iso.png` | RS00 arm half + tool plate, from below, locked / open |
| `chuk_ring_lugs.png` | chuk ring from below: 3 lugs with lead-in steps, stop tabs, detent grooves |
| `chuk_arm_rs00_face.png`, `chuk_arm_el05_face.png` | arm half tool face: bolts, datum pins, 9-pos contact strip at 180° |
| `knub_mini_iso.png` | knub ball Ø64 locked on the mini chuk (lymb/pro balls: `knub_*.loon`, render opt-in `KNUB_RENDER=1`, slow) |
| `gryp_iso_open.png`, `gryp_section.png` (y=0), `gryp_drive_section.png` (x=0) | gryp at 100 mm open: racks, 20T pinion, hub, spacer, 688ZZ, guide bars |

**D27 source:** no D27 decision doc was found in `muni-master-plan` or `rose`.
The only source is one line in the side-session notes (`nerv-ecosystem.md`): "two datum pins,
quarter-turn ring, 48 V + CAN-FD contacts, mate-last enable". The rest is my design.

## 1. chuk

**One tool-side interface for the whole line, two arm-side adapters.**
- The tool side (Ø52) is the same on mini, lymb and pro: any tool fits any arm.
- The arm side has two bolt patterns:
  - lymb and pro: J7 = RS00, 6× M3 on Ø27.
  - mini: J7 = EduLite 05, 6× M4 ▼3 on Ø24, Ø17.7 pilot, 3× Ø4 pins.
  - Same part outline either way: `gen_chuk.py --arm rs00|el05`.

The radial layout gives every feature its own ring, so nothing shares space with the motor's pilot, pins or bolts:

| r (mm) | feature |
|---|---|
| 0–9 | EL05 pilot recess (mini only) |
| 10.5–17 | output bolts + counterbores; EL05 Ø4 pins at r 12 between the bolts (pin PCD isn't on the drawing: measure) |
| 18–24 | 9-pos contact strip, tangential, centred on 180°; datum pins at r 21, 60° (round) and 300° (diamond) |
| 24–26 | adapter wall; the harness enters radially at 180° through a 9 mm notch |
| 26–32 | bayonet: ring (Ø64) rides on the adapter OD; tool lugs r 26–28.8 sit above ring lugs r 26.4–29.2 |

| item | design |
|---|---|
| published flange | the tool plate's bottom face. The arm half counts in arm mass, the tool half against payload |
| datum | 2× Ø4 h6 pins stand 4 mm proud: the round one locates, the diamond clocks. Axial datum: face to face |
| clamp | bayonet v2 (2026-12-18), see **Bayonet** below. 3 lugs, 30° wide. The ring turns 45°, a 10° lead-in ramp slides under each tool lug, the lug top dwells flat, a 0.4 mm ridge drops into a groove (detent), and a stop tab ends the turn |
| contacts | 9 pogo pins at 2.54 in the arm half, gold pads in the tool plate: 48 V ×2, GND ×2, CANH, CANL, MOT_A, MOT_B, EN |
| mate-last | EN stands 0.5 mm proud vs 1.0 mm for the rest: it closes only when seated and breaks first |
| switching | tool 48 V stays dead until EN closes. A 60 V eFuse (TPS2660 class) sits on the contact strip's PCB. The tool straps EN to GND. Inrush is limited on the arm side, so the pins never make or break live current |
| CAN | the chuk sits on nerv's **bus B**, which nerv's DESIGN.md already lists as "J5, J6 (RS02), J7 (RS00), gripper" (XT30 2+2). CAN 2.0 at 1 Mbit today (EL05 manual); the contacts are fine for CAN-FD. nerv's J15 (4th CAN-FD, "second limb or tool bus") is the upgrade path for a CAN-FD tool, at the cost of 2 more harness conductors |
| MOT_A/B | optional pass-through for nerv's J16 (DRV8871 brushed, 12 V, ILIM 0.78 A, "gripper or tool without a RobStride"). Needs 2 more conductors in the J7 coil. It's what makes a light gryp mini possible (§3) |
| harness | RS00 and EduLite are not hollow. The J7 harness keeps rose_fork's 3/4-turn coil round the J7 cartridge, then enters the adapter at 180° through a notch in the wall and shoulder. The ring has a 70° window, so the cable clears it open and locked. Roll stays ±180° |
| tool ID | by CAN ID (gryp = a fixed motor ID), no ID pin |
| gaps | adapter shoulder Ø62 sits 1 mm off the RS00 body face (RS00 output stands 1 mm proud): tight, check on the real motor |

Mass (as drawn, unpocketed): arm half **66 g**. It replaces the ~24 g bare tool-flange disc, so the arm grows ~42 g.
Tool half **34 g**. Pocketing could take ~30% off both; not done.
Cost (est): arm half $86 / $34 at q1 / q10; tool half $28 / $10.
The spec assumed a $15–25 cap. At q10 this adds ~$9–19 per arm, ~0.3–0.6 points of margin on a $2,999 lymb.

**Finish (Cam, 2026-12-17):** the chuk ring and adapter are **black anodized**, to match the gryp renders.
The datum pins stay bare steel, and the tool plate finish isn't decided.

**Bayonet** (v2, 2026-12-18, `gen_chuk.py`; modelled, nothing built):

v1 was wrong. Its wave spring sat between the adapter shoulder and the ring top, which pushes the ring, and so its lugs,
away from the arm. It could never clamp a tool. v2 turns the spring round:

- **Force path:** a spiral retaining ring in an adapter OD groove (z −5.8..−5.0, root r 25.4) carries a wave spring
  (z −5.0..−4.0). The spring pushes the ring up toward the arm, so the ring lugs pull the tool lugs up against the adapter
  face (z −6). Clamp load runs tool lug → ring lug → ring → spring → retaining ring → adapter.
- **Preload:** a seated tool holds the ring 0.3 mm below its free position. The ring has 1 mm under the shoulder for the
  detent's 0.4 mm overtravel.
- **Lock:** turn the ring +45°. Each ring lug has three zones:
  - 10° of lead-in, 1.5 mm rise in 5 steps (about 15°, CAD steps; machine it as a ramp);
  - 20° of flat dwell, so there's no wedge and vibration can't back it out;
  - a 3° stop tab on its trailing end, up to z −6.5, which hits the tool lug at exactly 45°.
- **Detent:** a 0.4 mm ridge across each tool lug, 10° in, drops into a groove on the ring lug top. Machine 30° flanks.
- **Clamp, hand estimates:** these assume a wave spring at about 150 N on 0.3 mm. The spring isn't picked yet.
  - The joint holds about 6 N·m of tipping before the face gaps (150 N on 3 lugs at r 27.6, ×1.5 geometry).
  - Static loads: gryp 0.26 N·m; a 3 kg payload 100 mm out on the max is about 2.9 N·m.
  - That's roughly a 2× margin at the max's full payload, before dynamics. Spec the spring at about 300 N for max, or confirm on the bench.
  - Turning over the detent takes about 3 N·m at the Ø64 grip (est), which is fine by hand.
- **Open:**
  - pick the wave spring (rate and solid height in a 1 mm pocket);
  - the retaining ring is broken by the harness notch at 180° (a spiral ring spans 9 mm, check it);
  - the ring rides only 1.5 mm of adapter OD now (z −4..−2.5), so check wobble;
  - the mini (el05) uses the same ring.

**Tool keep-out (found by the gryp look pass, 2026-12-17):** the chuk ring's skirt hangs 1.5 mm below the tool plate's
bottom face, out at r 29.2–32. A tool body must stay inside r 29 for the first 2 mm under the plate, or sit on a
2 mm spacer: Ø52/Ø30 × 2 is what gryp direction D uses. gryp v2 as drawn here breaks this rule (plate_top is 70 × 56).
The knub ball clears it: it's only about r 12 at that depth.

**gryp D tool plate** (`gen_chuk.py --tool --gryp`, same plate for gryp and gryp mini, from fab4/gryp/BOM.md on
`claude/gryp-beauty-618404`):
- 4× Ø3.4 holes, 90° countersunk from the top, at r 17.5, at ±20° and ±140°.
- Ø6.5 × 3 underside pockets at r 19.25, at 0°, 90° and 270°.
- A cable hole at 180°, r 20–23, y +4..+12, under the pad strip.

The requested 4th pocket at 180° is dropped: it sits under the pad-strip pocket and would leave a 0.4 mm web.
Free bands for a pocket at r 19.25: about 80–118°, 242–280° and −2..+2°.

## 1b. knub (ball end)

**LOCKED by Cam (2026-12-16, "Yes, lock both"):** knub mounts on the chuk like any tool; sizes Ø64 lymb mini / Ø72 lymb pro / Ø84 lymb max
(this doc's mini / lymb / pro); a knub ball ships in the box with every lymb.

**It's a tool: it mounts on the chuk like gryp does.** Arm end = chuk, always. `gen_chuk.py --tool --locked --knub D`.

- **Body:** one PA12 (MJF) print: the standard Ø52 tool plate with the 3 bayonet lugs and 2 datum bores,
  and a hollow ball of 2 mm wall hanging off it. Two pressed steel bushings in the datum bores.
- **No pad strip.** knub is passive, so the chuk's mate-last EN never closes: 48 V and CAN stay dead
  at the face whenever the arm wears the ball. Firmware reads "no tool on bus" as knub.
- **Size per arm:** mini Ø64 (= the chuk ring OD, the smallest that reads as a ball not a cap), lymb Ø72, pro Ø84.
- **Mass (geometry, PA12):** mini 34 g, lymb 40 g, pro 51 g. Cost ~$27 / $13 (q1 / q10, est), one size or all three.

Why not fixed:
- A fixed ball would have to come off for every tool. Mounted, the swap is one quarter-turn.
- It makes the chuk the one arm end on every arm, so there's no second end-cap part to keep in step.
- It costs ~34–51 g of payload, which is under 6% on every arm.
- The case for fixed: the ball becomes structure and takes pushes and falls. Here those loads go through the bayonet lugs
  and the PA12 lugs. If bench pushes crack lugs, print the plate in alu and keep the PA12 ball (+~25 g).
  That's a v1 call.
- The ball doesn't cover the chuk ring (Ø64 OD at the top). On the mini, the Ø64 ball is flush with it.
  A soft TPU sleeve over ring + ball is an option if Cam wants one continuous round end.

## 2. gryp (lymb, pro): v2 made buildable (`gen_gryp.py`)

**Superseded on layout:** Cam picked direction D, with the EduLite on the tool axis ("stop A, D is the play", 2026-12-16).
See rose `claude/gryp-beauty-618404` @ 79c7756, `arm/tool/GRYP-LOOK.md` / `gryp4.py`. The drive, force and stroke numbers below
still apply. Two known faults in this v2 drawing aren't fixed here: the chuk keep-out (§1), and a closed-pose clash.
In the closed pose, rack_l's carrier tab and the finger top sit inside the pinion's r 11, which stops the jaws at about 16 mm
open (arithmetic from the look pass, not re-checked).
- **The POM racks fail at the 6 N·m peak, here as in D:** Lewis bending is about 62–97 MPa, and the overhang bends the rack
  (modelled, rose `claude/gryp-beauty-618404` @ a590036, `checks4.txt`). Cam's fix for D is 6061 hard-anodized racks.
  The rack line items in §6 and `numbers.py` are POM and not updated here.
- **Stall heating:** the force table below uses the sheet's stall torque on a 150 × 150 plate. In open air on that plate, continuous
  stall is about 0.64 N·m at 40 °C (look pass), not 1.1, so read the "continuous" row as a limit, not a rating.

The 4040 router (3.175 mm end mill) can't cut module-1 teeth, so the gear set is bought. The EduLite
output is a flange, not a shaft, so the pinion needs a hub. And v2's racks were held only by the mesh
(`rack_geom`; the fingers pass through an open palm slot): there was no guide.
- **Drive:** stock steel m1 **20T** pinion (r 10, face 10) on a Ø8 shaft pressed into a turned **Ø32×6 hub disc**.
  The hub bolts to the EduLite output: 6× M4, Ø17.7 pilot, torque through the 3× Ø4 pins.
- **EduLite mount:** stood off 7 mm on a Ø46/Ø35 spacer ring (front 8× M3 on Ø41.5), so the hub fits. plate_r gets a Ø35 bore.
- **Shaft support:** the far end runs in a **688ZZ** pressed into plate_l. plate_l's window is split to leave the boss.
- **Racks:** stock **POM m1, 10×10, 72 long** (travel + 2r + 2 at r 10). They're the wear item.
- **Guide:** each rack is captured between the pinion and a routed guide bar (70×50 framed, 3.175) with a POM rub strip.
  Upgrade path if that's sloppy: MGN7 rail. Two carriages need ≥ 2×carriage + 2×stroke ≈ 145 mm of rail
  (MGN7C), longer than the 70 mm body.
- **Mount:** plate_top loses the Ø61 lobe and its 6× M3, and carries the chuk tool plate (4× M3).
- **Mass: 542 g + 34 g tool half = 576 g.** v2's 485 g had no guide, hub, spacer or bearing.
- **Grip:** from the sheet's stall table (a gripper holds at stall), with η 0.8:

  | case | torque | squeeze per finger | holds (μ 0.5, SF 2) |
  |---|---|---|---|
  | continuous | 1.1 N·m | 44 N | 2.2 kg |
  | 175 s | 1.8 N·m | 72 N | 3.7 kg |
  | peak, 1 s | 6 N·m | 240 N | — |

  v2's "112 N rated" used the rotating rating (1.8 N·m at 100 rpm), which doesn't apply to holding.
- **Stroke:** 50 mm per side, 0–100 mm opening. No-load jaw speed is 450 mm/s: cap it in firmware.
- **CoM:** ~45 mm below the flange; grasp point ~125 mm below.
  Straight out, that offset adds ~6% to the payload moment on a 734 mm arm.
- **Cost:** $203 / $138 at q1 / q10 including the tool half. The spec had 200 / 140.

## 3. gryp mini: first sizing (rough, not drawn)

**~150 g is not reachable with an EduLite:** the motor alone is 242 g (sheet).
- **EduLite version:** same drive pattern at r 8 (16T), 2 mm plates, POM racks 8×8×48, guide bars.
  - Mass: 368 g + 34 g = **402 g**.
  - Grip: 55 N per finger continuous, 300 N peak. Stroke 30 mm per side.
  - Cost: $166 / $116.
- **Light version:** drive it from nerv's J16 brushed channel through the chuk's MOT_A/B pins.
  - An N20-class gearmotor + leadscrew (self-locking, so no holding current) puts ~150 g in reach.
  - No electronics in the tool, but no encoder: it's position-blind unless you add a sensor.
  - It's not RobStride and not CAN. Cam's call.

## 4. Is Cam's EduLite 05 the EL05?

From the documents, yes: "EduLite 05" is RobStride's product name and EL05 is its model code.
- The EL-series sheet (2026-09-22) titles the page "EDULITE 05 - ¥299".
- The manual in `Product Literature/CAN2.0/EL05/` has "EDULITE 05" on the cover and "EL05 instruction manual" inside.
- The product photo on the sheet shows a label reading "RobStride Edulite 05" with S/N `EL05P0120251029002`.
- Mass, ratio, torque, speed and size all match: 242 g, 9:1, 1.8 / 6 N·m, 430 rpm, Ø46×44.
- RS05 (`rs05.yaml`, `RS05User Manual`) is a different motor.

Whether **Cam's unit** is that product needs a label check: S/N starting `EL05P`, Ø46×44, ~242 g.
That's a 30-second look.

## 5. Payload left (published, continuous, straight out, at the flange)

| arm | published | bare chuk | knub ball | with gryp (576 g) | with gryp mini (402 g) |
|---|---:|---:|---:|---:|---:|
| mini | 0.60 kg | 0.60 | **0.57** (Ø64, 34 g) | 0.02 (don't pair) | **0.20** |
| lymb | 1.00 kg | 1.00 | **0.96** (Ø72, 40 g) | **0.42** | 0.60 |
| pro | 3.00 kg | 3.00 | **2.95** (Ø84, 51 g) | **2.42** | 2.60 |

- The brief's "mini ~0.45 / lymb ~0.5 / pro ~2.5" assumed 150 g and 485 g grippers: correct the brief.
- These are flange-equivalent numbers. The CoM offset (§2) costs a few more percent.
- The chuk arm half adds ~42 g to every arm beyond the bare disc. Re-run each arm's payload model with it
  (not done here). The mini's wrist is EduLites, so its model is the most sensitive.

## 6. Cost and what blocks a first build

| | q1 | q10 |
|---|---:|---:|
| chuk arm half (per arm) | $86 | $34 |
| chuk tool half (per tool) | $28 | $10 |
| gryp incl. tool half | $203 | $138 |
| gryp mini (EduLite) incl. tool half | $166 | $116 |
| knub ball (PA12 print + bushings) | $27 | $13 |

EduLite at $82: a reseller page read on Oct 20 (repo notes). The sheet lists ¥299.

Blockers:
1. Parts have no part numbers yet and nothing is bought: 20T/16T m1 pinions, POM racks, 688ZZ, pogo strip, eFuse. Needs Cam's go.
2. The contact-strip PCB (eFuse + pogo landing) isn't designed: there's design intent only.
3. Four turned parts need a lathe or a shop: adapter, ring, tool plate, hub/spacer. The 4040 can't turn.
   A v0 could be a printed ring on a routed adapter.
4. Measure the EL05 Ø4 pin PCD and the RS00 tapped depth. Bench the EduLite in hand: label, and stall heating in gryp
   (the sheet's thermal rows assume a 150×150 plate).
5. The bayonet ramps, detent and stop are modelled (v2) but the wave spring isn't picked, and the clamp numbers are hand estimates.

## Decisions that are Cam's
- One tool interface across the line (recommended) or a sized pair.
- Chuk at ~$34 per arm at q10 vs the spec's $15–25, or v0 arms with a plain cap and the chuk later.
- gryp mini: EduLite at ~402 g (0.20 kg left on the mini), or a J16 brushed drive to chase 150 g.
- Accept gryp at 576 g and correct the brief's payload-left numbers.
- EN on a pogo pin with a local eFuse (recommended), or no switching.
- Run MOT_A/B (J16) and/or J15 CAN-FD through the J7 harness, or bus B only.
- Guide bars (recommended for v0) or an MGN7 rail.
