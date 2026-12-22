# nerv (85x56): layout notes and lessons carried over

These are lessons from nerv v0.3 (`../limb-controller/v03`, retired) and nx-hat. Apply them from the first placement.

## Routing lessons (do not repeat)
- **Run the generator once, then hand-finish.** On v0.3, every re-run or scripted rip-up made things worse: 78 → 144+ opens, and both rounds were rolled back. Cam's rule is no router scripts after the first pass.
- **Batch auto-route passes made things worse.** Close the last opens one at a time with the hand tools (lay.py, spot.py).
- **Pad escape is the real limit, not layer count.** Going 6 → 8 layers on v0.3 moved routing from 84.7% to 85.1%, and the inner layers carried only about 1/3 of the outer-layer copper. Leave every fine-pitch pin room to drop a via. Don't stack ICs back-to-back under fine-pitch parts, and budget the back side to about 50% full, not 70%.
- **Via-in-pad for power: 0.4/0.2 mm, filled and capped (VIPPO), through vias only.** Cam signed this off. Reuse nx-hat `powervia.py` and `escape.py` for power via-in-pad and plane escapes.
- **Split power planes on inner layers** (nx-hat In3/In4/In6 style). Stitch the islands; don't route power as tracks.
- **No 0.1 mm tracks on plane nets.** Rip them up and connect through vias to the plane instead.
- **Power net classes must be in the loon before the first route.** v0.3 routed everything at 0.15 mm until the EcadClass lines went in. Board-level 48 V clearance is 0.2 mm: 0.3 mm violates 0.5 mm-pitch IC pins.
- **Keep the 48 V side compact and on one side of the board.** Logic stays clear of it, so it isn't walled in by passives.
- **DNP blocks still cost routing room.** Leave out what isn't needed rather than placing it DNP.
- **Fab:** CircuitHub, 1 oz on all layers (3 mil min), USB 90 ohm and Ethernet 100 ohm differential.

## Stackup
8 layers, 1.6 mm, 1 oz, through vias only (Cam, 2026-12-18; was 6):
- F sig / In1 GND / In2 sig / In3 power split (VBUS48, VPSE54) / In4 +3V3 / In5 sig / In6 sig / B sig + GND.
- Why: at 6 layers the router put 271 signal traces on In3 and cut the 48 V plane apart. 8 layers keeps In3 a clean plane.

## Floorplan (u right, v down, mm)
- **Top edge**, from STANDARD/SPEC: USB-C 7–16, buttons 17–37, LEDs 38–51, STOP 52–60, RJ45 61–77. The PoE PSE + 54 V boost sits right under the RJ45, at u 60–80 and v 6–25, with its heat pad on the back.
- **Bottom edge port wall:** XT90 pack in, then 5× XT30.
  - The input chain (fuse, ideal diode/eFuse, INA228, TVS, bulk) sits above the XT90.
  - Each port's eFuse sits directly above its own XT30.
  - The 48 V bus runs along v ≈ 38–48 on In3 + F.
- **Centre:** STM32H723 at about (42, 26), with the IMU next to it. The CAN transceivers sit in a row between the MCU and the ports. Black-box flash and the board-ID EEPROM are on the back.
- **Mount holes:** keep 5.2 mm clear at the four corners. The key slot is centred on the top edge, at u ≈ 40.5–44.5, between the LEDs and STOP.

## XT30PW(2+2)-M.G footprint (Amass spec, read 2026-12-17)
- **Power pins:** 2× Ø1.90 mm, 5.00 mm apart.
- **Signal pins:** 2× 0.60 mm square, 3.85 mm past the inner power pin (8.85 from pin 1). They are stacked **perpendicular** to the power row, 1.23 and 3.23 mm from the hole row toward the mating face (2.00 mm apart). The hole row sits 11.73 mm behind the mating face.
- **Body:** 15.50 × 12.53 × 5.20 mm, solder legs 1.9 mm.
- **Ratings:** 15 A rated, 30 A for 1 min, 500 V DC, creepage 1.5 mm, 100 mating cycles.
- **Drills:** signal 1.0 mm, pad 1.3 mm (torc A24 found 0.8 mm was under the pin diagonal). Power 1.9 mm, pad 3.2 mm.
- **The Amass spec has no pin numbers or +/−, H/L labels.** nerv uses **torc's map**, so the cable is straight-through. Source: muni `hardware/torc/source/torc_a24_place.rs:256`, A24 netlist.

| pad | position (origin pin 1, +y toward the signals) | net |
|---|---|---|
| 1 | power, (0, 0), far from the signals | VBUS48 |
| 2 | power, (0, 5.0), next to the signals | GND |
| 3 | signal, 1.23 from the hole row (rear) | CAN_L |
| 4 | signal, 3.23 from the hole row (toward the face) | CAN_H |

  torc's own source flags the 1.23/3.23 offsets as read from an ambiguous dimension. **Meter-check a mated pair before the first fab.** If torc changes, nerv must follow.

## XT90PW(2+2)-M.G.Y footprint (Amass spec, LCSC C3040694, read 2026-12-17)
- **Body:** 27.60 × 20.80 × 10.20 mm, legs 2.8 mm. This is the 2.8 mm leg variant, which settles the SPEC's "2.8 vs 3.3" question.
- **Rating:** power 30 A rated / 60 A for 1 min, signal 3 A, 500 V DC, creepage 1.5 mm.
- **Land:**
  - 2× Ø3.80 power holes 10.90 apart, 0.65 mm from the board-edge datum.
  - 2× Ø1.80 signal holes on the centreline between them, 0.65 and 4.65 mm from the power row, on the mating-face side (Amass sheet XT90PW(2+2)-M.G.*, p. 2; an earlier reading said 4.55).
  - 2× 1.50 × 0.6 slotted holding tabs, 18.90 apart, 15.20 back.
- **Polarity:** the housing is moulded with **+ and −**. Seen from the mating face, + is at the top and − at the bottom in the drawing, so the board footprint must put VIN on the + pin.
- **Signal pins:** no H/L labels on the part. Agreed with hart 2026-12-22: the 0.65 mm hole (rear, the contact farther from the board) is CAN_L, and the 4.65 mm hole (toward the mating face, the contact nearer the board) is CAN_H. Same rule as the XT30. No CAN ground pin: hart joins its CAN ground to P- in the pack plug.

## Next board: outline, holes and tabs (agreed with rose 2026-12-22, not placed yet)

- **Outline:** 88.5 x 78 mm. Holes: `H1` 3.5/3.5, `H2` 85/3.5, `H3` 3.5/58.5, `H4` 85/58.5.
- **At every hole, front and back:** an 8 mm circle stays free of parts. The screw comes from the front, so the driver needs that circle clear all the way forward: no plug or cable leans over a hole.
- **Copper around the holes:** bare 58 V pads outside 9 mm (`H1`, `H2`), other copper outside 7.2 mm. The spacer is round, 6 mm.
- **Under the tabs (the 12 x 12 mm at each hole):** signal parts up to 2 mm tall only. No 58 V pads and no 58 V tracks on the surface.
- **Air gap to the tab: at least 3 mm always stays**, the insulating sheet not counted. As planned it is 5.5 mm (7.5 mm spacer minus a 2 mm part); up to 2.5 mm is rose's allowance for tolerances and bending in a fall. The side rail's movement in a fall closes it by less than 0.5 mm (rose, by hand formulas, for the 3.2 mm side rail as drawn; the new chest rail isn't drawn), so the 3 mm stay. **Exception:** a free fall onto the shoulder without the overhead support can bend the rail for good. Then the robot stays off until a person has checked the gap.
- **Sideways, in the board's plane:** `H1` and `H2` can move up to about 2 mm against `H3` and `H4`. rose holds the board firmly at `H1` and `H2` and gives `H3` and `H4` play. **Open:** how much play, and that it sits in the tab, not in this board's holes.
- **No condensation, no conductive dirt on this board** (audit): the 2 mm at `J1` are only enough then. This belongs in the housing notes too.
- **Room:** 10 mm behind the board, 11 mm in front (hard limit), 25 mm beside it for plugs and cable bends.

## Next board: does it fit? (measured 2026-12-22, before any placement)

Area on both sides together, in mm². Parts count with the box around their courtyard, through-hole pads count on both sides.

| | old 85 x 72 | new 88.5 x 78 |
|---|---|---|
| usable: board minus 0.3 mm edge and the hole circles | 11,784 | 13,236 (8 mm circles) |
| parts | 9,942 (84.4 %) | 11,391 as drawn, `Q59`'s room included |

**84.4 % was tight already.** At the same filling the new board takes 11,167.

| With the two charger inputs (178, *proposed circuit*) | parts | filled | against 84.4 % |
|---|---|---|---|
| **Option 1:** no room for `Q59`, panel 5 V stays | 11,419 | 86.3 % | **252 too much** |
| **Option 2:** `Q59` stays, panel 5 V on its own board | 11,297 | 85.4 % | **130 too much** |
| Both: no `Q59` and panel 5 V on its own board | 11,147 | 84.2 % | 20 to spare |

- **Under the tabs:** about 200 mm² on the back (39 + 39 + 62 + 61, outside the circles) take only signal parts up to 2 mm. That costs nothing if such parts fill them, up to 200 if not. Not in the table.
- Whether more than 84.4 % is possible only a trial placement shows.

**Charger inputs, *proposed* (hart, 2026-12-22; don't draw for good, hart's switch board isn't designed):**
- Two isolated optocoupler outputs on hart's switch board, "loop free" and "voltage free". Each conducts **only while no charger is there**, so a torn wire, a pulled plug or a dead switch board block arming.
- **3 wires, plug GH-3** (no other GH-3 on this board; `J4` has 4 pins, `J5` 8, `J18` 11). **The common wire carries nerv's 3.3 V through a resistor and a diode, not GND.** Then a wire shorted to ground also blocks. **Pin 2, the middle one, is the common wire** (hart), so the two signals aren't neighbours.
- **Levels:** about 0.3 mA per signal, load resistor about 10k, leakage of hart's outputs under 0.02 mA when hot (0.2 V). **Open:** 3.3 V minus feed diode, feed resistor and optocoupler leaves only about 2 V, which is too close to the gate's threshold. Pick the values before drawing.
- **Until both inputs exist, the pack isn't charged inside the robot** (coordinator).
- Area: plug 54, shared feed 17, two paths of 47 each, readback 14 (I2C expander, because the processor and `U65` have no free pin). Each path: load resistor, filter, paired 5.6 V clamp, Schmitt gate, its own gate into one latch. Path A joins latch 1's arming condition, path B holds `ARM2_D` low.
- **A robot without a socket** gets a labelled bridge plug that joins all three wires.
- **Not solved yet:** pressing the button again while armed must not stop latch 2 because path B blocks. That may take a few more small parts.
- **Not found by hardware:** 48 V or 3.3 V on one of the two wires reads as "free". The other path still blocks; the readback compares both with hart's CAN message. The two wires shorted together also read as "free" once one of the outputs conducts.

**Option 2 on paper only:** `U63` and `U64` with their parts and the limiter `U56` move to a small board at the panel, 375 less here. nerv keeps the fuse `F4` and `R339` and gets a 2-pin plug for 48 V and GND (Nano-Fit, about 103 with its pads on the other side; a GH plug isn't meant for this voltage). `J5` keeps its signals. Saves 272. It needs one more board and one more fused 48 V cable. **Open:** nerv loses `PNL_EN` and `PNL_FLT` unless the plug gets two more pins.

**Plugs (audit, from the old placement):** all openings face an edge with nothing in front. Check with the real plugs:
- `J1`, `J15`, `J19`: about 1.3 mm between the bodies, `J17` about 2 mm from `J1`. Can every latch be reached?
- `J11`/`J12` and `J13`/`J14`: 2.5 mm between the bodies, so they can only be gripped from above and below. The housing has to leave room there.
- `J17`, `J1`, `J15`, `J19` in front and `J20`, `J4`, `J18` on the back leave over the same edge: room for cable bends on both sides.

## Open before layout
- hart XT90 (2+2) signal-pin H/L: check against hart's harness.
- Meter-check the XT30 (2+2) signal-pin offsets on a real part, shared with torc.

## Finish and silkscreen (spine look, Cam 2026-12-17)
- Matte black solder mask, white silkscreen, ENIG (gold). `place/finish.py` stamps these into the board's stackup.
- Reference designators go on Fab only; the white silk carries only the art from `lib/gen_art.py`:
  - port legends (L ARM, L LEG, R ARM, R LEG, NECK, PACK 48V, HEAD PoE, USB, PWR MODE PAIR, STOP)
  - a ▲+ key at the 48 V pin of every XT30/XT90
  - the back: a "nerv" logotype in exposed ENIG copper with no net, plus a version tag; `place/place.py` reserves the clear patch for it
- The exposed copper strip along the spine is not done: the centre is full of the 48 V parts. It could go along the back once the 48 V pours are drawn (there is no room on the front).
