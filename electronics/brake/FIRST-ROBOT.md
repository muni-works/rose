# What is the simplest brake that's enough for the first robot?

**Draft for audit, brake, 2026-12-23.** For Cam, asked by the coordinator. The first robot only ever runs in its overhead support. By hand (`support.ts`), simulated or read from makers' pages. Nothing is measured, ordered or asked from a company. rose's and nerv's answers are still missing.

## In short
**One small brake channel on nerv, and a lab supply outside instead of the battery.** No brake board, no big capacitors, no battery and no open resistor plates in the chest. Today's board stays on paper until the robot walks freely. **Before that, one bench test decides everything: do the motors switch off at 60 V by themselves?**

## Why a brake at all
A motor that brakes sends energy back. Nothing takes it: the battery counts as 0 (hart, audit) and nerv's input diode blocks. From 48 V up to the motors' limit of 60 V, nerv's own capacitors take **0.02 to 0.07 J.** Arms and legs moving at only 1 rad/s hold 0.8 J. A calm sit stays below that, because the windings burn nearly everything, but a firm stop or a push may not. So without a brake the robot could switch off in the middle of ordinary movements.

## How much comes back in the support
| Case | Energy | Highest power |
|---|---:|---:|
| Calm sit (rose, simulated) | 0.4 J | 4 W |
| Every joint braking at once at 2 / 4 rad/s | 3 / 13 J | 45 / 180 W |
| The same at 7.6 rad/s, today's speed limit | 46 J | 655 W |
| Dropped into the strap while standing, 50 mm of slack | 10 J | **280 W** |
| Dropped in a moving squat, 10 mm of slack | 3.5 J | 130 W |
| Turned by hand, drives off, at 10 rad/s | the bus gets 15 V at most | harmless |
| Pushed by hand, drives on | rose is asked | under the rows above for the same speed |
| For comparison: real fall, what today's board is for | 170 J | 780 W |

Only the motors' windings are counted as loss, everything else would lower the figures. The strap drop leaves out the arms' motion. A heavier case is a drop into the second strap, which is 0.3 m longer: that already means the first one broke.

## The options
| | Brake in the chest | Bus at worst while it works | If it fails unnoticed |
|---|---|---|---|
| **0. No brake** | nothing | 60 V in under 1 ms at 180 W | that is the normal case |
| **1. Today's board** | 327 parts, 4 big capacitors, 4 plates, 2 plugs, 68 x 80 mm | about 56 V, up to 1,000 W | the other half goes on |
| **2. Small board of its own** | about 40 parts, 1 resistor, 1 plug | about 55 V, up to 355 W | bus goes to 60 V |
| **3. Small channel on nerv** | about 25 to 30 parts, 6 cm2 plus 1 capacitor, 1 resistor | about 55 V, up to 355 W | bus goes to 60 V |
| **4. Bought module inside** | ODrive 66 x 50 x 15 mm plus resistor | about 53 V | bus goes to 60 V. It stands only 58 |
| **5. Bought module outside, lab supply** | nothing but a cable | about 55 to 56 V with 5 m of cable | bus goes to 60 V. **Also when the cable comes off** |

Part counts, area and voltages of 2 and 3 are guesses until someone draws them.

**What happens at 60 V, the same for 0 and 2 to 5:** the motors should switch off, and then they send nothing back. The robot goes limp and hangs in the strap. The makers' manuals only say that they report a fault. If they don't switch off, nerv's bus goes to 64 to 94 V, and nerv's protection takes only about 0.6 J. **So test 2 in `BENCH.md` comes first, for every option except today's board.**

## Option 3 in detail
- **On at about 53.3 V, off at about 52.6.** That's above a full battery (50.4), so the same channel also works with a battery later. It has to stay under 57.
- **355 W, 6.6 A** with 8.2 ohm: a quarter more than the 280 W of the drop. At today's speed limit all joints at once would be too much. So the drives get a **limit of 4 rad/s** for the support. In a drop the strap's jerk can still turn a knee at up to 10 rad/s, that is in the 280 W. Arms moving at the same moment come on top and aren't counted: rose is asked.
- **Heat:** 10 J warm a closed 50 W aluminium resistor by less than 1 K, and the frame not noticeably. About 50 x 30 x 16 mm. It's insulated all round, so no mica, no steel cover, no film to touch.
- **Two switches in series: not needed.** One stuck on makes 355 W. A timer in hardware switches nerv's ports off after about 1 s (355 J), and a fuse of its own opens a few seconds later. Both have to be tested, and the resistor sits away from the battery's place.
- **Falls away:** the brake board, both plugs with cables and their contact checks, four big capacitors with wires and splash sheets, air coils, the hard-short trip, U20 and its program, the hot spot behind the battery's wires.
- **One fault is enough to be without a brake:** comparator, its supply or reference, switch, fuse, resistor or its wire. nerv tests the channel at every start with a short pulse. A fault after that stays hidden until the next start.
- **Acceptable in the support:** yes, if the motors switch off at 60 V, because then it ends in the strap. **Not acceptable for walking freely.**

## Lab supply instead of the battery (hart's idea)
- Good with every option: nothing in the chest that can burn for long, the stop and the current limit are where the person stands, 48 V leave more room than 50.4.
- **If the cable comes off in the middle of a movement,** a brake outside is gone too. The bus then passes 60 V after 0.07 J, so in 0.4 ms at 180 W or 7 ms at 10 W. **A brake inside, like option 3, keeps working.** That's why I prefer it to option 5. The robot then goes limp because it has no power.
- **maxon's DSR 70/30 outside is the way that needs no new electronics:** 53 or 54 V can be set, 475 W for a short time, about 397 euros, 180 x 103 x 26 mm. No tolerance stated. When too hot, it stops protecting. A good second choice, and useful on the bench.
- Open: how much current the robot needs, and the missing weight of the battery in the chest.

## audit's other questions
- **What can burn, how close to the battery?** Options 2 and 3: one closed resistor, 355 W for about 1 s. With the lab supply there is no battery. Option 1: up to 267 C on the rail behind the battery's wires.
- **Which limits, and who keeps them?** Power: the resistor, hardware. Slack: the strap, a person sets it. Speed: the motor drives' own setting, so a program. If it's broken, the bus reaches 60 V and the motors have to switch off.
- **Weakest part on the bus:** the motors, 60 V. ODrive's module 58 V, maxon's 70. nerv's parts are meant to stand 94 V, nerv is asked again.

## Checked and out
ODrive's Regen Clamp: right voltage (2.35 to 2.5 V above its input), but shown as sold out, only for 0 to 40 C around it, and it would sit in nerv's main current. Outside the robot it would fit. Pololu: up to 35 V. AMC SRST50: 50 V, below a full battery. Bigger capacitors alone: 10 J would need about 28,000 uF.

## Before free walking
All of today's board has to come back, with its tests. Its papers and audit's signatures stay as they are.
