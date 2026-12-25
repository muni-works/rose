# Short neck with RobStride motors only
> **This neck does NOT meet the finger requirement yet** (coordinator, audit, 22 December 2026). How the neck looks and how far it stands out isn't decided. Cam doesn't want the ribbed soft cover, skul is drawing smooth necks. **The lock is the same for all of them. Stem, clamp ring, stop bars and guard will change with skul's shape.** The first robot is for adults only, on the bench and under the overhead support. Children near it: not allowed.

Cam: "we need to use all robstride motors", and short. **By hand and by boxes, from RobStride's own files and skul's check of the head. The lock is drawn, the head isn't. Nothing ordered.**

**Short answer: RobStride works at 47 or 55 mm visible, both with a desk base of 56 mm. The base is that high because the turn motor sits deep, so only a slim stem is left under the head. The condition: hart allows the nod motor about 28 mm from the battery cell. nogn can move its parts up by 15 mm, by boxes.**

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
- **Without power the head hangs up to about 14 degrees from level, then drops onto its stop** in about 0.4 s, the crown at 0.3 m/s, 0.5 without friction. By hand. That's why it gets a friction ring, see "Nod: what keeps people safe".
- Open: whether the fan still gets enough air, with 4 mm below and 3 above it (skul).

## Turn: best two versions
**A: the turn motor comes off with the head.** It stands upright, lower part inside the lock, upper part in the neck. **What the neck gets shorter, the base gets higher. This table is for the earlier version with the turn motor higher up. With it 26 mm deeper the base is 56 at 47 mm visible:**

| Visible neck | Base, axis high | Base, axis low |
|---:|---:|---:|
| 33 mm | 44 mm | 50 mm |
| 40 mm | 37 mm | 43 mm |
| 43 mm | 34 mm | 40 mm |
| **47 mm** | **30 mm** | **36 mm** |

- With the axis high, the head's underside then keeps about 8 mm to the turn motor's end and 5 mm to the cap on it, fully nodded down. By hand.
- **Head to chest, smallest over nod and turn (skul, by boxes):** 14 mm at 33 visible, 21 at 40, **28 at 47**, with rose's newest chest. 25 are wanted, so 33 and 40 aren't finger-safe. An arm raised straight up stays more than 40 mm away.
- **Under the chin a finger can get caught at every height,** and with this shape a skirt doesn't help. That's why the motor went deeper.
- Two slim motors for comparison: 47 mm visible, base 29.

**B: the turn motor stays under the lock,** in the torso and in each base.

| | **A, 47 mm visible, axis high, before the motor went deeper** | **B, about 23 to 33 mm visible** |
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

- **A's plug no longer fits,** see "Turn motor 26 mm deeper".
- **B's open point is room in the torso,** right above nerv and the battery.
- **Dropped:** both motors above the chest (about 80 mm visible), nod motor beside the axis with a belt or link (skul: at most 34 mm across fits there).

**A was the pick.** Under the chin it wasn't finger-safe, so the turn motor went deeper:

## Turn motor 26 mm deeper: as drawn now
- **What it gives:** under the head only a slim stem is left, 20 mm across, so there's room to keep fingers out. How, is open: skul proposes a stiff barrel on the head and a curved shield on the stem.
- **Base 56 mm,** at 47 and at 55 mm visible. At 55 the stem gets 8 mm longer and the motor stays where it is. An earlier note said 54, but the lid above the motor has to be 3 to 3.5 mm thick for the 65 Nm of a hard fall. At 1.3 mm it would break.
- **Lock:** the motor hangs through its middle. Lip r 30.7 to 35.7, flange r 32.4. **Holes: 80 mm in the plate, 82 in the skin.** Below the plate's top the motor with its contacts goes 52 mm deep, the bolt's coil 64.
- **Air to the shoulder motors in a hard fall:** 7.4 mm at the flange, by rose's outline. 5 are needed.
- **Stem in a hard fall, by hand:** about 140 MPa at 47 mm visible, 155 at 55. 17-4PH takes about 1,000. At 55 lid and lock get about 10 % more load, still to be checked.
- **UNPROVEN: the turn motor's connection.** The usual plug reaches out to about 33 mm and there's room to about 24. Angled XT30 (2+2) cables exist, their height isn't known. Drawn is a flat strip, marked as unproven. Cam's EL05 gets measured for it: how far the plug stands out, how deep and wide the socket is, how deep its pins sit.

## Nod: what keeps people safe
**Nothing here is built or measured. Figures by hand.** The nod is locked by default (coordinator, hart), and stays locked near people until [`head/NOD-PEAK-TEST.md`](https://github.com/muni-works/rose/blob/claude/nod-peak-test/head/NOD-PEAK-TEST.md) has passed on real parts. **No more force sums on paper until then** (coordinator).

**Friction ring at the nod axis, always on. UNPROVEN, so nothing may count on it yet**
- On the head's side of the clutch, on the right, 3 mm thick, with a hole of about 17 mm for the speed sensor.
- **Never under 0.4 Nm,** below that it has failed. At most 0.7, because of the battery's 7 W on average (hart). 0.6 new and 0.5 at service are placeholders until there's a wear test, which comes before the first use near people.
- Body upright, the head's weight pulls with 0.29 Nm at most, so it would stay where it is without power. **Leaning far over it's up to 0.54, there the ring may not hold.** So nobody may be within reach of the head in those poses.
- Measured with the motor uncoupled when it's built in and at every service, both directions, several positions, the lowest value counts. The motor has to come off without opening the ring.
- Oil has to be kept out by design (hart): closed chamber, only sealed or dry bearings beside it.
- Nodding at most half of the time and at most 5 s in one go.
- No rigid pin, because then a caught finger couldn't get out.

**The nod motor's supply is off by default,** in hardware. A person switches it on.

**Too much speed cuts the motor off in hardware** (nerv and gryp, not ready to draw)
- **Working figures (coordinator): normal nodding at 60 degrees per second, cut-off at 70, never above 80.** The sums below still count with 110.
- Its own sensor at the nod axis, head against neck. The kind is open: inductive first, optical second, not magnetic, because the motor's magnets are about 10 mm away. The bearing must have no play: 0.05 mm looks like 0.5 degrees, as much as the head turns in the 5 ms it has.
- After the trip the head still gets faster for 5 ms: up to about 249 degrees per second and 26 N on a finger with a clutch at 2.5 Nm. **With a stuck clutch about 390 degrees per second and 65 N on average. Not accepted: the peak has to stay under 40 N, so on paper the average under 20** (coordinator, audit).
- **Current limit in front of the nod motor (hart, nogn, nerv, gryp): 39 W must pass, at 45 W it switches off within 0.3 ms and stays off.** Counted as power, because the battery's voltage changes. The program never asks for more than 38 W, so the clutch check goes up to 2.2 Nm and a jolt gets at most 1.5 Nm. Full torque would take 140 W or more. By hand, average over 2 mm: about 18 N just under a limit like that if the speed cut-off acts within 3 ms, 32 N at 5 ms.
- **NOT met: a motor that presses slowly with a stuck clutch.** Just under 45 W it gives about 3.2 Nm, more than 55 N at 55 mm from the axis, and neither limit trips at once. A healthy clutch at 2.5 Nm gives 45 N there. **So nobody may be within reach of a powered nod, at the desk either** (audit). For the new shape: fingers can't get closer to the axis than about 80 mm, or the torque has to come down.

**Clutch check, proposal**
1. Body upright. The head moves slowly to a hard end. Audit suggests the front one, away from the hands that just let go of the buttons, once the gaps at chin and bars are covered. The rear one would need a gap big enough for a hand. If it takes more than 0.5 Nm extra or gets slower, something is in the way: back off, locked. That's about 9 N at 55 mm from the axis. Near the axis it's still 22 to 28 N, so those spots need the cover first.
2. On the way the cut-off gets tested at 30 degrees per second with its threshold lowered.
3. Only once the sensor shows the angle of the steel stop does the torque go up until the clutch slips, to 2.2 Nm at most. The gap doesn't get smaller then.
- A reading over 2.1 Nm counts as failed. A failure is stored and a person clears it.

**Falling head without ring and gears:** about 0.5 J, more than a cover takes (hart). Idea: a contact that's closed without power shorts the nod motor's supply. By hand the head then sinks at about 4 rad/s with 52 mJ. Through 4 ohm it would be about 8 rad/s and 175 mJ, too fast. The contact may only close once both switches in the head are open. Not known whether the motor's electronics allow it. The manuals of RS00 and RS10P describe damping when turned fast without power, in the RS05's that chapter is empty.

**Closer than 27 mm to the axis** the heavy head presses with more than 20 N even at rest, so no finger may get in there at all, also when pushed (coordinator). Something stiff has to close it, not a soft cover.

**To measure on the first RS05, before the circuits are drawn (nogn):** capacitance at its supply, what its electronics draw at 36 to 58 V standing still, how fast the torque ends below 12 V, and voltage and torque when turned by hand, open and through 1 and 4 ohm.

**To measure on the first neck:** ring (new, worn, oily), clutch, peak force on a finger in every gap, rear gap, the motor's input capacitance and how fast it stops below 12 V, jolts while walking.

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
Cam: how the neck looks and how tall it is. EL05's socket and the braking try are on the bench list. skul: neck, guard, room for ring and sensor. nerv: cut-off. audit: whether all that is enough. Noise: Cam's EL05 could be listened to on the bench.
