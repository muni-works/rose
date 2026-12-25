# The neck motors' plus wire: what can go wrong, and what makes it harmless

**On paper only. Nothing here was measured.** There is no fuse in the neck and none is drawn. **The neck runs only from a bench supply limited to 2 A, with a written procedure, until something else is decided in writing.** The rule stays at 2 A for the single plus contact in the chuk until that contact has been measured.

No current limit makes a fault here harmless: 2 A at 44 V is 88 W in one spot, 5 A is 220 W, and anything below a limit isn't seen at all. So the spot has to be unlikely, and harmless if it happens. There are two different faults, and what finds one doesn't find the other.

**2026-12-24: the head has its own battery now, 16.8 V, and the neck motors run from it.** The contact at 150 is no longer needed. The page stays as the record of that contact. Its figures for 36 to 48 V don't apply to the battery.

## 1. A poor contact in the line

The current does **not** go up. No fuse and no current limit sees this. The contact gets warm and the motor gets less voltage.

| | |
|---|---|
| Contact | one spring pin, [Mill-Max 0908-1](https://www.mill-max.com/products/datasheet/0908-1-15-20-75-14-11-0), on a gold face |
| Data sheet | at most 20 mΩ, 60 g at mid-stroke (0.71), gold over nickel, up to 1,000,000 strokes, −55 to 125 °C; 6.5 A for 30 °C of warming, 5.2 A derated |
| Heat when good | 20 mΩ at 2 A: 0.08 W |
| Heat when poor | 2 Ω at 0.5 A: 0.5 W. 1 V lost at 3 A: 3 W, probably too much for a pin this small |
| How often it's opened | only when the head comes off, always with the power unplugged, so no spark wears it |
| What makes it poor | dirt or water on the gold, a pin that sticks, a head not fully locked, worn gold |

- **Check on the bench, no new part:** head locked, 1 A from the bench supply, measure the voltage across the closed contact. 20 mΩ gives 20 mV. Proposal: above 50 mV clean it and measure again, above 100 mV don't use it. Repeat after wiggling the head and after a fall.
- **In use:** the motor can report its supply voltage (`0x701C`). A drop against the supply's own voltage shows a poor line. **Open: the threshold.** It has to be well under 1 V, and whether the motor reads that finely has to be measured first.

## 2. Current leaking from plus to minus

Here the current does go up, from almost nothing to a full short. Between them lies the bad range: enough to burn, too little to trip anything.

| Place | Plus to minus | What helps |
|---|---|---|
| Ring, gold side | **1.6** (was 1.0), bare | widened in this version, same outline |
| Ring, wire side, soldering faces | 0.75 and 0.87 | insulating varnish over every joint, already in `ring/RING.md` |
| Ring, tracks under the varnish | 0.9 | varnish |
| Ring to the metal of the plate's slot | 0.85 | polyimide tape on the metal |
| Coil in the waist | two wire jackets | wire rated 150 °C and 600 V |

For 50 V in dirty surroundings the usual figure is 1.5 to 1.9 along a surface. **That is from memory, not looked up in the standard.** The soldering faces are below it, so they only pass once every joint is covered.

- **Water:** the head's ring faces down, drops hang on it and fall off. The lower half faces up, so water collects **there**. The desk base has two drain holes and its contacts stand 5.4 above the wire ring under them. The pins stand in insulating holders with about 1.6 to the metal, see `chuk/PINS.md`.
- **Metal dust:** comes from the plate, latch and lugs, right next to the ring. Wipe both halves before every closing.
- **Check on the bench:** motors unplugged, head locked, measure the resistance between plus and minus at the supply's end. It has to read open. Again with the head turned to both ends and nodded to both ends.

A comparison of the current with what the motors should draw is planned on the robot's power board. It is only a program, sees nothing below about 1.4 A (70 W) at rest, and at first only counts.

## What sits next to the contacts and the coil

| Part | Distance | Material | Flame rating |
|---|---|---|---|
| Contact ring | 0 | FR4, 0.6 thick | V-0 has to be asked for in the order |
| Tape on the slot's metal | 0.85 | polyimide | not looked up |
| Wire jackets, tape on the wall beside the coil | 0 | ETFE type jacket, PTFE glass tape, silicone | not looked up |
| Plate, latch, lugs | 0.85 and up | aluminium, steel | doesn't burn |
| **Neck cover** | about 11 from the contacts, **but the coil lies against it** | printed PETG or ASA, 1.2 thick | **none clear in the data sheets read** |

**A flame-retardant PA12 doesn't solve it.** [HP's PA 12 FR](https://www.protolabs.com/media/ohwkj0ab/hp-data-sheet-pa12fr.pdf) is V-0 only from 2.5 thick, V-2 at 1.8 and HB at 1. Our wall is 1.2 and there's no room for more. Proposal: keep the material, and keep the coil off the wall with glass tape.

**The tape:** one layer of PTFE glass cloth ([3M 5451](https://www.3m.com/3M/en_US/p/d/b40068298/)), 0.14 thick, 260 °C. It lies on the wall and under the ledge, once all the way round, not round the coil: there it would cost 9 degrees of turning, here 2. **What holds it for good:** its ends overlap by 10 where the coil's moving end is tied to the cover, so that tie presses on them. The ledge keeps its upper edge from lifting, and the coil pushes it outward. Its glue on printed plastic is not tried: one day at 50 °C on a printed ring, then it must not lift. **Look at it after every fall,** and whenever the neck is open.

## Where the wire can rub

| Place | Rubs on | Held by |
|---|---|---|
| Edge of the plate's slot | metal | tape on the edge, silicone |
| Ends of the waist's slots | printed edge | silicone and tape |
| Coil, on the foot's wall and ledge | printed wall | glass tape on the wall, fixed end tied to the motor, moving end to the cover |
| Turn motor's plug wires | motor and cover, 0.3 to 0.7 of air | tied |
| Behind both motor plugs | the wire's own bend | not tried yet, needs the real plug |
| Nod motor's loop, notches in the arms | printed edge | tied, still to check with broken arm pieces |

Look at all of these after every fall and before power goes back on. The metal edge matters most: the plate is connected to nothing we rely on, but two wires worn through on it are a short.

## How warm the wire gets

By hand, from 50 °C to the 150 °C the jacket takes, cooling left out. 22 gauge is drawn. 20 gauge was tried on paper: the coil gets too thick and the head turns only ±55.

| Current | 22 gauge | 26 gauge (turn motor's own plug wires) |
|---|---|---|
| 5 A | 61 s | 9.5 s |
| 8 A | 24 s | 3.7 s |
| 13 A | 9 s | 1.4 s |

The right arm's port, which the neck would share, can't trip below 11.4 A without dropping the arm, and may be set to 12.8. **So that port protects neither these wires nor the contact.**

## The two limits: 0.5 Nm and 1.5 A

**A proposal, not settled.** Motor figures are from RobStride's [RS05 manual](https://raw.githubusercontent.com/RobStride/Product_Information/main/Product%20Literature/CAN2.0/RS05/RS05User%20Manual260713.pdf), 13 July 2026. The supply currents also use the winding resistance of the EL05 (2.72 Ω), **unconfirmed for the RS05.**

**Is 0.5 Nm enough?** Yes on paper. Head 0.69 kg, centre 40 above and 5 behind the axis:

| | Nm |
|---|---|
| Upright robot, 19 back / 20 down | 0.12 / 0.08 |
| Robot leaning 10 / 20 / 45 more | 0.165 / 0.20 / 0.26 |
| Worst possible position | 0.27 |
| Reaching 90 degrees/s in 0.1 s | 0.04 |
| **Needed at worst** | **0.31 of 0.5** |

Not in it: the motor's friction, the pull of the cables, and a hard step, which can briefly go over.

**Is 1.5 A the current in the wire?** No. `0x7018` limits the **phase** current in the motor. In the wire, both motors together:

| | 36 V | 48 V |
|---|---|---|
| Both at 0.5 Nm, held still / at 90 degrees/s | 0.07 / 0.12 A | less |
| Both at 1.5 A phase (about 1.0 Nm), held still / at 90 degrees/s | 0.28 / 0.38 A | 0.21 / 0.28 A |
| The same at the motor's full speed | 3.4 A | 2.5 A |
| **Limits lost,** both at 11 A phase, held still | **about 15 A** | **about 11.4 A** |

With working limits that is under the pin's 5.2 A everywhere, and under our 2 A at any speed the head uses. With lost limits it's far over both.

**In which mode do they work?**

| Limit | What the manual says |
|---|---|
| `0x700B` torque, 0 to 5.5 Nm | no mode named |
| `0x7018` phase current, 0 to 11 A | speed and position modes only |
| `0x7017` speed | position mode (CSP) only |
| Motor's default (operation) mode | its formula names none of the three |

**Proposal: run the neck in position mode (CSP).** There the speed and current limits are named. Whether `0x700B` works there has to be measured. All three are lost at power-off, so they get written and read back in both motors after every power-on, before anything moves.

**A motor that lost its limit** shows it in its own reported torque. Planned, not written: above 1.0 Nm for 0.2 s, or no reports at all, the port goes off. Three weak points:
- The power board doesn't hear the neck motors, the head's computer does. It has to pass it on. If it hangs, only its silence stops things.
- It's a program. A motor that reports wrongly gets past it. **It doesn't protect the wire.**
- Turning that port off also takes the right arm, and on the first robot opens the main breaker. Fine only while the robot hangs in its support.

## Open

- [ ] Resistance of the closed contact, and its warming at 2 A
- [ ] How finely the motor reads its supply voltage, then the threshold
- [ ] Which of the three limits act in position mode, on a real motor nobody is within reach of
- [ ] Real plug, its wires and the bend behind it
- [ ] Flame ratings of tape and wire jacket, creepage figure from the standard
- [x] Insulation round the pins of chest half and desk base, and the right depth, on paper (`chuk/PINS.md`)
- [x] The same for the two arm halves, on paper
- [ ] What protects the neck's wire once it leaves the bench supply. **Undecided**
