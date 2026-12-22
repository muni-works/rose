# How hard is an unpowered RS00 to turn?

**The first test on real hardware. No power, nothing electrical, one afternoon.** For the two RS00 already here. Everything you need is on this page.

**It only answers for the ankle.** The RS00 sits there, two per joint. Hips and knees have other motors, so this says nothing about them.

**Why:** when the robot sits without power, its joints have to hold themselves. Today's sitting pose needs about 2 N·m per joint in simulation, an assumption nobody has measured. rose is working on a pose that holds without friction, and nothing may rely on friction (coordinator). The number is still needed: it shows how much today's pose is off, and lymb's brake test subtracts it.

Written by brake, **rose and audit haven't read it yet. Not run.** (For the agents: the limits come from [`BENCH.md`](BENCH.md), section 2.)

**In short:** screw a bar to the motor, hang a water bottle on it 100 mm from the middle, add water until the motor starts to turn, weigh the bottle.

## What you need

**Probably in the garage:**
- Both RS00
- A stiff wooden board, about 12 mm thick, 150 x 250 mm, and two clamps to hold it upright on a table
- **A straight bar, about 240 x 30 x 10 mm,** wood or aluminium
- A plastic bottle, 2 litres, with a loop of cord round its neck, and water
- Kitchen or luggage scale that shows 10 or 20 g
- Calipers, phone, tape, felt pen, a drill with a 3.4 mm bit, a pencil
- A folded towel or foam, and a few wooden blocks
- For the warm round: a sealable bag, a heater, and a kitchen thermometer

**Maybe to buy, a few dollars:** M3 screws, 14 and 16 mm long, about ten each, with washers. The right length depends on your board and bar, see step 3.

**Leave everything unplugged. The motor's plug stays open and touches no metal.** A shorted plug makes the motor brake itself, and the number is wrong.

## Prepare, 1 hour

1. **Label the motors A and B** and write down both serial numbers. Which is which: the one with a visible or audible defect is B, otherwise the higher serial number.
2. **Measure the holes with the calipers before screwing anything in.** Expected: back 4 x M3 on a 38 mm circle, 4 mm deep. Output 6 x M3 on a 27 mm circle, 5 mm deep.
3. **Work out the screw length: board or bar + washer + 3 mm. The tip must never touch the bottom of the hole.** For 12 mm of board that's usually 16 mm, for a 10 mm bar 14. Check with the calipers how far the tip sticks out of the board or bar: 3 to 3.5 mm. **If a screw gets tight before its head touches, take it out, it's too long.**
4. **Bar:** one line across the exact middle. On it, two holes 27 mm apart, 13.5 to each side of the centre. At each end one hole exactly **100 mm from the centre.** Lay it across a pencil at the centre line: it has to balance. If not, stick tape on the lighter side.
5. Drill four 3.4 mm holes on a 38 mm circle into the board and screw the motor's back to it. Clamp the board **upright** to the edge of a table, so that the shaft is level and the bar can swing freely in front of the table.
6. Screw the bar to the output. Tape a sheet of paper behind it with three lines: level, 15 degrees up, 15 degrees down.
7. **Stack blocks and the towel so that the bottle hangs at most 5 cm above them,** and a block under the bar stops it at 20 degrees.

## Keep it safe

- **Nothing heavier than the full 2 litre bottle on the bar.** The coordinator allows 4 kg at most on an RS00, this stays at half.
- Hands and feet never under the bottle. Hold the bar level while pouring, let go, take the hand away.
- Pull on the board first, with about twice the weight. If it moves, clamp it better.

## Measure

**1 kg on the hook at 100 mm is 0.98 N·m,** so kilograms are nearly the same as N·m.

**Before each reading turn the output once all the way round by hand, slowly.** Does it catch anywhere, does it scrape? Write it down.

**a. When does it start to turn?**
1. Bar level, empty bottle on one end.
2. Pour in 100 ml at a time, wait 5 seconds each time. From the first sign of movement on, use 50 ml steps in the next tries.
3. **If the full bottle (2 kg) doesn't move it: stop, write "over 2 kg".** That's a clear pass.
4. When the bar goes down by itself: take the bottle off, weigh it **with cord and water.** That's the first number.

**b. At what weight does it keep turning?**
1. Bar at the upper line, a bit less water than in a. Give it a light push downwards.
2. Does it stop: a little more water. Does it get faster and faster: a little less.
3. The weight at which it sinks **slowly and evenly** from the upper to the lower line. Weigh it. That's the second number.
4. **Film one of them at 240 frames a second** with the lines in view. More than 2 seconds from line to line is good, that's under 0.3 rad/s.

**c. Everywhere and both ways**
- Three tries of a and one of b at each position.
- Then the bottle on the other end, that's the other direction.
- Then unscrew the bar and put it on the next pair of holes, 60 degrees further. **Three pairs in all,** then turn the output by half a turn and do the three again. Six positions.
- Both motors. That's 72 readings of a and 24 of b.

**d. Warm.** Grease gets thinner, so **warm is probably the lowest and the one that counts.** Put the motor in a dry, sealed bag on a heater until its case reads 40 to 45 C, never above 50. Then position 1 to 3 again, both ways, within 5 minutes. A cold garage is worth a round too, but doesn't decide anything.

## Write down

Photo of the set-up, the film, and one line per reading:

| Motor | Position | Direction | Case temperature | a1 | a2 | a3 | b | Remarks |
|---|---|---|---|---|---|---|---|---|
| A | 1 | left | | kg | kg | kg | kg | |

## What the number means

**The lowest a of all counts, warm ones too, for the weaker of the two motors.** The RS00 sits at the ankle, two per joint.

| Lowest reading | N·m | Then |
|---|---|---|
| **1.53 kg or more** | 1.5 | **pass for the ankle** |
| 1.22 to 1.53 kg | 1.2 to 1.5 | rose repeats the simulation with this number |
| 0.76 to 1.22 kg | 0.75 to 1.2 | today's pose only works with added friction rings |
| under 0.76 kg | | today's pose doesn't hold |

- **It says nothing about hip and knee.** Those are RS06, and the hip's yaw is an RS02.
- **New motors only.** After some hours of running it has to be repeated, that needs power and comes later.
- **It isn't a pass for the robot.** No pose is allowed to rely on friction, whatever comes out. rose is working on one that holds by its shape.
- **How exact:** about 5 %. The scale gives 10 to 20 g, the bar's length 1 %. Sideways pull on the bearing comes along, a small part.
- b goes to lymb, who subtracts it in the brake test.
