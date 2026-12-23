# Heated box: is one blower enough for the first robot?

*kore, 2026-12-23, asked by the coordinator. **Draft.** audit says yes on paper, its additions are in. nerv says yes (2026-12-23), rose's changes are in, its yes is still to come. Nothing is bought or built. **Nobody builds the box before rose has given blocks and slots.** Heat and limits are from rose's `MINI-COOLING.md` and nerv's `VALUES.md`, by hand and not measured. No motor, no battery, none of our boards in it.*

**The first robot has its battery pack in the chest** (Cam, 2026-12-23), and no brake board. **One blower only counts as enough with the pack in.**

**What to expect: one quiet blower probably fails.** By hand, how much warmer than the room the leaving air gets while walking. First number: the walls shed heat like a closed box. Second: they shed nothing. The shoulder motors allow 20 °C, 17 with the reserve below:

| | Air in the chest, a guess | All 19 W of the pack go into the air | Only 5 W do |
|---|---|---|---|
| **One quiet blower** (-035-293) | 1.7 CFM | **21 to 35 °C** | 12 to 20 °C |
| One of the next size (-045-348) | 2.2 CFM | 18 to 27 °C | 10 to 15 °C |
| **Two quiet ones** | 3 CFM | 15 to 20 °C | 8 to 11 °C |

**The 5 W are the hope:** a pack heats itself first and passes on little during a walk, 0.2 to 0.3 W per degree by rose's rough sum. After a long time it's nearer 19. So the dummy has to be as heavy as the pack, not only as warm. **Until that's measured, the second blower's place stays free.**

## The box
- **The narrow mini's inside at full size,** printed or in board (rose: `places.ts` and `NARROW.md`, "One blower, both cases"), with the slots at the neck, filter, outlet, rails, nerv's plate, and blocks for everything that stands in the air's way.
- **The blower's place, high on the left** (rose): x -6.5 to 46, y 47.5 to 62.5, z 148 to 202.5. Inlet to the left rail, through a 36 mm opening at x 20, z 173, with 18 mm of air behind it. Outlet forward.
- **The second one, for run 3,** sits below it, opening at z 118. For runs with one it's out, and its opening is taped shut.
- **The pack's dummy, no real cells:** a closed metal box of the pack's size and place (rose: x -60.5 to 37, y -53.5 to 41.5, z 90 to 212), filled with dry sand up to the pack's weight, resistors spread through it. Sand stores about as much heat per kilo as cells do. Same air round it as in the robot.
- **Blowers: two CBM-5015BF-035-293-20 and one CBM-5015BF-045-348-20,** three wires, no speed control. In the robot it always runs at full speed (nerv agrees), so the control wire of the -22 isn't needed. Same air and current by the maker's sheet. The -045 has the same case, 2.85 instead of 2.22 CFM with nothing in the way, 34.8 instead of 29.3 dB(A), 0.21 A at most. nerv's 5 V would keep 25 % of reserve with it, its limiter would have to go up.
- **Blower at 4.6 V,** the least it gets on nerv's 5 V by hand.
- **Each heat source has its own switch,** all on one supply at 12.1 V:

| Stands for | Heat | Resistors | Can be taken out |
|---|---|---|---|
| **Battery pack** | 19 W at 11 A, a new one. An aged one makes more (hart) | 4 x 30 ohm in the sand | no |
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
Room (1 m away), air at the neck, air at each shoulder motor, air before, behind and after nerv, breaker spot, 5 V converter, processor, one leg port's transistor, neck plate, **middle and outside of the pack's dummy,** rails at the shoulders, plastic beside the shoulder motors, air leaving, **and the skin outside at its hottest spots, found by hand-held thermometer first.** Flow at the outlet with a 30 litre bag: 32 s is 2 CFM, 21 s is 3.

**The robot's own sensors: only these may start a stop in runs 4 and 5** (audit). The box has one at the same place for each:

| Sensor in the robot | Starts | May read too low by |
|---|---|---|
| Air at the neck, just past the neck plate (panel) | arms down at 45 °C, sit at 48 | 0.9 °C, calculated |
| Neck plate (panel) | arms down after a minute at 55, sit at 60 | 1.3 °C, calculated |
| Two at the breaker, beside `Q2` and `Q3` (nerv, next board) | warning at 70, sit at 80 | 3 °C, calculated. The transistor itself is about 1 °C hotter than the sensor at 11 A, up to 8 at 28 A (assumed) |

The motors' own sensors don't count here, there are no motors in the box. **All other probes only show whether it got too hot somewhere the robot doesn't notice.**

**Each run lasts until nothing rises by more than 0.5 °C in 15 minutes.** What counts is how much warmer a spot is than the room. That gets added to a 30 °C room, the first robot's limit for walking.

## Runs
| | Blowers | |
|---|---|---|
| **1** | one quiet, -035 | **comes first, this is the working plan** |
| **2** | one of the next size, -045 | only if 1 fails |
| **3** | two quiet, -035 | always, for comparison |

**Each run starts cold and is read twice:** after 30 minutes, the longest walk hart expects, and when nothing rises any more. **What counts is the second.** If only the first passes, audit and the coordinator decide whether a time limit is allowed.

**4, blower dead:** from the end of the run that passed, blower off, heat on. The speed signal doesn't count here: **the temperatures alone have to stop the robot in time** (audit).
- The minute starts when one of the robot's own sensors reaches its **sit** limit, plus its worst error. The room is counted as 30 °C.
- One more minute with full heat, then 6 W.
- **Keep measuring until everything is falling.** Plastic and skin often get hottest after the heat is off.

**5, too little air** (audit): the blower turns, its speed signal looks fine, but the inlet is covered until about half the flow is left. Same rules as run 4. If run 4 passes easily, a sum is enough instead.

**6, air:**
- Without heat: flow with a plate 2, 3, 5 and 10 mm in front of the inlet, and with the rail's opening.
- Without heat: flow with the head straight, tilted back 20° and turned to both sides.
- **With heat: is leaving air drawn in again?** Both inlets, chest and head, have to stay within 1 °C of the room. The outlet sits high in front, close to the neck's slots.
- Noise: at most 35 dB(A) at 1 m.

**7, the blower by itself:** start current, current when blocked, and whether it starts again by itself. By the maker's sheet this type doesn't, so nerv has to switch it off and on. rose's test of the control wire isn't needed with this type.

## Pass, for one blower
| Spot | Limit | So above the room, at most |
|---|---|---|
| Air at the neck | 45 °C: arms down | 15 °C |
| Air at the shoulder motors | 50 °C | 20 °C |
| Neck plate | 55 °C: arms down (sensor may read 1.3 low) | 23 °C |
| Rails at the shoulders | 60 °C | 30 °C |
| Breaker spot | 70 °C: warning. The sit comes at 80 | 40 °C |
| **Skin where people can touch it** | **48 °C** | **18 °C** |

- **At least 3 °C must be left everywhere,** less counts as not passed. For the skin that means at most 45 °C, calculated for a 30 °C room (audit).
- **Skin over 48, everything else fine:** then it only holds for the first robot in its support, **with nobody near until the outside is measured at 48 or below.** That goes into the result word for word.
- **Runs 4 and 5:** the breaker's sit starts at a true 83 °C (nerv: 80 plus the sensor's 3). Plastic at most 70 °C, skin at most 51, breaker spot below 95, where the hardware drops the robot. Highest values, also those after the heat is off.
- **A pass holds only for the row that was run, and only for that place of the blower.** The pack's dummy is always in.
- **Run 1 fails:** the next size, if run 2 passes, otherwise two blowers, if run 3 passes. **Two need more than nerv's 5 V gives with 20 % of reserve** (16 are left), so that goes to nerv and the coordinator. If all three fail, to the coordinator. **If only the breaker is too warm:** rose's run with the raised spot and its pad.

## Not covered
Arms held out (up to 57 W more at the shoulders for a minute), 28 A for 5 s through the breaker, the pack's own temperature, rooms over 30 °C.

## Still needed
- **hart:** the pack's weight, the heat of an aged pack at 11 A, and how much of it goes into the air during a walk.
- **rose:** blocks and slots, once the left side is settled. This page then replaces both air tests in `body/BENCH.md`, section 6.
- **Buying:** three blowers, resistors, thermal fuses, sensors. Cam decides, through the coordinator.
