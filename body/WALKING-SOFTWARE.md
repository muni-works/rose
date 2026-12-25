# What the mini's walking software needs from the body

Nothing here has been weighed or measured. For the first steps: no covers, head or arms, with weights where they will sit.

## Ending a session: there's no valid sit-down
**These legs have no sit-down that may be used.** The stored one was made for the old legs and runs into the new knee stop. Wherever this file still says "sit" or "squat and switch off", read this instead:

1. Warning, and no new movement.
2. Arms down while the legs hold.
3. A person takes the robot up on the hoist and confirms that it hangs.
4. Motors off.

It's nerv's rule "Ending a session" (`electronics/nerv/STATUS.md`). **Low battery:** warning at 44 V, arms down at 43 V, hard end at 42 V. All three are provisional until the real pack has been measured.

**Condition for walking freely:** a new sit-down has to exist and be simulated first, with every joint's stop in the model. Without it there's no session off the hoist.

## Weight
**Train for 24.5 kg and check at 26 kg.** The parts list adds up to 23.6 kg, or 24.6 with the bigger shoulder motors. With those, 25.5 and 27 kg are proposed instead (`mass/MASS.md`).

Positions are in mm from the robot's middle: x forward, y left, z up from the waist's zero, which is 572 mm above the floor when standing straight.

| Stand-in weight | kg | x | y | z |
|---|---:|---:|---:|---:|
| Head and neck | 1.5 | 4 | 0 | about 390 |
| Each arm, hanging, with gripper | 3.1 | 0 | about +-125 | 51 (155 below the shoulder) |
| Each shoulder motor | 0.38 | 0 | about +-120 | 206 |
| Chest cover | 0.53 | 0 | 0 | about 185 |
| Waist cover | 0.08 | 0 | 0 | about 75 |
| Pelvis cover | 0.35 | 0 | 0 | about -5 |
| Each leg's covers | 0.55 | 0 | +-79 | about -370, spread along the leg |

- "About" means read off the drawing's outside, not calculated from a finished part.
- **A hanging arm swings.** A fixed weight doesn't, so the first gait won't carry over to real arms unchanged.
- **Moments of inertia per link aren't available yet.** They follow when the leg frames are redrawn.

## Leg lengths
Hip pitch to knee 190 mm, knee to ankle 218, ankle to floor 38. Hip pitch axes are 158 mm apart; hip roll axes 96 mm apart and 96 mm higher.

## Joint limits, as drawn
| Joint | From | To | |
|---|---:|---:|---|
| Waist turn | -45 | 45 | metal stop there |
| Hip roll | -24 inward | 48 outward | **not both legs at 24 inward together: they meet in the middle** |
| Hip pitch | -110 | 50 | |
| Hip yaw | -45 | 45 | |
| Knee | 0 | 128 | in the program only to 108 with the new covers, see [below](#knee-the-programs-limit-with-the-new-covers) |
| Ankle pitch | -35 | 35 | |
| Ankle roll | -20 | 20 | |

**Ankle, toes up and tilted sideways at once:** the two push rods touch each other. Up to 30 degrees up, 20 of tilt are free; at 45 up only 6 (straight line in between). The software has to limit both together. In simulation, today's crouched walk gets to 41 up and 9 of tilt at worst, right at that line. Walking 20 mm taller needs 36, 30 mm taller 33. Only the first 3 seconds of walking were simulated.

Hip pitch, yaw, knee and ankle still have to be swept again with the redrawn frames. With the old solid covers on, the hips moved much less.

## Motor limits
| Joint | Motor | Peak N.m | Holding still N.m |
|---|---|---:|---:|
| Hip roll, hip pitch, knee | RS06 | 36 | 8 |
| Hip yaw (option C, Cam hasn't picked) | RS06 | 36 | 8 |
| Each of two ankle motors | RS00 | 14 | 3.6 |
| Waist | RS02 | 17 | 6 |

- **"Holding still" is the maker's figure** for a stalled motor on a particular metal plate. A smaller plate gives less.
- **Speed: 7.6 rad/s at most, every joint,** also enforced in each drive. The brake is sized for it.
- **CAN timeout:** set in every drive and read back before enabling it.
- **RobStride's own brake when power is lost** (setting `damper`, 0x702A; 0 = on, the factory setting): leave it on, **and read it back on every motor.** Its strength isn't published, so no calculation counts on it.
- **Total pack current under 55 A.** Cut motor power as the voltage falls.
- **Each leg port: 32 A at most.** Limit the leg's torque so that its calculated power stays under 32 A times the measured pack voltage. nerv's port may open at once from 38.6 A. Stays at 32 A until nerv has new port FETs and peaks have been measured. Reason and cost: [`power/POWER.md`](power/POWER.md).
- **Whole robot: above 30 A only for 0.3 s at a time.** nerv's input breaker trips above about 32 A, at the earliest after 0.44 s, and then everything drops.
- **Head running on its own pack because 48 V is gone:** no new walking. Finish the step, put the feet side by side and stand. If 48 V is back within 10 s and the head allows another step, go on. Otherwise [end the session](#ending-a-session-theres-no-valid-sit-down).
- **For 5 s after a peak above 30 A: all motors under 28 A, and stop.** The 28 A apply at once when the 0.3 s peak ends, not only when the robot stands. Finish the step, put the feet side by side and stand still. nerv can't rule out that its breaker adds up two peaks close together and cuts the power. With 28 A a second stumble gets about 25 N.m at knee and hip pitch instead of about 30, enough for a knee bend of about 43 degrees instead of 53 (calculated). That's a weaker catch, but the legs keep their power. The 5 s can go once nerv's bench test 22 has measured it.
- **Getting up from a squat is only for later,** it belongs to the sit-down that doesn't exist yet. All of this together. Simulated ([`sit/SIT.md`](sit/SIT.md), "Getting up again"), not measured, so still only under the overhead support:
  1. Only from the squat, both feet side by side, **in 3 to 5 s, not faster.** At 2 s it draws half as much again and 1 of 77 simulated rises fell. No rough rise: 1.5x load needs about 1,470 W and trips nerv's breaker.
  2. Tell nerv first, wait for its bit "keep charging off", then 1 s more. Then port 5 must be below 48 W and the head's pack message must allow walking. Otherwise stay seated. nerv proposed this; the messages aren't written yet.
  3. The pack must be able to give 1,000 W for 2 s: at rest 41.3 V new and warm, 44.0 V aged or at 10 °C (hart, calculated). Below 10 °C stay seated.
  4. **Limit the torque from the start:** each leg under 14 A, all motors under 28 A, at the measured voltage. Stopping or sinking doesn't help in time, because holding the weight takes most of the current.
  5. **Never command a joint past its end stop:** pressing against the hip stop doubled the power in the first simulation.
  6. If nerv still measures more for 0.1 s, lower the limits step by step. nerv's limits: all motors 29 A for 0.3 s, one leg 14.5 A for 0.6 s, at least 35 V.
  7. **If the head computer stops on the way up,** nerv brakes over 0.3 s and goes back down the same path to the joint angles it noted before the rise, then switches the power off. In simulation 176 of 180 end sitting and none falls. nerv needs the path up and about 3.6 s of power for that. Proposed, not programmed.
- **A sitting robot isn't safe to leave free:** in simulation a push of 20 N at shoulder height tipped it over in 4 of 152 cases, and the weakest start tips at 18 N. Keep it on the overhead support or against a stand. **Nobody within reach of the head,** in any pose, until the neck's finger protection has passed its test ([`SIT.md`](sit/SIT.md)).
- **Pack reserve while walking:** 1,300 W for 0.3 s and 1,000 W for 1 s. If either is missing, finish the step and [end the session](#ending-a-session-theres-no-valid-sit-down). By hart's calculation that's **42.1 V at rest new and warm, 45.8 V aged or at 10 °C.** It becomes 40.6 and 44.4 V only after a bench test: the head gets through 100 dips to 33 V each, with a cold, aged head pack. nerv says when it has passed.
- **Ankles:** two motors drive pitch and roll together through rods. As drawn, pitch gets about 0.82 of the motors' torque. This linkage will be redrawn.

## What the controller must guard, for the whole robot
rose's controller owns this for legs, waist and arms. **None of it is written yet.** Arm limits and how to set them: [`../arm/build/MINI-POWER.md`](../arm/build/MINI-POWER.md). CAN timeout: [`../arm/build/MOTOR-TIMEOUT.md`](../arm/build/MOTOR-TIMEOUT.md).

1. **Before anything is enabled, at every start:** set each motor's torque limit and CAN timeout, and read both back. If any motor is silent or reads back something else, enable none.
2. **Watch each power port's average current over 10 s,** with nerv's own measurement where there is one. For the left arm port, **act at 5 A.** nerv acts at 10 A, and the port breaker works on its own behind both.
3. **A missing or old measurement is a fault,** never zero current.

**Why 5 A (calculated, not measured):** normal arm work averages 2.2 A, and a 0.3 s push at 6.2 A adds only about 0.1. A jammed arm at its limits draws 6.5 A and reaches the 5 A average in about 6.5 s. At a steady 15 A, 5 A comes after 2.2 s and nerv's 10 A after 6.1 s, which leaves 3.9 s. At 39 A only 1.3 s is left. **The waist shares this port for now, so arm and waist must not move together** until the waist has its own.

**When it acts, or an arm is jammed:**
1. Stop moving: hold the arm where it is. This must not wait for anything else.
2. If the current is still too high 1 s later, lower the torque limits to what holds the arm: J1 8.5, each J2 motor 4.5, J3 4, J4 4, J7 1, gripper 0.6 N.m. All motors stalled at these draw about 3.1 A, +-30 %.
3. Then go to the low-torque pose: hanging, J2 at -20 degrees, the rest at 0. J2 outward first, then J1, then J3 and J4. **Meanwhile that side's hip rolls outward 15 degrees at most.** Not checked in the squat yet.
4. If the arm doesn't move, hold and report. Don't push.
5. **While sitting down it's the other way round: the blocked arm goes limp at once.** Holding or pressing tips the robot (`sit/SIT.md`, "An arm is blocked or held"). Limp means no stiffness and a little damping, not RobStride's stop command.

**Don't rely on current alone:** 6.5 A could really be 4.6. Also treat a joint that stays off its target for 1 s as a jam. **Never use RobStride's stop command here: the arm falls.** Until the bench shows whether torque drops out while a limit changes, step 2 is a last resort.

## When a motor can give less torque soon
> **Sitting down isn't valid for these legs.** Use [Ending a session](#ending-a-session-theres-no-valid-sit-down). What this section says about sitting is kept for the new sit-down, its numbers are from the old legs.

**On paper only, nothing programmed.** A drive that is hot, or runs from a low battery, gives less torque, and a loaded joint then sinks. Some drives will announce it over CAN: limit now, reason, time until it drops further.
For RobStride motors rose's controller makes the same warning itself from their measured temperature. The threshold comes from the bench.

**How long the robot needs, worst pose:**

| | Time | From |
|---|---:|---|
| Arm from straight out to hanging | 2.8 s | simulated; in 1 s the robot tips if it sits at the same time |
| Arm from straight up (140 degrees) to hanging | 1.5 s at the speed limit, 4.4 s at the calm speed | calculated |
| Put an object down on something | about 5 s, with reaching for the place | guess |
| Sit down from standing | 2.8 s, power for 3.5 s | simulated |
| Arms down first, then sit | 6.3 s | sum of the two |
| In mid-step: finish the step, feet side by side, then sit | about 6 s, 8 to 9 with the arms out | guess, no walking simulation exists |

**So a warning of 5 s is needed for the arms and 9 s for the legs.** Where a drive can't give that much, the robot must not start such a load:

1. **Holding without a time limit is the normal case.** Any pose or load held longer than a moment stays under the torque the motor can hold for ever. Peak torque is only for moving, catching a stumble, rising and sitting.
2. **The legs always keep enough for one sit.** It needs up to 18 / 26 / 19.5 N.m per leg at hip, knee and ankle, and the knee holds about 11 N.m or more for the last 1.5 s (by hand). If the announced limit or time no longer
   covers that, sit now, while it still works. A rise only starts if it covers the rise and a sit after it.
3. **Never start a move that needs more than the limit now.**

| Warning | Arms | Legs |
|---|---|---|
| Reason set, more time left than needed | no new load, move to the carrying pose: upper arm hanging, forearm level | walk slower, shorter steps, no stairs, no rise |
| Time left is about what's needed | put the object down if there's a place, otherwise lower it slowly with the arm to hanging. Don't drop it | end the walk in order, feet side by side, arms down, sit |
| Limit already below what the joint holds | lower with what is left, in the direction it sinks anyway. Don't fight it | both feet down: sit at once. In mid-step: put the foot down first; if that fails, only the support catches the robot |
| Low battery, "possible at any time" | as the second row, at once | as the second row, at once |
| Warning missing for 200 ms | counts as "time is up": second row | the same |

- **One arm getting weak is an arm matter. One leg joint getting weak is a matter for the whole robot.**
- **A sit that has begun is finished,** also if a new warning comes.
- **Neck and waist:** neck to straight ahead, waist to the middle, before the sit starts.
- **If the head is gone, nerv reacts, and it doesn't need the warning for that:** for the new legs it holds them and brings the arms down, it doesn't sit. Proposed to nerv: it keeps the drives' last limits and refuses a rise that they don't cover.

## After the pack's warning: what the robot may still draw
> **Sitting down isn't valid for these legs.** Use [Ending a session](#ending-a-session-theres-no-valid-sit-down). What this section says about sitting is kept for the new sit-down, its numbers are from the old legs.

Agreed with hart on 2026-12-22, by hand, whole robot: **900 W for 0.2 s, 630 W over 10 s.** Not below 10 C.

Order: 1. nerv lowers the arms' torque limits to what holding them needs, 2. the arms come down while the robot stands (at most 10 s), 3. it sits.

| Highest of 40 simulated starts, W | Legs | Arms (lymb) | Head and nerv, at most | Sum | Allowed |
|---|---:|---:|---:|---:|---:|
| Standing, arms coming down, average | 284 | 185 | 140 | 609 | 630 |
| Sitting down, worst 0.2 s | 477 | 160 | 140 | 777 | 900 |
| The same, both arms jam, limits lowered | 477 | 270 | 140 | 887 | 900 |
| The same, limits **not** lowered | 477 | 540 | 140 | 1,157 | **900, not allowed** |

The middle start needs 119 W for standing. Whether the arms still come down in time with lowered limits is open (lymb).

**Nothing comes back from the motors in a normal sit.** After winding and gear loss it's at most 4 W in any 10 ms, and no leg or arm alone goes below zero. Falls, pushes and a blocked arm aren't covered by that.

## In a fall: brake, don't switch off
**Required: once the program notices a fall, all motors of legs, waist and arms brake. They aren't switched off.** Simulated only, 96 falls each on the hoist with 100 mm slack:

| Highest in 96 falls | Motors off | All motors braking |
|---|---:|---:|
| Ankle rod | 2.52 kN | 1.16 kN |
| Ankle motor's gearbox | 56 N.m | 26 N.m |
| Hip forward/back stop | 152 N.m | 39 N.m |
| Hip sideways stop | 165 N.m | 156 N.m |
| Turn stop | 386 N.m | 183 N.m |
| Knee stop | 344 N.m | 344 N.m |
| Waist stop | 273 N.m | never reached |

- No stop gets worse. The gearbox figures are for an almost rigid gearbox, so they're high.
- **What braking means here:** each motor pushes against its own speed, 1/k in N.m per rad/s (k = 0.377 RS06, 0.721 RS02, 1.335 RS00), never above its peak torque.
- **It never counts for the strength of any part.** The stop button, an open breaker or a lost pack takes it away.
- Power fed back: earlier runs gave at most 164 W for 1 ms on the hoist, 320 W as a ceiling. nerv's brake is worked out for 1,700.
- Not looked at: how fast and how surely the program notices a fall. The simulation brakes from the first moment.

## Heartbeat and timing
> **Blocked for the new legs.** The stored squat ends at a knee angle of 123 and rests on a stop at 124. The new stop starts at 110.5, so the path isn't valid and nerv must not have it or start it. A path whose knee angle goes past the program's limit is refused as a whole, never cut short. Until there is a new one, a silent loop means what [`STOPS.md`](STOPS.md) says under "Computer or its messages gone". Needed before any session off the hoist.

**nerv has no stored sit-down path.** When the control loop is silent for 50 ms with motors enabled, the legs hold and the arms come down, on the hoist only. Someone has to enable the robot again afterwards.

- **The loop itself raises a counter,** once per cycle, only after it has read fresh sensor data and sent its commands. No separate timer or thread. A reading older than 20 ms isn't fresh.
- **Timing budget, a proposal:** one cycle every 5 ms, longest allowed pause 20 ms. The microcontroller passes the counter on every 10 ms, so 50 ms still leaves about 20 ms spare.
- **To keep pauses that short:** a real-time kernel; the loop on its own processor core with top priority and locked memory; no disk, network, logging or memory allocation inside it. Cameras, speech and the arm policy run on other cores.
- **What must be fresh, and what happens if it isn't.** Split between the loop and nogn's supervisor (`electronics/nogn/HEAD_SUPERVISOR.md`, on nogn's branch). A proposal; the ages for walking come from sums, not from a walking simulation:

  | Input | Oldest allowed, walking, standing, rising and sitting down | If it's older |
  |---|---|---|
  | Tilt sensor in the body | 20 ms | the loop can't steer: counter stops |
  | Position and speed of every leg and waist motor | 20 ms | the same |
  | Foot contact, if the gait needs it | 20 ms | end the walk in order, if the loop can finish the step without it; otherwise counter stops |
  | Next step from the walking policy | two of its own cycles | the same |
  | Pack voltage and nerv's currents, for the torque limits | 200 ms | count with 35 V, end the walk in order |
  | nerv's status, pack message, supervisor's word | 200 ms, pack 1 s | end the walk in order |
  | Arm and neck motors | 200 ms | hold them if possible, end the walk in order |

  - Standing gets no looser limit, because the robot also falls over standing. Only after "sit finished", with the leg motors off, none of these matter for the balance.
  - **Checked for rising and standing only:** with the tilt reading 20 to 80 ms old, 6 of 6 simulated rises stood; at 100 ms one kept swaying. The highest leg current rose by up to about a third at 40 ms. Only the tilt reading was delayed, not the motors' own. So 20 ms has room there. For walking nothing is shown.
  - **"End the walk in order" while rising:** finish the rise, stand, then sit. While sitting down: finish the sit. Neither is simulated as a fault yet.
  - **The walking policy runs on the processor, inside the loop,** not on the graphics part, so nothing has to take over when that part hangs. Proposed limit: 1 ms at worst on the real module. By hand, 80 inputs and layers of 512, 256 and 128 take about 0.4 ms. There's no policy for the mini yet. Anything with cameras only gives it a wish, such as speed and direction.
  - **The loop itself sends "squatting",** so a sit is still announced when the supervisor is dead.
- **The squat only works with both feet side by side, and isn't ready to rely on.** In mid-step it topples, with or without the delay. See [`sit/SIT.md`](sit/SIT.md).
- **Feet not side by side, or nerv's tilt sensor lost or not plausible: nerv doesn't sit.** It only damps the joints and calls for help. Only the 60 s timer or the stop button switches the motors off.
- **Then the robot drops into the overhead support,** so the support must hold a full drop, not only steady it. See [`BENCH.md`](BENCH.md), section 8.
- **A press on the power button while the robot is running may stop it at once. The robot then drops.** The panel and the manual have to say the same.
- **After a sit starts, the motors keep their power until it's finished,** also when the head has gone silent. nerv has no time limit of its own for it; the backup timer ends it at the earliest 60 s after the head goes silent.
- **"Squatting" and "wants to get up or walk"** go to nerv in their own message, every 100 ms. Proposed by nerv, not programmed; the identifier is provisional.
  - `0x012`, 8 bytes. Byte 0: bit 0 squatting, bit 1 wants to get up or walk. Bytes 1 to 4 zero. Bytes 5, 6, 7: format version, sequence, checksum.
  - **Set "squatting" 0.2 s before the legs start to bend, and clear it only when the robot stands again.** Then 100 ms is fast enough.
  - "Wants to get up or walk" stays set until the robot sits again.
  - **If the message is missing for 300 ms:** no getting up and no new step, and nerv holds the arm still. If the robot is already moving, nerv keeps the head's charging off until it sits or the motors are off.

nerv plans to send its measurement at 100 Hz, up to 12 ms old, within about 5 % above 3 A. Below 3 A it counts as low, not as zero.

Open: the low-torque pose for legs and waist.

## Upper arm sideways (J2): ends, slow zones, stuck motor
Simulated and calculated, not tested. **All of this has to be in the program before J2 is powered for the first time.** The limits themselves belong to the arm: [`../arm/study/layout/LIMITS.md`](../arm/study/layout/LIMITS.md).

J2 counts more negative = further out. -10 is plumb down, -90 is along J1's axis, -190 is straight up.

| J2, degrees | What is allowed |
|---|---|
| -12.5 | the arm stands here. The bending tab touches here too |
| -12.5 to -15.5 | slow only: at most 10 deg/s and 5 N.m |
| -15.5 to -187 | normal, fast |
| -187 to -190 | slow only, the same two numbers. -190 is the end, the tab touches at -190.5 |

- **With J1 above 105 the far end is closer:** -186 up to J1 130, -184 up to 140, -180 up to 150, -178 up to 160, -176 up to 185, the last 3 degrees slow. No powered J1 above 105 until the check over all four joints exists.
- **Slow down before both slow zones,** so J2 arrives there with 10 deg/s or less.
- **Walk with J2 at -15.5.** At -12.5 the arm knocks on the tab at a real 0.33 to 0.42 m/s, with up to 24 N.m. At -15.5 it stayed at least 2 degrees clear in steady walking and 1.8 while starting off, and 0.26 in shoves up to 8 N.s from walking and 12 N.s from standing. J1 didn't swing in these runs, so repeat them once it does. Go back to -12.5 slowly after standing still.
- **Before another arm joint or the body moves fast,** J2 goes out to -15.5.
- **Stuck motor.** A program rule, agreed on paper, not written yet. Test it without load first, then with a dead weight. Stuck is when this lasts longer than 0.2 s:
  1. **Between the slow zones, by movement, not by torque:** the target is moving or has moved within the last second, it's more than 3 degrees from the measured angle, and J2 has moved less than 0.5 degrees towards it. Then J2 **holds where the arm is:** target = measured angle, extra torque = only the calculated weight, not the last measured torque. So it doesn't fall and doesn't push on against whatever or whoever is in the way.
  2. **Lower slow zone:** torque above 5 N.m. Then J2's torque is **cut.** The hanging arm drops 3 degrees at most and rests on its tab. J2 stays off until someone has looked at the tab.
  3. **Upper slow zone:** torque above 5 N.m. Then J2 **holds** as in 1, with 5 N.m at most. **Never cut there: a raised arm would fall all the way.**
  - **Holding ends:** after it the arm comes down slowly or gets a normal Stop, within the time and temperature limits: 6 N.m lasting, above that 1 minute at most (provisional, not measured).
- **At the top the tab doesn't protect:** the shoulder's cover meets the chest 1 to 2 degrees after it touches.

## Knee: the program's limit with the new covers
Calculated for one knee, nothing measured or programmed.

- **The metal stop starts at 110.5 degrees** (working design, was 120). The covers touch at about 115 with the deeper groove behind the knee.
- **The knee's target ends at 107 degrees, never further.** The knee itself then goes to 108.7 at most.
- **The motor's zero is set by touching the stop,** by the written procedure in [`KNEE-ZERO.md`](KNEE-ZERO.md). The program's limit is that measured angle minus 3.5, and never more than 107. **No measured angle: the knee stays below 90,** except in that procedure.
- **Past 100 degrees the program pushes with at most 8 N.m towards bending.** Holding back stays at the full 36. A motor has only one torque limit for both directions, so the program does it through the target: never further ahead of the measured angle than 8 N.m divided by the stiffness (1.5 degrees at 300 N.m/rad, 3 at 150). The squat isn't touched by it: in simulation the knee only holds back past 100 degrees, always with at least 11 N.m.
- **Slow down before it:** target speed at most 4 per second times the angle still left to the limit. That's 40 deg/s at 10 degrees before it and 20 at 5.
- **What the 108.7 covers:** squats at up to 3 rad/s, 30 % more weight on one knee than its half, the weight counted 15 % too low, a soft controller (150 N.m/rad, damping 8), and a leg in the air at up to 16 rad/s. The knee motor gives 36 N.m at most.
- **Without slowing down it doesn't work:** from a squat at 2 rad/s the knee would run well past the stop's start.
- **Not covered:** a fall, a dead motor, or all the weight on one bent knee. Then the stop catches it, see [`STOPS.md`](STOPS.md).
- **Measure on the hoist:** the real overshoot, first slowly and without load. If it's more than 2 degrees, the limit goes down.

**Room between 108.7 and the stop, worst case, everything added up** (1 mm at the stop is 1.8 degrees, lever 32 mm):
| What can bring the stop earlier | degrees |
|---|---:|
| stop faces on thigh and shin, 0.05 mm each | 0.18 |
| bar 0.1 mm longer, pocket 0.05 mm shallower | 0.27 |
| screw holes of the motor and the shin's pins | 0.34 |
| play in the knee's gear: **ASSUMED,** line 15 on the [measuring page](measure/RS06.md) | 0.25 |
| zero set by gauge instead of by the stop: **ASSUMED** | 0.5 |
| **all of it** | **1.5** |
| **with the zero set by touching the stop** (play, reading, give) | **0.45** |

- Of the 1.8 degrees as drawn, 0.3 are left without touching the stop and 1.35 with it. With a target of 108 it would be 0.7 as drawn and less than nothing without touching, so it went to 107.
- **A pocket dented by 0.1 mm moves the stop 0.2 degrees later.** That costs room at the covers, not here. All late errors together: 0.6 degrees, about 0.6 mm less between the covers.

**Touching the stop slowly.** One bar alone gives way from about 87 N.m, both from about 175 (weakest metal of its class). Calculated for a zero that is 3.5 degrees wrong, so the program arrives at about 14 deg/s:
| What pushes | N.m at the stop | Bars |
|---|---:|---|
| setting the zero, 5 N.m | up to 17 | not dented |
| program, with the 8 N.m limit | 31 to 39 | not dented |
| the same with the robot's weight on that knee | 70 to 76 | shouldn't dent, but close |
| full motor torque, without weight | 78 to 83 | **may dent one bar** |
| full motor torque with weight | 124 to 127 | **may dent one bar** |
| arriving without slowing down, 1 rad/s or more | 130 to 290 | **may dent them** |

**After any touch at full motor torque or without slowing down: look at the bars and set the zero again,** as after a fall.

## Deep squat with the new hips: arms first
Calculated with the covers, nothing measured or programmed.

> The earlier runs to 107 at the knee went to 45 at the ankle, past the ankle's bars, so their "stays up" doesn't count. Today's walk went to 43 and is open for the same reason. The runs below have every stop in.

- **Ankle stop stays at 41, trunk leans 36 to 37 degrees.** Hips end 313 mm above the floor, 50 higher than in the squat to 120 planned before. That comes from the knee's limit, not the ankle's. Simulated: stays up in all 6 runs, pushed up to 6 N.s forward or backward, no stop touched. At 30 to 34 degrees of lean it falls when pushed 6 N.s backward.
- **A later ankle stop at 48 doesn't bring the hips lower:** 317. It allows 33 degrees of lean, but the ankle's rods then hit each other in 42 of 96 simulated legs in falls, against none at 41.
- **Arms before hips.** The hip starts down only when both arms report they are in place. If one isn't, the squat doesn't start.
- **Pose for now: arms straight down or up to 30 back, 12 degrees outward.** More than 20 mm to the thighs. Hanging at 3 outward they touch, and about 30 forward they come down to 0 to 15 mm.
- Arms 90 forward would also clear the thighs, but the rule against raised arms still stands. Once it's lifted: at most 1 minute, counted from when the arms go up. **If the squat stops halfway, come up first, then lower the arms.**
- **Hip at most 117 forward when the leg is more than 20 out.** 2.4 mm between thigh and waist there, under 1 mm past 119. The controller's overshoot isn't measured yet.
- **Never wait in a squat.** Too hot means stand up straight or sit on something, see [`STOPS.md`](STOPS.md).

## Every motion against every joint's limit
**Required: the program pushes back before each limit.** The walk 30 mm taller only works with it, without it the knee runs into its straight stop. It has to run in the control loop at every joint of the legs, in every motion, and nothing may switch it off while the motors are on.

Simulated with all stops in, nothing measured. Largest angles in degrees. **As simulated: the program ends 3.5 before each stop and starts pushing before that:** the last 10 degrees before a straight knee, 3 before a bent one, 4 at the other joints, with 120 N.m/rad and 3 N.m.s/rad. Without this the taller walk runs the knee into its straight stop.

| Joint | Walk, 30 mm taller | Same, shoved 5 N.s, 8 directions | Squat, lean 36, shoved up to 6 N.s | Program ends at | Stop |
|---|---:|---:|---:|---:|---:|
| Hip pitch, forward / back | 24.2 / 5.7 | 28.1 / 12.6 | 110.9 / - | 116.5 / 46.5 | 120 / 50 |
| Hip roll, in / out | 0.9 / 10.9 | 6.7 / 18.5 | 0.9 / 0.9 | 20.5 / 44.5 | 24 / 48 |
| Hip turn, either way | 8.1 | 11.3 | 1.1 | 41.5 | 45 |
| Knee, straight / bent | 6.8 / 54.2 | 5.2 / 56.3 | 34.2 / 104.5 | 3.5 / 107 | 0 / 110.5 |
| Ankle, toes up / down | 33.2 / 3.4 | 35.0 / 9.7 | 37.1 / - | 37.5 / 21.5 | 41 / 25 |
| Ankle sideways | 9.3 | 12.7 | 1.6 | 16.5 | 20 |

- Arms and waist are in the runs too: with +20 mm the waist turned at most 2.1 degrees, J1 stayed within 4, J2 between -13 and -22, J3 near 0, J4 between 2 and 6. No arm stop touched.
- **Shoved 8 N.s it falls in 4 of 8 directions,** forward, backward and to both sides. When it stays up, no stop is touched.
- **Getting on and off a stand: not simulated.** Not needed for the first hoist sessions. Needed before anyone lets the robot do it.
- The stops of hip roll, hip turn and ankle sideways aren't drawn yet.

## Asked of the gait
- **Requirement: turn the hips less.** With option C, hip yaw needs 7.3 N.m on average at 24.5 kg and 7.7 at 26, against 8 when stalled. That is the thinnest margin in the legs.
- **Limit hip-yaw motor temperature in software,** with less torque as it warms and a safe stop at the end. The threshold comes from the bench.
- **Lower leg torque means more time.** 20 % less gives about 30 minutes on a new pack instead of 23.
- **Walk only under an overhead support.** The stored squat doesn't work in mid-step; that needs real balancing with a tilt sensor.
- **Hips, knees and ankles were to get end stops at 99, 124 and 45 degrees** for that squat. Replaced: the knee's stop starts at 110.5 and the program ends at 107, see [above](#knee-the-programs-limit-with-the-new-covers).
- **Carrying pose for the arms, with RS02 shoulders:** upper arm hanging, forearm level and straight forward, not inward. J1 then holds about 2.8 N.m instead of 6.3 and stays much cooler (lymb, calculated). Whether the robot can squat from this pose hasn't been simulated.
- **Never get up on one leg.** It needs about 41 N.m at the knee, and the motor's peak is 36 (calculated, [`power/POWER.md`](power/POWER.md)).
- **Arm poses to avoid while walking and before a planned sit:** hand low (J1 below 45 degrees) with the elbow bent 30 degrees or more toward the middle of the body. A rising thigh can catch it. Details: [`../arm/build/MINI-POWER.md`](../arm/build/MINI-POWER.md).
- **No motor of the whole robot is enabled until a stop button on a cable exists,** for the person standing 1.5 m away, or 2.5 m with something in a hand. kore and nerv design it.
- **Nobody within 1.5 m of the robot's feet, in any direction, while its motors are enabled.** The person with the stop button stands outside it too. **With anything in a hand, at any arm height: nobody within 2.5 m of that shoulder.** Without power the hand may let go. In tests the load is also tied to the arm with a short cord, and it's soft or unbreakable. Where both distances apply, the larger one counts. Ends only when the brake test has passed for the motor really used at J2 and it's known whether the gripper holds without power (`arm/build/MINI-POWER.md`).
