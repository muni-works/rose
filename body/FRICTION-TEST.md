# How hard is an unpowered RS00 to turn?

> **Not planned any more (Cam, 2026-12-23): no bench tests of bought motors.** Kept as history, not a task.

**The first test on real hardware. No power supply, one afternoon.** The only electricity is two AA cells, in the last step. For the two RS00 already here. Everything you need is on this page.

**It only answers for the ankle.** The RS00 sits there, two per joint. Hips and knees have other motors, so this says nothing about them.

**Why:** when the robot sits without power, its joints have to hold themselves. Today's sitting pose needs about 2 N·m per joint in simulation, an assumption nobody has measured. rose is working on a pose that holds without friction, and nothing may rely on friction (coordinator). The number is still needed: it shows how much today's pose is off, and lymb's brake test subtracts it.

Written by brake, read by rose and audit. **Not run.** (For the agents: the limits come from [`BENCH.md`](BENCH.md), section 2.)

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
- For the last step: a multimeter, two AA cells in a holder, a 10 kilohm and a 100 kilohm resistor, thin clip leads or a matching XT30(2+2) cable plug
- For the warm round: a sealable bag, a heater, and a thermometer that can touch the motor's case (kitchen or infrared). Infrared reads too low on bare metal: stick a piece of matte tape on the case and aim at that

**Maybe to buy, a few dollars:** M3 screws, 16 mm long, about ten, and a few of 14 and 20 mm in case your board or bar is thinner or thicker. 50 ordinary M3 washers (7 mm across). The right length depends on your board and bar, see step 3.

**Leave everything unplugged and put tape over the motor's open plug,** so that no contact touches metal. It stays on until the last step. A shorted plug makes the motor brake itself, and the number is wrong.

## Prepare, 1 hour

1. **Label the motors A and B** and write down both serial numbers. Which is which: the one with a visible or audible defect is B, otherwise the higher serial number.
2. **Measure the holes first, position and depth.** Expected: back 4 x M3 on a 38 mm circle, 4 mm deep. Output 6 x M3 on a 27 mm circle, 5 mm deep.
3. **HARD LIMIT FOR EVERY SCREW, before the first one goes in.** A screw that's too long breaks the motor.

   | | **Aim for** | Goes in only between | Never more than |
   |---|---|---|---|
   | **Motor's back** (hole 4 mm deep) | **2.5 mm** | 2.2 and 2.8 mm | 3.0 mm |
   | **Output** (hole 5 mm deep) | **3.0 mm** | 2.7 and 3.3 mm | 3.5 mm |

   - **The middle is the aim, so that one thin washer can't break the motor.**
   - **Measure every single screw with the calipers:** put it through everything that will sit between its head and the motor (washers, board or bar, and for the bar the spacer washers from step 6), press it on firmly, measure how far the tip sticks out. **Leave those washers on that screw.**
   - **Too long: add a washer. Too short: take one off.** One washer changes it by about 0.5 mm. If it won't land in the range, that screw doesn't go in: take another length.
   - **If a hole is less deep than expected,** aim for its measured depth minus 1.5 mm at the back, minus 2 mm at the output. If that's less than 2.2 mm: stop and ask.
   - Tighten by hand, no power tool, with a short key, just snug. **Always a washer under the head on wood,** or the head sinks in and the screw reaches deeper than measured. If a screw gets tight before its head touches, take it out.
   - As a start, with 16 mm screws: a board of exactly 12 mm needs three washers under the head. A 10 mm bar needs two under the head, plus its four spacers.
4. **Bar:** one line across the exact middle. On it, two holes 27 mm apart, 13.5 to each side of the centre. At each end one hole exactly **100 mm from the centre.** Lay it across a pencil at the centre line: it has to balance. If not, stick tape on the lighter side.
5. Drill four 3.4 mm holes on a 38 mm circle into the board and screw the motor's back to it. Clamp the board **upright** to the edge of a table, so that the shaft is level and the bar can swing freely in front of the table.
6. Screw the bar to the output, **with a gap, or it rubs on the housing and you measure that instead:** the output stands only 1 mm in front of it.
   - On each of the two screws, **four M3 washers between bar and output,** about 2 mm. Ordinary ones, 7 mm across: bigger ones would touch the housing.
   - **Check: a sheet of paper slides between bar and housing all the way round,** also after turning the bar. If it catches anywhere, add a washer to each screw and measure the screws again.
   - Then tape a sheet of paper behind it with three lines: level, 15 degrees up, 15 degrees down.
7. **Stack blocks and the towel so that the bottle hangs at most 5 cm above them,** and a block under the bar stops it at 20 degrees.

## Keep it safe

- **Nothing heavier than the full 2 litre bottle on the bar.** The coordinator allows 4 kg at most on an RS00, this stays at half.
- Children and pets out of the room while the bottle hangs.
- Hands and feet never under the bottle. Hold the bar level while pouring, let go, take the hand away.
- Pull on the board first, with about twice the weight. If it moves, clamp it better.

## Measure

**1 kg on the hook at 100 mm is 0.98 N·m,** so kilograms are nearly the same as N·m.

**Once at the start, before the bar goes on: turn the output all the way round by hand, slowly.** Does it catch, does it scrape? Write it down. If you want to do it again later: **bottle off, block out, then turn, then put everything back.**

**a. When does it start to turn?**
1. Bar level, empty bottle on one end.
2. Pour in 100 ml at a time, wait 5 seconds each time. Once you know roughly where it moves, use 50 ml steps near it.
3. **If the full bottle (2 kg) doesn't move it, give the bar a light push.** Does it stop again: write "over 2 kg" for a and b, that's a clear pass, go to the next position. Does it keep turning: go on with b.
4. When the bar goes down by itself: take the bottle off, weigh it **with cord and water.** That's the first number.

**b. At what weight does it keep turning?**
1. Bar at the upper line, a bit less water than in a. Give it a light push downwards.
2. Does it stop: a little more water. Does it get faster and faster: a little less.
3. The weight at which it sinks **slowly and evenly** from the upper to the lower line. Weigh it. That's the second number.
4. **Film one of them at 240 frames a second** with the lines in view. More than 2 seconds from line to line is good, that's under 0.3 rad/s.

**c. The rounds**

| Round | Motor | Where | Readings |
|---|---|---|---|
| 1 | A, room temperature | all six positions, both ways, one a and one b each | 24 |
| 2 | A, warm | the three positions with the lowest readings, both ways | 12 |
| 3 | B, room temperature | the same three positions, both ways | 12 |
| 4 | **only if the lowest reading is within 0.2 kg of a limit below** | that position three more times, and B warm | about 20 |

- **Other direction:** the bottle on the other end of the bar.
- **Six positions:** unscrew the bar and put it on the next pair of holes, 60 degrees further. Three pairs in all. Then turn the output by half a turn and do the three again.
- **Warm:** grease gets thinner, so warm is probably the lowest. Motor in a dry, sealed bag **next to** a heater, never on a glowing or open heating element. **Stay with it.** At 45 C on the case it comes off. Measure within 5 minutes.

## Write down

Photo of the set-up, the film, and one line per reading:

| Motor | Position | Direction | Case temperature | a, starts | b, keeps turning | Remarks |
|---|---|---|---|---|---|---|
| A | 1 | left | | kg | kg | |

## Last step: how much charge the motor's input holds, 20 minutes

**Only after all friction readings on both motors are done.** Bar and bottle off, motor lying still. Nobody turns it during this step.

**Why:** nerv picks its transistors with this number. The measurement is lymb's.

**Never more than these two AA cells, about 3 V. No power supply, no charger, no battery pack.**

1. Measure the resistor and the two cells with the meter. Write both down. The cells' voltage is **B.**
2. Take the tape off the plug. The two **big** contacts are plus (VBAT+) and minus (GND). Leave the two small ones (CAN) alone. The clips must not touch each other.
3. Meter on the two big contacts, DC volts. More than 0.05 V: connect the resistor across them until it's below that, then take it off again.
4. Start filming the meter. Cells' minus to GND, cells' plus **through the 10 kilohm resistor** to VBAT+.
5. Wait until the voltage stops rising, 2 minutes at least. That's the end voltage **E.**
6. In the film, find the time from connecting to **0.63 x E** (1.9 V if E is 3.0). That's **t,** in seconds.
7. Cells off, empty it as in 3, and repeat. Three times per motor.

**Capacitance in microfarads = 100 x t x B / E.** With B and E the same, 1 second is 100 microfarads.

- **Faster than 2 seconds:** use 100 kilohm, then it's 10 x t x B / E.
- **E only 0.3 to 0.7 V:** plus and minus are probably swapped. Take it off, check, start again. At most 0.3 mA flows, so it does no harm.
- **E more than 0.2 V below B:** write it down, but the figure doesn't count. There may be a diode in the way. nerv decides what comes next.
- **A meter that measures capacitance** up to a few thousand microfarads also works: empty it first, nothing else connected, write down what it shows.

| Motor | B, V | Resistor, kilohm | E, V | t1 | t2 | t3 |
|---|---|---|---|---|---|---|
| A | | | | | | |
| B | | | | | | |

**Afterwards take everything off and tape the plug again.** If a friction reading is ever repeated, the plug has to be open, or the motor brakes itself.

The number is probably a bit too high for 48 V. That's the safe side for nerv's transistors, but nobody may count on it where capacitance would help. **The steps haven't been tried on a motor.**

## What the friction number means

**The lowest of all readings counts, a or b, warm ones too, for the weaker of the two motors.** Once a joint moves, b is what holds it, and it's usually lower than a.

**The limits are from the old body and will be repeated** (rose expects little change for the ankle).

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
- The capacitance goes to nerv and lymb.
- b goes to lymb, who subtracts it in the brake test.
