# Room for the brake board's big parts in chest E

**On paper only. DO NOT MAKE.** The whole chest checked at once, with all tolerances: [`FIT.md`](FIT.md). Capacitors 3 and 4 are needed now (kore), and number 4 is too close to the shoulder motor.

 Found by searching the drawn chest E with the pack at 124 mm high and the brake board above it, 8 mm thick. Nothing is measured, and no part is chosen. Positions in mm: x forward, y left, z up from the waist's zero.

| Part | Place | Fits |
|---|---|---|
| Capacitor block | left of the board, above the battery cable, on the left rail: x -54 to 6, y 35 to 54, z 207 to 224 | **not as 60 x 25 x 13. Yes as 60 x 19 x 17,** up to 76 x 19 x 17 |
| Resistors | outside of the left rail, screwed flat to it: x -46 to 46, y 59 to 80, z 90 to 170 | **yes,** one of 50 x 30 x 16 or two together as 60 x 15 x 58. Now four flat plates instead |

**Drawn with kore's parts in [`../loon/mini/brake_parts.loon`](../loon/mini/brake_parts.loon)** (kore's PR #222): two capacitors, each 16.5 x 33.5 mm at most, end to end with the leads in the middle, and four flat resistor plates.

| Gap, with the pack at 124 mm | In the drawing | Tolerances added up | Left at worst |
|---|---:|---:|---:|
| Capacitors, above and below together, **both battery cables clamped flat side by side** (5 mm high) | 6.0 | 2.0 | **4.0** |
| The same with the cables bundled (8 mm high) | 3.0 | 2.0 | 1.0 |
| Capacitors to the pack, 1 mm clamp on the rail | 3.5 | 1.6 | 1.9 |
| Capacitors lengthwise, skin to the metal strip | 3.0 | 1.5 | 1.5 |
| Resistor plates, nut and cover, rail to skin | 11.2 | 2.3 | 8.9 |

The tolerances are my assumptions: 0.3 mm per bolted joint or bend, 0.5 for clamps, the pack's play and printed parts. **Not included: how far the neck plate bends down in a fall on the head.** It may bend about 2 mm before it touches.

So that it stays that way: the capacitors are clamped to the rail, not to the board or the pack, and the cables lie flat and can't rise. The wires from the board to the capacitors stay at 30 mm, as a wide strip or tight pair (kore: 60 nH at most).

**Not settled: the brake board itself.** It needs 8 mm because of two chokes (kore, estimate). Over the metal strip, x 24 to 44, there are only 8.5 mm with the pack at 124 mm, less than the board plus about 1.5 mm of tolerances. **So the pack counts as 122 mm for now.** A way to 124, asked of kore: behind the strip, x -38 to 22, there are 11.5 mm. Chokes and plugs go there, and the part over the strip stays at 6.5 mm. A neck plate that bends in a fall comes on top.

**A second pair of capacitors, if two aren't enough:** only outside the right rail, y -78 to -60.5, z about 139 to 176, as two single ones. The straight way from the board is 35 to 43 mm, depending on the pack's height, through openings in the rail that aren't calculated.

**Near the resistor plates:** chest skin 18 to 30 mm away (printed plastic, can burn), the pack's plug about 1 mm behind the rail, the shoulder motor about 6 mm above. So the cover is sheet metal with mica or ceramic inside, no printed plastic, and cables stay 15 mm away. One temperature sensor sits on each plate's steel edge.

**kore's resistors:** four flat plates of 32 x 28 x 1 mm. The rail needs one machined flat spot for them, milled after bending. Screws countersunk from the inside, nuts outside, nothing sticking out toward the pack. The live side gets a fixed cover, and the temperature sensor beside the plates is insulated from it. The screws only have to press the plates flat: tightened to what an M2 takes, locked, and checked by hand. A loose plate isn't noticed by the electronics.

## How hot the rail gets
**Sitting down doesn't warm it.** In 30 simulated sits at most 0.4 J came back per sit after the motors' losses. With half the winding loss and no gear loss it's 2.6 J at most (12 sits). kore keeps 44 J, without any losses, as the worst case. Falls are what counts:

The left rail is 5052 sheet, about 92 x 152 x 3.2 mm, 0.11 to 0.12 kg, about 100 J/K. All of 170 J per fall goes into it, no cooling counted:

| Falls in a row | Rail warmer by |
|---:|---:|
| 1 | 1.7 K |
| 3 | 5 K |
| 5 | 9 K |
| 10 | 17 K |

- **Limit for the rail: 60 C,** because the shoulder motor sits on it. If it starts at 50 C, 5 falls in a row are fine and 10 are not.
- This is the average. The spot under the resistor gets hotter for a moment. The resistor itself takes 170 J in about 0.2 s, and that decides which part works.
- It sits in the air that leaves the chest, behind the slots, and can't be touched from outside. The right rail is no good: it takes the heat of the cells.

## What the board must not mistake for a fault
Power from the motors into the bus. Only sitting is simulated, the rest is by hand or guessed, nothing is measured, and there's no walking simulation. The resistors only see what lifts the bus above 53 V.

| Case | Power | Duration | Known from |
|---|---|---|---|
| Sit down | 4 W after losses. Without losses 75 W peak, 44 J in all | about 3 s | simulated |
| Get up | under 50 W | 3 to 5 s | guess |
| Both arms down from straight up, 0.35 kg each | about 15 W | 4 to 6 s | guess, from 31 J by hand |
| Both arms moved by a person against the motors | 105 W at most | seconds | by hand |
| Robot pushed or pulled | 150 W | 1 s | guess |
| Catching step in a stumble, up to three, 0.3 s apart | 400 W | 0.1 s each | guess, with a factor of 2 |
| Hardest fall, in any split | 750 W, 170 J | 0.23 s | by hand |

After a fall the robot waits at least 30 s before it starts again (kore: a transistor gets too hot otherwise if one channel has failed). A stumble that was caught doesn't start that wait, and switching off and on doesn't shorten it.

**All of these pass now by kore's calculation** (PR #222): the timer counts energy, at least about 225 J at any power (lowest at 400 to 500 W, 370 J at 750 W), and up to about 200 W without limit. That leaves about a third above the hardest fall of 170 J. Condition: its light sensor lets go within 60 us, to be measured before the first run. Within 45 us it would be 250 J.

**When the timer acts, the motors go off at once, and without support the robot falls.** That takes two failures at once. Waiting 3 s for a sit would put 1.1 kW beside the battery and heat the rail by about 33 K. With only the first failure the robot finishes its step, sits down and doesn't start again until it's repaired (nerv agrees).

## For the board's design
- **Height:** 8 mm for the board with its flat parts. Everything taller goes to the two places above.
- **Air:** about 3 CFM through the whole chest, 42 to 51 C inside. Don't count on air blowing at the board or the resistors.
- **Cable, board to resistors:** about 150 to 250 mm, over or through the left rail. Estimate, the path isn't drawn.
- **Falls to design for, a proposal:** 5 worst falls, 30 s apart, then 10 minutes of rest. In use a robot stays off after a fall until a person has checked it, so this is mostly for drop tests.
