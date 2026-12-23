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

- **Outline: 88.5 x 80 mm** (coordinator 2026-12-22, on paper). The 2 mm are added at the battery edge, the robot's left; the holes stay where they are, measured from the other edge. The plugs on the battery edge move out by 2 mm. rose keeps 50 mm for the battery plug with its bend, 25 mm beside the board on that side and 15 on the opposite one. Holes: `H1` 3.5/3.5, `H2` 85/3.5, `H3` 3.5/58.5, `H4` 85/58.5.
- **At every hole, front and back:** an 8 mm circle stays free of parts. The screw comes from the front, so the driver needs that circle clear all the way forward: no plug or cable leans over a hole.
- **Copper around the holes:** bare 58 V pads outside 9 mm (`H1`, `H2`), other copper outside 7.2 mm. The spacer is round, 6 mm.
- **Under the tabs (the 12 x 12 mm at each hole):** signal parts up to 2 mm tall only. No 58 V pads and no 58 V tracks on the surface.
- **Air gap to the tab: at least 3 mm always stays**, the insulating sheet not counted. As planned it is 5.5 mm (7.5 mm spacer minus a 2 mm part); up to 2.5 mm is rose's allowance for tolerances and bending in a fall. The side rail's movement in a fall closes it by less than 0.5 mm (rose, by hand formulas, for the 3.2 mm side rail as drawn; the new chest rail isn't drawn), so the 3 mm stay. **Exception:** a free fall onto the shoulder without the overhead support can bend the rail for good. Then the robot stays off until a person has checked the gap.
- **Sideways, in the board's plane:** `H1` and `H2` can move up to about 2 mm against `H3` and `H4`. rose holds the board firmly at `H1` and `H2` and gives `H3` and `H4` play. **Open:** how much play, and that it sits in the tab, not in this board's holes.
- **No condensation, no conductive dirt on this board** (audit): the 2 mm at `J1` are only enough then. This belongs in the housing notes too.
- **Room:** 10 mm behind the board, 11 mm in front (hard limit), beside it see the outline above.
- **One plate instead of tabs** (rose 2026-12-22, on paper): 1.5 mm aluminium, 9 mm behind the whole board (2 mm plate). The holes no longer move against each other. With 3 mm of air that always stays, **parts on the back may be 6 mm high at most,** except `J20` (about 7.0, distributor figure). Tallest others by their sheets or listings: `L1` 4.5, `J4`/`J18` about 4.3, clamps about 2.6. Solder ends of the through-hole plugs also point there: at most 3 mm, to be measured. If the coordinator accepts the plate, the limits "under the tabs" can be looked at again.
- **Plug limits:** the lowest in the chest is JST GH with 85 °C, the plug's own heating included (JST). Amass XT90: 120 °C, but at 45 A it may warm by up to 85 K by itself.

- **The single plate is what rose builds** (2026-12-22): four round 6 mm spacers, no brackets or ribs at the holes. **The back corners can be used** outside the 8 mm circles, signal parts up to 2 mm high, about 200 mm2 in all. The right rail ends at the front plate, so nothing of it is beside the board. `J20` stays on the battery edge; rose looks for the missing 4 mm to the lower blower.

## Next board: does it fit? (measured 2026-12-22, before any placement)

Area on both sides together, in mm². Parts count with the box around their courtyard, through-hole pads count on both sides. The old 85 x 72 board was 84.4 % full, and that was tight.

| | 88.5 x 78 | **88.5 x 80** |
|---|---|---|
| usable: minus 0.3 mm edge and 8 mm circles | 13,236 | 13,587 |
| and minus the areas under the tabs | 13,035 | **13,387** |
| room for parts at 84.4 %, tabs lost | 10,998 | **11,294** |

Parts with the charger inputs, the plugs that replace what moves out, and 15 (estimated) for "pressing again while armed":

| Moved out | parts | spare, tabs lost | spare if `Q59` is needed |
|---|---|---|---|
| Panel and blower 5 V | 11,175 | 119 | -31 |
| **and USB-C (the plan)** | **11,126** | **168** | **18** |
| and klik left out | 11,025 | 269 | 119 |

- **It stays at two input transistors** (coordinator 2026-12-22): multisim found that neither two nor three IPT015N10N5 pass, so `Q59`'s place goes. The spare area is for input clamps instead.
- The USB cable's protection `U24` has to stay on nerv's end (coordinator), 14.6 more: **about 153 spare, not 168.**
- If the tab areas can be used after all, it's 170 more.
- Whether 84.4 % can be reached again only a trial placement shows.

**Cover in front** (rose 2026-12-22, planned, nothing made): flat sheet 0.5 to 0.8 mm, UL 94 V-0, on spacers at `H1` to `H4`, about 12 mm above the board; rim down to the board except at the plugs; openings of at most 2 mm over the input transistors and port transistors, a closable one over `J6`. Whether enough air gets through has to be measured. `H1` and `H2` must still touch the frame through their screws.

**PLACEMENT ON HOLD (coordinator, rose 2026-12-22):** chest width and battery position are open again. The outline, the 5 mm at the top, the mounting and the plugs' free space may all change. Everything below about places is from before.

**Clamps pinned near the input (2026-12-22, trial only, without the doubled breaker's parts):** with the 5 mm, all parts find a place with 12 clamps (run 184) and with 10 (runs 191, 192). Only `F1` overlaps `Q1` and `Q2`, still to be solved by hand. 31 to 34 connections are longer than allowed, worst `Y1` to `U7` about 40 mm, `C207` to `U28` 46 mm, `D86` to `L1` 67 mm (192). Not a layout yet.

**AREA AGAIN, 2026-12-23, circuit of `3cbfa22d`** (sum of the courtyards' boxes from the KiCad 10 footprints, through-hole pads twice, both sides, 0.3 mm edge and four 8 mm circles off; nothing placed). 1,214 parts. The seven port coils have no footprint yet and are missing. (The checks' count of 1,247 also contains 20 power flags, which are no parts.)

| | mm2 |
|---|---|
| Parts as drawn | 15,554 |
| + LFPAK88 at ports 1-4 (84.6 instead of 40.5) and 7 (instead of 15.2) | about 246 |
| **Together** | **15,800** |
| Room at 84.4 % on **80 x 110** | 14,323: **about 1,480 too little** |
| Room at 84.4 % on **90 x 110** | 16,170: **about 370 left** |

- **Not in the sum:** seven port coils (type open, likely the biggest item), floating supply for `U2`, 1 A source and a comparator per port, areas under the tabs.
- **So 80 x 110 is out, and 90 x 110 probably doesn't hold everything either.** The last steps were safety parts and aren't up for trade. Bigger board, second board or fewer ports on it: for rose and the coordinator, once the coils are known.

**BOX STUDY 80 x 110 mm (coordinator, 2026-12-22; boxes only, nothing routed, no final places).** 14 clamps, four freewheel strings, four 47 uF, second `Q1`, a second brake plug, second copy of the fast trip, about 45 stand-ins for strike, reference, heat sensors and seat lock. 959 parts, four runs, checked by a second script.
- **By area it fits:** every part has a place, 82.9 % full. The old board was at 84.4 and that was tight. Overlaps: `F1` with `Q1` and `Q2` (known) and `C803` with `J13`.
- **It isn't usable like this:** 58 to 70 links are too long. **The breaker's parts don't come together:** second `Q1` 28 mm from the first (10 wanted), the two new strings 30 and 36 mm from the choke (8 wanted), two of the capacitors 46 and 50 mm from `J11` and `J12` (15 wanted). The room is at the top, the breaker sits at the bottom between `U7` and the CAN chips.
- **So it needs a new arrangement, not more squeezing:** ports 3 and 4 with their plugs to the top edge (already done in these runs), then the processor and CAN chips up behind them, and the breaker with its clamps and strings gets the bottom third. That also puts the logic after the breaker in the air, if the air comes from below.
- **New arrangement tried (coordinator 2026-12-22, boxes only, nothing routed): it works.** `U7` moves 32 mm up on the back, its place goes to the second `Q1` and all four strings, right under the choke. 956 parts, all placed. Overlaps only `F1`/`Q1` and `F1`/`Q2`, as before. **9 links still too long instead of 58.** Six runs, best one counted, checked by a second script. `C1` is fitted twice, the panel's 48 V limiter isn't in it.
  - **Strings to choke, pad to pad: 0.1, 1.7, 7.1 and 12.6 mm** (8 wanted). Second `Q1` 0.7 mm from the first on `VIN_F`, but on the other side of the board, over each other's heat. Second trip's shunt and comparator beside the first.
  - **Clamps to `Q1`/`F1`:** 0, 1.8, 3.9, 6.2, 11.3, 12.9, 13.7, 13.8, 18.1, 19.6, 20.6, 22.7, 23.7 and 23.7 mm. **The far ones are for multisim.**
  - **Capacitors at the limb plugs:** 7 mm (`J14`), 15 (`J13`), 19 (`J12`) and **50 mm (`J11`)**. The last one finds no place near its plug.
  - **Other long links:** `Q96`-`U2` 37 mm, `C206`-`U58` 25 mm, `D81`-`U1` 12, `R320`-`U1` 10, three around 5 mm.
  - Not checked: heat of the two `Q1` over each other, heights, air gap, whether it can be routed. `U7` now sits beside the Ethernet chip.
- **The strings' places are open again (2026-12-22):** they were chosen without looking at the inductance of the path. `VALUES.md`, "What rests on the 5 nH runs".
- **Accepted as the working layout** (coordinator). `J11`'s capacitor at 50 mm is fine: up to 200 nH don't change the 56.1 V, 50 mm are about 50 nH (brake). The hold at each gate and either version of the trip cell still fit, all parts placed; gate parts of `Q2` land up to 12 mm from its pad, wanted 5.
- **Heights** (coordinator; from sheets, plugs not measured): **front 10.2 mm at most of 11** (`C7` and the four port capacitors), choke 7.0. 0.8 mm for tolerances is little. **Back: 4.5 mm at most** (`L1`), 2.6 for the clamps, 7.0 for `J20`, which is already the exception.
  - **Front air:** parts and plugs leave about 37 % of the 11 mm gap at the narrowest, 8 to 14 mm above the lower edge (`J11`, `J12`), about 38 % at the upper plugs, 53 % on average. **So the lower limb plugs stand right in the air's way in.** Behind the board 64 % at least, 76 % on average. Plug heights are assumed (10 mm), cables not counted. **Real heights are needed before the heated-box test** (coordinator).
- **rose's room** (`7a603103`): `H2`/`H4` and the upper plugs may move up. Second brake plug at the battery edge: yes. **The board shifts 1 mm toward the battery edge, so `J1` has to go 2 mm inward instead of 1.** The cross strip moves up to about 37 mm above the upper edge or goes, so the upper plugs get 35 mm (rose). Largest board: 90 x 110, then `J1` moves inward.
- **Decided (coordinator): the board becomes 90 x 110 mm now,** `J1` moves inward, and **6 cm² stay free on it for a third brake channel.** The working layout above is still 80 x 110.
  - **First try at 90 x 110 (boxes only, nothing routed): it fits.** All parts have a place, with 18 small ones more than before: the "bus gone" latch and `Q1`'s test. The 10 mm are added at the battery edge, the holes stay, the plugs there move out with it, `J1` stays back in a notch 21 mm wide and 10 mm deep. **Field for the third brake channel: 30 x 20 mm on the front, right behind the second brake plug.** Its resistor goes elsewhere, that spot gets the least air (rose).
  - **rose's check of the outline:** the board fits (y -55 to 35), but from its left edge to the front post there are 19 mm, so **plug and cable bend get 17 mm at most there,** cables turning up or down. The post starts at about z 215, below it the side rail stands in the same place. **An XT30 with its cable probably needs more, 20 to 35 mm by estimate, never measured.** **Until it's measured, 27 mm is the figure to draw with** (13 for the plug outside its socket, 11 for the tightest bend, 3 spare; from memory and by hand). That's exactly what the notches give, so there's no reserve. The blocked area stays provisional. To be measured before the next arrangement: how far plug and bent cable stick out of the socket, for the XT30 and the Nano-Fit plugs `J15` and `J19`. *If it's more than 17:* both brake plugs go back 10 mm into notches like `J1`, which gives them 27 mm but costs the space where the third channel's field is now.
  - **Not good yet:** 21 links too long, 14 before. New or worse: `J14`'s capacitor 33 mm away instead of 7, because the brake field took its place, and the farthest clamp sits 31 mm from `F1` instead of 24, which multisim hasn't run. `J11`'s capacitor still 50 mm. `D64` (port 4) still lies in the field. Next: move the field or the capacitor, then heights and air again.
- **If something has to go, in this order** (coordinator): a bigger board if rose has room, then the two capacitors at the lower limb ports (needs another plug type), then the second `Q1` (0.16 W at walking). **Never** clamps, strings, the second brake plug or the second trip.
- **Assumed, rose has to confirm:** `H2` and `H4` move up with the edge; the second brake plug sits at the front edge near the top (x 87 to 102), so `J20` can stay. Its cable must be as long as the first one's.
- Heights and the air gap behind the board are not checked in these runs.

**Room for the changed input breaker (2026-12-22, trial only, nothing decided):** rose can give **5 mm at the top edge** (`x` = 88.5 to 93.5, in the deeper chest only); `J13` and `J14` move with the edge, 0.25 mm to the skin is left after tolerances. Left edge 1.5 mm at most, right and bottom nothing.
- With 5 mm more all parts have a place, with 10 and with 12 clamps and four freewheel diodes. With today's size about a dozen don't.
- **Not usable yet:** most clamps end up 20-70 mm from `F1`/`Q1`, about 60-70 links are too long, and `Q4`, `RS14`, `U3` overlap neighbours. How far away a clamp may sit is with multisim.
- **Waist plug `J20`:** the blowers sit behind it (rose plans them 4 mm forward, 2.7 mm left after tolerances; 6 mm only after `J20` with its real plug is measured, test 34). **Its cable bends up, down or to the robot's right, never backward.** rose adds a clip or cover between cable and blower.
- Lower plugs `J11`/`J12` stay: only about 17 mm in front of the board there, too little for upright plugs.
- **`J1` moves 1 mm inward in the next layout** (agreed with rose, also needed in the wider chest; about 0.5 mm is then left), with a notch in the board in front of it, because the battery plug is 0.4 mm too long for the chest by rose's drawing. Its 50 mm were never measured (bench test 34).

**Trial placement with the seat check, port timers and `BRK_CUT` parts (2026-12-22):** all 870 parts have a place. Overlaps left: `F1`/`Q1` and `F1`/`Q2`. Still too far from their chip: `C400` (36 mm from `U12`), `C152`, `Q96`, `D216`, `R190` and the current-reading capacitors at `U7`, among others. **Room for the changed input breaker is not in it.** Not routed.

**With klik gone (Cam 2026-12-22) and the proposed breaker A** (choke, fast trip, bus check, 4 clamps): all 840 parts have a place, 28 are still too far from their chip. The choke takes `C7`'s place in front. With klik on the board the 1 uH choke found none. The second ADS7128 and the air sensor fit in both cases. The processor can't move: nothing else has room for it.

**Fourth trial, last parts moved by hand (2026-12-22, breaker A, nothing routed):** all 858 parts have a place. No overlaps except the known `F1`/`Q1` and `F1`/`Q2`, which still have to go. `U3` now sits beside its shunt, `C203` at `H1`, the timer capacitor `C3` at `U2`; `D1` moved 3 mm for that, `C7` is in front.
- **22 parts are still further from their chip than wanted.** Longest: `Q96`-`U2` 16 mm and `R190`-`U2` 13 mm (enable signals), `C701`, `C601`, `C501` 8-13 mm (current readings, slow), `R320`-`U1` 10 mm. **To look at before routing:** crystal `Y6`-`U20` 9 mm, freewheel diode `D209`-`L9` 8 mm, gate resistors `R704`, `R705` 8 mm, supply capacitors `C175`, `C25`, `C26`, `C27` 4-5 mm, `C217`, `C218`-`U3` 5 and 8 mm.
- **The board is full:** no free place for even one more 1206 part. The seat check's extra parts (about 10), the worn-strip signal and `BRK_CUT` aren't in it yet.
- It's a trial outside the Loon file. `nerv.loon` still has the old places.

**Trial placement (2026-12-22, 88.5 x 80, two transistors, tab areas lost, nothing routed).** Every part of today's Loon without `Q59`, the panel's 5 V and the USB socket, plus stand-ins for the charger inputs and the new plugs: 823 parts and the extra clamps. Checked with a second script for overlaps, holes, tabs and edges.

| Extra SMC clamps | all in all | every part has a place | parts further from their chip than wanted |
|---|---|---|---|
| **4** | **8** | yes | 24 to 25 |
| 5 | 9 | yes | 28 |
| 6 | 10 | yes, one of two runs left `U49` out | 38, among them gate and supply parts of `U2` and port 7 |

- **8 is what the board carries sensibly, 10 is the most that was squeezed in.** Beyond 8 the small parts pay for it.
- **They aren't close to the breaker:** 14 mm from `Q1` for one, 17.6 to 20 mm from `F1` for the others (pad to pad), because `U7` sits behind `Q1` to `Q3`. They need their own wide `VIN_F` and GND areas. How much that costs in voltage: multisim.
- **Left over:** `U3` overlaps `D79` and `U7` at its old place and needs a new one close to `RS1`; `U33` touches two capacitors. `F1` to `Q1`/`Q2`: 0.1 mm of courtyard, as before.
- The spare area is used up by the four clamps. Whether it can be routed is open. The places are not in Loon.

**Charger inputs, *proposed* (hart and audit, 2026-12-22; don't draw for good, hart's switch board isn't designed):**
- **Two paths with opposite levels** (audit): in a crushed cable both signal wires have the same level, so at least one path blocks.
  - **Path A:** hart's output joins it to nerv's 3.3 V while no charger is there. Free = high, load resistor to GND. Blocks latch 1.
  - **Path B:** hart's output joins it to GND while no charger is there. Free = low, pull-up on nerv. Blocks latch 2.
- **4 wires in this order: A, B, 3.3 V, GND.** Plug GH-5 with one pin empty: a GH-4 would fit the stop button's `J4`.
- A torn wire, a pulled plug or a dead switch board blocks arming. Where there's no socket: a labelled bridge plug.
- **Conditions for hart's board** (audit): the two outputs in separate packages, each driven by its own measurement, no shared part whose failure switches both on.
- **Self-test:** both paths must change every time a charger is plugged in, and match hart's CAN message.
- Area 195: plug 70, 3.3 V feed 17, two paths of 47, readback 14 (I2C expander, because the processor and `U65` have no free pin).
- **Open:** pressing the button again while armed must not stop latch 2. Levels: 3.3 V minus feed diode, feed resistor and optocoupler leaves only about 2 V on path A, too close to the gate's threshold.
- **Until both inputs exist, the pack isn't charged inside the robot** (coordinator).

**Plugs (audit, from the old placement):** all openings face an edge with nothing in front. Check with the real plugs:
- `J1`, `J15`, `J19`: about 1.3 mm between the bodies, `J17` about 2 mm from `J1`. Can every latch be reached?
- **Second brake plug beside `J17`** (brake 2026-12-22, on paper: two plus contacts, so one open contact doesn't end all braking). Checked against trial 191:
  - An XT30 needs 14.4 x 17 mm of front edge. The only gap is left of `J17`, x 3 to 17. `U33`, `U94`, `RS17` and about 25 small parts would have to leave.
  - **Its solder pins come out under `J20` on the back,** through that plug's pads. So it only fits if `J20` moves, and no other place on that edge is free: right of `J18` the pins of `J15`, `J19` and `J21` come through.
  - **Decided (coordinator 2026-12-22): plan room for two separate plugs from the start and move `J20`.** One or both can then be fitted. Each carries one plus and one ground, 19 A for 0.2 s alone. A clip for the cable right beside each plug, and its seating visible when assembled.
  - Molex Mega-Fit 76825-0004 is out: 16.8 mm high (brake), 11 mm is the limit in front.
  - The four brake wires have the same length and size, otherwise brake's contact test misreads them.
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

## Trial placement on 90 x 135 mm (2026-12-23, next board, boxes only)
Not in `nerv.loon`, nothing routed. Fill figures: `BOARD_OPTIONS.md`. Heights are robot `z`; the board spans z 95 to 230.

| Edge | Plugs (middle) |
|---|---|
| Top | battery `J1`, y -27 (rose: y -45 to -15 stays right in every version) |
| Left, front, in notches of 2 to 8 mm | `J14` z 159, `J11` z 141, `J12` z 123. Brake resistor's plug near z 208, *asked rose* |
| Right, front | `J15` z 166, `J19` z 153, `J20` z 120 |
| Right, back, flat | `J4` z 166, `J5` z 139. Blower's plug near z 112, *asked rose* |
| Bottom | `J13` y -25 in a notch of 17 mm, `J3` y -7 |

- **`J13`:** rose has 17 mm below the edge for plug and cable within 9 mm of the board, 11 mm if 11 mm high. Within 9 mm the notch can be 10 instead of 17. *Height of plug and cable still to be checked.* The whole board can move up to 9 mm higher.
- **Coils:** at 200 A and 97 A/us (short at another port) a sense loop of 5 mm2 sees up to 45 mV when its chip sits over the end of a foreign coil, against 75 mV for the lowest trip. **So keep port chips and shunts at least 3.5 mm away from every coil's outline, on both sides of the board, and sense loops small.** With that rule 16 mV at most (calculated).
- **Not solved by the trial, to be placed by hand:** parts between the fast-trip cells and the gate pads of `Q2`/`Q3`, and the clamps of port 5.
- **Heat:** about 2 W in the top 50 mm (breaker chain 1.1, 5 V converter 0.7), about 4 W below. The port coils stand 10 mm high across the air, z 105 to 170.
