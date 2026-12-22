# Short neck with RobStride motors only
> **As drawn, this neck does NOT meet the finger requirement** (coordinator, audit, 22 December 2026). Under the chin a finger can get squeezed. The next version has the turn motor 24 mm deeper, see "Next version" below.

Cam: "we need to use all robstride motors", and short. **By hand and by boxes, from RobStride's own files and skul's check of the head. The lock is drawn, the head isn't. Nothing ordered.**

**Short answer: RobStride works at 47 mm visible with a desk base of about 30 mm. That's about what Cam picked before. Shorter is possible, but every millimetre goes onto the base. The condition: hart allows the nod motor about 28 mm from the battery cell. nogn can move its parts up by 15 mm, by boxes.**

**Corrected:** an earlier version said 40 mm visible with a 30 mm base. There the head would hit the neck when nodding down.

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
| Winding to the cell, by hand | about 32 mm, less than our 45. hart and audit agreed on paper, only for this motor in this place | 45 mm |
| Sticks out under the head | 6 mm | 19 mm |
| Needs | hart's yes, and nogn's parts 15 mm higher | nogn's parts not checked |
| Worst torque, fast nod and 3 g, of 5.5 Nm | about 2.2 Nm with a head of 1.5 kg | not recalculated |

- **Torque is plenty.** I limit it to 2 Nm, above that the head gives way for a moment.
- **Without power the head hangs up to about 14 degrees from level, then drops onto its stop** in about 0.4 s, the crown at 0.3 m/s, 0.5 without friction. By hand. That's why it gets a friction ring, see "Next version". RobStride's manual names a guard against dropping after switching off, but the chapter is missing.
- Open: whether the fan still gets enough air, with 4 mm below and 3 above it (skul).

## Turn: best two versions
**A: the turn motor comes off with the head.** It stands upright, lower part inside the lock, upper part in the neck. **What the neck gets shorter, the base gets higher:**

| Visible neck | Base, axis high | Base, axis low |
|---:|---:|---:|
| 33 mm | 44 mm | 50 mm |
| 40 mm | 37 mm | 43 mm |
| 43 mm | 34 mm | 40 mm |
| **47 mm** | **30 mm** | **36 mm** |

- With the axis high, the head's underside then keeps about 8 mm to the turn motor's end and 5 mm to the cap on it, fully nodded down. By hand.
- **Head to chest, smallest over nod and turn (skul, by boxes):** 14 mm at 33 visible, 21 at 40, **28 at 47**, with rose's newest chest. 25 are wanted, so 33 and 40 aren't finger-safe. An arm raised straight up stays more than 40 mm away.
- **Under the chin a finger can get caught at every height,** and with this shape a skirt doesn't help, see "Next version".
- Two slim motors for comparison: 47 mm visible, base 29.

**B: the turn motor stays under the lock,** in the torso and in each base.

| | **A, 47 mm visible, axis high: as drawn** | **B, about 23 to 33 mm visible** |
|---|---|---|
| Desk base | **30 mm** | 78 mm, or about 50 with the motor beside it and a pair of gears |
| Depth below the plate's top | 42 mm, set by the catch ring as drawn | 71 mm, only with the plate 25 mm higher (rose) |
| Motors | 2 per head | 1 per head, 1 per robot, 1 per base |
| Weight above the lock | 1.9 kg to size it for (head 1.5, skul), about 1.56 expected | about 0.3 kg less |
| Neck's shape | round, about 50 mm, steps in above the motor | could be slimmer |
| Lock, bearing | stand still, as drawn | lock turns with the head, bearing goes below it |
| Hole in plate and skin | 78 mm in the plate, 80 in the skin | about 83 mm, weakens the plate |
| Catch ring at 4.6 m/s | leans about 15 degrees. Neck plate at +110 assumed, so the shoulder motors sit lower | same weight on it, sits deeper |
| Latch and bolt | as drawn | latch turns along |
| Behind the pads | both motors | only the nod motor |

- **A's plug fits on paper:** it sits in the wide gap between two lugs, see the drawing. It needs wires that leave it flat, within 33 mm of the middle. Still to be tried on a real motor.
- **B's open point is room in the torso,** right above nerv and the battery.
- **Dropped:** both motors above the chest (about 80 mm visible), nod motor beside the axis with a belt or link (skul: at most 34 mm across fits there).

**A at 47 mm visible was the pick,** finger-safe to the chest, with a slim base. Under the chin it isn't finger-safe, so it changes:

## Next version: turn motor 24 mm deeper
**The coordinator's choice if it fits. Outlines only, not drawn. Cam still has to see it, because the desk base gets 54 mm high instead of 30.**
- **What it gives:** under the head only a slim stem is left, 20 mm across, so a skirt finds room there (skul draws it). The stem holds: about 140 MPa in the hard fall, 17-4PH takes about 1,000.
- **Lock:** the motor hangs through its middle. Lip r 30.7 to 35.7, so 5 mm bigger across, flange r 32.4. Lock and ring go 43 mm below the plate's top, the motor with the contacts about 50. Holes in plate and skin stay.
- **Not settled: air to the shoulder motors in a hard fall.** 4.0 mm with rose's present place, 5 are needed. It works with them 1 to 2 mm further out or 4 mm lower.
- **Nod locked by default** (coordinator, hart), because a child may be in the room. Proposal:
  - **A friction ring at the nod axis that's always on,** on the head's side of the clutch, at least 0.4 Nm. The head's weight pulls with 0.29 at most, so it stays where it is without power. A caught finger comes free by pushing the head, about 13 N at the crown at most.
  - **The nod motor's supply is off by default,** in hardware. How a person enables it is open.
  - No rigid pin, because then a caught finger couldn't get out.
  - Checked at every start: head at 30 degrees down, supply off, it must not move. In service with a spring scale.
  - Body leaning far over: 0.53 Nm of pull, so the head can still sag there.
- **Highest nod speed, proposal:** 110 degrees per second with people near (30 degrees in about half a second, 10 mJ in the head), 225 only with nobody in reach.

## Goes along
- **Two switches that feel the neck, for hart's battery:** in the head's half, in two different gaps between the lugs, 13 x 5 x 6 mm each. The side of a claw presses them only once the head is locked. Each needs a rubber skin and a guard against fingers.
- **24 V converter and driver board are gone.** Port 6 feeds the motors directly.
- **Current, corrected. The 1.1 A at 48 V for the nod motor that stood here no longer counts.** If you used it, use this. By hand from the winding's 2.72 ohm line to line (RobStride's RS sheet of 8 December, page 27). Winding at 125 °C and 10 % high, cold about a third less. Not measured, the motor's electronics not included:

| Nod motor | Torque | Power | At 48 V |
|---|---:|---:|---:|
| Holding, body upright / leaning far | 0.29 / 0.53 Nm | 0.6 / 2.0 W | 0.01 / 0.04 A |
| Fast nod, 0.25 s | 0.40 Nm | 3.1 W | 0.07 A |
| Nod with a 3 g jolt, 0.3 s | 2 Nm, limited | 34 W | 0.7 A |
| Stuck at the 2 Nm limit | 2 Nm | 28 W | 0.6 A |
| Stuck and the limit in the program fails | 5.5 Nm | about 210 W | about 4.5 A |

- hart, nogn and nerv got figures about 15 % higher, from before I found the resistance. They're on the safe side.
- Turn motor at 1 Nm about 0.15 A. Both stuck at 2 Nm each: 1.2 A.
- **The torque limit is a program.** So the protection has to be hardware: hart's limit for the nod motor, nogn's 2 A for both.
- **Finger under the chin:** 2 Nm are about 67 N at 30 mm from the axis. **The program can't be the protection there either.** Required (coordinator, audit): at least 25 mm free everywhere a finger gets in, up to both hard stops, or a skirt that never pushes back with more than 20 N. **Not met yet:** under the chin there's no room for 25 mm, so the skirt has to do it. At the rear stop, now at 22.5 degrees, 28.4 mm minus up to 3.3 of tolerances leave 25.1, with hardly any reserve. **skul: a skirt under the chin gets pressed flat, so it doesn't work there as drawn.**
- **No clutch can give 20 N at the chin.** Just holding the head with the body leaning takes 0.65 Nm, 22 N at 30 mm.
- **At the crown** 2.5 Nm are 25 to 27 N, over the 20 for children. Open.
- **Slipping clutch between motor and head, set to 1.8 Nm** (coordinator). Not drawn. It comes on top and doesn't replace the free space.
  - Healthy, lowest to highest about 1.3 to 2.5 Nm, a guess without a source. So everything about fingers is judged at 2.5 Nm until it's measured (hart): new, worn, cold, warm, and after standing still for a long time.
  - Magnetic ones are out for now (audit): bought ones with 2 Nm are 60 to 84 mm across and there's room for 40 x 14 mm. One of our own would still reach about 2.1 Nm, can seize too, and jumps by 45 degrees when it slips.
  - **A stuck one lets the motor's full 5.5 Nm through, about 180 N at 30 mm.**
  - So it checks itself: the motor pushes the head against its rear hard end until it slips. Too strong or too weak counts as failed, nodding then stays off until a person clears it. Only with nobody near. The motor's current shows the torque only to about +-20 %, so a spring scale at the crown is the check in service.
  - To measure: lowest and highest slipping torque, new, worn, cold, warm, after slipping until it's hot, after a long standstill, and in several positions.
  - The head needs an angle sensor on its own side of the clutch. After a slip it goes back slowly.
- **Voltage:** both motors hang on port 6, the motor side (`VBUS48`), see [`electronics/BUS_VOLTAGE.md`](https://github.com/muni-works/rose/blob/main/electronics/BUS_VOLTAGE.md). RobStride lists them for 15 to 60 V. With the brake board working they stay inside that. **With it dead that net reaches 64 to 94 V without a guaranteed end, and that's outside what they're listed for.** What happens to them then isn't known, brake is planning a test at 60 V.
- **A switch in front of the motors in the head is needed again,** because they feed back while braking.

## Who has to say what
rose: shoulder motors 1 to 2 mm further out or 4 mm lower. skul: skirt, room for the friction ring. Cam: visible height against base height, 54 mm base. Noise: Cam's EL05 could be listened to on the bench.
