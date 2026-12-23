# Heated box: is one blower enough?

*kore, 2026-12-23, asked by the coordinator. **Draft: rose and nerv haven't agreed yet, nothing is bought or built.** Heat and limits are from rose's `MINI-COOLING.md` and nerv's `VALUES.md`, by hand and not measured. No motor, no battery, none of our boards in it.*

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
| nerv's board | 6 W, 1.1 of it at the breaker | rose's dummy board, 11 resistors | no |
| Neck motor | 4 W | 36 ohm on the neck plate | no |
| Electronics of neck, both shoulders, waist | 4 x 0.9 W | 160 ohm each | no |

**Safety:** resistors rated for at least twice their heat, a thermal fuse on each group, a base that can't burn, never left alone.

## Measure
Room (1 m away), air at the neck, air at each shoulder motor, air before and after nerv, breaker spot, neck plate, rails at the shoulders, plastic beside the shoulder motors, air leaving, **and the skin outside at its hottest spots, found by hand-held thermometer first.** Flow at the outlet with a 30 litre bag: 32 s is 2 CFM, 21 s is 3.

**Each run lasts until nothing rises by more than 0.5 °C in 15 minutes.** What counts is how much warmer a spot is than the room. That gets added to a 30 °C room, the first robot's limit for walking.

## Runs
| | Blowers | Pack | Brake board |
|---|---|---|---|
| **1** | one | in | in |
| **2** | two | in | in |
| **3** | one | out | in |
| **4** | one | in | out |
| **5** | one | out | out |

Run 1 is the hardest. **If it passes, 3 to 5 aren't needed.** Run 2 always happens, for comparison. If the robot's build is decided by then, its own row comes first.

**6, blower dead:** from the end of the run that fits the robot, blower off, heat on. Note which limit comes first and when. From there one more minute with full heat, then 6 W. The speed signal doesn't count here: **the temperatures alone have to stop the robot in time** (audit).

**7, inlet:** flow with a plate 2, 3, 5 and 10 mm in front of the inlet, and with the rail's opening.

## Pass, for one blower
| Spot | Limit | So above the room, at most |
|---|---|---|
| Air at the neck | 45 °C: arms down | 15 °C |
| Air at the shoulder motors | 50 °C | 20 °C |
| Neck plate | 55 °C: arms down (sensor may read 1.3 low) | 23 °C |
| Rails at the shoulders | 60 °C | 30 °C |
| Breaker spot | 70 °C: warning. The sit comes at 85 | 40 °C |
| **Skin where people can touch it** | **48 °C** | **18 °C** |

- **At least 3 °C must be left everywhere** (*proposed*). Less counts as not passed.
- **Skin over 48, everything else fine:** then it only holds for the first robot in its support, **with nobody near until the outside is measured at 48 or below.** That goes into the result word for word.
- **Run 6:** plastic at most 70 °C, breaker spot below 85 until the robot has sat down, skin at most 51.
- **A pass holds only for the row that was run.** Passed without a pack says nothing about a robot with one.
- **Failed:** two blowers, if run 2 passes. Otherwise it goes to the coordinator.

## Not covered
Arms held out (up to 57 W more at the shoulders for a minute), 28 A for 5 s through the breaker, the pack's own temperature, a clogged filter, rooms over 30 °C.

## Still needed
- **rose:** which chest, inlet and outlet, blocks. Is 16 W still right for the pack? Does this replace your two tests in `body/BENCH.md`, section 6?
- **nerv:** 6 W and 70 °C at the breaker right? Which spots besides?
- **audit:** the skin limit and run 6.
- **Buying:** two blowers, resistors, thermal fuses, sensors. Cam decides, through the coordinator.
