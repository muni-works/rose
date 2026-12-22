# Trial placement for upright cells (mini, 80 × 74 mm)

2026-12-22, by hart. **Do not order, do not build. Nothing is routed, simulated or measured.** It only answers whether the parts have room, before rose builds a chest around it.

**Out of date since the evening of 2026-12-22:** the 33 A stop, the heartbeat, the 3.3 V watch and the storage change add 57 parts to the drawing. One of them, `C103`, is 5 mm high and doesn't fit under the 4.1 mm of the front. It has to be placed again; the figures below are without them.

**Cam's choice (Coordinator, evening of 2026-12-22): the pack with barriers, 95 × 97.5 × 122 mm outside,** 92 × 94.5 mm inside, 5 mm between the cells. Shoulders go out about 10 mm each. **The outer size isn't locked yet:** rose draws the whole robot first, for Cam's yes on the proportions. After that the board gets placed again.
- **Cam's direction (rose, 2026-12-22): torso 55 mm longer, shoulders about 367 mm across, the shoulder motors above the pack.** The pack stays 95 × 97.5 × 122 with 10 mm of air per side. rose checks in simple boxes, nothing gets redrawn yet. By hand, nothing measured:
  - **Over the pack: 15 mm free to anything, 10 at least,** no wires, plugs or plastic in it, and nothing that rests on the case. Below the motors a closed steel sheet with mineral board, because a burning cell heats the case's top.
  - **The shield comes on top of the air: 2.5 mm at least,** 0.5 mm stainless steel towards the pack and 2 mm mineral board, plus about 3 mm of air to a circuit board above it. So 15.5 mm from the pack to such a board at the very least, 20.5 as wanted. **rose plans with 20.5 plus tolerances (Coordinator, 2026-12-22).** A guess, no test; the gas test decides.
  - **There's no barrier beside the pack.** The barriers sit between the cells, inside the 95 × 97.5 × 122. The 10 mm per side are air and end level with the pack's top. Straight above that strip a metal part may sit if it stays 10 mm from the case in every direction, also diagonally; no wires, plugs or plastic there. The shield reaches 10 mm past the pack's edge or bends down there. Also a guess.
  - **Warm parts may sit there up to 60 °C on the side facing the pack.** Through 10 to 15 mm of air that's about 1 W into the pack, at 80 °C about 3 W. The pack makes about 19 W itself at 11 A, and its cells warn at 50 °C.
  - **Both gas openings stay at the back, top and bottom,** because either end of a cell can open. If height is left over: 20 mm of gas space per end instead of 16 gives 16 cm² instead of 13, 25 mm gives 20. 14 is the figure to plan with, 27 the worst case (`battery/HOT_GAS.md`).
  - The upper opening blows right below the shoulders: no cables, motors or skin that burns behind or above it, and a steel lip that turns the gas backwards.
- **Open again (rose, same evening): Cam wants the shoulders closer to the body. Until Cam has decided, 95 × 97.5 × 122 stays and none of the shapes below gets drawn (Coordinator).** rose's pick is a torso 55 mm longer with the shoulder motors above the pack. If not: 81 × 108 first. The gas goes out to the back, and rose sees no way along the long side. Other layouts of the same 12 cells with 5 mm barriers, by hand, ±3 mm, plus 14 mm for this board and 18.5 mm for the plug on one side each:

  | | width × depth × height | walking, new / aged | |
  |---|---|---|---|
  | **three rows of four, short side across** | 74 × 122 × 122 mm | 23 / 12 min | about 136 mm deep with the board in front |
  | **in between: three rows of four, not staggered** | 81 × 108 × 122 mm | 23 / 12 min | about 122 mm deep with the board. Any step up to 74 × 122 works too, 78 × 117 for example |
  | 12 P30B (18650) | 84 × 87 × 117 mm | about 11 / 3 min | |
  | lying, 3 layers of 4 | 122 × 122 × 74 mm | 23 / 12 min | too wide, no room for the board, gas paths all new |
  | two halves of six | 95 × 51 × 122 mm each | about 23 / 12 min | second plug in the main current, sense wires or a second board |
  | two layers | 95 × 51 × about 240 mm | 23 / 12 min | too high; the 200 further down is without barriers and separate gas paths |
  - **Barriers and heat (by hand):** the same 5 mm everywhere, two cells in the middle and about the same outside wall in each. Not staggered, a cell has four neighbours at 5 mm instead of six. No test shows how much that helps.
  - **Gas is the weak point of the narrow ones.** With 16 mm at each end the opening is 71 mm wide instead of 92 if the gas leaves to the front or back: 11 cm² instead of 15, so about 1.7 times the pressure (1.4 times at 81 mm). Either about 21 mm per end (19 at 81 mm), so 10 or 6 mm more height, or a way out along the long side, 19 cm² (17 at 81 mm).
- **More room for the board:** about 89 × 91 mm instead of 80 × 74, so about a third more area for the 57 new parts (by hand, nothing placed).
- **Everything about cells and leads below was worked out for the pack without barriers.** The lead points in particular have to be found again.
- **A barrier makes it harder for one bad cell to set off the next, it doesn't rule it out.** The gas test stays.

**The pack's plug, open, still decides the chest's width (2026-12-22, on paper, no drawing read):**
- **Place: beside the pack, on its left** (rose). In front of it is out: nerv's lower plugs can't leave. Top and bottom are out: gas.
- **Kind: flat rack power plug, 2 power + 24 signal contacts,** TE MULTI-BEAM XLE (43.6 mm long, 14.1 to 14.6 mm thick, 43 to 50 A a contact by TE's pages) or Amphenol PwrBlade (200 matings). Not confirmed: size with guides, stock, which halves fit.
- **Length front to back about 47 mm, rose has 49** with the blowers 4 mm further forward: pack's half 29.2, robot's half 12.7, its board 2, clipped pins and insulation 3. Wires soldered flat above the plug, about 70 mm high in all, 90 are there.
- **Width about 18.5 mm:** the pack's half lies on a small board of its own, receptacle 14.1, board 2.1, pins 1.3, insulation. The robot's half needs 16.6 with 1 mm of float, held only at the top and bottom. So the chest would get about 6.5 mm wider. **rose plans with 8 until the drawings are there.**
- This board's compartment stays at 14 mm. The leads from `J3` and `J5` go to the plug's board.

**Pulling the pack under load: hardware switch-off drawn (2026-12-22), not simulated, not audited.** Circuit, times and faults: `PROTECTION_REVIEW.md`, "Pack pulled under load".
- **Plug:** short signal contacts for `S3` and, separately, for `S3B`, two or three each, and one for `S3W`, which wakes a sleeping pack when it's pulled. They open about 1.9 mm before the power (Amphenol, difference of the two minimum overlaps, so tolerances may take some of it): 0.95 ms at 2 m/s, 1.9 ms at 1 m/s, both assumed. The FETs need about 0.5 ms (by hand).
- **Latch:** a switch in the pack, gold contacts, closed only when really latched, two wires to `J6`, open whenever the pack is out. **Its first movement opens the switch while the bolts still hold; at least 100 ms before the power contacts part** (the board needs 30 to 64 ms). rose has about 15 × 8 × 8 mm for it near the upper bolts.
- **Pulling the pack under load isn't allowed until the 100 ms are proven (Coordinator, 2026-12-22). The rule: sit, switch off, wait until the light is out, then pull the pack.** The hardware is only for somebody who does it wrong.
- **Two movements only fix the order, not the time.** rose plans a quarter turn that opens the switch first and frees the pack at its end. The Coordinator adds: a separate second step, for example a catch that frees the pack only once the handle is back. To be measured on a printed dummy with 240 fps video.
- **How far the plug's contacts still overlap once the pack moves** (Amphenol PwrBlade, seller's listing for 51741-10002406AALF, no drawing read; the plug isn't chosen): power at least 5.8 mm, signals at least 3.9. Pushed in 1.3 mm less than fully: 4.5 and 2.6 mm. So the pack may never sit loose by anything near 2.6 mm.
- **To measure once a rail exists:** how fast a person can really pull the pack out. The plug's contacts alone are enough up to about 2 to 2.7 m/s, by hand.
- **No play in the latch:** a switch open for more than 30 ms while walking drops the robot.
- **The latch still opens only when the robot sits.** The rest is for when somebody gets past it. The pack can't warn a walking robot in time: a sit takes up to 16 s.

**Handle in the lower half of the pack's face (rose's proposal, 2026-12-22, so a slipping hand doesn't end up at the neck).** **audit, 2026-12-22: 200 mm from the handle's upper edge to the nearest gap that can close is enough, then the battery needs the brace but not the block.** Conditions: a place for both hands, both 200 mm away; pulled straight back or down, never up; the pull is measured and the brace tested with twice that, at least 100 N; the pack doesn't drop. **Until it's drawn, measured on the real part and the brace is tested, nobody pulls the battery with the head on** (rose's `CARTRIDGE.md`, #192). Heights are rose's: pack top 212 mm, chest top 350, so the handle at 150 or lower. Checked by hand against this page, nothing drawn:
- **Works, but the strip is narrow.** The two gas openings are at the pack's top and bottom end on the same face, about 16 mm high each. Between the lower one and 150 mm about 44 mm are left. **Handle and hand must not cover or reach in front of the lower opening.**
- **The switch opens first and the bolts free the pack at the end, as above.** With the handle low and the bolts at the top there's a rod of about 60 mm or more in between. It must have no play that lets the switch open for 30 ms while walking, and it may not run through an opening.
- **Both hands don't fit on a handle 95 mm wide.** hart's proposal: a stop in the rail after a few centimetres that also carries the pack. Until there one hand pulls; then the other takes a marked grip on the pack's underside, both hands free the stop, and it comes out. audit accepts one hand pulling and one supporting. **Before the pack moves, the second hand gets something low down to hold,** or it lands on the shoulder.
- **Pulled low, with the contacts at the left, the pack can jam in its rails.** To try on the printed dummy.
- **Force to pull it out: about 40 N, not measured.** Contacts 20 to 25 N (search results, no sheet read), friction in the rails about 6 N and the slope while the robot leans forward about 7 N, both with 2 kg assumed. **The seal isn't in it, no material is chosen. It gets pressed at the end of the travel and doesn't rub (rose),** so it pushes the pack outward: that helps the pull, but the bolts have to hold against it without play. It may stick after weeks closed. Aim: at most 50 N with everything, measured on the dummy. If it doesn't come at that, nobody yanks: something is jammed.

**TEST WITH A PRINTED DUMMY (2026-12-22; nothing drawn or made, waits for the handle's shape). No more on paper before it.** Pack weighted to the real weight, rail and handle, trunk leaning 10, 20 and 30° forward, 10° sideways (rose's 105 simulated starts: sitting still up to 20° forward and 7° sideways, on the way down up to 27; no upper bound).

| measured | pass |
|---|---|
| handle's upper edge and both hands to the nearest gap that can close, head fallen back onto its stop | at least 200 mm, all the way out |
| both hands at the lower gas opening, bare and in a glove, also with the pack partly out | never in front of it |
| force to pull it out, 20 times, without jamming, highest value, luggage scale | at most 50 N; the brace is then tested with twice the highest value, at least 100 N |
| pulled on purpose at one side | doesn't jam |
| let go at every point | the pack doesn't drop |
| latch switch opens, then contacts part; phone at 240 fps, pulled as fast as a person can | at least 100 ms |

**One test together with rose** (`CARTRIDGE.md`, #192). Real contacts and seal go in once they're chosen, and the pull is measured again after the seal has been closed for weeks. Until then the dummy can only rule a shape out, because printed parts slide differently. Force and time are measured again on the real part.

**Requirement for plug, latch and frame: no brief breaks (Coordinator, 2026-12-22).** Nothing chosen, nothing tested.

Why: signal contacts open for 0.28 to 0.39 ms or longer switch the pack off for good, and a power contact that opens for 0.1 ms or more gives a surge that can stop the robot. Both drop it. "Momentary" means up to 0.28 ms.

- **In a shake and drop test no signal contact opens for more than 0.1 ms, no power contact for more than 10 µs** (nerv, 2026-12-22, 20 before), tested under current. Several breaks right after each other count together. It only holds with at least 300 µF on nerv's bus.
- **Prefer a plug whose sheet states such a test,** often 1 µs, with the vibration and shock it was done at.
- **Test it as it will be used:** contacts worn by the planned number of swaps, the pack's real weight on it, dust, moisture. A new plug on the bench proves little.
- **Frame and latch carry the pack's weight, never the contacts.**
- **At least two power contacts in parallel per pole,** spaced so that one jolt doesn't open both. Each has to carry the full current alone for as long as the other is open. The maker has to allow sharing. One that stays open goes unnoticed, so it's measured at every service (`battery/SERVICE.md`, step 3). nerv shows with multisim that a break of one alone does nothing.
- **It stays at 0.28 ms, also while the latch says "closed" (audit, 2026-12-22).** Waiting 2 ms would only be in time up to 0.9 m/s if somebody pulls by force with the latch broken; today's 0.5 ms are good up to about 3.8 m/s. And a stuck switch or contact stays hidden while the pack is in.
- **So the real plug gets tested, latched, shaken and knocked, hot and worn,** with the longest break measured on every signal contact. Not clearly under 0.28 ms: the robot doesn't walk with that plug.

**Wear and shaking**
- 200 matings is Amphenol's figure for this family. What wears is the gold on both halves; after that the resistance rises and the contact gets warm. Everyday charging goes over its own socket, so only swaps count.
- **Both halves have to be replaceable:** on the robot a floating panel part on cables (Amphenol lists such), on the pack a small board of its own with the two soldered leads, not this board. The pack counts its matings through `S3` and warns from 150.
- **Rails and latch carry the weight and the shaking, the contacts nothing.** The robot half floats and moves along with the pack. If the halves rub against each other, the gold is gone long before 200. A shaking test with the resistance and `S3` recorded decides that.
- **Force, 2 power + 24 signal contacts:** 37 N at most to push in, typically about 20 to 25 N in and out (Amphenol's figures per contact, from search results, sheets not read).

**Result of the trial without barriers: they do.** All 358 parts of the mini's version fit on 80 × 74 mm with parts on both sides. Front 61 % full, back 27 %. KiCad 10.0.9 finds no overlapping parts, no shorts, and no pads of two parts closer than 0.5 mm where the 48 V rule asks for it. **Third version, same day** (cells' plus lead moved, turn-off transistors at the gates). The second one had soldered leads instead of the M5 lugs, which are too tall, and three spots corrected by hand.

**Mistake in the first version, corrected here:** all four transistors were turned the wrong way, their source leads facing away from the bars. **The "short current path" reported with it was wrong, don't use it.** Now the sources sit at their bars and the drains face each other in the middle.

![front](renders/upright-trial-front.png)
![back, seen through the board](renders/upright-trial-back.png)

Red outline: front. Blue: back. Orange: the isolated CAN side. Centres of all outlines are in [`renders/upright-trial.csv`](renders/upright-trial.csv).

## What was asked

| | result | |
|---|---|---|
| **Both sides** | fits, with room for tracks | about 70 % of the back is free, but the window behind the transistors has to stay empty |
| **Large parts** | fit | only the four transistors the mini needs. The other four, for the big robot's pack, have no place here. **So it's a board of its own** |
| **Current path** | short | plus: lead `J1`, 26 mm bar, `Q1`/`Q2`, `Q5`/`Q6`, 56 mm bar, lead `J3`. Minus: lead `J5` top, 7.5 mm bar, both shunts, 7.5 mm bar, lead `J5` bottom. All on the front, no part of it through vias |
| **Heat** | small | by hand at 11 A about 0.3 W in the transistors and shunts, at 30 A about 2.2 W, plus under 1 W in copper. A window of 24 × 28 mm behind the transistors is free for a heat pad |
| **48 V distances** | kept between parts | 0.5 mm between bare pads, 1.4 mm between the CAN side and the pack side. Tracks aren't there yet |

## Height: 14 mm are available

| | with M5 lugs | leads soldered on instead |
|---|---|---|
| front | about 9 mm | about 4.1 mm (plugs, `D25`) |
| board | 1.6 mm | 1.6 mm |
| back (`L2`) | 4.2 mm | 4.2 mm |
| **total** | **about 14.8 mm, too much** | **about 10 mm** |

That leaves about 4 mm for the plate against hot gas, insulation and the heat pad. **Decided (Coordinator): soldered leads instead of lugs, for the mini.** Conditions:
- **Strain relief,** so that no movement reaches the solder: the lead is clamped to the case or board within 15 mm of the joint, with a small free bend in between.
- **Hole and copper for 30 A with margin when hot.** Planned: 12 AWG, a plated hole of 3.0 mm with a pad of 6 mm on both sides, joined to its bar. To check at 85 °C: board copper and joint for 40 A.
- **48 V with a bent strand in mind:** 3 mm of bare board around each pad to any other net (kept in the placement, checked), a sleeve over the joint, and a mask ridge or slot between plus and minus.
- **Order of work: leads get soldered to the board before the cells are connected.** Goes on the board's print and into the build steps.

## What isn't good yet

- **Gate resistors: done.** All four sit within 2.5 mm of their gate pin. **The turn-off transistors too, since the third version:** `Q11` and `Q12` sit on the back, each between its two gates, 6 to 6.5 mm from each (centre to pin, was up to 26). Room for that came from the window behind the transistors, which no longer needs to be free for a heat pad. Only the strip behind the drain tabs stays empty.
- **The shunts are 41 mm from the measuring chip `U1`,** 40 today. As a pair of its own through the board that should work. multisim has to include it.
- **The 5 V converter: done.** Both input capacitors sit right at `U7`'s pins 1 and 2 on the same side, the coil beside it.
- **`U1` and the backup chip `U2` need all 13 cell lines from one plug.** Drawn close together, but the lines cross.
- **Lights, button and debug plug: done,** in one row at the bottom edge between the two plugs. Whether the case has an opening there is rose's to say.
- Fixing: four free corners of 7 × 7 mm. **Leads: `J5` (cells minus, robot minus) and `J3` (robot plus) on the right, seen from the front. `J1` (cells plus) on the left.** So one lead from the cells has to come to the left side.

**How it was done:** large parts by hand, the rest by a program that shortens the connections, outlines from the footprints of KiCad 10.0.9, 0.2 mm between outlines. The two bars are cut to length. Five starts out of eight gave a placement without overlaps, the other three had two parts overlapping.

## How the board lies in the chest (rose's proposal, agreed on paper)

- **Flat, below the upright cells, parts facing down,** the edge with button and lights towards the robot's back. Then `J5` and `J3` are at the robot's left, where the pack's plug is. "Left" and "right" elsewhere in this file mean looking at the parts.
- **Heat:** the back of the board, and with it the empty window behind the transistors, then faces the cells. **No heat pad there:** it would warm the cells. At 11 A it's about 0.3 W, at 30 A 2.2 W for seconds. If anything is needed, a soft pad from the tops of the four transistors to the metal floor. Insulation between floor and parts everywhere else.
- **Both cell leads come down through the plate and through the gas space below the cells,** about 15 mm. **Each in its own tube: steel with an insulating lining, or ceramic, tight at the plate.** A silicone or glass sleeve alone isn't enough (rose). The gas test has to show that plus and minus don't short.
  - minus at the robot's left, 6 mm from the board's side edge and 14 mm from its front edge: a free gap there (rose);
  - plus at the robot's right, 6 mm from the side edge and **28 mm from the front edge,** moved there because a cell stands at the old place.
- **How the cells stand (proposal to rose):** four rows of three, staggered. The cell is up to 21.55 mm thick; with sleeve and a little room for swelling I plan **22.0 mm from centre to centre at the least.** Spread over the spare width, 23.6 mm within a row and 18.6 mm from row to row, the block is 81 × 77.6 mm. With 0.5 mm of insulation on each wall and 1 mm of tolerance: **80 mm of depth inside, 83 outside,** 3 more than today. **rose's check (2026-12-22): it doesn't fit the chest Cam picked (E).** 86 × 83 mm needs 4 mm more depth so that nothing touches, 8 with room to crush; with a barrier 20 to 24. **Decided since: the pack with barriers, see the top.** Height is fixed at 122 mm.
- **Other layouts, rough, by hand,** outside, without barrier. Walking at 11 A to the voltage limit, 33 V version, new / aged:

  | | width × depth × height | walking | |
  |---|---|---|---|
  | 12 P50B, 4 rows of 3 (this one) | 86 × 83 × 122 mm | 23 / 12 min | |
  | **12 P50B, 3 rows of 4** | 104 × 65 × 122 mm | 23 / 12 min | board about 98 × 59 mm, plug elsewhere |
  | 12 P30B (18650), 4 rows of 3 | 72 × 74 × 117 mm | about 11 / 3 min | 60 % of the energy, ±3 min |
  | 12 P50B in two layers | 82 × 46 × about 200 mm | 23 / 12 min | |
  | 10 P50B | 93 × 65 × 122 mm | – | voltage too low for this robot |
- **What a barrier between the cells would cost (by hand, asked by the Coordinator):**

  | | gap | centre to centre | inside, width × depth | outside |
  |---|---|---|---|---|
  | without | about 0.5 mm | 22.0 mm | 83 × 80 mm | 86 × 83 mm |
  | thin | 2.5 mm | 24.0 mm | 84.5 × 86.5 mm | 87.5 × 89.5 mm |
  | **with, to plan with** | 5 mm | 27.0 mm | 92 × 94.5 mm | **95 × 97.5 mm** |

  5 mm because the published tests used that gap (`battery/HOT_GAS.md`), and even there no barrier surely stopped it. The lead points have to be checked again then.
- **The board sits at the front, 1.5 mm from the front wall (rose).** Then both leads are free: plus has 5.3 mm to the nearest cells, minus 4.9 mm. Tubes 8 mm outside. If the board moves back by 3 mm, minus has only 2 mm.
- **Height 122 instead of 124 mm (rose, fixed):** about 16 mm of gas space per end instead of 17. Over an 82 mm wide opening that's 13 cm² instead of 14, so about 13 % more pressure. That stays inside the case's margin. The worst case in `battery/HOT_GAS.md`, 27 cm², isn't met with either. The gas test decides.
- **Button, lights and debug plug behind a tight cover** in the back of the case, reached with the pack pulled out or the skin off.

## The big robot's pack: parked

This board can't carry it. It would need: four more transistors (`Q3`, `Q4`, `Q7`, `Q8`) with their gate resistors, longer bars, lugs or thicker leads for 60 to 100 A, about 30 × 28 mm more on the front, and its own short-circuit runs. The 110 × 66 mm board in the loon was meant for both.

## Next, in this order

1. *Done:* rose confirmed the case, 83 × 77 mm inside with 1.5 mm metal walls around the board.
2. *Done:* leads, gate resistors, 5 V converter, lights and button.
3. multisim: short circuit with the new copper. The old runs don't count here.
4. Audit. Then the re-route, with the heartbeat and the 3.3 V watch in it.

## Heat on a walk: what each way out brings

By hand. Limit: `sit_now` at 48 °C. The highest room temperature at which a whole normal walk (11 A, down to the voltage limit) still fits, with cells at room temperature at the start. ±3 K, and more for the cooling lines.

| | new, 20 min | aged, 9 min | price |
|---|---|---|---|
| **today** | **25 °C** | **32 °C** | |
| air over the closed case | 30 °C | 34 °C | a fan or an air path from rose. The heat transfer is a guess |
| air between the cells | 34 °C | 35 °C | **not possible together with the gas:** the case would have to be open |
| **stop at 55 instead of 50 °C,** with a lower overload stop | **30 °C** | **37 °C** | see below |
| walking at 9 A instead of 11 | 29 °C | 35 °C | rose: slower or lighter. Also walks about a fifth longer |
| walking at 8 A | 31 °C | 36 °C | same |
| **55 °C and 9 A** | **34 °C** | **40 °C** | |
| 55 °C and air over the case | 35 °C | 39 °C | |

- **What makes 55 °C safe again:** the overload stop has to open at 35 A at the latest, instead of 45. Then the worst case after a hung processor (24 s, one bad cell) ends at about 74 °C, less than the 81 of today's 50 °C with 45 A.
- **What that costs the robot:** at most about 29 A averaged over any 3 s, where today 26 A for 4 s plus 1 s above 38 A is allowed. rose's simulated getting up takes about 18 A. **I'd do it,** if nerv and rose agree.
- **I'd plan "55 °C and 9 A" and keep the air as a reserve.** 34 °C covers a home in summer. Before that counts: real cell resistance and one measured walk.
