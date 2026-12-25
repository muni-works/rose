# Lymb mini: supply current and torque limits (2026-12-22)

**Nothing here is measured. Every current is calculated, at ±30%.** The limits are accepted in principle by the coordinator; the final values wait for nerv's exact port limits.
**The arm must not share a port with rose's waist motor** until the bench list below is done and the coordinator has agreed.

**The arm's motors hang on `VBUS48`, the motor side, see `electronics/BUS_VOLTAGE.md`.** With the brake board dead it can reach 64 to 94 V, and 94 only as long as nerv's clamps live. RobStride allows 60 V.

## Current, one arm at 44 V, gripper included
**Five motors per arm and the hand's:** J1 RS02, J2 RS02 (one motor), J3 RS00, J4 RS00, J7 EL05. The hand is counted as another EL05. New figures of 2026-12-24, the older arm had two motors at J2 and an RS02 at J3. Averaged over 0.35 s.

| | 44 V | 35 V | 35 V and 30 % more | older arm, 44 V |
|---|---:|---:|---:|---:|
| Holding 0.35 kg level | 1.4 A | 1.8 | 2.3 | 1.8 |
| Raising one arm with 0.35 kg | 2.4 | 3.0 | 3.9 | |
| Hardest normal movement: J1, J2 and the elbow together | 5.5 | 6.9 | 9.0 | 4.2 |
| With the limits below, every motor stalled | 6.0 | 7.5 | 9.8 | 6.1 |
| With the limits below, every joint at 2.5 rad/s, hand stalled | 8.1 | 10.2 | 13.2 | |
| Fault: J1 and J2 at 2.5 rad/s, the others at 7.6 | 10.6 | 13.3 | 17.3 | 12 |
| Fault: the speed limits of J1 and J2 gone too | 12.9 | 16.2 | 21.1 | |
| No torque limits, every motor stalled at its peak | 29 | 37 | 48 | 35 |
| No torque limits, every motor at peak and 7.6 rad/s | 44 | 55 | 72 | 53 |

- The last five rows are upper bounds, for a software fault or a jammed arm. The two "hardest normal" figures aren't the same movement: the new one drives J1 and J2 at their limits at the same time.
- More detail, waist and neck: [currents for the program](../study/layout/SHEET.md#currents-for-the-program). **Other places on this page that speak of J2's two motors or 10 s averages are still about the older arm.**
- Kt and peak torque are RobStride's. Winding resistance is from `../../../arm/thermal_v10.py`, ×1.3 for hot windings. Gears and driver at 85% and 14 W for idle electronics are guesses. Same method as rose's `mini/power/POWER.md`.

## Proposed torque limits
| joint | motor | peak | **limit, each** | needed to hold 0.35 kg level |
|---|---|---:|---:|---:|
| J1 | RS02 | 17 N·m | **8.5** (was 10) | 6.3 |
| J2, one motor | RS02 | 17 | **8.5 for short moments, 6 lasting, 6 in the first tests with nothing in the hand** | 6.4 |
| J3 | RS00 | 14 | **6 for short moments** (RobStride rates it at 5 lasting) | 2.8 |
| J4 | RS00 | 14 | **6 for short moments** (RobStride rates it at 5 lasting) | 2.8 |
| J7, gripper | EL05 | 6 | **2.5** | not worked out |

**J1's 8.5 N·m goes with its 2.5 rad/s speed limit** (coordinator, 2026-12-22). **Calculated, to be confirmed on the bench.** Reasons, stopping distance and what to do when it isn't enough: [DRIVEN.md](../study/mini-j1-stop/DRIVEN.md).

**J2 also gets 2.5 rad/s** (coordinator, 2026-12-22): CSP position mode and `limit_spd`, index `0x7017`. Without it, a fault that drives J2 inward bends the arm at its stop.
- **It sits in the motor, and is written and read back at every start,** because written values are lost at power-off. The same after a motor has restarted by itself or been swapped.
- **If one motor is silent or reads back anything else, enable none.**
- Not written yet, and not tested on the bench. The current table has a row for the case that this limit fails.

**Cost:** nothing at the 0.35 kg payload. The quickest lifts take about 1.4 to 2.2 times as long, a quarter turn of J1 about 0.7 s at best, and grip drops from 240 to about 100 N.

## The rule: set and read back before every enable
Same as the CAN timeout ([MOTOR-TIMEOUT.md](MOTOR-TIMEOUT.md)), and at the same moment, before anything is enabled:
1. Write `limit_torque`, index `0x700B`, a 4-byte float in N·m, with a type 18 frame. 10 N·m is `0B 70 00 00 00 00 20 41`.
2. Read it back with a type 17 frame. It must report success and exactly the value written.
3. **If any motor is silent or reads back anything else, enable none of them.**

Do this at every start, whatever the bench says about power-off.
- The manuals say a type 18 write is lost at power-off (RS02 p. 45, RS00 p. 42, EL05 p. 44).
- **Don't save it with type 22, and leave the host tool's own `limit_torque`, `0x2007`, alone.** RobStride asks users not to change the torque limit there (RS02 p. 21).
- The RS02 manual gives the range of `0x700B` as 0 to 14 N·m (p. 49), although the motor peaks at 17. Our limits are well inside it.

**No slipping clutch is needed:** the RS02 peaks at 17 N·m and the arm bends at about 42, so the motor can't bend it by pushing. An RS03 was not chosen (Cam, 2026-12-22); the rules it would have needed are in this file's git history, up to b20c763f.

### Not solved
**A controller fault that drives J1 into its end stop can bend the arm, even inside the torque limits.** The stop is sized for a fall, about 9 J. An RS02 at its 10 N·m limit can bring up to about 50 J over the full swing.
- **Proposed: limit J1 to 2.5 rad/s inside the motor,** by running it in CSP position mode. Rose accepts it (2026-12-22); it still needs a bench test. A separate check in nerv is the fallback. [Numbers and the other options](../study/mini-j1-stop/DRIVEN.md).

### Average current
**The controller also watches the 10 s average current.** It lowers the torque limits before the port would open, because an arm jammed at these limits can still draw too much together with the waist. Reducing torque can let the arm sag, so it should first stop moving and go to a pose that needs little torque.

**Not written yet:** neither `../../../arm/build/measure/robstride.py` nor any controller sets these limits or watches the average.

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
| J2, one motor | 6.4 | **8.5, for 1 minute at most (provisional)** | **−20°** |
| J3 | 2.8 | **4** | 0° |
| J4 | 2.8 | **4** | 0° |
| J7 | about 0.2 (guess) | **1** | as it is |
| gripper | about 0.2 | **0.6** | keep holding |

- **Margin:** 1.3 × the load plus 0.3 N·m, for Kt tolerance and friction. Both are guesses. J7's and the gripper's limits are simply set well above their need.
- **These hold the arm. They aren't enough for fast moves,** and nobody has shown that they are enough to lift from the worst pose.
- **Current with every motor stalled at them:** about 3.1 A.
- **Angles:** all zeros is the arm straight, at right angles to J1's axis. J1 0° is hanging and + is forward. **J2 negative is away from the body, on both arms.** Check every sign on the real robot first.

**The pose** is the arm hanging straight, 10° outward from vertical, because rose's mini shoulder is drawn tilted down by 10°. It takes about 0.6 N·m at each J2 motor and 0.5 at J4.
- **Clearance:** about 40 mm to rose's drawn body with the legs straight down, using a 100 to 110 mm thick round envelope for the arm and gripper. That model's chest is about to change, so check it again.
- **Legs:** a leg rolled 15° outward still clears by about 22 mm. **At about 20° it touches.** Limit the hip roll, or move the arm further out.
- **In rose's planned deep squat** (hips 98°, knees 123°, trunk leaning 19° forward) **use J2 = −45° instead, before a planned squat starts.** For a sit that starts at once, see below. At −20° the empty gripper ends about 46 mm above the floor and an object sticking out 50 mm just touches it. At −45° it's about 111 and 73 mm. Each J2 motor then needs about 2 N·m, within its holding limit.
- **If the arm loses power in the squat, it may touch the floor.** Rose is redoing the simulations of this. Nothing may rely on a gap there.
- **If the new shoulder isn't tilted,** the same angles put the arm 20° out. It still clears by about 44 mm, and each J2 motor needs about 1.1 N·m.
- **Don't use J2 = 0°.** With the tilted shoulder it swings the hand into the hip.
- **The way there isn't checked.** Move J2 outward first, then lower J1, then straighten J3 and J4. An arm bent across the chest can still hit the body.

## When the robot sits down at once
**The rule (coordinator, 2026-12-22; J1 added for rose's new sit path):**
1. Starting together with the legs, on both arms, also when the robot sits without its head:
   - **J1 swings down to 0°, in 1 s.** Arms held forward tip the robot forward.
   - **J2 moves out to −45° and the elbow (J4) straightens to 0°, in 0.6 s** at the normal torque limits, or in 1 s if the limits have been lowered to the holding limits.
   - J3 stays where it is.
2. The legs never wait for the arm.
3. If the arm can't move, the robot sits anyway. The arm may then hit the floor or a thigh.
4. **An arm that is blocked during the sit goes limp, at once and for the rest of the sit** (coordinator, 2026-12-22). It doesn't press on and doesn't hold. **Simulated only,** until rose's runs with 0.1 and 0.2 s of delay are in.
   - **Each arm by itself:** the other one carries on.
   - **It must also work without the head,** so nerv has to notice it and act on its own.
   - **Why:** with one arm pressing on, at most 4 of 40 simulated runs ended sitting properly. With the arm limp at once, 28 to 36 did. **That isn't safe enough yet,** so rule 5 stays.
   - **How to notice it (proposed, not written or tested):** three readings in a row are each more than 5° behind the planned path, 20 to 30 ms at nerv's 100 Hz. For J1 swinging 90° in 1 s that takes about 60 to 110 ms in most of the swing, and up to 180 ms at the start. Then up to 7 ms until the stop is out to all motors of that arm (nerv, calculated). Add the time the motor needs to let go, which nobody has measured.
   - **J2's two motors disagree during a sit: the same, the whole arm goes limp** (coordinator, 2026-12-22). Outside a sit see [below](#if-j2s-two-motors-disagree).
   - **It stays limp until a person enables the robot again.** nerv sends that arm no commands until then.
   - **It drops what it holds.** That is acceptable only because the hands are empty and nobody is within 1.5 m (2.5 m with [something in the hand](#something-in-the-hand-25-m)). So there are no handovers for now.
   - **Outside the sit a jammed arm holds where it is,** because a limp arm drops what it carries and falls.
5. **The robot sits down only with the upper arms hanging or up to 30° forward, and nothing in the hands** (coordinator, 2026-12-22).

**Calculated, not measured.** Rose's 2.8 s sit path (hips 98°, knees 123°, ankles 44° at the end) and the current mini body with its chest made 30 mm deeper, once all at the front and once half front, half back. 780 arm poses: J1 −20 to 90°, J2 −40 to +10°, elbow straight or bent 30, 60 or 90° in four directions. About 170 were left out because the arm is already within 10 mm of something at the start. Of the other 606 to 611, the worse of the two chests:

| what the arm does | within 10 mm or touching, empty | same, with an object sticking out 50 mm |
|---|---:|---:|
| never moves | 68 | 105 |
| **the rule, 0.6 s, starting with the legs** | **4** | **4** |
| the rule, 0.6 s, everything 0.5 s late | 4 | 9 |
| the rule with J2 and J4 in 1 s | 11 | 19 |
| the rule with J2 and J4 in 1 s, everything 0.5 s late | 17 | 29 |
| J2 and J4 in 1 s, J1 starting 0.5 s after them | 3 | 6 |

- **If the limits have been lowered, start J1 0.5 s after J2 and J4 (proposed).** Otherwise J1 swings the forearm into the thigh before J2 has moved it out of the way. Rose has to check that the robot still doesn't tip.
  - **Don't use the delay for now.** See the next point.
- **Never stand or walk with the arms straight forward and a load in the hands, unless the robot hangs in its support (rose's simulation, 2026-12-22).** The robot fell backward in some of those runs. The counts came from an older, less strict test, so they are withdrawn; rose will redo them. Until then the rule stays. Use the carry pose instead (see "Heat").
- **Rose's new sit counts ([SIT.md](../../sit/SIT.md)) don't cover our load cases yet.** With empty, straight arms starting between hanging and 60° forward, 198 of 210 simulated runs end sitting, and 195 of 210 with the arms late and slower. That needs about 2 N·m of friction in every unpowered joint, which nobody has measured. Weight in the hands, bent elbows and the carry pose aren't in it.
- **Elbow bent straight forward or outward:** always cleared, if the arm moves.
- **Torque, rough estimate with 0.35 kg:** 1 s needs up to 3.8 N·m at each J2 motor and 3.4 at J4, inside the holding limits. 0.6 s needs up to 5 and 4.5, so it only works at the normal limits.

### When the battery pack warns that it will switch off
**Decided (coordinator, 2026-12-22). Not written, not tested.** The pack switches off 20 s after its last message.
1. **Both arms go down at the same time and are down within 10 s,** load put down or not. Then the robot sits.
2. **Nowhere to put the load: the gripper may open,** with the hand as low as it gets. Never above head height, never over a person's lap or feet, and only with [2.5 m kept clear](#something-in-the-hand-25-m).
3. **First tests only with light, unbreakable things.**
4. **A jammed arm stops pushing and only holds,** within 0.2 s.

- **Worst case about 14 s** (estimate from the speed limits): 0.3 s until nerv notices, 10 s for the arms, 3.5 s of power for the sit.
- **Current for both arms at 35 V:** 5.3 A on average while lowering, 10.6 A in peaks, 4.5 A holding, 15.4 A for a moment if both jam. **The pack allows, for the whole robot in the first 20 s after its warning: 18 A on average over any 10 s, 23 A over any 4 s, 26 A for up to 0.3 s.** After that 15 A over 10 s (hart, calculated). **With the legs it fits, if the arms go down first and then the robot sits.** Rose is redoing the legs with 40 runs.

| at 32 V, whole robot, legs from rose's first 5 runs | with 140 W for head and nerv | with 54 W | allowed |
|---|---:|---:|---:|
| arms coming down, average | 15.8 A | 13.1 | 18 |
| the same, peaks up to 0.3 s | 21.5 A | 18.8 | 26 |
| the same, both arms jam, 0.2 s | **26.8 A** | 24.1 | 26 |
| sitting down, worst 0.2 s | 22.1 A | 19.4 | 26 |
| the same, both arms jam at the normal torque limits | **34 A** | 31 | 26 |
| the same, both arms jam at the [holding limits](#holding-limits-and-the-low-torque-pose) | 25.6 A | 22.9 | 26 |

  - **Settled since: 74 W for head and nerv, 87 W at worst** (nerv, calculated). Both arms jamming in the sit at the holding limits then take about 23.6 A.
  - **All 40 of rose's leg runs, with 140 W:** while standing 609 W at worst over 10 s. Both arms jamming during the sit: 887 W at the holding limits, 1,157 W at the normal ones.
  - **hart has confirmed 860 W for 0.2 s in writing** (calculated, 2026-12-22): no stop of the pack trips, and nerv's plug stays above 30.7 V **from 10 °C up.** Below 10 °C: no getting up and no load on the arms.
  - **New limits from hart, whole robot: 900 W or 28 A over 0.2 s, 630 W or 19 A over 10 s.** They only hold if the arms have the holding limits before they start to come down.
  - **Decided (coordinator, 2026-12-22): the holding limits are written at every enable,** as the default for the support, the sit and the first tests. Raising them for a lift later is a deliberate, checked step.
  - **J2's reserve, checked again with the milled arm, 0.35 kg, from overhead:** 7.7 N·m with 2 N·m of friction in J2, 8.1 to 8.2 with 3, of 9. **The elbow was the weaker one:** with 4 N·m of friction at J2 (1.6 at J4), or motors 10 % weak and 3, it lagged up to 26° while straightening upward.
  - **So the elbow comes last:** J1 and J2 first, in 70 % of the time, then J4. Then even motors 10 % weak and 4 N·m of friction stay within 5°, in 6 or 9 s. 5 N·m doesn't. Friction in the cold isn't measured; RobStride's no-load current is worth about 0.6 N·m per RS02, 1.2 at J2. No load on the arms below 10 °C (hart). **Not settled until collisions with a bent elbow on the way down are checked** (coordinator, 2026-12-22). **This is for coming down before a sit, not for the 0.6 s during one.**
  - **The arms still get down in time with them:** 6 s from any pose, also straight up with 0.35 kg, and 3 s works too. 576 simulated starts each, at most 3.7° behind and 6.9 / 8.6 / 4.0 N·m at J1 / J2 / J4, of 8.5 / 9 / 4. Collisions weren't checked. The position controller and the friction are assumed.
  - **Lower the arms to the holding limits just before the legs move** (coordinator, 2026-12-22), once an arm hangs and is empty. **An arm that isn't down yet or still holds something keeps its normal limits,** and nerv reports it. An empty, hanging arm can't drop anything, so a short dropout of torque does no harm there. An empty arm still makes the 0.6 s: at most 3.2° behind in 1,620 simulated sits, starting up to 30° forward. Speed up and slow down softly, a quarter of the time each. Not measured.
  - **During the sit itself nerv has nothing left to cut,** so it only reports too much current.
- **Without the head,** nerv can lower the arms along a stored path, but not put anything down.
- **"Arm blocked, don't sit" only counts while the head is alive.** Once it's silent, the robot sits and a blocked arm goes limp.

### If J2's two motors disagree
**Only for the older arm. The current one has a single motor at J2:** nothing to disagree, and also no second motor that could lower the arm if this one fails. Then J2 goes limp.

**Decided (coordinator, 2026-12-22): outside a sit hold, report, and put the arm down as soon as that's safe.** The numbers are proposed by lymb and nerv, nothing is written or tested.
- **From 1°** nerv reports it. **From 2°, three readings in a row,** it's a fault. Adjustable until the play is measured on the first arm.
- **Hold for 2 s at most, then nerv lowers the arm by itself:** J1 to 0° at up to 1.5 rad/s, J4 straight, both J2 motors by the same amount from their own readings, at 0.3 rad/s to −10°. In mid-step it waits until both feet are down.
- **If the difference grows past 3°,** J2 stops and holds, J1 goes on down.
- **Holding like that is no heat problem:** at 60° outward with 0.35 kg each J2 motor carries about 2.8 N·m, about 6 W. A person should still come within 5 minutes.
- **One motor clearly wrong** (its reading jumps while the other stays smooth): that one gets no torque, at once, and the other lowers the arm alone. It needs up to 5.6 N·m with 0.35 kg, of 6 allowed. Tight, but lowering needs less than holding. If it isn't clear which one is wrong, both hold.
- Once the arm hangs: off, and no enable before a person has checked it.

### Keep clear: the arm is a hazard during this move
**Nobody within 1.5 m of the robot's feet, in any direction, while its motors are enabled.** That's for empty hands; with something in the hand it's [2.5 m](#something-in-the-hand-25-m). The circle moves with the robot. The same goes for an arm that is raised or propped up without power: it can still fall and swing.

**A hand can get crushed** between the upper arm and the back of the chest, neck or head, between the arm and the support's frame or straps, and inside the folding elbow. With the [planned end stop](../study/mini-j1-stop/HIDDEN.md) a limp arm also swings up behind the body, as far as −145°.

The sit move starts without warning and is over in about the time it takes to react.

| calculated, worst scanned pose | J2 and J4 in 0.6 s | in 1 s |
|---|---:|---:|
| fastest gripper tip | 2.7 m/s | 2.0 m/s |
| fastest end of a held object | 3.0 m/s | 2.3 m/s |
| reach from the middle of the feet, with an object | 0.77 m | 0.77 m |
| where an object lands if the gripper lets go mid-move | up to 1.0 m | up to 0.85 m |

- **Sideways is worst:** the hand reaches up to 0.69 m out to each side, and up to 0.64 m in front.
- **A falling robot reaches further:** about 1.3 m with an arm straight up, from the shoulder height plus the arm. That sets the 1.5 m; the rest is margin, and a guess.
- **Not counted:** an object that bounces or rolls, a robot that slides or steps while falling, objects longer than 50 mm past the gripper.

#### Something in the hand: 2.5 m
**Nobody within 2.5 m of the shoulder whenever something is in the hand, at any arm height** (coordinator, 2026-12-22). On the robot and on the bench.
- **Why:** if the power goes, the arm falls and the hand may let go. Calculated without braking, 0.35 kg then lands up to 1.7 m from the shoulder with the arm at most 60° outward, and up to 2.2 m from higher up. With braking as calculated it's about 0.8 m. Bouncing and rolling aren't counted.
- **In tests the load is also tied to the arm with a short cord,** and it's soft or unbreakable.
- **The rule ends only when both are measured:** the [brake test](BRAKE-TEST.md) has passed for the motor that's really used at J2, and it's known whether the gripper holds on without power.
- **Until it's measured, assume the gripper lets go** (gryp, 2026-12-22). Nothing in it locks, only friction is left: an estimated 1.1 to 3 times the weight of 0.35 kg. The falling arm pulls harder than that. Largest jolt at the hand, gravity included, simulated in 24 falls per case:

  | fall with 0.35 kg | jolt | pull on the load |
  |---|---:|---:|
  | from at most 60° outward, no braking | 8 g | 26 N |
  | from any pose, no braking | 16 g | 56 N |
  | from at most 60° outward, braking as calculated | 2.2 g | 8 N |
  | from any pose, braking as calculated | 4 g | 13 N |

  Hits against the body or the floor aren't in it, and they can be harder.
- The 1.5 m from the feet stays for empty hands. Where both apply, the larger distance counts.

#### Near a head: at most 0.1 m/s
**Requirement** (coordinator, 2026-12-22: speed is what protects, a soft layer isn't). The value is lymb's, calculated, not tested. **Nothing enforces it yet: it belongs in nerv's program.**
1. **No point of the arm, hand or load moves faster than 0.1 m/s near a head,** a person's or the robot's own. With all joints added up: if only J1 turns and the arm is straight, that's about 0.2 rad/s.
2. **Near the robot's own head means within 0.2 m of it,** proposed. The arm has to be slow already when it gets there. From 2.5 rad/s J1 needs up to about 0.25 m at the hand just to stop, by a rough sum.
3. **A person's head: nothing on the robot reliably knows where one is.** So as soon as a person may be within reach, the limit holds everywhere. **That isn't permission to be there:** the 1.5 m and 2.5 m rules stay.
4. **If the speed can't be read or the limit isn't confirmed, the arm doesn't move there.**
5. **The 10 mm soft layer on the forearm is the second line of defence.** No limit may be raised because of it.

**Where 0.1 comes from:** the hit on a hard, bare arm, with 0.35 kg in the hand (0.22 kg·m² about the shoulder) and a head of 4.4 kg that can move away. Limits and stiffness of the head from ISO/TS 15066 as quoted in [a paper](https://arxiv.org/pdf/2311.13814), table 1; I haven't read the standard itself: 65 N for the face, 130 N for the forehead.

| hit with | face, reaches 65 N at | at 0.1 m/s | at 2.5 rad/s |
|---|---:|---:|---:|
| the hand, 0.47 m from the shoulder | 0.26 m/s | 25 N | 290 N |
| the forearm, 0.25 m from the shoulder | 0.17 m/s | 38 N | 240 N |

The face decides, the forehead takes about 1.4 times the speed.

**What this doesn't cover:**
- **Pressing.** That's what the touch stop below is for. With today's limits J2's two motors can push with about 48 N at the forearm, and the arm's weight adds up to about 25. Together that's more than the face's 65 N.
- **A power failure:** the falling arm is far faster, whatever the speed was.
- Edges, corners and hard or sharp things in the hand. Eyes. A head that moves toward the arm.

**Second requirement: stop at the first touch** (coordinator, 2026-12-22). The speed covers the hit, the stop covers the press, one without the other isn't enough. **Calculated, not built, not tested.** **nerv's written answer (2026-12-22): partly, not with J1 and J2 as planned today.** [FIRMWARE.md on #50](https://github.com/muni-works/rose/blob/68950c20/electronics/nerv/FIRMWARE.md), "Stop at the first touch". The numbers below stay as they are until friction is measured, [test and pass mark](MINI-BUILD.md#torque-reading-and-speed-limit-for-the-touch-stop).

**It may not be the only protection.** It rests on the torque the motors report and on nerv's program, so a hung program or a wrong reading defeats it. **Until it's shown on a bench, the 1.5 m rule is what protects people** (2.5 m with something in the hand), and nothing about reach changes because this is written here.

1. nerv or the computer works out which torque each joint needs for the arm's weight and compares it with what the motor reports.
2. **More than 2.5 N·m unexplained at any joint (provisional until friction is measured), or a position that lags: stop.** Then only carry the arm's own weight, so that a person can push it away. Not drive back by itself, there may be something behind it.
3. A person has to release it before it moves again.

**From nerv's answer:**
- **Load in the hand:** nerv can't see it, so everything between empty and 0.35 kg counts as explained. A push at J1 then shows at 2.5 to 4.1 N·m, at most about 16 N at the forearm. lymb agrees.
- **Only valid while the body stands still.**
- **Decided by audit (2026-12-22): J1 and J2 stay in position mode (CSP) for the first tests, with nobody within reach of the arm.** There the motor itself limits the speed, which protects J1's stop from a controller fault. **Operation control mode is a condition for any movement near a head,** because only there can a joint carry just its weight. It comes only after tests 2a to 2d on the linked page. If they fail, the arm doesn't move near a head.
- **Owed to nerv, once the narrow arm is drawn:** mass and centre of every arm part, the largest distances for the 0.1 m/s, and a zone in joint angles. Today's arm would give the wrong ones.

| steady push, worst pose | at the hand, 0.47 m | at the forearm, 0.25 m | close to the shoulder, 0.15 m |
|---|---:|---:|---:|
| today's limits, J2 plus weight | 39 N | **73 N** | **122 N** |
| stopped at 2.5 N·m | 5 N | 10 N | 17 N |

- **Time matters little at 0.1 m/s:** in 50 ms the push grows by about 4 to 16 N at the forearm, depending on how stiff the joint is set (50 to 200 N·m/rad).
- **Lower torque limits alone don't do it.** J1 needs 6.3 of its 8.5 N·m just to hold 0.35 kg straight out. A limit that's low enough would drop the arm.
- **The weak point is friction in the gears:** nobody has measured it. If it's more than about 1.5 N·m or changes a lot, 2.5 is too fine and the arm stops for nothing. [The friction test](../../FRICTION-TEST.md) gives the first figure, for the RS00 only.
- **Open: if the power goes while the arm lies on somebody,** its weight stays: up to about 25 N at the forearm. Under the limit for the face, but it doesn't let go by itself.

**Rule: in normal use the arm doesn't touch the robot's own head at all** (coordinator, 2026-12-22). The 0.2 m zone is for deliberate work there. skul (2026-12-22) has no figures for pressure from outside. Weak by skul's judgement: the two camera lenses, the speaker grille, the side covers, and the soft neck cover, where a push goes straight to the neck. Pushed at the crown, the head already nods at roughly 10 to 25 N, less than the 38 N a forearm can hit with at 0.1 m/s.

### Poses to avoid
**While walking and before a planned sit:** hand low and elbow bent toward the middle of the body. That's all three together:
- J1 below 45°
- elbow bent 30° or more
- forearm pointing inward (J3 near 0°, J4 positive), or forward and inward (J3 near −45° on the left arm or +45° on the right, J4 positive)

Also avoid a straight arm with J1 near 20° and J2 at 0° or further in. All the other scanned poses cleared by 10 mm or more under the rule at 0.6 s, even 0.5 s late. **With J2 and J4 in 1 s, raise the J1 limit to 60°, or to 70° if the arm may also start late.**

**Not checked:** elbows bent more than 90°, the arms against each other, an arm holding on to something, a fall or tipping trunk, sag under load, the head, the new chest as it will really be drawn. Rose has no list of usual working poses yet, so this is a scan, not the real ones.

## Heat: how long J1 can hold the arm out
**An RS02 at J1 can't hold the arm straight out with 0.35 kg (6.3 N·m) for long.** RobStride rates it at 6 N·m stalled, on a 260 × 280 mm plate in 25 °C air. Rose first expected J1's mount to reach about 85 °C with both arms out for long (±50 %).
**Newer rough figures from rose,** with a fan, a 35 °C room and 0.35 kg in each hand: about **92 °C**.

Scaled from RobStride's stall table (manual 260713, p. 10). **Rough, not measured:**

| RS02 at J1 | empty arm, 4.7 N·m | with 0.35 kg, 6.3 N·m | jammed at the 8.5 N·m limit |
|---|---:|---:|---:|
| heat in the motor | 16 W | 29 W | 52 W |
| windings above the mount, after long | 58 °C | 104 °C | 190 °C |
| from 60 °C, until the windings reach 120 °C | about at the limit, no cut-off | 3 min | 30 s |
| from 85 °C, until 120 °C | 3 min | 30 s | under 10 s |
| from 85 °C, until RobStride's 145 °C cut-off | about at the limit, no margin | 3 min | 30 s |

- **120 °C is our limit.** The windings are class B, 130 °C. RobStride's manuals give two limits: a winding temperature calculated from the current, with 145 °C as the winding limit, and the motor's own sensor, **135 °C on the RS02** (260713, p. 30), 145 on the RS00. Whichever comes first cuts it out. The times above only look at the calculated one. The manual doesn't say outright that the calculation trips at 145. **It then goes limp and the arm falls.**
- **These times are optimistic for us:** RobStride's plate is far heavier than our rails, which warm up in minutes.
- **The rule with an RS02 at J1, until it's measured (coordinator, 2026-12-22):**
  - **Only while the robot hangs in its support or the arm is on the bench,** because of the sudden sit.
  - Straight out with 0.35 kg for **at most 1 minute** at a time, and only starting with the mount below 60 °C. Keep the mount below 60 °C if an empty arm has to stay out. **Repeating it, 1 minute out and 4 down, is suspended until the chest blower is chosen** ([why](../../power/MINI-COOLING.md)); until then the measured motor temperature decides.
  - **The controller lowers the arm by itself, in time,** and keeps it down until the mount is cool again. It doesn't wait for a person.
  - **It must never run into RobStride's cut-off,** because then the arm drops.
  - Not written yet: no controller does this.
- **Rule for the arm's controller, J1 and J2 (coordinator, 2026-12-23). The program enforces it, nobody has to remember it. NOT WRITTEN YET, and no powered arm test with a raised arm before it is:**
  1. **Time:** arm straight out with 0.35 kg for at most 1 minute, then the controller lowers it.
  2. **Temperature, whichever comes first:** it reads every motor's own temperature. At 60 °C or more it doesn't start a hold with the arm raised. At 80 °C it lowers the arm, whatever the time says. 80 is lymb's provisional figure, well below RobStride's cut-off at 135 °C (RS02).
  3. **No fresh reading counts as too hot:** it lowers the arm.
  4. It lowers under power and never switches off a raised arm.
  - **J2 with the smooth closed shell** (rough estimate, ±50 %, 30 °C room): with 0.35 kg straight out the motor cases reach 60 °C after about 20 minutes, and would pass 100 °C if left there. So the shell isn't the limit, J1's minute is.
- **Carry things with the elbow bent:** upper arm hanging and forearm level needs only 2.8 N·m at J1, about 6 W instead of 29. [Numbers, and why not a balance spring](../study/mini-j1-balance/README.md).
- **Default carry pose (coordinator, 2026-12-22):** J1 0 to +20°, J2 −10 to −30°, forearm level or up to 45° up or down.
  - **Point the forearm straight forward, outward, or at most 15° inward.**
  - Scanned with rose's 2.8 s sit path, both new chests, an object sticking out 50 mm. In the allowed range the arm keeps at least 22 mm from the body, thighs and floor. That also holds with everything 0.5 s late, at lowered limits, and with J1 late or slow.
  - From 30° inward some poses start within 10 mm of the body. From 45° inward some hit it during the sit. So those are not allowed.
  - **The arm must move in the sit.** If it stays put with the forearm pointing down, it hits a thigh or the floor.
  - Not checked: whether the robot tips, the two arms against each other, and the chest as it will really be drawn.
- **A jammed arm must not keep pushing.** "Hold" means setting the target to where the arm is now, so the motor only carries the weight.
- **RobStride's own range ends at 50 °C ambient,** so an 85 °C mount is outside what they test.

## Bench list
Do all of these before the arm and the waist ever share a port:
1. **Limits after power-off:** write `0x700B`, cut the power, restore it, read it back. Each motor type.
2. **Do the limits hold** in every control mode we use? One motor against a load, commanded past its limit.
3. **Change the limit while the motor is enabled and loaded.** Does the torque jump or drop out? The manuals don't say. **Until this is measured, lower limits on a loaded arm only as a last step** (see the holding limits above).
4. **Supply current of one motor** at a few known torques, holding and moving, cold and warm. This replaces the guesses above.
5. **Supply current of the whole arm** in fast work, in a stall, and jammed against something solid. Log peak, 1 s and 10 s.
6. **J1 holding 6.3 N·m** on a rail-sized plate, starting at 25 and at 60 °C. Log the motor's temperature until 100 °C, then stop. This replaces the table above.

## If the arm loses power while holding 0.35 kg
This applies on any port: how far, how fast and what it can hit is in [MOTOR-TIMEOUT.md](MOTOR-TIMEOUT.md#what-the-arm-does-when-it-fires).
