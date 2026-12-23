# Heated box: is one blower enough?

*kore, 2026-12-23, asked by the coordinator. **Draft.** audit says yes on paper, its additions are in. rose's and nerv's changes are in too. Nothing is bought or built. **Nobody builds the box before rose has given blocks and slots.** Heat and limits are from rose's `MINI-COOLING.md` and nerv's `VALUES.md`, by hand and not measured. No motor, no battery, none of our boards in it.*

**What to expect: with a pack in the chest, one blower probably isn't enough for walking.** By rose's sums that takes 1.8 to 2.9 CFM in a 30 °C room. One blower gives 2.2 with nothing in the way, about 1.7 in the chest. **The pack decides it, not the brake board** (rose, by hand, if the walls shed nothing): the leaving air is about 36 °C above the room with both in, 33 without the brake board, 18 without the pack. The walls do shed some, so it's really less.

## The box
- **The narrow mini's inside at full size,** printed or in board (rose: `places.ts` and `NARROW.md`, "One blower, both cases"), with the slots at the neck, filter, outlet, rails, nerv's plate, and blocks for everything that stands in the air's way.
- **Two builds, because the blower sits somewhere else in each** (rose):
  - **Without brake board:** left, beside the pack, inlet to the left rail, with a 36 mm opening in it. Room for a second one. With one, the other's place stays empty and its opening is taped shut.
  - **With brake board:** outside the right rail, x -24 to 28.5, y -77 to -62, z 148 to 200.5, inlet to the skin with 5 mm of air. No place for a second one.
- **Blowers: CBM-5015BF-035-293-22.**
- **Blower at 4.6 V,** the least it gets on nerv's 5 V by hand. At full speed, control wire open.
- **Each heat source has its own switch,** all on one supply at 12.1 V:

| Stands for | Heat | Resistors | Can be taken out |
|---|---|---|---|
| **Battery pack** | 19 W at 11 A, a new one. An aged one makes more, hart is asked | 4 x 30 ohm, spread over a block of its size | **yes, block and all** |
| **Brake board** | 3 W, a guess | 47 ohm on a plate of its size | **yes, plate and all** |
| Small brake's resistor on nerv, *proposed by brake* | none in normal use, 10 J at most warm it by under 1 K | block of 50 x 30 x 16 mm, no heat | yes, only with the brake board out |
| nerv's board | 6 W in all: 1.1 at the breaker, 0.7 at the 5 V converter right beside it at the top | rose's dummy board, its resistors arranged that way | no |
| Neck motor | 4 W | 36 ohm on the neck plate | no |
| Electronics of neck, both shoulders, waist | 4 x 0.9 W | 160 ohm each | no |

**Safety:** resistors rated for at least twice their heat, a thermal fuse on each group, a base that can't burn, never left alone.

## Measure
Room (1 m away), air at the neck, air at each shoulder motor, air before, behind and after nerv, breaker spot, 5 V converter, processor, one leg port's transistor, neck plate, rails at the shoulders, plastic beside the shoulder motors, air leaving, **and the skin outside at its hottest spots, found by hand-held thermometer first.** Flow at the outlet with a 30 litre bag: 32 s is 2 CFM, 21 s is 3.

**The robot's own sensors: only these may start a stop in runs 6 and 7** (audit). The box has one at the same place for each:

| Sensor in the robot | Starts | May read too low by |
|---|---|---|
| Air at the neck, just past the neck plate (panel) | arms down at 45 °C, sit at 48 | 0.9 °C, calculated |
| Neck plate (panel) | arms down after a minute at 55, sit at 60 | 1.3 °C, calculated |
| Two at the breaker, beside `Q2` and `Q3` (nerv, next board) | warning at 70, sit at 80 | 3 °C, calculated. The transistor itself is about 1 °C hotter than the sensor at 11 A, up to 8 at 28 A (assumed) |

The motors' own sensors don't count here, there are no motors in the box. **All other probes only show whether it got too hot somewhere the robot doesn't notice.**

**Each run lasts until nothing rises by more than 0.5 °C in 15 minutes.** What counts is how much warmer a spot is than the room. That gets added to a 30 °C room, the first robot's limit for walking.

## Runs
| | Brake board | Blowers | Pack |
|---|---|---|---|
| **1** | in | one, right | in |
| **2** | in | one, right | out |
| **3** | out | one, left | in |
| **4** | out | one, left | out |
| **5** | out | two, left | as in the first robot |

- **The first robot's own row comes first** (audit), as soon as Cam has decided. The small brake's block is in for rows 3 to 5.
- **Then only that build.** The other one gets its box only if it's needed.
- With the pack in is harder than without. If row 3 passes, row 4 isn't needed, and the same for 1 and 2. **Row 1 or 2 says nothing about 3 or 4, and the other way round.**
- **Row 5 always happens in the build without brake board,** in the same box, for comparison.

**6, blower dead:** from the end of the run that fits the robot, blower off, heat on. The speed signal doesn't count here: **the temperatures alone have to stop the robot in time** (audit).
- The minute starts when one of the robot's own sensors reaches its **sit** limit, plus its worst error. The room is counted as 30 °C.
- One more minute with full heat, then 6 W.
- **Keep measuring until everything is falling.** Plastic and skin often get hottest after the heat is off.

**7, too little air** (audit): the blower turns, its speed signal looks fine, but the inlet is covered until about half the flow is left. Same rules as run 6. If run 6 passes easily, a sum is enough instead.

**8, air:**
- Without heat: flow with a plate 2, 3, 5 and 10 mm in front of the inlet, and with the rail's opening.
- Without heat: flow with the head straight, tilted back 20° and turned to both sides.
- **With heat: is leaving air drawn in again?** Both inlets, chest and head, have to stay within 1 °C of the room. The outlet sits high in front, close to the neck's slots.
- Noise: at most 35 dB(A) at 1 m.

**9, the blower by itself:** control wire open, shorted to minus, shorted to plus: which speed? It has to be full speed when open. Start current, current when blocked, does it start again by itself?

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
- **Runs 6 and 7:** the breaker's sit starts at a true 83 °C (nerv: 80 plus the sensor's 3). Plastic at most 70 °C, skin at most 51, breaker spot below 95, where the hardware drops the robot. Highest values, also those after the heat is off.
- **A pass holds only for the row that was run, and only for that place of the blower.** Passed without a pack says nothing about a robot with one.
- **Failed:** two blowers, if row 5 passes. Otherwise it goes to the coordinator. **If only the breaker is too warm:** rose's run with the raised spot and its pad.

## Not covered
Arms held out (up to 57 W more at the shoulders for a minute), 28 A for 5 s through the breaker, the pack's own temperature, rooms over 30 °C.

## Still needed
- **Cam:** with or without brake board, pack or outside supply. That picks the build.
- **rose:** blocks and slots, once the left side is settled. This page then replaces both air tests in `body/BENCH.md`, section 6.
- **hart:** heat of an aged pack at 11 A.
- **Buying:** two blowers, resistors, thermal fuses, sensors. Cam decides, through the coordinator.
