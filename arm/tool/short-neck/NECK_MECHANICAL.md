# Turning and nodding next to people without a motor board
23 December 2026, gryp. **On paper only: calculated with `neck_force.mjs`, nothing drawn, measured or ordered.** For the coordinator, audit and skul.

**Short answer: clutches, springs, gaps and soft edges alone can't do it. With oil dampers they can on paper, but the head gets slow.**

## Why a clutch isn't enough
A slipping clutch limits how hard the motor pushes, not how fast the head gets. If the program hangs, the head speeds up over its whole travel and its momentum hits the finger.

| Program hung, motor at full power | Nod, finger at 31 mm | Turning, at 55 mm |
|---|---:|---:|
| Clutch alone (0.36 and 0.42 Nm) | **214 N** | **465 N** |
| Clutch and damper, warm oil | 17 to 30 N | 16 to 30 N |
| Damper, but the clutch stuck (5.5 Nm) | **over 180 N** | **over 140 N** |

A damper is thick silicone oil in a narrow gap between neck and head. It hardly brakes a slow head and brakes a fast one hard. It works without power, program or voltage limit, so the same at 20 V and 48 V.

## Two options

| | **1: two clutches, two oil chambers** (my recommendation) | **2: one clutch, one oil chamber** |
|---|---|---|
| Per axis | A second clutch inside the first one's disc, set to 0.70 Nm at most. Two sealed oil chambers, each one enough | One of each |
| Worst force, all parts whole | 17 N nod, 16 N turning | 30 N both |
| **One part failed, program hung as well** | **32 N nod, 30 N turning** | **over 180 N** |
| Nod speed at 25 °C / 10 °C | about 5 / 4°/s | about 10 / 7°/s |
| Turning speed at 25 °C / 10 °C | about 7 / 5°/s | about 13 / 10°/s |
| From the middle to the side, 90° | about 13 s | about 7 s |

- **Option 2 only holds while clutch and damper are both fine.** Today's rule asks for more. The motor's own torque limit doesn't close that gap: at 0.6 Nm, 0.15 too high, a finger still gets 54 to 60 N.
- **Angles stay:** nod about 38°, turning 95° to each side.
- **Holding itself up stays:** the springs do that, also without power. The oil makes a tipping head slower.
- **Moving the head by hand** gets stiff if someone does it quickly.
- **Outside:** nothing changes for turning, by today's sizes. For the nod the left side needs about 4 to 5 mm of room above the axis. If that isn't there, skul has to look at it first.

## Power, without any board
- **Desk:** the charger's 20 V go straight to the motors, through their own pair of contacts in the lock. The base stays just wires. The motors are listed for 15 to 60 V.
- **Robot:** the 48 V of port 6 go straight to the motors.
- **A plain fuse** in each motor's wire. It protects the wires, not fingers.
- **A hung motor heats its slipping clutch** with up to 21 W at 48 V and 9 W at 20 V. So each clutch needs a thermal cut-out in the motor's wire, a small part without electronics.

## Stopping
- **The latch can still stop both motors:** its switch sits directly in the motors' plus wire. No board, and the computer stays on.
  - The tiny switches I just drew can't take that current. It needs one for about 3 A, and none is chosen yet. It was meant to be 13 x 5 x 5.7 mm at most, common ones are a bit bigger.
  - **Time until there's no torque:** about 0.02 s on the desk, but about 0.3 s on the robot from the motors' capacitors (guessed). The rule says 0.1 s. On the robot nerv would have to cut port 6 as well.
  - After letting go, only the program keeps the 20 seconds and the signal. If it's hung, the head moves again at once, but no harder than in the table.
- **Pulling the plug** stops everything, the computer too.

## What isn't met or known
1. **A hung program keeps pushing** with about 13 N nodding and 8 N turning until someone presses the latch. With the first clutch stuck it's up to 24 N. The rule says 15 N at most and gone after 0.5 s. **audit has to decide.**
2. **Everything hangs on the oil.** It's about twice as thin at 60 °C, and it also gets thinner when moved fast. I've counted that for 100,000 cSt, but turning needs about 370,000 at the drawn size, and thicker oil thins sooner. **It can miss the figures.**
3. **Leaking oil:** without any oil it's 214 and 465 N. Each start has to check that the motor needs as much torque as usual. A program does that, so it's a check, not a protection.
4. **The second clutch and the oil chambers aren't drawn.** I think they fit, for the nod it's tight.
5. **Guessed:** head's inertia 0.0056 kg m2, finger 75 N per mm. With 1.5 times the inertia and one chamber empty it's 37 N.

**First test, before anything is drawn finished:** one oil ring for turning, without motor and without people: torque at 5 to 100°/s, at 10, 25 and 60 °C, and after a week at rest. Fits on the bench list, nothing has to be bought before the coordinator's yes.
