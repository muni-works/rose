# Air path test, mini

**Question:** does the new head stay cool enough at full power in a room of about 26 C, or only at about 18? Both come from the same sum with different guesses for the air path. This test replaces the guesses.

Plan only. Nothing is drawn, printed or ordered. The shape waits for Cam's choice. No cells and no computer in this test.

## What it can and can't show

- **It shows** the air path: flow, warm air drawn back in, and whether air and module stay under their limits.
- **It doesn't show** the cells' own warming on battery (hart: about 11 K over a full discharge). The 26 C is set by the cells, the air alone would allow about 29. So the test proves the air's part, and the cells' part stays a sum until hart's cells are measured.
- **It doesn't show** ageing. The sum takes a quarter off the flow for dust, so a clean print has to do better than the limit asks. Run C imitates the dust.

## Set-up

- **Print:** the whole outer head in the chosen shape, full size, with every air opening, the inner duct, the closed cell tunnel as an empty box, and plain blocks for board, second board, motor and plugs. ASA, not PLA: the air gets up to 60 C.
- **Real parts:** the planned Sunon fan (50 x 50 x 10) and a heatsink with **8 mm** fins, 40 x 57 mm.
- **Heat:** 33 W, as much as the head keeps at 41 W. One 10 ohm resistor on the heatsink through a 2 mm metal plate gives 16.6 W, two pairs in series on the dummy board 8.3 W each, all at 12.9 V. That is 1.6 W more than planned on the heatsink, so correct the module's figure by calculation.
- **Protection:** a 90 C thermal fuse on each resistor, on a non-burning base, never left alone.
- **Stand:** neck height above the table as on the robot, with a plate the size of the chest below. No draught, no wall within 0.5 m.

## Why 33 W and not 41

41 W is what the whole head draws. About 8 W of that go to the two neck motors, an early assumption. Moving the head doesn't warm the air path much, and the nod motor sits outside the head. The other 33 W turn into heat inside: 15 at the module, 18 in everything else, with about 3 W in it for the turn motor and the cells.

**The weak spot:** the turn motor sits inside the head. If more than 3 W of its power stays there, 33 is too little. Run G checks how much that would matter.

## Measure

| Probe | Where |
|---|---|
| 1 | room, 1 m away, at the height of the head |
| 2 | air just inside the intake |
| 3 | air just behind the fan, two probes, because the air isn't evenly mixed |
| 4 | the plate under the resistor on the heatsink (stands for the module) |
| 5 | inside the empty cell tunnel |
| 6 | skin beside the outlet |

Also the fan's speed signal, voltage and current of heater and fan, and noise at 1 m.
The 4-channel thermometer on the bench list isn't enough: two of them, or two rounds.

## Runs

Each until nothing moves more than 0.5 K in 10 minutes. Always note the difference to the room, not the bare temperature.

- **A.** Clean, full fan, 33 W. Three times, on different days or after taking it apart.
- **B.** As A with 28 W (36 W mode), to see whether the sum holds at another point.
- **C.** Fan slowed until the flow is a quarter lower. That stands for dust.
- **D.** As A, but with outlet and intake separated by a card, so no warm air gets back. A minus D is the drawn-back share.
- **E.** As A, with the head nodded down as far as it goes, and with a wall 50 mm behind it.
- **G.** As A with 38 W: 5 W more on the dummy motor block. That is the case where most of the motors' power stays in the head. It's for information, not for the pass mark.
- **H.** Does cell gas get to the fan, the coil or anything that can spark? Flaps open, test gas out of the tunnel: 1.5 l in 1, 10 and 60 s, and once 4.5 l. Each once with 40 % CO2 and 60 % helium (as heavy as the gas) and once with pure CO2 (for heavy vapour). Fan running and off. CO2 probes at the fan, the hole in the base and the plugs. **Limit (hart): 1.1 % of the gas.** With the mix that's 0.44 % CO2, on top of the room's 0.04 %. Air the room well. No cells, no flammable gas.
- **F.** Only if A fails: tape and card on one opening at a time, to find which spot chokes the air.

**Flow:** from the heat (watts divided by 1.14 and by the warming in K gives litres per second, minus what the skin gives off), and a second time with a bag of known size over the outlet and a stopwatch. If the two differ by more than 15 %, find out why before going on.

## What the sum expects, whale, 8 mm fins, run A

| | the 26 C case | the 18 C case |
|---|---|---|
| Flow | 1.4 l/s | 1.1 l/s |
| Air behind the fan over room | 19 K | 27 K |
| Module's outside over room | 35 K | 43 K |
| Intake over room (drawn back) | 1 K | 3 K |
| **Run C: air behind the fan over room** | **26 K** | **37 K** |

Owl within 1 K of these, hare up to 2 K warmer.

## Decide, before the test starts

Judged by run C, because the head has to work with dust too. Limits: air at the fan 55 C, module's outside 75 C.

- **Passed, 25 C room:** air behind the fan at most 30 K over the room, module's outside at most 50 K, all three times.
- **Failed:** more than 30 K. Then warmest room = 55 minus the measured warming. Do run F and change the openings before anyone draws parts.
- **Between runs more than 2 K apart:** no result, fix the set-up first.

The tunnel's probe should stay at most 12 K over the room. Above that a full discharge from hart's 37 C start isn't possible in a 25 C room.

## Open

- Which resistor plate spreads heat like the real module. NVIDIA's module sheet is still missing.
- A heatsink with 8 mm fins in this size: not looked for yet.
- Noise: only a rough reading without a quiet room.
