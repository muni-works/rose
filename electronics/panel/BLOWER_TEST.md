# Heated box: is one blower enough?

*kore, 2026-12-23, asked by the coordinator. **Draft: audit says yes on paper, its additions are in. rose and nerv haven't agreed yet, nothing is bought or built.** Heat and limits are from rose's `MINI-COOLING.md` and nerv's `VALUES.md`, by hand and not measured. No motor, no battery, none of our boards in it.*

**What to expect: with a pack in the chest, one blower probably isn't enough for walking.** By rose's sums that takes 1.8 to 2.9 CFM in a 30 °C room. One blower gives 2.2 with nothing in the way, about 1.7 in the chest. Without the pack about half the heat is gone, then it could work.

## The box
- **The chest's inside at full size,** printed or in board, with the planned slots at the neck, filter, outlet, left rail with its opening, nerv's plate, and blocks for everything that stands in the air's way. Which chest: rose.
- **Two blowers fitted, CBM-5015BF-035-293-22.** For runs with one, the other's inlet and outlet are taped shut.
- **Blower at 4.6 V,** the least it gets on nerv's 5 V by hand. At full speed, control wire open.
- **Each heat source has its own switch,** all on one supply at 12.1 V:

| Stands for | Heat | Resistors | Can be taken out |
|---|---|---|---|
| **Battery pack** | 16 W | 4 x 36 ohm, spread over a block of its size | **yes, block and all** |
| **Brake board** | 3 W, a guess | 47 ohm on a plate of its size | **yes, plate and all** |
| Small brake's resistor on nerv, *proposed by brake* | none in normal use, 10 J at most warm it by under 1 K | block of 50 x 30 x 16 mm, no heat | yes, only with the brake board out |
| nerv's board | 6 W, 1.1 of it at the breaker | rose's dummy board, 11 resistors | no |
| Neck motor | 4 W | 36 ohm on the neck plate | no |
| Electronics of neck, both shoulders, waist | 4 x 0.9 W | 160 ohm each | no |

**Safety:** resistors rated for at least twice their heat, a thermal fuse on each group, a base that can't burn, never left alone.

## Measure
Room (1 m away), air at the neck, air at each shoulder motor, air before and after nerv, breaker spot, neck plate, rails at the shoulders, plastic beside the shoulder motors, air leaving, **and the skin outside at its hottest spots, found by hand-held thermometer first.** Flow at the outlet with a 30 litre bag: 32 s is 2 CFM, 21 s is 3.

**The robot's own sensors: only these may start a stop in runs 6 and 7** (audit). The box has one at the same place for each:

| Sensor in the robot | Starts | May read too low by |
|---|---|---|
| Air at the neck, just past the neck plate (panel) | arms down at 45 °C, sit at 48 | 0.9 °C, calculated |
| Neck plate (panel) | arms down after a minute at 55, sit at 60 | 1.3 °C, calculated |
| Two at the breaker, beside `Q2` and `Q3` (nerv, next board) | warning at 70, sit at 80 | **open, nerv** |

The motors' own sensors don't count here, there are no motors in the box. **All other probes only show whether it got too hot somewhere the robot doesn't notice.**

**Each run lasts until nothing rises by more than 0.5 °C in 15 minutes.** What counts is how much warmer a spot is than the room. That gets added to a 30 °C room, the first robot's limit for walking.

## Runs
| | Blowers | Pack | Brake board |
|---|---|---|---|
| **1** | one | in | in |
| **2** | two | in | in |
| **3** | one | out | in |
| **4** | one | in | out |
| **5** | one | out | out |

**The first robot's own row comes first** (audit). If it's decided to go without brake board and pack, that's run 5, with the small brake's block in. If nothing is decided, run 1 comes first: it's the hardest, **and if it passes, 3 to 5 aren't needed.** Run 2 always happens, for comparison.

**6, blower dead:** from the end of the run that fits the robot, blower off, heat on. The speed signal doesn't count here: **the temperatures alone have to stop the robot in time** (audit).
- The minute starts when one of the robot's own sensors reaches its **sit** limit, plus its worst error. The room is counted as 30 °C.
- One more minute with full heat, then 6 W.
- **Keep measuring until everything is falling.** Plastic and skin often get hottest after the heat is off.

**7, too little air** (audit): the blower turns, its speed signal looks fine, but the inlet is covered until about half the flow is left. Same rules as run 6. If run 6 passes easily, a sum is enough instead.

**8, inlet:** flow with a plate 2, 3, 5 and 10 mm in front of the inlet, and with the rail's opening.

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
- **Runs 6 and 7:** plastic at most 70 °C, skin at most 51, breaker spot below 95, where the hardware drops the robot. Highest values, also those after the heat is off.
- **A pass holds only for the row that was run.** Passed without a pack says nothing about a robot with one.
- **Failed:** two blowers, if run 2 passes. Otherwise it goes to the coordinator.

## Not covered
Arms held out (up to 57 W more at the shoulders for a minute), 28 A for 5 s through the breaker, the pack's own temperature, a clogged filter, rooms over 30 °C.

## Still needed
- **rose:** which chest, inlet and outlet, blocks. Is 16 W still right for the pack? Does this replace your two tests in `body/BENCH.md`, section 6?
- **nerv:** 6 W and 70 °C at the breaker right? Which spots besides? Does the sit start at 80 °C, as in `FIRMWARE.md`, or at 85? How much too low can the two sensors at the breaker read?
- **Buying:** two blowers, resistors, thermal fuses, sensors. Cam decides, through the coordinator.
