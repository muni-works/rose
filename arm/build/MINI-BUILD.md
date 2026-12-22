# Lymb mini: manufacturing and assembly (2026-12-18)

Supersedes MINI-FIRST.md (v9 fork, RS06 shoulder) for the kit-frame mini that's in the shop. Design only:
nothing ordered, quoted or uploaded. Figures are modelled.

> **Out of date (2026-12-22):** this plan was written for the 6-DOF 220 / 150 mini, retired later on 2026-12-18. The files in
> `fab-kit/lymb-mini/` are the 5-DOF 175 / 186 arm (V10.9.md, "One mini"). Only the forearm tube length below has been updated to match.

**The arm (rose_fork `ROSE_ARM=lymb-mini`):**
- 220 / 150 mm links; reach 467 mm from J2 to the chuk flange.
- 4.66 kg skinned; 0.5 kg claimed payload straight out.

## 1. Blockers before anything is cut
1. ~~Face-to-wall corner joint isn't designed.~~ **Designed 2026-12-18:**
   - Each face plate now stops at its wall's inner face and passes through it on two tabs, 0.1 mm clear in the wall's slots.
   - An M4×16 button head from the wall's outer face runs into a DIN 562 square nut in a T-slot in the face's edge, pulling them together.
   - Each screw is placed clear of the tube, the motor's bolt holes and the tabs.
   - The tabs sit in notches open to the wall's edge (a finger joint), so the wall keeps its size and the skin ranges are unchanged. A 4 mm ear on the wall, ±5 mm about the screw, keeps 4 mm of metal round its hole.
   - The 1/8" twin-J2 web is too thin for an in-plane M4, so it has tabs only. It's clamped between the two RS02 backs, and its wall is held by the neck's T-nut.
   - Mini: 3 corner screws (J4 body, J4 output, J6 body) plus 2 neck screws.
   - Checked: a sampled-interior test found the old faces 2.3 mm into their walls; now 0 on every arm.
2. ~~Base, turret and pedestal plates~~ **Done 2026-12-18:** `fab_bones.py` now writes them with the rest (`fab-kit/lymb-mini/`: foot, turret-disc, tower-a ×2, j2-spacer-a ×2, pedestal-side ×4, pedestal-base; 958 g). Two faults turned up and are fixed on every arm:
   - **Foot:** the EL05's back bolt circle (bc 38.5) sat inside the foot's r 40 cable bore, so J1's back bolts had no metal. The bore is now inside the bolt circle with a 4 mm web: r 13.6 on the mini; the lymb and Max keep r 40.
   - **Turret disc:** the tower tabs' slots left a 2.5 mm rim. The disc now grows to keep 1.5 T (4.8 mm) past them: mini r 63, Max r 73.
   - The mini is now 4.66 kg (+90 g, mostly the foot's smaller bore). Payload is unchanged at 0.5 kg.
3. ~~Skin print files~~ **Done 2026-12-18:** `skin_print_kit.py` → `skin-stl/print-kit/lymb-mini/` (+ parts.json). Each part is the render skin hollowed to a 1.2 mm wall, open where the frame passes through.
   - **Slit:** each link sleeve is cut right through on its inner face, with a 1 mm lap (0.2 mm clear of the far edge) and magnet bosses for pairs of 6 × 2 N52 discs. Magnets: upper 3, upperd 1, fore 2, wrist 2.
   - **Checks:** every part is watertight. Nothing enters the frame; the closest wall is 0.37 mm from a plate on its own link. The lap and bosses keep 0.8 mm.
   - **Skin changes to make it fit:** the turret neck grows 1.5 mm across the arm (and 1 mm along x at its foot), and the desk puck grows to clear the base plate's rim. Ranges and coverage are unchanged.
   - Not yet: the lymb / Max print sets (same script, `ROSE_ARM=v10 [ROSE_ARM_TWIN_SH=1]`). The drums, caps and chuk ring are turned 6061, per LYMB-SKIN-DFM.md.
4. **Motor set (needs Cam's nod):** keep RS02 at J3. With an EL05 there (the lock note's "EduLite J3") the mini holds −0.30 kg sideways at J3: it can't carry its own forearm. Code as is: EL05 at J1 / J6 / J7, twin RS02 at J2, RS02 at J3, RS00 at J4.
   - **Body-mount mini (rose):** J1 is the shoulder pitch there. An EL05 can't hold the arm (−1.0 kg modelled); an RS03 gives +1.6 kg bare. Recommended to the rose session: `ROSE_ARM_MOTORS=RS03,RS02,RS00,RS00,EDU05,EDU05`.

## 2. What gets made where
| what | how | qty / arm | source |
|---|---|---:|---|
| Knuckle plates (faces, walls, flanges, necks, tongues) | laser 3/16" 6061 | 16 | SCS, from `fab-kit/lymb-mini/*.dxf` |
| Twin-J2 centre web | laser 1/8" 6061 | 1 | SCS |
| Forearm tube Ø38.1 × 1.65, L 84.7, 4 tab slots + 4 × Ø4.5 cross-holes | tube laser 6061 | 1 | **DO NOT MAKE yet:** `forearm-tube.step` has no cross-holes and its tab slots are suspect (vcad export bug, 2026-12-22; see `fab-kit/README.md`). Then SCS |
| Tool disc | laser 1/8" 5052 | 1 | SCS |
| Nub | laser 1/2" 6061, then face / chamfer by hand | 1 | SCS |
| Base, turret, pedestal | laser 1/4" (foot) + 1/8" 6061 | 10 | SCS, from `fab-kit/lymb-mini/*.dxf` (not the STEPs, several are wrong) |
| Skin sleeves, turret shell | MJF PA12, dyed, vapour-smoothed | 4 sleeves + turret + desk puck + J7 ring + 2 inserts | MJF service, from `skin-stl/print-kit/lymb-mini/` |
| J2 drum, cap discs, chuk ring | turned 6061, anodized | per LYMB-SKIN-DFM.md | local shop |
| Motors | EL05 ×3, RS02 ×3, RS00 ×1 | 7 | RobStride / reseller |
| Fasteners | M4 SHCS (RS02 / RS00 patterns), M3 SHCS (EL05 patterns), M4 + nyloc cross-bolts (4), M4×16 button head + DIN 562 nut (2 necks + 3 corners = 5) | lot | McMaster |
| Bus | XT30(2+2) chain, 120 Ω at each end, USB-CAN, 48 V 600 W, e-stop, 3–10 Ω brake resistor | 1 | V10.9 "In the box" |

- **Cut from DXF:** `forearm-tongue-b` and `j6-face` have no clean STEP (vcad cracked the boolean). SCS cuts laser parts from DXF, so this costs nothing.
- **Frame past J2:** 642 g in 19 parts. That's one SCS order plus one tube.

## 3. Checks on the parts, before the motors arrive
1. **Tab-and-slot fit:** slots are drawn 0.1 mm clear; SCS's laser holds about ±0.13 mm. Test one tongue in one wall
   slot and one tube end. Tight is fine (file it); loose means a thin shim, or adhesive at the tab.
2. **Neck T-nut pocket:** 7.2 × 2.4 mm, about 1.3 mm from the plate's edge. Check the square nut drops in, and that the
   M4×16 reaches through it.
3. **Dry-fit every knuckle with screws only**, using motor dummies if the motors aren't in.

## 4. Assembly order
Each step torques its screws with Loctite 243 before the next.

0. **Bench each motor alone** (48 V current-limited supply, e-stop in line):
   - Set CAN IDs 1–7. Run `measure/bringup.py scan`.
   - Measure every motor face's thread depth, and fix the screw lengths before buying them.
1. **Base:** pedestal tabs into the foot; J1 EL05 back face onto the foot; turret onto J1's output.
2. **Shoulder sub-assembly, on the bench:**
   1. Both J2 RS02 backs onto the centre web.
   2. Shoulder-neck tab into j3-back-flange's slot, then j3-back-flange onto J3's back (this traps the tab).
   3. The web's tabs into j2-wall's slots, and the neck's other tab into its slot. M4 T-nut screw from the can side, pulled tight.
3. **Shoulder into the turret:** both J2 outputs onto the turret's towers.
4. **Upper arm:**
   1. j3-out-flange onto J3's output, with the upper-neck tab in its slot.
   2. j4-face's tabs into j4-wall; corner T-nut from the wall's outer face. Then j4-face onto J4's back.
   3. Neck's other end into j4-wall. Neck T-nut.
5. **Forearm:**
   1. j4o-face's tabs into j4o-wall; corner T-nut. Then j4o-face onto J4's output.
   2. Tongue A through j4o-wall into the tube's slots; 2 M4 cross-bolts.
   3. j6-face's tabs into j6-wall; corner T-nut. Tongue B through j6-wall the same way; j6-face onto J6's back.
   - Do each corner screw before its face goes on the motor: the screw is driven from the wall's outer face, along the plate.
6. **Wrist and tool:** j6o-face on J6's output, j7-back-flange tabbed to it, J7 EL05, tool disc, nub.
7. **Harness:** XT30 daisy chain through each knuckle's cable hole; termination at both ends.
   - After each motor goes in, power it alone, jog it ±10° in `bringup.py watch`, and check nothing rubs.
8. **Firmware:** both J2 motors get the same torque command (one CAN group, or the same frame). The 0.5 kg figure assumes it.
9. **Skin last:**
   - The sleeves slide on over the knuckles before each joint closes. B' is one piece, so a sleeve goes on before the motor at its far end.
   - Drums and caps go on after the motor at their joint.
   - **Plan the order with the skin:** a sleeve can't be fitted afterwards without opening a joint.

## 5. Measure (scripts in `measure/`)
| test | script | what it settles |
|---|---|---|
| Hold, 30 min at 0.5 kg straight out | `hold.py --pose out --load 0.5` | the 0.5 kg claim; case under 80 °C |
| Sag at 0 / 0.5 kg | dial on the flange + `hold.py` | tab-and-slot joint stiffness (not modelled) |
| J1 bearing | `bearing.py` scaled to the mini's moment (about 6 N·m) | output-bearing moment, in the base pose |
| Tool-point gate | `teach.py` + `report.py` | first measured ε, model vs encoders |
| Thermal derate | thermocouple on the J4 case at the hold | the skin's 0.78 J4 derate |

## 6. Time
- Motors set the date: EL05 and RS02 lead times are unconfirmed (RS02 was 10–20 working days in October).
- SCS laser: about 1 week.
- MJF: about 1 week.
- Turned parts: local.
- Build: 1–2 days once blockers 1–3 are closed and the parts are in hand. Measure: 1 day.
