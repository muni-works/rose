# knob (tool changer) + gryp + gryp mini: design for review

Status: design only. Nothing built, bought, quoted or cut. Name locked by Cam: **knob** (working name was "nub", as in the line brief).

- `gen_knob.py` and `gen_gryp.py` emit loon. Both evaluate with `loon2vcad` and render with `vcad-render`
  (vcad-app @ 1ef2545, built locally).
- `numbers.py` gives mass, force, payload and cost. Masses marked "geometry" are hand-computed from the drawn parts.
  Every cost is an estimate unless labelled.
- `gen_gryp.py` is a copy of `muni-master-plan/hardware/gripper/gen_gripper.py` (gripper v2), changed here.
  The original is untouched.

| render | what |
|---|---|
| `knob_rs00_locked_iso.png`, `knob_rs00_open_iso.png` | RS00 arm half + tool plate, from below, locked / open |
| `knob_arm_rs00_face.png`, `knob_arm_el05_face.png` | arm half tool face: bolts, datum pins, 9-pos contact strip at 180° |
| `gryp_iso_open.png`, `gryp_section.png` (y=0), `gryp_drive_section.png` (x=0) | gryp at 100 mm open: racks, 20T pinion, hub, spacer, 688ZZ, guide bars |

**D27 source:** no D27 decision doc was found in `muni-master-plan` or `rose`.
The only source is one line in the side-session notes (`nerv-ecosystem.md`): "two datum pins,
quarter-turn ring, 48 V + CAN-FD contacts, mate-last enable". The rest is my design.

## 1. knob

**One tool-side interface for the whole line, two arm-side adapters.**
- The tool side (Ø52) is the same on mini, lymb and pro: any tool fits any arm.
- The arm side has two bolt patterns:
  - lymb and pro: J7 = RS00, 6× M3 on Ø27.
  - mini: J7 = EduLite 05, 6× M4 ▼3 on Ø24, Ø17.7 pilot, 3× Ø4 pins.
  - Same part outline either way: `gen_knob.py --arm rs00|el05`.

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
| clamp | 3 lugs, 30° wide. The ring turns 45°, putting its lugs under the tool's. Ramps (3°, not modelled: flat in the CAD) pull the tool up and a wave spring under the adapter's shoulder preloads it; ball detent at locked |
| contacts | 9 pogo pins at 2.54 in the arm half, gold pads in the tool plate: 48 V ×2, GND ×2, CANH, CANL, MOT_A, MOT_B, EN |
| mate-last | EN stands 0.5 mm proud vs 1.0 mm for the rest: it closes only when seated and breaks first |
| switching | tool 48 V stays dead until EN closes. A 60 V eFuse (TPS2660 class) sits on the contact strip's PCB. The tool straps EN to GND. Inrush is limited on the arm side, so the pins never make or break live current |
| CAN | the knob sits on nerv's **bus B**, which nerv's DESIGN.md already lists as "J5, J6 (RS02), J7 (RS00), gripper" (XT30 2+2). CAN 2.0 at 1 Mbit today (EL05 manual); the contacts are fine for CAN-FD. nerv's J15 (4th CAN-FD, "second limb or tool bus") is the upgrade path for a CAN-FD tool, at the cost of 2 more harness conductors |
| MOT_A/B | optional pass-through for nerv's J16 (DRV8871 brushed, 12 V, ILIM 0.78 A, "gripper or tool without a RobStride"). Needs 2 more conductors in the J7 coil. It's what makes a light gryp mini possible (§3) |
| harness | RS00 and EduLite are not hollow. The J7 harness keeps rose_fork's 3/4-turn coil round the J7 cartridge, then enters the adapter at 180° through a notch in the wall and shoulder. The ring has a 70° window, so the cable clears it open and locked. Roll stays ±180° |
| tool ID | by CAN ID (gryp = a fixed motor ID), no ID pin |
| gaps | adapter shoulder Ø62 sits 1 mm off the RS00 body face (RS00 output stands 1 mm proud): tight, check on the real motor |

Mass (as drawn, unpocketed): arm half **66 g**. It replaces the ~24 g bare tool-flange disc, so the arm grows ~42 g.
Tool half **34 g**. Pocketing could take ~30% off both; not done.
Cost (est): arm half $86 / $34 at q1 / q10; tool half $28 / $10.
The spec assumed a $15–25 cap. At q10 this adds ~$9–19 per arm, ~0.3–0.6 points of margin on a $2,999 lymb.

## 2. gryp (lymb, pro): v2 made buildable (`gen_gryp.py`)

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
- **Mount:** plate_top loses the Ø61 lobe and its 6× M3, and carries the knob tool plate (4× M3).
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
- **Light version:** drive it from nerv's J16 brushed channel through the knob's MOT_A/B pins.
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

| arm | published | with gryp (576 g) | with gryp mini (402 g) |
|---|---:|---:|---:|
| mini | 0.60 kg | 0.02 (don't pair) | **0.20** |
| lymb | 1.00 kg | **0.42** | 0.60 |
| pro | 3.00 kg | **2.42** | 2.60 |

- The brief's "mini ~0.45 / lymb ~0.5 / pro ~2.5" assumed 150 g and 485 g grippers: correct the brief.
- These are flange-equivalent numbers. The CoM offset (§2) costs a few more percent.
- The knob arm half adds ~42 g to every arm beyond the bare disc. Re-run each arm's payload model with it
  (not done here). The mini's wrist is EduLites, so its model is the most sensitive.

## 6. Cost and what blocks a first build

| | q1 | q10 |
|---|---:|---:|
| knob arm half (per arm) | $86 | $34 |
| knob tool half (per tool) | $28 | $10 |
| gryp incl. tool half | $203 | $138 |
| gryp mini (EduLite) incl. tool half | $166 | $116 |

EduLite at $82: a reseller page read on Oct 20 (repo notes). The sheet lists ¥299.

Blockers:
1. Parts have no part numbers yet and nothing is bought: 20T/16T m1 pinions, POM racks, 688ZZ, pogo strip, eFuse. Needs Cam's go.
2. The contact-strip PCB (eFuse + pogo landing) isn't designed: there's design intent only.
3. Four turned parts need a lathe or a shop: adapter, ring, tool plate, hub/spacer. The 4040 can't turn.
   A v0 could be a printed ring on a routed adapter.
4. Measure the EL05 Ø4 pin PCD and the RS00 tapped depth. Bench the EduLite in hand: label, and stall heating in gryp
   (the sheet's thermal rows assume a 150×150 plate).
5. The bayonet ramps and detent aren't modelled (flat lugs in the CAD). gryp mini isn't drawn.

## Decisions that are Cam's
- One tool interface across the line (recommended) or a sized pair.
- Knob at ~$34 per arm at q10 vs the spec's $15–25, or v0 arms with a plain cap and the knob later.
- gryp mini: EduLite at ~402 g (0.20 kg left on the mini), or a J16 brushed drive to chase 150 g.
- Accept gryp at 576 g and correct the brief's payload-left numbers.
- EN on a pogo pin with a local eFuse (recommended), or no switching.
- Run MOT_A/B (J16) and/or J15 CAN-FD through the J7 harness, or bus B only.
- Guide bars (recommended for v0) or an MGN7 rail.
