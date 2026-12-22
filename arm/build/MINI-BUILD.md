# Lymb mini: build guide, folded frame (2026-12-22)

**Decision (Cam, 2026-12-22): the mini is built on the folded frame, `arm/lymb_mini_folded.loon`.** It replaces the kit frame
(`fab-kit/lymb-mini/`) and the billet frame (`fab-bones/lymb-mini/`). The lymb and lymb max keep the kit.

> **NOT READY TO MAKE.** Nothing is quoted, uploaded or ordered, and nothing will be without Cam's OK. There are no cut files yet.
> The model needs changes before there can be: see [MINI-READINESS.md](MINI-READINESS.md).

Numbers are marked **C** calculated, **E** estimated, **Q** quoted (there are none).

**The arm:** 5 DOF, 175 mm upper + 186 mm forearm = 361 mm from J2 to the tool face. No wrist pitch. Used on a desk, or on
rose's shoulder without the base (part 1).

## 1. Parts
All folded parts are 3.175 mm (1/8") 5052-H32, inside bend radius 3.175 mm. Masses are from the model, before screw holes (C).

| # | part | bends | mass (C) |
|---|---|---:|---:|
| 1 | Base hat-channel (desk only) | 4 | 213 g |
| 2 | Turret U-bracket, J1 to J2 | 2 | 123 g |
| 3 | Upper proximal channel, J2 to J3 | 3 | 77 g |
| 4 | Upper distal channel, J3 to J4 | 3 | 52 g |
| 5 | Forearm channel, J4 to J7 | 3 | 78 g |
| 6 | Tool flange Ø46 × 6.5, 6061-T6, CNC | 0 | 29 g |

Total 573 g with the base; 237 g of it moves past J2. The printed shells are drawn, but there are no print files for this frame.

## 2. Motors
| joint | motor | mass |
|---|---|---:|
| J1 yaw (shoulder pitch on rose) | **RS02** (was RS03 on the kit) | 380 g |
| J2 shoulder pitch | 2 × RS02, back to back, same torque command | 760 g |
| J3 upper-arm roll | RS02 | 380 g |
| J4 elbow | RS00 | 310 g |
| J7 tool roll | EL05 | 242 g |

Six motors: RS02 × 4, RS00 × 1, EL05 × 1.

## 3. Fasteners (from the design; confirm lengths before buying)
| joint | screw | qty |
|---|---|---:|
| Base to desk | M6×16 SHCS | 4 |
| J1 back to base; J1 output to turret | M4×10 SHCS | 4 + 6 |
| J2 outputs to turret cheeks | M4×10 SHCS | 12 |
| J2 backs to part 3's web (**unresolved**, section 5) | M4×10 SHCS | 4 |
| J3 back to part 3; J3 output to part 4 | M4×10 SHCS | 4 + 6 |
| J4 back to part 4; J4 output to part 5 | M3×8 SHCS | 4 + 6 |
| J7 back to part 5 | M3×8 SHCS | 4 |
| J7 output to tool flange | M4×10 FHCS | 6 |
| Tool to flange | M5×10 SHCS | 4 |
| Base skirt | M3×8 BHCS + M3 PEM nut | 4 + 4 |
| Shells to channels | M2.5×14 SHCS + brass insert | 6 + 6 |

**Don't buy the RS02 screws yet.** An M4×10 through 3.175 mm leaves 6.8 mm in the motor (C). The RS02's thread depth hasn't been
measured; the assumed figure is 6 mm (E), and at that depth the screw bottoms out before it clamps.

## 4. Order of assembly
0. **Bench each motor alone** on a 48 V current-limited supply with an e-stop in line. Set CAN IDs and measure thread depth on every motor face.
1. Press the M3 PEM nuts into the base legs, and the M2.5 inserts into the shells.
2. J1's back onto the base deck, then the turret's floor onto J1's output.
3. On the bench: both J2 motors onto part 3's web, then J3's back onto part 3's bulkhead.
4. Lower that into the turret. Both J2 outputs onto the cheeks.
5. Part 4 onto J3's output; J4's back onto part 4.
6. Part 5 onto J4's output; J7's back onto part 5; tool flange onto J7.
7. Harness: 48 V + CAN up through the base bore and along the channels, with a service loop at J1, J3 and J7. CAN is terminated at both ends.
8. Power up without shells. Check all six motors answer, set zeros, and jog each joint ±10° looking for rubbing.
9. Shells last.

Thread locker (Loctite 243) on every screw into a motor.

## 5. Still undecided
1. **Part 3 can't be folded as drawn.** Nearly half of J3's bulkhead is on the wrong side of its bend.
2. **How the two J2 motors bolt to one web.** The four screw heads are drawn inside the second motor's body.
3. **Turret cheeks** are too tall for SendCutSend's U-channel rule. Split the part, change the shape, or use another shop.
4. **J1 on rose.** With the RS02 the arm can hold about 0.4 to 0.5 kg straight out there (C, from an estimated motor rating). An RS03 would lift that limit. Bench test open.
5. **Shell fit.** The forearm channel pokes 2.5 mm through its own shell near J7, and the turret cheeks run through the upper shell.
6. **Joint limits** aren't set for this frame.
7. **Harness** isn't drawn: no cable path, connector clearance or loop length.
8. **Rated payload** isn't agreed for this frame.

## 6. Measure on the first arm
| test | what it settles |
|---|---|
| Hold straight out for 30 min at the rated payload, case under 80 °C | the payload claim |
| Sag at 0 and rated payload, in line and with J3 rolled 90° | the channels' sideways stiffness |
| J1 bearing: 1.25× its worst bending moment for an hour, then check play | whether the RS02 is enough at J1 |

The scripts in `measure/` were written for earlier arms and haven't been checked against this one.
The kit-frame build plan this replaces is in git history (last at 8f7bb7f).
