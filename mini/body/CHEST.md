# Mini chest frame: two upright plates, a deck, a neck plate

**Bow and lugs are dropped (Cam, 2026-12-23). A handle for a hoist replaces them. There is no valid support right now.** "Together with the strap of the support" and the lug screws below are outdated and get worked out again for the handle. The plates stay as they are, all four in 7075, and so does the rule of one raised arm at a time.

**Do not make.** First measure the real battery pack and one real RS02, review this drawing, and measure every exported file against it. Nothing here has been built or tested; the strength figures are calculated.

Drawing: `chest_mech.loon`. Run it with `VCAD_LOON_PATH=<repo root>:<repo root>/mini/body`. It replaces `../../body/loon/mini/torso_mech.loon`: no side rails, posts, crossbars or straps between them.

| Part | Made from | Weight |
|---|---|---:|
| Front plate `cnc-chest-front` | 12 mm **7075-T6**, pockets leave 4 mm | 543 g |
| Rear plate `cnc-chest-rear` | 10 mm **7075-T6**, pockets leave 4 mm | 558 g |
| Deck with waist hub `cnc-chest-deck` | milled **7075-T6** | 381 g |
| Neck plate `cnc-neck-plate` | 10 mm **7075-T6** | 353 g |
| **Together** | | **about 1.8 kg** |

**The exported STL files of all four parts, both brackets and the shield match the drawing** (checked 23 December 2026). A STEP file for a shop needs its own check.

## What carries what
- **Both shoulder motors sit on lymb's own plate**, and that plate screws onto the slanted edges of the two uprights: three M4 in front, two behind, per side. (Old drawing. Now four in front and four behind, see [`CHEST-SHEET.md`](CHEST-SHEET.md).)
- **The uprights stand on the deck,** the neck plate closes the top. The deck's hub bolts to the waist motor.
- **The outside is E and stays 186 mm wide.** Only the rounded front and rear corners at the shoulders fill out by 3 to 6 mm, because lymb's 4 mm plate sits there.

## Room inside
| What | Where it sits | Room |
|---|---|---|
| Battery, 145 x 120 x 40 mm, about 1.3 kg | upright in the middle, two straps. Comes out sideways, only with the arm lifted | 150 x 125 x 45 mm |
| 48 to 16.8 V module that charges the head's battery (skul picks it, size to come; the space was measured for the old 12 V converter) | behind the front plate, below | 14 mm to the outside |
| nerv, 90 wide x 75 high | in front, on 8 mm spacers, 5 mm free behind it | 5.3 mm to the outside |
| Two brake resistors (TE HCF80, 80 x 76 x 15 mm) | flat on the back of the rear plate, upper half | 6 to 8 mm to the outside |
| Charging socket (Weipu SP1312/S2) | rear, low, in a 92 x 42 mm window, on `cnc-socket-bracket` | its solder tabs end 9 mm from the battery. **Between them stands `cnc-socket-shield`,** 1 mm plastic sheet bent into a tray, 5.5 mm behind the tabs and 2.5 mm in front of the battery. The wires bend sideways behind the tabs (18 AWG, soft) and leave above the shield. Heat-shrink on both tabs as well. The room for the wires is to be tried with the real socket |
| Charging fuse (holder Schurter 0031.1622) | above the battery, on `cnc-fuse-bracket` behind the front plate. The cap faces forward through the upper window | about 70 mm long with its wires, 20 mm to each shoulder motor |
| A blower, if ever needed | room above the battery stays free | |

- **Nothing sharp points at the battery.** The threads for lymb's plate, nerv and the converter end in the plates.
- **Round the edges of the front plate's upper window (z 270 to 308) by hand, about 2 mm.** The shoulder motors' wires run past it. Not in the drawing, so it goes into the order as a note.
- **Charging:** two wires go from the socket through a fuse near the pack straight to its charging plug, **never through its output plug (probably XT60).** The charging minus is never joined to the frame's or nerv's ground at the socket. **Charge only with the battery cut-off open** (coordinator, 2026-12-23): there's no switch, and nerv doesn't notice a charger. A cap closes the socket flush with the cover.
- **Neck:** skul's part screws straight onto the neck plate: six M4 on a 24 mm circle, wires through a curved slot in front. **The plate is flat, no recess:** the pad on the back of skul's part is dropped, and the 0.9 deep recess that `chest_mech.loon` still shows goes with it (agreed 2026-12-24). Never mix a flat part with a recessed plate, or one with the pad with a flat plate. Solid out to 31 mm. No pins. The screw heads sit 2.8 over the plate's top.
- **The cover around the neck:** straight at the back at least 5 mm of gap over 10 mm of width, down to z 333, and a rim that takes a light push. The head is released there with a thin tool.
- **Wires to the neck,** seen from below, inside the chest (contact plan: [`shared/hand/README.md`](../../shared/hand/README.md), 1c). Inner contacts at r 18.5, outer at 21.5, at most 2 A each:
  - 90: ground on both. 270: 16.8 V from the 48 to 16.8 V module on both.
  - 150: motors' plus inside, one contact on purpose, meant to come from the right arm's port `J13`. Ground outside. **Not connected to `J13` yet:** its fuse isn't decided. Until then the neck gets power only from a bench supply limited to 2 A, with a written procedure.
  - 330: one USB pair, **D- inside, D+ outside**, as on skul's ring ([`RING.md`](../head/neck/ring/RING.md)). Check both with a meter before soldering.
  - **210 stays without a wire, always.** No stop wire and no CAN wire to the neck.
  - The 16.8 V is there as soon as the pack is in, so a neck without a head gets a cover ([`PRE_SESSION.md`](../../PRE_SESSION.md), box 1).
- **The wire slot in the neck plate gets sealed against water.** skul's part lets water that got in at the neck run into its wire channel, right above this slot. Open, it would drip onto the power parts.
  - Eight wires go through: six 22 gauge, up to 1.2 mm across, and two 26 gauge for USB, about 1 mm.
  - Closed all round the wires over the slot's whole length, level with the plate's top or up to 0.5 below it, **never above:** skul's part stands flat on the plate. Neutral-cure silicone, the acid kind attacks copper. With a printed grommet each wire still gets sealed in its hole.
  - Order: wires through, skul's part screwed on, every pin checked for shorts, then sealed from below.
  - **Reached from below through the front plate's upper window** (132 x 38 mm, z 270 to 308), front cover off and fuse bracket out. On the drawing only, no hand has tried it. So it's done during assembly, before the chest cover goes on.
- **Height, from the head's drawing, without print tolerance or play:** with the neck's foot at z 346 the crown is at 523.7 level, 525.5 nodded down 20 (the highest point) and 521.0 up 19.
- **Neck rim of the cover: r 38.5, not tighter and not wider.** The neck's foot (r 37.5, edge at z 346) turns inside it. Air as drawn 1.0 all round; with the neck leaning about the turn motor's middle 0.77 at 0.5 degrees, 0.57 at 1, 0.40 at 1.5, 0.18 at 2. With both prints 0.3 off it can already rub. Open until a bench test with a feeler gauge and 100 N on the head.
- **Brake heat:** the resistors warm the whole chest. From 45 C it takes 20 kJ before the battery's near side reaches about 50 C and the shell about 60 C, and about 35 minutes until half of that is gone. By hand, with a guessed resistor weight. nerv counts it.

## Strength
Loads agreed with lymb, on both shoulders at once and always in the worst combination. Margin is yield strength divided by stress.

| Load per shoulder | Asked for | Front | Rear | Deck | Neck plate |
|---|---:|---:|---:|---:|---:|
| 180 N.m, arm falls forward or sideways | 1.0 | 2.9 | 2.4 | **1.5** | 14 |
| 180 N.m about the upright axis | 1.0 | **1.6** | 2.8 | 2.2 | 4.6 |
| 180 N.m twist about the motor's axis | 1.0 | 2.7 | 5.0 | 1.9 | 16 |
| 105 N.m tilt and 105 twist together | 1.0 | 4.1 | 3.7 | 2.4 | 14 |

- **180 N.m is not the worst case.** A limp arm falling from straight up brings up to about 180 N.m with an empty hand, but about **230 with 0.35 kg in it** (lymb, calculated). So nothing may be in the hand of an arm raised above level (rule below).
- **Margins at 230 N.m,** scaled from the runs at 180, in the same order of rows:

| Load per shoulder | Front | Rear | Deck | Neck plate |
|---|---:|---:|---:|---:|
| arm falls forward or sideways | 2.3 | 1.9 | **1.17** | 11 |
| about the upright axis | **1.25** | 2.2 | 1.7 | 3.6 |
| twist about the motor's axis | 2.1 | 3.9 | 1.5 | 12.5 |
| tilt and twist together (134 each) | 3.2 | 2.9 | 1.9 | 11 |

- **These tables are for 6061.** At 230 the deck and the front plate miss our goal of 1.5, **so both are 7075 now** (coordinator, 2026-12-23), same shapes: deck about 2.1, front about 2.3. Rear and neck plate followed, see below.
- **What it would take, by hand:** the deck in 7075 (about 2.1 at 230) or about 13 % thicker where it's stressed most. The front plate in 7075 (about 2.3) or about 10 % thicker.
- The arm's own new parts bend at about 160 to 250 N.m (7075, lymb's calculation, not drawn yet).
- **Calculated with** 2 mm blocks, the most stressed 30 mm3 left out. With those blocks the lowest margin is 1.4.
- **The neck plate** was calculated with a 72 mm hole in the middle. It's solid there now, except for the wire slot.
- **Not in it:** the threads at the screws, loads from the neck, a fall of the whole robot.
- **The waist motor's own bearing takes all of it.** See the next section, also for what changes with the new waist.

### Together with the strap of the support
The lugs for the bow stand on the neck plate ([`SUPPORT.md`](../SUPPORT.md), "Bow and lugs"). Lowest margin of the four plates, all 7075, with 2,000 N on one lug. Lug and neck plate can lift off what they stand on; only their screws hold them:

| | Neck plate | Front | Rear | Deck |
|---|---:|---:|---:|---:|
| Strap alone | 3.7 | 4.8 | 5.6 | 12 |
| **Strap and one arm at its stop, 230 N.m, in the same moment** | 1.9 | 2.0 | 2.0 | 3.5 |
| Strap and both arms at their stops, screws tightened to about 5 kN each | 1.8 | 1.9 | 2.0 | 2.9 |
| The same without any tightening | **1.19** | 1.42 | 1.42 | 1.9 |

- **One arm is what the rule below allows,** and it keeps more than our goal of 1.5 everywhere. That sum leaves out the tightening, which would help.
- **Both arms, third row:** counts 5 kN per screw, not the 7 kN that 7 N.m should give, because tightening by hand scatters by 30 % and more. **Fourth row:** leaves the tightening out altogether, so it reads too low.
- **The 1.19 is accepted because only one arm may be raised at a time** (rule below; coordinator, 2026-12-23). **If that rule is ever lifted, this has to be calculated again first.**
- **An earlier version of this table had 2.0, 2.0, 2.0 and 1.9 for both arms, and 3.0, 3.0, 4.8 and 9.0 for the strap alone.** It treated all joints as glued. Both arms got worse without the glue. The strap alone got better for two other reasons: the first lug was narrow at its foot and pulled on one edge of the neck plate, and that sum left out lymb's shoulder plates, which tie front and rear plate together.
- **Still treated as one piece:** uprights and deck, and the hub on the waist motor.
- Calculated with 2 mm blocks, the most stressed 30 mm3 left out, in the directions and arm combinations I expected to be worst.
- **The four small threads for the two brackets** kept 3 in the earlier sum: up to 50 MPa there, times 3 for the hole (by hand).
- In the simulated falls the strap pulls hardest about 0.2 s after the motors go off.

## The waist motor's bearing: an estimate
**This is about the old waist.** Once the new chest and hips are built, the 70 x 86 mm bearing at the waist takes this load instead of the motor's. The rule of one raised arm at a time stays until that bearing is calculated with its data sheet.

**It has room to spare for walking, just enough for a fall into the strap, and about 2.6 times too little for two raised arms falling at once.** RobStride gives no rating and doesn't say what bearing is inside.

**What such a bearing usually carries: about 50 to 65 N.m of tilt** before the balls or rollers leave small dents. Worked out as rating x half the roller circle, from bearings that would fit behind a 30 mm disc:

| Bearing | Size | Rating | Tilt |
|---|---|---:|---:|
| Ball bearing 6805 / [6806](https://www.oss.nsk.com/6806dd-dgbb-sr.html) | 25 x 37 / 30 x 42 mm | 3.15 / 3.65 kN | 49 / 66 N.m |
| Crossed rollers, type RB2508 | 25 x 41 mm | 3.8 kN | 63 N.m |
| The largest that could fit in the housing at all, RA5008 | 50 x 66 mm | 7.2 kN | about 205 N.m |

Ratings come from search results, not read in the makers' tables. A single ball bearing takes tilt worse than this sum says.

| Load on it, simulated | Tilt | Against 63 N.m |
|---|---:|---|
| Walking at 0.3 m/s, also with a moderate shove | 26 typical, 35 highest | 1.8 times to spare |
| Fall into the strap at 28 kg | 50 | 1.3 times to spare |
| One raised arm falls, empty hand, sideways / forward | 70 / 88 | 1.1 to 1.4 times too little |
| Same with 0.35 kg in the hand | 82 / 111 | 1.3 to 1.8 times too little |
| **Two raised arms fall at once** | **up to 149** | **2.4 times too little** |
| *The falling arms above were simulated with 180 N.m at the shoulder. Scaled to lymb's newer 199, empty hand: one arm / two arms* | *97 / 165* | *1.5 / 2.6 times too little* |
| Fall on a hard floor, folding / motors off / stiff | 281 / 299 / 548 | 4 to 9 times too little |

- **Too little means dents, play and a rough waist, not that the chest comes off at once.** Breaking usually takes several times more. Not known for this motor.
- **So: play measured when the motor is new** ([line 13](../../shared/motors/RS02.md)) **and again after every fall with a raised arm.** More play than before: no more raised arms until it's settled.
- **The way to stay under it is that two raised arms never fall freely at once.** **Decided (coordinator, 2026-12-23), until it's known what a real RS02 takes:**
  - only one arm raised at a time, and only in the support. **Right now that means no raised arm at all:** there's no valid support until the handle is calculated and tested
  - nothing in the hand of an arm raised above level
  - on every normal stop the program lowers the arms first and only then switches off, so only a sudden loss of power lets a raised arm fall
  - **not in force yet:** until the new chest and waist parts are built and measured, the first RS02 has passed its brake check and the coordinator has said yes in writing, raised arms are tied down or left off, and no arm goes more than 60 degrees outward (lymb)
- Walking loads it at every step. How long it lasts isn't calculated.

## Screws
| Joint | Screws |
|---|---|
| Deck hub to the waist motor's output | 6x M4x14 **class 12.9** in counterbores, not longer: 4.5 mm goes into the motor and 1.5 stays free. **Tightened to 2 N.m, dry,** crosswise. **3x 4 mm pins, required.** Sums below |
| Uprights to the deck, from below | 8x M5, 11.5 mm of thread, one 4 mm pin per side and plate |
| **Neck plate to the uprights, from above** | **8x M5x18.** The handle's own screws aren't known yet |
| **DROPPED, don't buy:** lugs of the support on the neck plate | Kept only until the handle is drawn. Per lug, outer pair: 2x M5x25 **class 12.9,** no washer, 7 N.m dry, 7.9 mm of thread. Inner pair: 2x M5x25 button head with a 1 mm washer, 4 N.m. Up to 4.7 kN on each outer one: screw 3.3, thread 4.4 ([`SUPPORT.md`](../SUPPORT.md), "Bow and lugs"). Not longer: the thread is 9 deep. **Without the lugs M5x18, never the long ones:** they would hit the bottom and leave the plate loose |
| lymb's plate to the uprights | 5x M4 per side, 14 mm deep. **Old, now 8x per side and 16 deep:** [`CHEST-SHEET.md`](CHEST-SHEET.md) |
| nerv, converter, resistors, USB clamp | M3 and M4, see the drawing |
| Socket bracket to the rear plate | 2x M3x16 with 6 mm spacers, the shield under them |
| Fuse bracket to the back of the front plate | 2x M3x8. The holder's own nut: 1.2 N.m at most |

### Deck hub on the waist motor
Calculated on 23 December, not tested. **Goal 1.5, everything reaches it.** Hub, motor disc and screws are separate parts in this sum, and the hub may lift off.

**Load: 147 N.m of tilt.** One raised arm falling limp from straight up with an empty hand, 97, plus a fall into the support, 50, simply added. **The 50 comes from the bow, which is dropped. It's a placeholder: redo the sum when the handle's loads exist.** The 97 is the simulated 88 scaled to lymb's newer 199 N.m at the shoulder.

| | Margin |
|---|---:|
| Hub, 7075, no tightening counted | 2.7 |
| Hub, 7075, low end of the tightening (about 1.2 kN per screw) | about 2.6 |
| Worst screw, class 12.9: 2.8 kN and some bending, by hand | 2.3 |
| The same in class 8.8: **not allowed** | 1.35 |
| Thread in the motor's disc, if it's 6061-T6 and 4.5 mm carry, by hand | 2.4 |

- **Why the pins are required:** friction alone holds about 14 N.m of twist, the motor makes 17. With no friction at all the pins hold it: about 1 kN each, with 1.5 kN sideways assumed on top.
- **The 2 N.m** should give about 2.5 kN per screw, between 2.0 and 3.3 depending on friction. Low enough for the thread: with the load on top it keeps about 1.7. By hand.
- **Nobody knows the thread yet.** Read its depth and material and the pin holes on the real motor first ([`RS02.md`](../../shared/motors/RS02.md), lines 2, 4 and 14). Less than 4.5 mm of thread, or softer than 6061-T6: calculate this joint again.
- Blocks of 0.75 and 0.625 mm agree within 6 % without tightening; with it only 0.75 was run. The most stressed 30 mm3 are left out. The fine runs cover one tilt direction, the worst of the coarse ones.
- The motor's own bearing isn't covered by this, see the section above.

## Order of assembly
1. Deck onto the waist motor: three 4 mm pins, then six M4x14 class 12.9 from above, 2 N.m, dry, crosswise.
2. Converter onto the back of the front plate, nerv and the USB clamp onto its front. Fuse bracket onto the back of the front plate. Resistors and the socket bracket onto the rear plate.
3. Both uprights onto the deck, M5 from below, before the deck goes onto the waist motor if the bracket is in the way.
4. Neck plate on top, 8x M5x18. The support's lugs are dropped; the handle's step comes when it's drawn.
5. Neck wires through the slot, skul's part on, pins checked for shorts, slot sealed from below. Before the shoulders, there's more room for a hand.
6. lymb's shoulders onto both sides.
7. Battery in from the side, straps closed.

## Taking the battery out
Only for service; it normally charges through the socket. This is the one case where an arm may be lifted by hand; everywhere else raised arms are tied down or left off.
1. Robot sitting. Stop button pressed, motors off, nothing in the robot's hand.
2. Lift the arm on that side straight out sideways to level, slowly, fingers away from the shoulder gap. Not forward: J1 has to stay within about 5 degrees of its hanging angle. **With the arm hanging or forward the battery jams on the shoulder.** Hold or support the arm the whole time.
3. **Before anyone reaches for the screws, rest the arm on something that can't slip: a strap or a simple stand, not only a person's shoulder.** An arm that slips from level loads the shoulder with 92 to 128 N.m (lymb's calculation), and the motor bearings have no published limit.
4. Undo the straps, pull the battery out until its plug is outside, hold it, unplug it.
5. Back in: plug first, cable flat on top of the battery, then push.

**Room under the lifted arm,** from lymb's outer shapes of 23 December, level: with shoulder A 6.7 mm above the battery, so a cable up to about 6 mm thick. With shoulder B it only comes out tilted by 4 degrees and with almost no room for a cable. Straight up A has 9 mm, B is the same as level.

**A battery on a tray that is also the hatch** (`../../body/loon/mini/chest_hatch.loon`) isn't used. The hatch is a piece of [`chest_cover.loon`](chest_cover.loon).
