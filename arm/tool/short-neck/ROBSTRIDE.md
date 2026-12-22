# Short neck with RobStride motors only
Cam: "we need to use all robstride motors", and short. **By hand and by boxes, from RobStride's own files and skul's check of the head. Nothing drawn, nothing ordered.**

**Short answer: RobStride works, and the neck can get shorter than 47 mm. At 40 mm visible the desk base stays about 30 mm high. The condition: hart allows the nod motor about 28 mm from the battery cell, and nogn can move some parts up by 15 mm.**

## Which motors are small enough
RS05 and EL05, both 46 mm across and 44 long. There's nothing smaller in their files. (RobStride on GitHub, `Product_Information`: RS sheet of 8 December, EL sheet of 22 September, 3D files.)

| | Across x long | Weight | Torque steady / peak | Voltage | Listed price |
|---|---|---:|---|---|---:|
| **RS05** | 46 x 44 mm | 243 g | 1.8 / 5.5 Nm | 15 to 60 V | 499 yuan |
| EL05 | 46 x 44 mm | 242 g | 1.8 / 6 Nm | 15 to 60 V | 299 yuan |
| RS00 | 57 x about 52 mm | 310 g | 5 / 14 Nm | 15 to 60 V | 598 yuan |

- RS05 has gears of machined steel, EL05 of pressed metal powder. **RS05 is the plan.** Cam's EL05 has the same outer size and fits for trying it out.
- An older RobStride page gives the RS05 191 g. I count with 243.
- The plug XT30 (2+2) sits on the side near the closed end. With its counterpart it reaches out to about 33 mm from the middle.
- No hole through the middle. Play, noise and how much side load the shaft takes aren't stated.

## Nod: the motor lies across in the head
Its body is held by the neck, the head hangs on its shaft on one side and on a bearing of its own on the other. skul: 46 x 44 mm fits, with 8 mm on each side.

| | **High: axis 17 mm above the head's floor** | **Low: axis 4 mm above it** |
|---|---|---|
| Motor's case to the cell | 28 mm | 41 mm |
| Winding to the cell, by hand | about 32 mm, **less than our 45** | 45 mm |
| Sticks out under the head | 6 mm | 19 mm |
| Needs | hart's yes, and nogn's parts 15 mm higher | nogn's parts not checked |
| Worst torque, fast nod and 3 g, of 5.5 Nm | 1.6 Nm | 2.1 Nm |

- **Torque is plenty.** The 2 g limit isn't needed for it any more.
- **Without power the head drops onto its soft stop,** the chin at about 0.2 m/s by hand, without friction. RobStride's manual names a guard against that after switching off, but the chapter is missing.
- Open: whether the fan still gets enough air, with 4 mm below and 3 above it (skul).

## Turn: best two versions
**A: the turn motor comes off with the head.** It stands upright, lower part inside the lock, upper part in the neck. **What the neck gets shorter, the base gets higher:**

| Visible neck | Base, axis high | Base, axis low |
|---:|---:|---:|
| 33 mm | 37 mm | 50 mm |
| 36 mm | 34 mm | 47 mm |
| **40 mm** | **30 mm** | **43 mm** |
| 47 mm | 23 mm | 36 mm |

The shortest that still clears chin and chest is about 23 mm visible (skul), with a base of 47. Two slim motors for comparison: 47 mm visible, base 29.

**B: the turn motor stays under the lock,** in the torso and in each base.

| | **A, 40 mm visible, axis high** | **B, about 23 to 33 mm visible** |
|---|---|---|
| Desk base | **30 mm** | 78 mm, or about 50 with the motor beside it and a pair of gears |
| Depth below the plate's top | 41 mm, set by the catch ring as drawn | 75 mm |
| Motors | 2 per head | 1 per head, 1 per robot, 1 per base |
| Head's weight with neck | about 1.6 kg | about 1.35 kg |
| Neck's shape | round, about 52 mm | could be slimmer |
| Lock, bearing | stand still, as drawn | lock turns with the head, bearing goes below it |
| Hole in plate and skin | 77 mm, to check again | about 83 mm, weakens the plate |
| Catch ring at 4.6 m/s | leans about 13 degrees instead of 11, air has to be checked again | same weight on it, sits deeper |
| Latch and bolt | as drawn | latch turns along |
| Behind the pads | both motors | only the nod motor |

- **A's open point is the turn motor's plug.** At 40 mm visible it sits right at the height of the lugs. It could go inside one wide lug, with the wires turned down flat. Not drawn, so not proven.
- **B's open point is room in the torso,** right above nerv and the battery.
- **Dropped:** both motors above the chest (about 80 mm visible), nod motor beside the axis with a belt or link (skul: at most 34 mm across fits there).

**My pick: A at 40 mm visible.** Shorter than the neck Cam chose, base as slim as planned, base without a motor. If hart says no to 28 mm: A at 40 mm with a base of 43.

## Goes along
- **Two switches that feel the neck, for hart's battery:** in the head's half, at two different lugs. Small pins, sunk by 1 mm behind a rubber skin. Bumps on the torso's half and on the base press them only once the head is locked. Place still to be drawn.
- **24 V converter and driver board are gone.** Port 6 feeds the motors directly.
- **Highest current:** about 1.1 A at 48 V for the nod at 3 Nm and full speed, about 0.2 A for the turn at 1 Nm. Both together stay under 2 A if we limit torque like that.
- **A switch in front of the motors in the head is needed again,** because they feed back while braking.

## Who has to say what
hart: 28 mm to the cell with steel floor, current limit and temperature switch. nogn: parts 15 mm higher. rose: 13 degrees of lean and 1.6 kg. Cam: visible height against base height. Noise: Cam's EL05 could be listened to on the bench.
