# lymb mini, 383 mm arm: software limits

Decided by the coordinator, 2026-12-24. Calculated from the drawn metal, covers and the agreed chest. Not measured, not tested. **The limits stay as they are with the shorter forearm** (2026-12-25), only the torques changed. **Replaces all earlier J2 numbers.** -3, -2.5, -172.5, -179 and -189 from older notes don't count any more.

**For now no arm goes above 60 degrees, in any direction, on any robot, neither powered nor lifted by hand and let go** (coordinator, 2026-12-24). Parts 4 and 5 don't hold J1's full stop yet ([table](SHEET.md#every-part-against-every-stop)). **60 only holds while the robot hangs upright, less than 10 degrees of lean** ([why](../../../body/STOPS.md#before-the-hoist-sessions)). The larger ranges below are what the drawn metal allows, not what's released.

## Which way J2 counts

**More negative = further out.** The arm seen from the front, the body on the left:

```
                 -190  straight up, end of travel
                   |     (arc touches at -190.5)
                   |
   body            |
   ______          |
  |      |         |
  |      |--- J1 --O- - - - - - -  -90  along J1's axis,
  |      |         |\                   out and 10 deg down
  |      |         | \
  |______|         |  \
                   |   -15.5  end of fast movement
                   |-12.5  the arm stands here, the arc touches
                 -10  plumb: BEHIND the arc's touch, can't be reached
                0  solid step closed, 10 deg inward of plumb: only in a hard fall
```

Not to scale. A number closer to zero than -12.5 is never a valid limit: it lies behind the soft arc's touch.

## J2

| J2 (deg) | |
|---|---|
| -12.5 to -15.5 | slow only, at most 10 deg/s and at most 5 N·m |
| -15.5 to -187 | normal |
| -187 to -190 | slow only, same numbers |

- The program slows J2 down so it enters a slow zone with at most 10 deg/s. **That has to be in before J2 is powered for the first time.**
- When J2 is in the lower slow zone and another arm joint or the body moves fast, J2 goes out to -15.5 first. Arm swing must not knock on the arc.
- **The program has to notice a stuck J2.** A program rule: it protects the arcs only while the program runs. Wording agreed with nerv on paper, not written. **Test it without load first, then with a dead weight.** Stuck is when this lasts longer than 0.2 s:
  1. **Between the slow zones:** the target is moving or has moved within the last second, it's more than 3 degrees from the measured angle, and J2 has moved less than 0.5 degrees towards it, whatever the torque. A torque threshold wouldn't work here: lifting 0.35 kg level leaves only 2.7 of the 8.5 N·m, so it would never trip. The arm's weight is always sent along as torque, so a healthy arm shouldn't lag 3 degrees without moving. If the bench shows that it does when starting up, the 3 degrees get raised. Then J2 **holds where the arm is:** target = measured angle, extra torque = only the calculated weight, not the last measured torque, so it doesn't keep pushing against whatever or whoever is in the way.
  2. **Lower slow zone:** torque over 5 N·m. Then J2's torque is **cut.** The hanging arm drops 3 degrees at most. J2 stays off until someone has looked at the arcs.
  3. **Upper slow zone:** torque over 5 N·m. Then J2 **holds** as in 1, with 5 N·m at most. **Never cut there: a raised arm would fall all the way.**
  - **Holding ends** (coordinator, 2026-12-24): after it the arm is lowered slowly or gets a normal Stop, within the time and temperature limits [below](#j2s-torque).
- **Every push on an arc leaves a trace,** counted with the weakest sheet: 5 N·m about 0.5 degrees, a motor stuck at its full 17 N·m about 1.3. Above 1.5 both arcs get swapped, [how to see it](SHEET.md#j2s-stop-two-soft-arcs).
- **Upper end:** the arc touches at -190.5, but the shoulder cover meets the chest at -191.5 (J1 60 to 100) to -192.5 (J1 0). So 3 degrees past vertical doesn't fit, and the arc can't give much there before the covers press on each other.
- Both arms can point straight up at the same time: they stand parallel, 297 mm apart, with the head between them.
- **Head beside a straight arm** (skul, calculated from the drawings): 31 mm of air with the arm straight up, 13 mm at 5 degrees past that, touching by 10 past. J2 at -190 is straight up, so today's limit is fine. A bent elbow wasn't looked at.

## Far end when J1 is turned

| J1 (deg) | J2 at most (deg), the last 3 slow |
|---|---|
| -80 to 105 | -190 |
| 105 to 130 | -186 |
| 130 to 140 | -184 |
| 140 to 150 | -180 |
| 150 to 160 | -178 |
| 160 to 185 | -176 |

At least 1.5 mm between arm cover and chest, elbow straight. Up to J1 105 checked again at -190 in steps of 20 degrees.

**No powered J1 above 105 until the check over all four joints exists.**

- **The four-joint check is still missing.** With the elbow bent the forearm can reach the chest or the head inside these limits, mostly with the arm hanging or straight up. J1 and J2 limits can't prevent that.
- **A limp arm past J1 105 can touch the chest cover.** These are software limits. The metal lets J2 go to -190.5 everywhere.

Check again when the covers or the chest change.

## J2's torque

- **Short: 8.5 N·m. Lasting: 6. First tests: 6, with nothing in the hand** (coordinator, 2026-12-24). J2 is one RS02.
- **Where the 6 comes from:** RobStride's figure for a stalled RS02 on a 260 x 280 mm plate in 25 C air (manual 260713, p. 10, table in [MINI-POWER.md](../../build/MINI-POWER.md#heat-how-long-j1-can-hold-the-arm-out)). Our arm cools worse, so it may be less.
- **Holding level takes 4.3 N·m empty and 5.8 with 0.35 kg since the forearm is 35 mm shorter** (2026-12-25, was 4.8 and 6.4). That's just under the lasting 6, too close to drop the time limit. **1 minute at most above 6 N·m** (coordinator, provisional), then the program lowers the arm by itself. Not measured.
- **The motor's own temperature is the real limit,** the same as [J1's rule](../../build/MINI-POWER.md#heat-how-long-j1-can-hold-the-arm-out):
  | J2's own reading | what the program does |
  |---|---|
  | 60 C and up | warning, no new hold with the arm raised |
  | 80 C and up, or no fresh reading | lowers the arm under power, whatever the time says |
  | 135 C | the motor cuts itself out and **the arm falls** (RobStride's default for fault and warning, manual 260713). Must never be reached |
- **Rest after such a minute:** arm down for at least 4 minutes and below 60 C again, whichever takes longer. 60, 80 and the 4 minutes are ours, not RobStride's, and not measured.

## Slowing the arm down when the port's current gets too high

Calculated with nerv, not measured. The torque limits stay as they are: nobody has measured whether a loaded motor lets go when its limit changes.

- **It slows down, it doesn't drop:** the arm stays under power the whole time (coordinator).
- Joints driven against their load: target speed to zero in a 100 ms ramp.
- **Joints that are being lowered: 300 ms,** at most 7.5 N·m at J2 with 0.35 kg (8.3 with the longer forearm). From 2.5 rad/s that takes 21 degrees. In the first tests, 6 N·m and an empty hand: lower at 1.5 rad/s at most, 240 ms, 10 degrees.
- **Those 21 degrees aren't free everywhere,** the forearm can reach the chest inside J1's and J2's limits. So the planner keeps them: 2.5 rad/s only with 21 degrees left to the limit or the body, less in proportion to the square root of what's left.

## J3

**-130 to +130.** Coordinator, 2026-12-24. Replaces -190 to +90, which was for the older arm. The cable sets it: in the simulation the wires are fine to 135 both ways, then part 4's strap catches them.

- **Without power a solid stop catches J3 at 137 both ways,** before the strap can drag the wires along. It holds the motor, and the hoist with a straight elbow and empty hands. Otherwise it can get dented. **It isn't shown to hold in hard falls** ([numbers](SHEET.md#j3-without-power)).
- After a fall, an emergency stop or turning it by hand: J3 beyond 130 isn't enabled. Look at the wires and the stop, turn it back by hand the way it came.
- **First sessions on the hoist: elbow (J4) at most 8 degrees on both arms, hands empty,** the angle enforced by the program. Otherwise J3 can hit its stop too hard after a power loss or a shove. The elbow's own stop is at 6, so in practice it's held at 6 to 8. A larger angle only with the coordinator's yes.
  - **One more reason for 8 degrees and for no arm above 60** (rose's simulated falls on the hoist, 2026-12-24): inside these limits the elbow's stop takes 0.4 J at most. With the arms anywhere it takes up to 6.6 J, more than a weak piece can (about 5), and it reaches the solid step, which gets crushed.
- After every fall J3's stop is looked at. Any dent: no raised arm until the coordinator has seen it.
- The folded pose needs J3 at +90, that is inside. The elbow doesn't fold before J3 is there.

## Hand and head, on or off

**A head or hand comes off or goes on only with the pack or bench supply unplugged** (coordinator, 2026-12-24). Stop and the emergency button don't cut the 16.8 V at the neck, which charges the head's own battery.
- Look at the part again before plugging in. For now a head also fits on an arm and an arm tool on the neck.
- With the pack in, an empty neck mount has 16.8 V on open contacts. Never leave it like that: cover it or unplug.

## Current, before J4 is powered

- **J4 and everything after it gets no power through the arm's cable from a port or the battery, only from the bench supply, set to 2 A at most and with a written procedure (not written yet), until Cam and the coordinator have decided in writing how the thin wire is protected.** Coordinator, 2026-12-24. A slower limit is possible in nerv's software, not settled. The port lets up to 14 A through for good, far too much for that wire.
- **J7 and the hand: `limit_torque` (0x700B) at 2.5 N·m, written and read back after every power-up, before either motor is switched on.** Coordinator, 2026-12-24. The motor forgets the value when the power goes. Without it both can draw 7.6 to 9.2 A when stalled, too much for the thin wire.
- **On top of that the program limits the current in the wires.** Numbers per stretch and for the first power-up: [SHEET.md](SHEET.md#currents-for-the-program).
