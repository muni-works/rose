# Heated box: is one blower enough for the first robot?

*kore, 2026-12-23, asked by the coordinator. **Draft.** audit says yes on paper, to the runs like a walk too (2026-12-23). nerv says yes (2026-12-23), rose says yes with changes (2026-12-23), they're in. hart has confirmed the pack's figures, by hand, with changes (2026-12-23), they're in. **What's still missing: rose's blocks, slots and duct.** Nothing is bought or built. **Nobody builds the box before rose has given blocks and slots.** Heat and limits are from rose's `MINI-COOLING.md` and nerv's `VALUES.md`, by hand and not measured. No motor, no battery, none of our boards in it.*

**The first robot has its battery pack in the chest** (Cam, 2026-12-23), and no brake board. **One blower only counts as enough with the pack in. Working plan (coordinator, the same day): one blower of the next size, -045-348, on nerv's 5 V.** A second blower has a place outside the right rail, kept free until this test has passed. There's no back panel any more (Cam).

**What to expect: tight.** By hand, how much warmer than the room the leaving air gets while walking. First number: the walls shed heat like a closed box. Second: they shed nothing. The shoulder motors allow 20 °C, 17 with the reserve below:

| | Air in the chest, a guess | All 19 W of the pack go into the air | Only 5 W do |
|---|---|---|---|
| One quiet blower (-035-293), *dropped* | 1.7 CFM | 21 to 35 °C | 12 to 20 °C |
| **One of the next size** (-045-348) | 2.2 CFM | **18 to 27 °C** | **10 to 15 °C** |
| **Two quiet ones** | 3 CFM | 15 to 20 °C | 8 to 11 °C |

**For one walk the right column is the better one** (rose, by hand): 19 W warm a pack of 1.25 kg by about 18 °C in 20 minutes. So it passes on nothing at first and 4 to 5 W at the end, an aged one 4 to 6. That holds if the pack starts no warmer than the air. **Several walks in a row without a break are worse.** Standing is no break, it takes nearly as much current as walking. So the dummy has to store as much heat as the pack, and the test runs like a walk.

## The box
- **The narrow mini's inside at full size,** printed or in board (rose: `places.ts` and `NARROW.md`, "One blower, both cases"), with the slots at the neck, filter, outlet, rails, nerv's plate, and blocks for everything that stands in the air's way.
- **The blower's place, high on the left** (rose): x -6.5 to 46, y 47.5 to 62.5, z 148 to 202.5. Inlet to the left rail, through a 36 mm opening at x 20, z 173, with 18 mm of air behind it. Outlet forward.
- **The second one, for run 2, on the other side** (rose): outside the right rail, x -24 to 28.5, y -77 to -62, z 148 to 200.5. Inlet to the skin with 5 mm of air, no opening in the rail. The front right post stands 14.5 mm ahead of its outlet, so it needs a bent duct. For run 1 it's out.
- **The pack's dummy, no real cells:** a closed metal box of the pack's size and place (rose: x -60.5 to 37, y -53.5 to 41.5, z 90 to 212), with dry sand and resistors spread through it. The whole pack weighs about 1.25 kg with case and board, without its skin (hart, by hand). **Weigh the sand, don't fill the box up:** full it would hold about 1.8 kg, store too much heat and make the test too easy. About 1.3 kg of sand in a box of 1 mm aluminium stores what the pack does, roughly 1.2 kJ per degree (kore, by hand). Fill the rest with something light that can take the heat, in the middle, so the sand touches the walls. Same air round it as in the robot.
- **Blowers: one CBM-5015BF-045-348-20, and two CBM-5015BF-035-293-20 only if it fails.** Same case, three wires, no speed control: they always run at full speed. By the maker's sheet 2.85 and 2.22 CFM with nothing in the way, 34.8 and 29.3 dB(A), 0.21 and 0.14 A at most.
- **Blower at 4.6 V,** the least it gets on nerv's 5 V by hand.
- **Each heat source has its own switch,** all on one supply at 12.1 V, the pack's dummy on a second one:

| Stands for | Heat | Resistors | Can be taken out |
|---|---|---|---|
| **Battery pack** | 19 W at 11 A, a new one. **29 W, an aged one,** at 10 °C or warmer (hart) | 4 x 30 ohm in the sand, at 12.1 V. For 29 W at 14.7 V, for 10 W at 8.7 V, on a supply of its own | no |
| Small brake's resistor on nerv, *proposed by brake* | none in normal use, 10 J at most warm it by under 1 K | block of 50 x 30 x 16 mm, no heat | no |
| nerv's board | 6 W in all | dummy board of 90 x 135 mm, see below | no |
| Neck motor | 4 W | 36 ohm on the neck plate | no |
| Electronics of neck, both shoulders, waist | 4 x 0.9 W | 160 ohm each | no |

**nerv's dummy board,** z 95 to 230, places from nerv's trial placement, they can still move by a few mm:

| Heat | Where | Resistors, in parallel |
|---|---|---|
| Breaker, 1.1 W | front, y -7, z 182, over about 45 x 25 mm | 4 x 510 ohm |
| 5 V converter, 0.7 W | top, y 22, z 220 to 228 | 2 x 430 ohm |
| Leg ports, 0.7 W | y -5 to 15, z 125 to 160 | 2 x 430 ohm |
| Logic, 2.75 W | back, around y 15, z 165 | 4 x 220 ohm |
| Rest, 0.75 W | spread evenly | 4 x 750 ohm |

**In front of it a block, 10 mm high, about 60 mm wide, z 105 to 170,** for the port coils. They stand in the air's way.

**Safety:** resistors rated for at least twice their heat, a thermal fuse on each group, a base that can't burn, never left alone.

## Measure
Room (1 m away), air at the neck, air at each shoulder motor, air before, behind and after nerv, breaker spot, 5 V converter, processor, one leg port's transistor, neck plate, **middle and outside of the pack's dummy, air right beside it,** rails at the shoulders, plastic beside the shoulder motors, air leaving, **and the skin outside at its hottest spots, found by hand-held thermometer first.** Flow at the outlet with a 30 litre bag: 32 s is 2 CFM, 21 s is 3.

**The robot's own sensors: only these may start a stop in runs 3 and 4** (audit). The box has one at the same place for each:

| Sensor in the robot | Starts | May read too low by |
|---|---|---|
| Air at the neck, just past the neck plate | arms down at 45 °C, sit at 48 | 0.9 °C. nerv gets about 0.8 with its own circuit, by hand, the chip's part assumed |
| Neck plate | arms down after a minute at 55, sit at 60 | 1.3 °C, calculated for the old panel. nerv gets 1.0 at 60 with its own circuit, plus the mounting, so 1.3 stays |
| Two at the breaker, beside `Q2` and `Q3` (nerv, next board) | warning at 70, sit at 80 | 3 °C, calculated. The transistor itself is about 1 °C hotter than the sensor at 11 A, up to 8 at 28 A (assumed) |

The motors' own sensors don't count here, there are no motors in the box. **All other probes only show whether it got too hot somewhere the robot doesn't notice.**

**"Nothing rises any more" means less than 0.5 °C in 15 minutes.** What counts is how much warmer a spot is than the room. That gets added to a 30 °C room, the first robot's limit for walking.

## Runs
| | Blowers | |
|---|---|---|
| **1** | one of the next size, -045 | **the working plan** |
| **2** | two quiet, -035 | only if 1 fails |

**Each run like a walk** (rose). Everything but the pack's dummy on until nothing rises any more, then the dummy:

| | Dummy starts | Dummy's heat | Counts for a pass |
|---|---|---|---|
| **a** | at room temperature | 19 W for 20 minutes | **yes** |
| **b** | as warm as the air in the box, like after a break | 19 W for 20 minutes | **yes** |
| **c** | as warm as the air in the box | 29 W for 15 minutes, an aged pack | **yes** |
| **d** | goes on from b | 19 W until nothing rises any more | no, the hardest case |
| **e** | any | 10 W until nothing rises any more | no, asked for by hart |

**Why e:** hart gets 5 to 6 W from the pack into the air by hand, but nobody has measured how the heat gets out through the case. Once nothing rises any more, all 10 W go into the air. So e shows what happens if the pack passes on about twice as much as expected.

**An aged pack lasts only 9 to 12 minutes** by hart's figures, so the 15 in c are on the safe side. **c is the hard case, not the normal one:** the first robot uses only about half the charge and no aged pack, so its walks are shorter and nearer to 19 W (hart).

**A pass with a, b and c holds only with a time limit** (audit): motors on for at most **20 minutes at a time, 15 with an aged pack,** standing included. nerv counts. **The next start only once pack and neck air are no warmer than they were at the start of b,** with an aged pack at the start of c. d is done and reported all the same.

**So write down as results: the temperature of the dummy and of the neck's air at the start of b and of c.** Those become nerv's limits for the next start.

**On a lab supply there's no pack temperature** (nerv gets it from the pack's own messages). Then only the neck's air counts, or a fixed pause. *audit decides.*

**3, blower dead:** from the end of c, with the dummy at 29 W, blower off, heat on. The speed signal doesn't count here: **the temperatures alone have to stop the robot in time** (audit).
- The minute starts when one of the robot's own sensors reaches its **sit** limit, plus its worst error. The room is counted as 30 °C.
- One more minute with full heat, then 6 W.
- **Keep measuring until everything is falling.** Plastic and skin often get hottest after the heat is off.

**4, too little air** (audit): the blower turns, its speed signal looks fine, but the inlet is covered until about half the flow is left. Same rules as run 3. If run 3 passes easily, a sum is enough instead.

**5, air:**
- Without heat: flow with a plate 2, 3, 5 and 10 mm in front of the inlet, and with the rail's opening.
- Without heat: flow with the head straight, tilted back 20° and turned to both sides.
- **With heat: is leaving air drawn in again?** Both inlets, chest and head, have to stay within 1 °C of the room. The outlet sits high in front, close to the neck's slots.
- Noise: at most 35 dB(A) at 1 m.

**6, the blower by itself:** start current, current when blocked, and whether it starts again by itself. By the maker's sheet this type doesn't, so nerv has to switch it off and on. rose's test of the control wire isn't needed with this type.

## Pass, for one blower
| Spot | Limit | So above the room, at most |
|---|---|---|
| Air at the neck | 45 °C: arms down | 15 °C |
| Air at the shoulder motors | 50 °C | 20 °C |
| Neck plate | 55 °C: arms down (sensor may read 1.3 low) | 23 °C |
| Rails at the shoulders | 60 °C | 30 °C |
| Breaker spot | 70 °C: warning. The sit comes at 80 | 40 °C |
| Outside of the pack's dummy | 60 °C, lasting (hart) | 30 °C |
| **Skin where people can touch it** | **48 °C** | **18 °C** |

- **At least 3 °C must be left everywhere,** less counts as not passed. For the skin that means at most 45 °C, calculated for a 30 °C room (audit).
- **Skin over 48, everything else fine:** then it only holds for the first robot in its support, **with nobody near until the outside is measured at 48 or below.** That goes into the result word for word.
- **Air right at the pack, 40 °C: reported, doesn't count for a pass** (audit and hart). Give the warmest room in which it stays at 40. The cells are protected by their own cut-off, not by the air beside them.
- **Middle of the dummy against hart's 48 °C** (audit): for a, b and c, add its rise above the room to 30 °C, plus 3 °C reserve. Report when that gets to 48, or how much room is left at the end. **Getting there before the 20 or 15 minutes are over doesn't mean the blower failed, but the walk is that much shorter,** and the result has to say so.
- **Runs 3 and 4:** the outside of the pack's dummy at most 80 °C, and over 60 for 5 minutes at most (hart). The breaker's sit starts at a true 83 °C (nerv: 80 plus the sensor's 3). Plastic at most 70 °C, skin at most 51, breaker spot below 95, where the hardware drops the robot. Highest values, also those after the heat is off.
- **A pass holds only for the row that was run, and only for that place of the blower.** The pack's dummy is always in.
- **Run 1 fails:** two quiet ones, if run 2 passes. Otherwise it goes to the coordinator. **If only the breaker is too warm:** rose's run with the raised spot and its pad.

## Not covered
Arms held out (up to 57 W more at the shoulders for a minute), 28 A for 5 s through the breaker, rooms over 30 °C.

**The pack's cells, and they're the real limit** (hart): at 48 °C the robot has to sit, at 50 the pack switches off. Sand in a box doesn't show that. **In a warm room the pack ends the walk, not the blower:** with a new one from about 22 to 28 °C in the room, by hand. So a pass here doesn't promise 20 minutes of walking in a 30 °C room.

## Still needed
- **rose:** blocks and slots, once the left side is settled. This page then replaces both air tests in `body/BENCH.md`, section 6.
- **Buying:** one blower now, two more only if run 1 fails; resistors, thermal fuses, sensors. Cam decides, through the coordinator.
