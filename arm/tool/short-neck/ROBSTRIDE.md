# Short neck with RobStride motors only
Cam: "we need to use all robstride motors", and short. **By hand and from RobStride's own files. Nothing drawn, nothing ordered. skul still has to check the head.**

**Short answer: RobStride works, and by hand the neck can even get shorter than 47 mm. The price is depth below it, in the torso and above all in the desk base.**

## Which motors are small enough
RS05 and EL05, both 46 mm across and 44 long. There's nothing smaller in their December 2026 files. (RobStride on GitHub, `Product_Information`: RS sheet of 8 December, EL sheet of 22 September, 3D files.)

| | Across x long | Weight | Torque steady / peak | Voltage | Listed price |
|---|---|---:|---|---|---:|
| **RS05** | 46 x 44 mm | 243 g | 1.8 / 5.5 Nm | 15 to 60 V | 499 yuan |
| EL05 | 46 x 44 mm | 242 g | 1.8 / 6 Nm | 15 to 60 V | 299 yuan |
| RS00 | 57 x about 52 mm | 310 g | 5 / 14 Nm | 15 to 60 V | 598 yuan |

- RS05 has gears of machined steel, EL05 of pressed metal powder. **RS05 is the plan, the EL05 Cam has fits the same place for trying it out.**
- An older RobStride page gives the RS05 191 g. I count with 243.
- Plug XT30 (2+2) on the side near the closed end. With its counterpart it reaches out to about 33 mm from the middle.
- Neither has a hole through the middle, play and noise aren't stated.

## The nod is the same in both versions
**The motor lies across on top of the neck, half sunk into the head.** Its body is fixed to the neck, the head hangs on its shaft and on a bearing at the other end. Nod axis 5 mm below the head's floor.

- **Why not fully inside the head:** then the winding would be about 13 mm from the cell, and we need 45. At 5 mm below the floor it's just 45.
- **Torque is plenty:** 0.46 Nm holding with the body leaning 45 degrees, 2.5 in the worst mix of fast nod and 3 g. The motor gives 1.8 and 5.5. The 2 g limit isn't needed for torque any more.
- **Heat:** about 0.2 W upright, 1 W leaning.
- **Without power the head drops onto its soft stop,** the chin at about 0.25 m/s by hand, without friction. The slim motors would have let it sink. RobStride's manual mentions a guard against that after switching off, but the chapter is missing.
- **Shape:** a cylinder about 51 mm across and 56 wide lies between head and chest, its upper half in the head. The floor's opening gets about 60 mm wide.

## Best two versions
| | **A: turn motor through the lock** | **B: turn motor under the lock** |
|---|---|---|
| Turn motor | comes off with the head, sunk into torso or base | stays in torso and base |
| **Visible neck** | **32 to 47 mm, we choose** | **32 mm** |
| Desk base, height | 60 mm at 32 visible, 52 at 40, **45 at 47** | 78 mm, or about 50 with the motor beside it and a pair of gears |
| Depth below the plate's top | 57, 49, 42 mm | 75 mm |
| Motors needed | 2 per head | 1 per head, 1 per robot, 1 per base |
| Head's weight with neck | about 1.6 kg | about 1.35 kg |
| Lock | stands still, as drawn | turns with the head |
| Neck bearing | in the head's half, as drawn | moves under the lock, into the torso |
| Hole in plate and skin | 77 mm, to check again | about 83 mm, weakens the plate |
| Catch ring | same principle, leans about 13 degrees instead of 11 | same principle, sits deeper |
| Latch and bolt | as drawn | latch turns along, so it's only at the back when the head looks ahead |
| Capacitors behind the pads | both motors | only the nod motor |
| Winding to the cell | 45 mm | 45 mm |

- **In A visible neck and base height always add up to 92 mm.** Every millimetre less on top is one more below.
- For comparison, the two slim motors: 47 mm visible, base 29, depth 41, 1.3 kg.
- **A's biggest problem is the turn motor's plug.** It sticks out further than the lock's opening. It only works if the wires are soldered on flat, under one of the lugs, and lip and inner tube get room there. Not drawn, so not proven.
- **B's biggest problem is room in the torso:** 75 mm deep, right above nerv and the battery.

**Dropped:** turn motor standing in the neck under the nod motor (about 90 mm visible). RS00 (57 mm across). Nod motor beside or behind the axis with a belt or link: open until skul has checked the head, it would only help if the motor gets further from the cell.

**My pick: A at about 40 mm visible.** Shorter than today's 47, base 52 mm high, one kind of base without a motor. If the plug can't be solved, B.

## Goes along in both
- **Two switches that feel the neck, for hart's battery:** in the head's half, at two different lugs, small pins sunk by 1 mm behind a rubber skin. Bumps on the torso's half and the base press them only once the head is locked. In B there's room in the head's half. In A it's tight beside the motor, perhaps 3 mm more depth.
- **24 V converter and driver board are gone.** Port 6 feeds the motors directly, both are rated for up to 60 V.
- **Highest current:** about 1.1 A at 48 V for the nod at 3 Nm and full nod speed, about 0.2 A for the turn at 1 Nm. Both together stay under 2 A if we limit the torque like that.
- **A switch in front of the motors in the head is needed again,** because they feed back while braking.

## Open
skul: opening, floor and cell with the lying motor. rose: which depth is free, 42 to 75 mm. Input capacitance of a real motor. Noise: the EL05 Cam already has could be listened to on the bench.
