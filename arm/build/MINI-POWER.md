# Lymb mini: supply current and torque limits (2026-12-22)

**Nothing here is measured. Every current is calculated, at ±30%.** The limits are accepted in principle by the coordinator; the final values wait for nerv's exact port limits.
**The arm must not share a port with rose's waist motor** until the bench list below is done and the coordinator has agreed.

## Current, one arm at 44 V, gripper included
| | up to 0.3 s | 1 s | 10 s average |
|---|---:|---:|---:|
| Fast work with 0.35 kg: every big joint swinging 90° in 0.4 s, over and over | 6.2 A | 2.8 A | 2.2 A |
| Holding 0.35 kg still, worst pose | 1.8 A | 1.8 A | 1.8 A |
| No limits, every motor stalled at its peak torque | 35 A | 35 A | not worked out |
| No limits, every motor at peak torque and 7.6 rad/s | 53 A | up to 44 A | can't last |
| With the limits below, every motor stalled | 6.5 A | 6.5 A | 6.5 A |
| With the limits below, every joint at 7.6 rad/s | 14 A | 10.4 A | can't last |

- The last four rows are upper bounds, for a software fault or a jammed arm. The 1 s figures for moving joints assume 4 rad/s on average (guess).
- For an RS02 at J1. An RS03 comes out the same or slightly lower.
- Kt and peak torque are RobStride's. Winding resistance is from `../thermal_v10.py`, ×1.3 for hot windings. Gears and driver at 85% and 14 W for idle electronics are guesses. Same method as rose's `body/power/POWER.md`.

## Proposed torque limits
| joint | motor | peak | **limit, each** | needed to hold 0.35 kg level |
|---|---|---:|---:|---:|
| J1 | RS02 | 17 N·m | **10** | 6.3 |
| J1, if RS03 | RS03 | 20, our own cap | **14** | 6.3 |
| J2, two motors | RS02 | 17 | **6** | 3.2 |
| J3 | RS02 | 17 | **6** | 2.8 |
| J4 | RS00 | 14 | **6** | 2.8 |
| J7, gripper | EL05 | 6 | **2.5** | not worked out |

**Cost:** nothing at the 0.35 kg payload. The quickest lifts take about 1.4 to 2.2 times as long, and grip drops from 240 to about 100 N.

## The rule: set and read back before every enable
Same as the CAN timeout ([MOTOR-TIMEOUT.md](MOTOR-TIMEOUT.md)), and at the same moment, before anything is enabled:
1. Write `limit_torque`, index `0x700B`, a 4-byte float in N·m, with a type 18 frame. 10 N·m is `0B 70 00 00 00 00 20 41`.
2. Read it back with a type 17 frame. It must report success and exactly the value written.
3. **If any motor is silent or reads back anything else, enable none of them.**

Do this at every start, whatever the bench says about power-off.
- The manuals say a type 18 write is lost at power-off (RS02 p. 45, RS00 p. 42, EL05 p. 44).
- **Don't save it with type 22, and leave the host tool's own `limit_torque`, `0x2007`, alone.** RobStride asks users not to change the torque limit there (RS02 p. 21).
- The RS02 manual gives the range of `0x700B` as 0 to 14 N·m (p. 49), although the motor peaks at 17. Our limits are well inside it.

**The controller also watches the 10 s average current.** It lowers the torque limits before the port would open, because an arm jammed at these limits can still draw too much together with the waist. Reducing torque can let the arm sag, so it should first stop moving and go to a pose that needs little torque.

**Not written yet:** neither `measure/robstride.py` nor any controller sets these limits or watches the average.

## Holding limits and the low-torque pose
For the controller, when the current has to come down or the arm is jammed (coordinator, 2026-12-22):
1. **Stop moving first,** and hold position.
2. **Lower the limits to the ones below only if the current stays too high.** Nobody has measured whether a loaded motor's torque drops out for a moment when its limit changes. If it does, this drops the arm (bench list, item 3).
3. Then move slowly to the pose. If the arm doesn't move, hold and report.

**If the bench shows a dropout,** don't change limits under load. Use another way to bring the current down, for example a lower position gain or a different target position. Neither is tested, and a lower gain lets the arm sag.

**Calculated, not measured.**

| joint | needed for 0.35 kg, worst pose | **holding limit, each motor** | low-torque pose |
|---|---:|---:|---:|
| J1 | 6.3 N·m | **8.5** | 0° |
| J2, two motors | 3.2 | **4.5** | **−20°** |
| J3 | 2.8 | **4** | 0° |
| J4 | 2.8 | **4** | 0° |
| J7 | about 0.2 (guess) | **1** | as it is |
| gripper | about 0.2 | **0.6** | keep holding |

- **Margin:** 1.3 × the load plus 0.3 N·m, for Kt tolerance and friction. Both are guesses. J7's and the gripper's limits are simply set well above their need.
- **These hold the arm. They aren't enough for fast moves,** and nobody has shown that they are enough to lift from the worst pose.
- **Current with every motor stalled at them:** about 3.1 A, or 2.2 A with an RS03 at J1.
- **Angles:** all zeros is the arm straight, at right angles to J1's axis. J1 0° is hanging and + is forward. **J2 negative is away from the body, on both arms.** Check every sign on the real robot first.

**The pose** is the arm hanging straight, 10° outward from vertical, because rose's mini shoulder is drawn tilted down by 10°. It takes about 0.6 N·m at each J2 motor and 0.5 at J4.
- **Clearance:** about 40 mm to rose's drawn body with the legs straight down, using a 100 to 110 mm thick round envelope for the arm and gripper. That model's chest is about to change, so check it again.
- **Legs:** a leg rolled 15° outward still clears by about 22 mm. **At about 20° it touches.** Limit the hip roll, or move the arm further out.
- **(For the withdrawn path, to be rerun: see "When the robot sits down at once".)** **In rose's deep squat** (hips 101°, knees 124°, trunk leaning 20° forward, shoulder about 540 mm up) **use J2 = −45° instead, before a planned squat starts.** For a sit that starts at once, see below. At −20° the arm clears the leg by about 57 mm, but the empty gripper ends only about 43 mm above the floor, and an object sticking out 50 mm touches it. At −45° it's about 108 mm empty and 69 mm with that object, and the leg is about 160 mm away. Each J2 motor then needs about 2 N·m, within its holding limit.
- **(Same: withdrawn path, to be rerun.)** **If the arm loses power in the squat, it may touch the floor.** The calculated gap is only about 24 mm with an empty gripper, and a held object can hit. Nothing may rely on that gap.
- **If the new shoulder isn't tilted,** the same angles put the arm 20° out. It still clears by about 44 mm, and each J2 motor needs about 1.1 N·m.
- **Don't use J2 = 0°.** With the tilted shoulder it swings the hand into the hip.
- **The way there isn't checked.** Move J2 outward first, then lower J1, then straighten J3 and J4. An arm bent across the chest can still hit the body.

## When the robot sits down at once
> **THE FIGURES BELOW ARE FOR THE WITHDRAWN PATH, TO BE RERUN (2026-12-22).** Rose withdrew the 1.8 s squat they were calculated with and is looking for a new sitting pose.
> The mini's chest is also planned 30 mm deeper than the body used here.
> - **Still in force:** the rule, and the 1.5 m keep-clear distance.
> - **Not to be relied on until the rerun:** the pose counts, the list of poses to avoid and what clears outside it, and the clearances in the squat. Hand speed and reach also used this path. Keep avoiding the listed poses meanwhile; there may be others.

**The rule (coordinator, 2026-12-22):**
1. J2 moves outward to −45° and the elbow (J4) straightens to 0° in the same move, starting together with the legs. J1 and J3 stay where they are. Both arms, also when the robot sits without its head.
   - **0.6 s** at the normal torque limits.
   - **1 s** if the limits have been lowered to the holding limits.
2. The legs never wait for the arm.
3. If the arm can't move, the robot sits anyway. The arm may then hit the floor or a thigh.

**Why the elbow too:** with J2 alone, a bent forearm gets caught by the rising thigh more often.

**Calculated, not measured.** Rose's 1.8 s sit path and current mini body, 780 arm poses: J1 −20 to 90°, J2 −40 to +10°, elbow straight or bent 30, 60 or 90° in four directions. 160 were left out because the arm is already within 10 mm of the body while standing. Of the other 620:

| what the arm does | within 10 mm or touching, empty | same, with an object sticking out 50 mm |
|---|---:|---:|
| never moves | 73 | 117 |
| J2 only, in 1 s, starting 0.5 s late | 36 | 44 |
| J2 and J4, in 1 s, starting 0.5 s late | 15 | 23 |
| J2 and J4, in 1 s, starting with the legs | 4 | 7 |
| **J2 and J4, in 0.6 s, starting with the legs** | **0** | **1** |

- **Elbow bent straight forward or outward:** always cleared, if the arm moves.
- **Torque, rough estimate with 0.35 kg:** 1 s needs up to 3.8 N·m at each J2 motor and 3.4 at J4, inside the holding limits. 0.6 s needs up to 5 and 4.5, so it only works at the normal limits.

### Keep clear: the arm is a hazard during this move
**Nobody within 1.5 m of the robot's feet, in any direction, while its motors are enabled.** The circle moves with the robot. It starts without warning, and the move is over in about the time it takes to react.

| calculated, worst scanned pose | 0.6 s move | 1 s move |
|---|---:|---:|
| fastest gripper tip | 2.5 m/s | 1.4 m/s |
| fastest end of a held object | 2.8 m/s | 1.6 m/s |
| reach from the middle of the feet, with an object | 0.78 m | 0.77 m |
| where an object lands if the gripper lets go mid-move | up to 1.2 m | up to 0.95 m |

- **Sideways is worst:** the hand ends up to 0.70 m out to each side, and up to 0.64 m in front.
- **A falling robot reaches further:** about 1.3 m with an arm straight up, from the shoulder height plus the arm. That and the flying object set the 1.5 m; the rest is margin, and a guess.
- **Not counted:** an object that bounces or rolls, a robot that slides or steps while falling, objects longer than 50 mm past the gripper.

**Poses to avoid while walking and before a planned sit:** hand low and elbow bent toward the middle of the body. That's all three together:
- J1 below 45°
- elbow bent 30° or more
- forearm pointing inward (J3 near 0°, J4 positive), or forward and inward (J3 near −45° on the left arm or +45° on the right, J4 positive)

Also avoid a straight arm with J1 near 20° and J2 at 0° or further in. All the other scanned poses cleared by 10 mm or more with J2 and J4 moving, even 0.5 s late. **If only J2 moves, raise the J1 limit to 60°.**

**Not checked:** elbows bent more than 90°, the arms against each other, an arm holding on to something, a fall or tipping trunk, sag under load, the head, the new chest. Rose has no list of usual working poses yet, so this is a scan, not the real ones.

## Bench list
Do all of these before the arm and the waist ever share a port:
1. **Limits after power-off:** write `0x700B`, cut the power, restore it, read it back. Each motor type.
2. **Do the limits hold** in every control mode we use? One motor against a load, commanded past its limit.
3. **Change the limit while the motor is enabled and loaded.** Does the torque jump or drop out? The manuals don't say. **Until this is measured, lower limits on a loaded arm only as a last step** (see the holding limits above).
4. **Supply current of one motor** at a few known torques, holding and moving, cold and warm. This replaces the guesses above.
5. **Supply current of the whole arm** in fast work, in a stall, and jammed against something solid. Log peak, 1 s and 10 s.

## If the arm loses power while holding 0.35 kg
This applies on any port: how far, how fast and what it can hit is in [MOTOR-TIMEOUT.md](MOTOR-TIMEOUT.md#what-the-arm-does-when-it-fires).
