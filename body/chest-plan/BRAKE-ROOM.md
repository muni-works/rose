# Room for the brake board's big parts in chest E

**On paper only. DO NOT MAKE.** Found by searching the drawn chest E with the pack at 124 mm high and the brake board above it, 8 mm thick. Nothing is measured, and no part is chosen. Positions in mm: x forward, y left, z up from the waist's zero.

| Part | Place | Fits |
|---|---|---|
| Capacitor block | left of the board, above the battery cable, on the left rail: x -54 to 6, y 35 to 54, z 207 to 224 | **not as 60 x 25 x 13. Yes as 60 x 19 x 17,** up to 76 x 19 x 17 |
| Resistors | outside of the left rail, screwed flat to it: x -46 to 46, y 59 to 80, z 90 to 170 | **yes,** one of 50 x 30 x 16 or two together as 60 x 15 x 58 |

**The capacitor place is tight:** about 1 mm to the cable below, the neck plate above and the pack beside it. It only counts as fitting if
- the block is fixed to the rail, not to the board or the pack,
- the parts are at most 16.5 mm thick,
- the cable is clamped so it can't rise.

If the battery cable moves elsewhere, 72 x 19 x 25 fits. No other path for it is worked out. The block starts about 20 mm from the board's left edge.

**kore's parts for it** (PR #222, on paper): two capacitors of 16.5 x 33.5 mm at most, lying end to end, leads in the middle. They fit in x -54 to 22. It isn't settled before it's in the drawing.

**kore's resistors:** four flat plates of 32 x 28 x 1 mm. The rail needs one machined flat spot for them, milled after bending. Screws countersunk from the inside, nuts outside, nothing sticking out toward the pack. The live side gets a fixed cover.

## How hot the rail gets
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

## For the board's design
- **Height:** 8 mm for the board with its flat parts. Everything taller goes to the two places above.
- **Air:** about 3 CFM through the whole chest, 42 to 51 C inside. Don't count on air blowing at the board or the resistors.
- **Cable, board to resistors:** about 150 to 250 mm, over or through the left rail. Estimate, the path isn't drawn.
- **Falls to design for, a proposal:** 5 worst falls, 30 s apart, then 10 minutes of rest. In use a robot stays off after a fall until a person has checked it, so this is mostly for drop tests.
