# Lymb mini: build guide, folded frame (2026-12-22)

> **Older frame.** The current arm is the aluminum one: [SHEET.md](../study/layout/SHEET.md), parts in [MINI-PARTS.md](MINI-PARTS.md), assembly in [MINI-ASSEMBLY.md](MINI-ASSEMBLY.md). Only the motor list here is up to date.

**Decision (Cam, 2026-12-22): the mini is built on the folded frame, `arm/lymb_mini_folded.loon`.** It replaces the kit frame
(`fab-kit/lymb-mini/`) and the billet frame (`fab-bones/lymb-mini/`). The lymb and lymb max kits are parked for a redesign.

> **NOT READY TO MAKE.** Nothing is quoted, uploaded or ordered, and nothing will be without Cam's OK. There are no cut files yet.
> What is left to settle first: [MINI-READINESS.md](MINI-READINESS.md).

Numbers are marked **C** calculated, **E** estimated, **Q** quoted (there are none).

**The arm:** 5 DOF, 175 mm upper + 186 mm forearm = 361 mm from J2 to the tool face. No wrist pitch. Used on a desk, or on
rose's shoulder without the base (part 1).

## Do not use yet
| what | until |
|---|---|
| **The new end-stop range (limp swing back to −145°) while the robot hangs in its support** | rose has placed the lifting eyes and straps and checked that the arm clears them. The arm may touch the straps |
| **J1 beyond ±60° or faster than 1.5 rad/s, or with the elbow free.** The elbow is strapped straight and the block at +65° has soft padding (section 4) | the end-stop spring is fitted (section 4, step 0) |
| **J1 above +90°, the robot leaning more than 20°, or more than 0.35 kg in the hand,** with the spring fitted | the first tests are done and the coordinator changes the rule ([why](../study/arm-range/README.md#narrow-shoulder-where-the-end-stops-go)). **Coordinator's rule, 2026-12-22.** J2's 60° limit doesn't protect J1's stop |
| **Raised arms, rule 1, counts now. A raised arm on the narrow shoulders, even with the robot in its support: tied down or left off** (coordinator, 2026-12-23) | **all three are true:** (1) the chest and waist parts from rose's new drawings are built and have been measured, (2) the first RS02 has passed its [brake check](#does-an-unpowered-rs02-brake), (3) the coordinator has said yes in writing. Then rule 3 counts instead. Why: the old side frame is too weak. Steel straps, a front plate and crossbars are proposed instead of the aluminium tabs (rose), not finished. By hand the old tabs have a factor of 2.3 at 10 N·m, less at the screw holes, 0.9 at 50 and 0.5 at 105. **It counts whatever the cause, a limp fall too, so a torque limit in the motor isn't enough:** a limp arm from 40° outward already brings about 15 N·m at J2's soft stop, from 60° about 23, and the first tests were planned with up to 50. Tests on the bench, without the frame, aren't affected |
| **Raised arms, rule 2, counts now. An arm more than 60° outward (J2 below −60°), also not in the support** | the same three are true, then rule 3 counts instead. Why: the arm has to be strong enough for a limp fall from there ([what that costs](../study/mini-j1-stop/HIDDEN.md#what-a-stronger-arm-would-cost)). **Coordinator's rule for the first tests, 2026-12-22** |
| **Raised arms, rule 3, replaces 1 and 2 once those three are true.** Only one raised arm at a time, only with the robot in its support, and **nothing in the hand of an arm raised above level** (coordinator, 2026-12-23) | the empty-hand part ends when the chest is checked for 230 N·m, or the fall is slowed. All other rows of this table count next to rule 3. A limp fall sideways onto J2's stop tilts the chest's plate with up to **180 N·m from straight up with an empty hand, 230 with 0.35 kg; from level 130 and 161** (C, motors not braking, nothing measured). The chest was only checked for 180 |
| **Power on an arm that has slipped or fallen limp from above 40°** (coordinator, 2026-12-23) | a person has done the [check by hand](#after-a-slip-or-a-limp-fall) and it passed |
| **Sitting down with the arms further forward than 30°, or with anything in the hands** | the coordinator changes the rule ([MINI-POWER.md](MINI-POWER.md#when-the-robot-sits-down-at-once)) |
| **J2 more than 5° inward** (toward the body) | never: at 10° the arm touches the cover of J1's spring. **Once J2's [own stop](../study/mini-j1-stop/HIDDEN.md#j2s-own-stop) is fitted, the software limit is −4°** |
| **An arm more than 40° outward while J2's soft part is missing, cracked or unchecked** | it's fitted and was checked before this session |
| **The first bent arm on the robot** | it has passed the load test: 29 N·m, below |
| **Any arm straight out sideways** | one milled part 4 has held 60 N·m three times ([why](../study/mini-j1-stop/HIDDEN.md#what-a-stronger-arm-would-cost)) |
| **J1's plate in 5 mm 6061-T6: not accepted yet** | rose's full calculation holds with post load and spring hit together, and the frame behind it is checked for 12 kN |

## 1. Parts
**OUTDATED, DO NOT MAKE (2026-12-24).** These metal parts belong to the older arm, their files are gone. The current ones, 383 mm shoulders, are in [SHEET.md](../study/layout/SHEET.md), screws and purchases in [MINI-PARTS.md](MINI-PARTS.md). The current arm has one RS02 at J2, not two. Sections 1 to 3 wait to be rewritten for it.

Parts 7 and 8 are 5052-H32 sheet, the others 6061-T6. Masses are from the model with holes cut (C).

**Parts 3, 4 and 5 are drawn as milled 6061-T6** (Cam 2026-12-22, thicker version agreed with the coordinator 2026-12-23), in `lymb_mini_folded.loon`. By calculation (block model, ±20 %, guaranteed yield 240 MPa) they start to bend at 118 to 122 N·m at the shoulder. That's 1.5 times the 80 the arm may feel. About 230 g more per arm than the bent ones. **Exported and compared with the drawing 2026-12-23, and the shells now fit them:** they run into the upper shell by about 2 mm and the forearm shell by about 3 to 4. [Which falls that covers](../study/arm-range/README.md#bare-metal-stops-without-anything-soft-2026-12-23).

| # | part | sheet | bends | qty | mass each (C) |
|---|---|---|---:|---:|---:|
| 1 | Chest plate, and a stop block in 42CrMo4 (70 g). The desk base is gone. Outline waits for rose | 4 mm | 0 | 1 | 91 g |
| 2 | Turret, J1 to J2, milled 6061-T6, with J2's stops ([why](../study/arm-range/README.md#plain-stop-and-part-2-drawn)) | milled | 0 | 1 | 314 g |
| 3 | Upper proximal, J2 to J3, milled: one right, one mirrored | 4.5 mm | 0 | 2 | 124 g |
| 4 | Upper distal, J3 to J4, milled | 13 mm at J3, 12 at J4 | 0 | 1 | 202 g |
| 5 | Forearm, J4 to J7, milled | 9 mm | 0 | 1 | 173 g |
| 6 | Tool flange Ø48 × 7.2, 6061-T6, CNC | | 0 | 1 | 30 g |
| 7 | Output spacer Ø29, for J2 (2) and J3 (1) | 1.6 mm (.063") | 0 | 3 | 2 g |
| 8 | J4 output spacer Ø34 | 1.6 mm (.063") | 0 | 1 | 4 g |

430 g of this moves past J2. The four shell prints per arm are not the chosen look (2026-12-23): the smooth closed shells in `arm/lymb_mini.loon` are the target.

## 2. Motors
| joint | motor | mass |
|---|---|---:|
| J1 yaw (shoulder pitch on rose) | **RS02** (Cam, 2026-12-22, final for the first build) | 380 g |
| J2 shoulder pitch | RS02, one motor | 380 g |
| J3 upper-arm roll | RS00 | 310 g |
| J4 elbow | RS00 | 310 g |
| J7 tool roll | EL05 | 242 g |

Five motors: RS02 × 2, RS00 × 2, EL05 × 1, plus the hand's own. **This is the current 383 mm aluminum arm.** The folded frame on the rest of this page had six, with two RS02 at J2 and an RS02 at J3. Its screws below don't fit the current arm: use [MINI-PARTS.md](MINI-PARTS.md#screws-for-one-arm).

## 3. Fasteners (from the design; confirm lengths against a real motor before buying)
| joint | screw | qty |
|---|---|---:|
| J1 | see [MINI-PARTS.md](MINI-PARTS.md#screws-for-one-arm) | |
| J2 fronts to part 3 | M3×10 flat head | 18 |
| J2 outputs to turret, through spacers | M4×16 SHCS, cut to 14 | 12 |
| J3 front to part 3 | M3×10 flat head | 6 |
| J3 output to part 4, through a spacer | **open,** M4×14 is deeper than the rule below | 6 |
| J4 back to part 4 | **open,** M3×10 flat head is deeper than the rule below: the thread is only 4 mm deep | 4 |
| J4 output to part 5, through a spacer | **open,** M3×12 is deeper than the rule below | 6 |
| J7 back to part 5 | M3×16 SHCS, through 9 mm | 4 |
| J7 output to tool flange | M4×10 flat head | 6 |
| Tool to flange | M5×10 SHCS, on a **38 mm** circle (was 34, which cut into the M4 heads). No tool uses it yet: the chuk's arm half bolts straight to the EL05 | 4 |
| Shells to tapped holes in parts 3, 4 and 5 | M3×8 | 8 |

**How deep a screw goes into a motor** (checked 2026-12-22, by calculation, sheet parts as in the table above). Counted from the surface the part sits on. For an output that's the output's own surface, not the motor's face. **The rule on the bench:** hole depth minus 1.5 mm at an output, minus 1.0 at a back or front.

| screw | reaches in | hole | at most | |
|---|---:|---:|---:|---|
| **J2 output, M4×10** | **5.2 mm** | 6 | 4.5 | too deep |
| **J3 output, M4×14** | **6.05** | 6 | 4.5 | **no,** hits the bottom |
| **J4 output, M3×12** | **4.05** | 5 | 3.5 | too deep |
| **J4 back, M3×10** | **3.65** | 4 | 3.0 | too deep |
| **J7 back, M3×12** | **5.65** | 8 | 7.0 | too short: the thread starts 1.9 mm in, so it holds on 3.75 |
| **J7 output, M4×10** | **2.8** | 3 | | **no** (audit): only 0.2 mm left |
| J2 and J3 fronts, M3×10 | 6.8 | 8 | 7.0 | fine |

The RS02's output holes are 6 mm deep in RobStride's 3D file, the manual says at least 7; the table uses 6 (corrected 2026-12-23). The other reserves are too small for an unmeasured motor. **No screw is bought from this table:** parts 3 to 5 get redrawn with other thicknesses, and the lengths are set then.

## 4. Order of assembly
0. **Bench each motor alone** on a 48 V current-limited supply with an e-stop in line. Set CAN IDs and measure thread depth on every motor face.
   **Before enabling any motor, at every start, set its CAN timeout and read it back** ([MOTOR-TIMEOUT.md](MOTOR-TIMEOUT.md)). The arm falls when it fires, so keep a rest under it.
   **Set each motor's torque limit and read it back the same way,** and do the current tests before the arm shares a port ([MINI-POWER.md](MINI-POWER.md)).
   **Keep-clear circle for all bench work and first tests: nobody within 1 m of J1 while a motor is enabled or the arm is propped up.** A limp arm hanging from J1 swings back up several times off its end stop. It reaches 0.47 m with the gripper; the rest is margin (E).
   **With the arm on rose, keep 1.5 m from the robot's feet instead:** the arm swings out without warning when the robot sits down at once ([MINI-POWER.md](MINI-POWER.md)).
   **With anything in the hand: nobody within 2.5 m of the shoulder, at any arm height** (coordinator, 2026-12-22). On the bench too. In tests the load is tied to the arm with a short cord and is soft or unbreakable. [Why, and when it ends](MINI-POWER.md#something-in-the-hand-25-m).
   **Nobody within reach of the arm while it's powered,** or while it's raised or propped up without power: it can still fall and swing. **A hand can get crushed** between the upper arm and the back of the chest, neck or head, between the arm and the support's frame or straps, and inside the folding elbow. With the [planned end stop](../study/mini-j1-stop/HIDDEN.md) a limp arm also swings up behind the body, as far as −145°.
   **Until J1 has its end-stop spring, only on the bench or hanging in the support** (coordinator, 2026-12-22): J1 never beyond ±60°, at most 1.5 rad/s, **elbow strapped straight and a softly padded block at +65°.** ±60° counts only with both. Nobody lifts the limp arm past +60°. A limp fall from higher up into a solid stop bends the arm, and no speed or torque limit helps once the power is off.
   These are software limits, so a fault can still drive J1 higher. **Clamp a solid, padded block in its way at about +65°, to the bench and not to the arm.** It has to take a driven hit: 42 N·m at J1, about 170 N at 250 mm from its axis, with a safety factor of 2.
   **J1 also stays above −60°** (coordinator, 2026-12-22). **±60° alone doesn't keep a limp arm off the block:** with a bent elbow it swings further than where it started, up to about 125° if nothing is in the way (calculated, no friction). What the block and the arm then get, 0.35 kg or empty, started at up to 1.5 rad/s:

   | elbow | soft padding: block / arm | hard padding, three times stiffer: block / arm |
   |---|---:|---:|
   | **strapped straight** | **doesn't reach it** | **doesn't reach it** |
   | strapped, but 10° bent | 7 / 5 N·m | 13 / 11 |
   | strapped at 45° | 21 / 17 | 35 / **31, where the bent arm starts to yield** |
   | limp, within 45° when the power goes, moving at up to 2.5 rad/s | 25 / 11 | 46 / 24 |
   | same, moving at its full 7.6 rad/s | 29 / 18 | 52 / **35** |
   | limp, up to 105° | 30 / 18 | 52 / **34** |

   - **So for the first tests the elbow is strapped straight, within 10°, with J4 not enabled.** A strap doesn't depend on a program. Better a splint along both sides than a loose band: by a rough guess it has to hold about 10 N·m, not calculated.
   - **Without the strap, later but still before the spring:** J4 within ±45° and at most 2.5 rad/s, and only after the swing test's last step. Soft padding either way: it gives about 60 mm at 250 mm from J1's axis under the hit (coordinator, 2026-12-22).
   - The figures are for a flat swing with J2 and J3 held. With J2 limp the arm can also swing sideways, that isn't in them.
   - **Swing test before any power,** block fitted and checked by hand, elbow strapped straight: let the unpowered arm go with a line from outside the keep-clear circle. Empty from −30°, then −45°, then −60°, then the same with 0.35 kg (2.5 m keep-clear, load tied on). It shouldn't touch the block. **Last step, only before tests without the strap:** elbow limp, let go from 20° and then 45° bent, in the same order.
   - **After every swing** write down how far it went and look at the padding. **Stop at the first sign of a hard hit,** then the limit gets smaller.
   - Nothing may stand behind the arm either: from +60° it swings back just as far.
   **J2's motors also get a 2.5 rad/s limit,** set and read back the same way ([MINI-POWER.md](MINI-POWER.md)).
   **On the first RS02, measure the bearing play before the end stops are final:** clamp the body, push and pull with 20 N at 100 mm from the output face, and read a dial gauge there. More than about 0.5 mm in all (0.3°) uses up the stop's reserve; then stop and recalculate.
   **Load test of the first bent arm, before it goes on the robot** (coordinator, 2026-12-22): 29 N·m, 1.25 times the most that a fall from 60° outward brings.
   - Frame only, motors unpowered. Clamp both side plates of part 3 to the bench. J3 turned by 90°, elbow straight and blocked, so that part 4 is loaded sideways, its weak direction.
   - Hang 8.1 kg (80 N) from the tool face, 361 mm from J2's axis. Lower it slowly, hold it for 1 minute, three times. Nobody under it, feet clear.
   - Read a dial gauge at the tool before and after. **Pass: no more than 0.2 mm of lasting change after the second and third time,** no crack or dent at part 4's screw holes. The first time may settle the screws.
   - By calculation part 4 bends at 31 to 37 N·m, ±20 %. **So the test itself may bend it.** Then that part is scrap and the 60° rule has to come down.
1. On the bench: one part 3 onto the front of each J2 motor, centred on its ring, with 3 mm pins in the three plain holes.
2. Bring the two halves together around J3 and screw both onto J3's front. J2's backs end up 2 mm apart.
3. Spacer and part 4 onto J3's output, **before J4 goes on**.
4. J4's back onto part 4.
5. On the bench: J7's back onto part 5, then the tool flange onto J7. Then part 5 onto J4's output, with its spacer.
6. J1 and turret: waits for the end stop. In the sketch, both turret brackets go onto J1's output first, then the arm drops between the cheeks with its two spacers.
   **Then set J2's stop with shims** (not drawn yet), motors unpowered, arm hanging and turned inward by hand:
   - Its metal end has to be at **+7.0° ± 0.3°**, measured with a digital angle gauge between part 2's cheek and part 3. 0° is the arm at right angles to J1's axis.
   - Same angle on both side plates: both blocks touch, and a 0.1 mm feeler doesn't go in on either side.
   - At the metal end the arm still has at least 2 mm to the spring's cover. Write down the angle and the shims.
   - Before each session: the soft part is there and not cracked. Without it a fall from more than about 45° outward can bend the arm.
7. Harness: one trunk with a short branch to each motor, and slack at J1 to J4 (the motors aren't hollow). CAN is terminated at both ends.
8. Power up without shells. Check all six motors answer, set zeros, and jog each joint ±10° looking for rubbing.
9. Shells last.

Thread locker (Loctite 243) on every screw into a motor.

## 5. Still undecided
1. **J1's end stop.** It may not be visible from outside. [Proposal](../study/mini-j1-stop/HIDDEN.md). Parts 1 and 2 wait for it.
2. **Rated payload.** On rose, after the gripper: 0.35 kg with the elbow bent, 0 kg straight out for long, and 0.35 kg straight out for 1 minute at most. On a desk J4 limits it to 1.20 kg at the bare flange, or 0.35 to 0.4 kg after the gripper. A stronger J4 is costed in [MINI-READINESS.md](MINI-READINESS.md), not designed.
3. **Part 5's J7 end**: SendCutSend has to confirm holes that close beside a narrow bend.
4. **Shoulder on rose.** The turret is 103 mm wide over the cheeks in the sketch, up from 93.
5. **Joint limits** in software: J3 **−130 to +130°** for the cable ([why](../study/layout/LIMITS.md#j3)). J2 between −60 and −4° on rose, at 2.5 rad/s, for the first tests ([why](../study/mini-j1-stop/HIDDEN.md#j2s-own-stop)). J1 stays **between −75 and +90°** in the first tests, at 8.5 N·m and 2.5 rad/s ([MINI-POWER.md](MINI-POWER.md)). **Until its spring is fitted: −60 to +60°** and 1.5 rad/s, with the elbow strapped and the padded block (above). The upper limits are the coordinator's (2026-12-22), −75° is 5° before the turned stop's spring begins, and −60° is agreed too, with the block and the swing test in section 4. **These belong in nerv's program, not only on paper. It isn't written yet, so today nothing enforces them.** **No powered arm test before these limits are written and tested,** in nerv or in a separate bench program (coordinator, 2026-12-22). J1 also needs a **soft end stop**: a limp fall into a rigid one bends part 4.
   - **Near a head no part of the arm moves faster than 0.1 m/s, and it stops at the first touch** ([both required](MINI-POWER.md#near-a-head-at-most-01-ms)). Not in any program yet either.
   - **After a hit on J1's stop the arm doesn't move until a person has checked the rings,** and with one broken not before it's repaired (coordinator, 2026-12-22). [How to check](../study/arm-range/README.md#how-a-broken-ring-gets-noticed). **Every hit counts toward the rings' life, first tests too.** [How many are allowed](../study/arm-range/README.md#when-the-rings-get-replaced): none until the bench test has run.
   - **Angles after power-on:** a RobStride counts from 0 to 360° by default, so an arm at −10° reads 350°, and every limit is wrong. **Set `zero_sta` to 1 on all arm motors,** save it and read it back before enabling (manual, section 4.2.2). Then it counts from −180 to +180°. J3 stays within ±130°. **A reading beyond 130 means it was turned by hand or fell past its limit: don't enable it,** look at the wires first and turn it back by hand the way it came.
   - **Reading the angle while a motor isn't enabled:** by the manual the answer to the stop command (type 4) carries it. **Not tried on a real motor yet.** Test it on the first RS00: power off, turn it by hand to several angles, power on, compare.
6. **Cable thickness, loops and plug size.** The cable is drawn 5 mm thick, but needs about **7.5 mm** with its sleeve. The shell opening near the elbow has to grow with it. Loop lengths aren't drawn (about 25 mm inside bend radius), and the plug size is a guess.
7. **Shells** need styling and a turret opening. **And they're too tight in three places** (calculated from the drawing, 2026-12-22, zero pose; an earlier check of mine used shells with square corners and missed it):
   - part 3's right plate runs into the upper shell's 2 mm wall, from x 45 to 103, up to 1.0 mm deep
   - part 5 runs into the forearm shell's wall, from x 223 to 285, up to 1.6 mm deep. The milled part 5 would come out by about 0.5 mm
   - the cable at the elbow (x 119 to 123) goes right through the shell and 1.7 mm out, and it's drawn too thin

   Fix it when the slim arm is drawn. The metal parts themselves don't change.

## 6. Measure on the first arm
| test | what it settles |
|---|---|
| Hold straight out for 30 min at the rated payload, case under 80 °C | the payload claim |
| Sag at 0 and rated payload, in line and with J3 rolled 90° | the channels' sideways stiffness |
| J1 bearing: 1.25× its worst bending moment for an hour, then check play | whether the RS02 is enough at J1 |
| J1 bearing, tilting load from a fall onto J2's stop: 31 N·m, 20 times (1.25 × the 25 N·m from today's 60° limit). Then check play and turning torque | whether falls onto J2's stop are allowed with this bearing. RobStride gives no limit. **Any pose above 60° needs its own figure,** after the [brake test](BRAKE-TEST.md) |
| J1 bearing, side load from the end stop: 770 N sideways, about 15 mm in front of J1's face, 20 times. Then check play and turning torque | whether the first coiled stop is allowed to push on it. RobStride gives no limit. **The [smaller coil](../study/mini-j1-stop/HIDDEN.md) needs about 960 N, the [107 mm stop](../study/arm-range/README.md#narrow-shoulder-where-the-end-stops-go) 1,300 N, 20 times, then 1,600 and 2,200 once each,** about 11 mm in front of the face. [How](#sideways-pull-on-j1s-bearing). **Has to pass before that stop gets built** (coordinator) |
| J1's torque reading against a luggage scale, at about 2.4 and 5 N·m, slowly in and out | whether the motor itself can notice a missing ring in the stop (nerv) |
| J2's cable loop: bend it 180° many times, unpowered, then measure each wire's resistance and look at the insulation. Number of bends not set yet | how long the loop lasts. The wire's maker gives no bending life. **The loop must be replaceable without taking the shoulder motors apart** |
| **Unknown: do the bearings of J1, J3 (RS02) and J4 (RS00) survive a limp fall from level?** Calculated tilting load, empty hand: about 128, 83 and 59 N·m. No published limit. Test not planned yet. Until then the [check by hand](#after-a-slip-or-a-limp-fall) after every fall | whether the 40° limit can ever be raised. **Nobody asks RobStride without Cam** |
| Input capacitance of an RS00, later an RS02, [at 3 V at most](#input-capacitance-of-a-motor) | nerv chooses the port transistors with it. **Until then no real motor on nerv's arm and leg ports** (coordinator): use another supply |
| **How strongly does an RS02 brake with nothing connected?** On the first RS02 that arrives, one check with a [hanging weight](#does-an-unpowered-rs02-brake) (coordinator, 2026-12-23) | how hard a limp arm hits its stop, so whether the limits for raised arms can ever change. RobStride publishes no figure |

### Does an unpowered RS02 brake?
One check, not a test series: run **a** of [BRAKE-TEST.md](BRAKE-TEST.md), with nothing plugged into the motor. Set-up and safety as written there: weight in a closed box, nobody within 2.5 m, released from a distance, screws no deeper than the measured holes allow.
1. Motor clamped with its shaft level, 100 mm radius drum on it. Pull the cord slowly with a scale and write down the friction.
2. Drop **1 kg** by 0.5 m and film the drum at 240 frames per second. Without any braking it would end at 8 to 14 rad/s (C; friction and motor inertia are guesses). **If it ends above 7, stop there:** no braking we could count on at this load.
3. If it stayed below 7, once more with **4.1 kg** (4 N·m).
4. Write down the speed over the last 0.2 m, and whether it had settled. A settled speed is where the motor's braking and friction together hold the weight. lymb puts it into the fall calculation; by itself it doesn't lift any rule. **The mark for "passed" isn't set yet:** it has to be written here before the check is run, and the coordinator decides it.

### After a slip or a limp fall
**Rule (coordinator, 2026-12-23): after a slip or any limp fall from above 40°, no power on that arm until a person has checked J1, J3 and J4 by hand.** If nobody knows how high it was, do the check. The method and the 1 mm are lymb's, not tried yet.

**When the arm is new,** do the check once on both arms and write down how each joint feels and how much it moves. That's what you compare with if the other arm is missing or has fallen too.

**Before you start:** robot sitting or in its support, stop button pressed, motors off, nothing in the hand. Let the arm hang and keep it below 40° the whole time. Fingers out of the shoulder gap and the elbow.

**Look first:** bent or cracked metal, loose screws, a pinched cable, a gap at a seam that wasn't there.

**Then each joint, first on the other arm, then on the one that fell:**

| joint | turn it slowly, about 5 s each way | then rock it: push and pull across its axis, without turning it |
|---|---|---|
| J1 | elbow straight, swing the whole arm forward and back | hold the upper arm close to the shoulder and push it up and down, then pull it away from the chest and push it back |
| J3 | elbow bent to about 90°, use the forearm as a lever and turn the upper arm's lower half | hold the upper arm still above J3 with one hand, rock the elbow forward and back, then sideways |
| J4 | bend and straighten the elbow | hold the elbow still, rock the forearm sideways, across the way it bends |

Do J3 and J4 twice, with the upper arm's lower half turned by 90° the second time. J2 can move too when you rock J1: watch the seam at J1, not the hand.

**It fails if any of these is true:**
- It grinds, clicks, scrapes or catches anywhere, and the other arm doesn't.
- It is clearly harder to turn than the other arm, or hard in one spot and easy in the next. An even, light resistance is normal: that's the gears.
- It rocks more than the other arm: a knock you can feel, or more than 1 mm of extra movement at the seam or 10 cm away from it.
- A joint doesn't turn through the range it had.
- You found something under "Look first".
- **You aren't sure.** That counts as a fail.

**Failed:** the arm stays without power, tied down or taken off. Don't open the motor. Write down which joint and what you felt, and tell the coordinator.
**Passed:** write down the date, how high it fell from, and who checked. Then power is allowed again, first moves slowly, below 40° and with an empty hand.

**A pass doesn't prove the bearing is fine,** small damage may not be felt. So repeat the check after the first hour of use.

### Fixed order for the one RS02
**Not a preference** (coordinator, 2026-12-22). Each step only starts when the ones above it are done and written down. Mark the motor with a label that says which step it has reached.

| | test | power |
|---|---|---|
| 1 | [input capacitance](#input-capacitance-of-a-motor) | 3 V at most |
| 2 | friction, then [braking without power](BRAKE-TEST.md), runs a and b | none |
| 3 | heat at J1, torque reading against the scale, brake runs a2, c and d | supply, **only after Cam's yes** |
| 4 | [60 V test](BRAKE-TEST.md#the-60-v-test-a-second-motor-no-weight), first as the drive for the RS06, then as the tested motor | same |
| 5 | **[sideways pull on the bearing](#sideways-pull-on-j1s-bearing), always last.** It may ruin the motor, and it gets opened afterwards | none |

**The bearing test needs no supply and could be done early, but not with this motor.** Only a second RS02 would allow that. After step 5 the motor goes into no robot and drives no other test.

### Torque reading and speed limit for the touch stop
Written down 2026-12-22, not run. **Part of step 3 above: only with a supply, a written procedure, and Cam's and the coordinator's yes.** After this the [touch stop](MINI-POWER.md#near-a-head-at-most-01-ms) isn't worked on any further on paper.

| | measured | pass |
|---|---|---|
| **1. Torque reading, RS02** | the motor holds a lever with known weights, at 0, 2, 4 and 6 N·m. Each one reached slowly from above and from below, both directions, cold and warm. Reported torque against weight times lever arm | **never more than 1.5 N·m off.** Otherwise 2.5 N·m is too fine and has to go up. At the mark the worst real push is 4 N·m, about 27 N close to the shoulder (audit) |
| **2a. Speed limit in operation control mode, first try** | output free, no lever. `limit_spd` at 1 rad/s written and read back, then a command for 2 rad/s | **never above 1.1 rad/s** |
| **2b. The same, slow** (audit) | `limit_spd` at 0.2 rad/s, because 0.1 m/s at the hand is only about 0.2 rad/s | **never above 0.22 rad/s** |
| **2c. Wrong target** (audit) | limit at 0.2, then suddenly a target far away, at the full allowed torque | same |
| **2d. Pulling weight** (audit) | limit at 0.2, lever with a weight that pulls in the direction it moves | same |

- **The highest single value counts,** overshoot included (audit).
- **If 2a to 2d don't all pass, the arm doesn't move near a head** (audit). Then it needs another protection, not just nerv's program.
- **J1 and J2 together** must stay under 0.1 m/s at the hand, so each one alone gets less than 0.2 rad/s.
- 1.5 N·m leaves 1.0 for errors in the arm's weights and the angle. Audit agrees with the marks (2026-12-22).
- **Parked until there's an RS02 and a supply.**
- **Parts:** one RS02, a plate to bolt it to, a lever with weights up to 6 N·m, a catch under the lever, a supply, a USB-CAN adapter. The lever and the catch aren't drawn.
- **The two RS00 can do tests 2a to 2d first.** That tells about the RS00, the RS02 still needs its own.

### Sideways pull on J1's bearing
Not run, needs an RS02. **The motor is used up either way:** an RS02 bought for this test is consumed, not borrowed (coordinator, 2026-12-22). **No power, no supply.**

**If it feels rough or clicks, it has failed, whatever the figures say.** The limits further down are invented, so they come second.

 For the [107 mm stop](../study/arm-range/README.md#narrow-shoulder-where-the-end-stops-go).
- **What it needs besides the motor:** the [fixture](#fixture-parts), a threaded rod with a shackle, a **hanging scale for 300 kg**, a dial gauge that reads 0.01 mm, a luggage scale for the turning torque, a closed box.
- **Before and after every step:** play at the stub, pushed both ways by hand with 50 N, and the torque it takes to turn the output slowly.
- **Steps:** 300, 600, 900, 1,300 N, the last one 20 times (133 kg on the scale). Turn the output by 30° between pulls. Then 1,600 once (163 kg), then 2,200 once (224 kg).
- **Limits: play grown by at most 0.02 mm, turning torque by at most 20 %. Both are guesses,** RobStride gives nothing. A bearing can stay inside them and still be damaged. So they can only fail it, not pass it alone:
  - **If it feels wrong, it has failed,** whatever the figures say: a rough or notchy spot, a click, a sound that wasn't there before, or a pull that changes as it turns. Turn it slowly by hand through at least three full turns before and after, the same person both times, and write down what they notice before looking at the figures.
  - **If the figures pass and it feels right, the motor gets opened** and the bearing's tracks looked at under a magnifier. Dents or bright marks at the balls' spacing: failed. Only without them has it passed. The motor is used up then, which is one more reason for doing this last.
  - Failed at 1,300 N or below: the stop can't be used with this bearing. Failed only after 1,600 or 2,200: it can, but the motor gets replaced after such a hit. To know which step did it, check by hand after each one.
- **Nobody in line with the rod.** A rod under 2,200 N that lets go flies. Tighten it with a long key from the side.
- **It pulls slowly, a fall hits within about a tenth of a second.** For dents in the balls' tracks that's close enough, by judgement, not by a source.
- **Always the last test on that motor,** see the [fixed order](#fixed-order-for-the-one-rs02).

### Fixture parts
On paper only, do not make, no price asked. [Drawing](bench/fixtures.loon), no overlaps found in it (0.7 mm grid).

![Cut through both fixtures](bench/fixtures.png)

*Top: J1's bearing. The link (orange) pulls the bearing (yellow) on the stub (green) to the right, rod and scale go through the block at the end. The base plate is the frame too, so the bench doesn't feel the pull. Below: J1's stop on a shaft (red) in two bearings instead of a motor, with the 0.5 m lever (dark grey).*

| | part | made by |
|---|---|---|
| **bearing test** | base plate, steel, 530 × 120 × 7, 3.4 kg. Nine M3 × 12 flat heads into the RS02's front, 5.0 mm deep of 8, at most 7.0 | cut from plate, drilled, nine countersinks |
| | stub, steel, 38 across. Six M4 × 12 into the output, 5.0 mm deep of 7, at most 5.5 | turned, drilled |
| | link, steel, 7 thick, bore for the bearing | cut from plate, bored |
| | end block, steel | sawn, drilled |
| | bought: 6807 bearing, M12 rod, shackle, 300 kg scale. **Measure the scale first:** there are about 300 mm for it, shackle and nut | |
| **J1's stop** | base plate, steel, 265 × 130 × 10, 2.5 kg | cut from plate, drilled, tapped |
| | housing for two 6005 bearings, steel, 1.3 kg | turned, bored |
| | shaft, stands in for the motor's output | turned, drilled, tapped |
| | lever, steel, 0.5 m, 1.3 kg | sawn, drilled |
| | the stop itself: chest plate, lugs, disc, cage, three pairs of rings | see its page |
| | closed box around everything but the lever's end | wood and polycarbonate |

**How much work, a guess:** the bearing fixture about a day for someone with a lathe and a mill, the stop's about two. A shop's waiting time comes on top. The stop's own parts are the bigger job and aren't in that.

### Stop for the RS00's temperature test
For test 1 in `electronics/brake/BENCH.md`, which can't run without it. On paper only, do not make, no price asked. [Drawing](bench/heat_stop.loon), no overlaps found in it (0.4 mm grid). Nothing tested.

![The stop from the front and cut lengthwise](bench/heat_stop.png)

*Top: seen from the front, without the cover. The lever (green) is screwed to the motor's output and sits in a slot of the frame (yellow). Orange: thin hard strips. Below: cut lengthwise. Dark blue: motor. Grey: the metal plate that cools it. Light blue: clear cover. Brown: two wooden posts, they only touch the frame.*

- **The torque stays inside:** housing, six M3, frame, lever, output. The posts only carry the weight. Works in both directions, with 0.7° of play each way.
- **Calculated for 28 N·m,** twice the RS00's peak: 350 N at each end of the lever, about 33 MPa in the lever where it meets its round middle. 350 N on each of the six output screws and 190 N on each housing screw. The output screws bend a little in the soft disc, about 350 MPa with friction and tightening not counted, so 12.9 screws.
- **Hardly any heat leaves through it:** frame, lever and disc are glass-fibre epoxy (G10). By estimate the frame costs the large metal plate about a tenth of its cooling, the small one about a seventh. So the motor gets a little warmer than on the bare plate. What leaves through the lever isn't calculated in detail, a few percent.
- **Two aluminium plates to swap, 6061, both 4 mm,** so the same screws fit both. They only pass the torque from housing to frame through their screw holes.
  - **60 × 60: one ankle motor's share of the shin rose plans** (2026-12-22, planned, not drawn, strength not calculated): a plate 4 thick with 60 to 66 mm clear between its turned edges, both RS00 on it, 62 mm apart, held by the front. The real one also has turned edges, about half as much surface again, so the bench is a little hotter than that.
  - **90 × 85:** RobStride's own test plate, the good case. Its thickness isn't in the manual, 4 mm is my choice.
  - **Pass on the small plate, rose's value, brake still checks it:** motor case at most 60 °C in a 25 °C room. It has to be that low because the bench doesn't show the heat from the knee motor and the second ankle motor.
  - **Write the plate's size next to every result.** Better still, later: both RS00 on one plate, both running.
- **These lengths are only for this stop.** The friction test (`mini/FRICTION-TEST.md`) screws other parts to the same motor and has its own depths: back 2.5 mm, output 3.0. For that test only its own page counts.
- **Screws for the temperature test's stop, class 12.9:** twelve M3 × 14. Six go 3.0 mm into the output, counted from the output's surface, six go 3.8 mm into the housing. Measure the threads first: 5 mm deep at the output by the drawing, 5.5 in the front by RobStride's STEP only.
- **Corrected 2026-12-22, found by audit:** the drawings at `ad7e720c` and `7926c0d1` had the output screws 1 mm too deep, 3.5 and 4.0 mm. I had counted from the motor's face, but the output stands 1 mm in front of it. **Not cleared until audit has seen this version. Nobody makes the stop or buys screws before that.**
- **Audit's conditions before it's used** (2026-12-22; the 28 N·m hold on paper):
  - **Output: only about 3 mm of thread in an unknown material.** Tighten by hand with a short key, not to the full torque of a 12.9 screw.
  - **Measure every screw** with the calipers before it goes in, put through lever and disc. What sticks out of the disc goes into the output: **at most 3.5 mm, counted from the output's surface, not from the motor's face.** No washers, they don't fit into the 6.5 mm holes. For the housing, put through frame and plate: at most the measured depth minus 1.0 mm.
  - **After the first 1 N·m and after every stage:** look for cracks, loose strips and turned screws. G10 can settle under a screw, so check that they're still tight.
  - **Cover on whenever there's power.** Power off before it comes off.
- **Always push the same way, and log the position.** One degree at the output is 140° electrical (28 poles, 10:1), so a small shift puts the load on another phase, and the hottest one changes.

| part | made by |
|---|---|
| frame, G10, 132 × 70 × 12.7 | milled: slot, 12 holes, six of them sunk |
| lever, G10, 92 long, 9.5 thick | milled, six holes, sunk |
| disc, G10, 34 across, 5 thick | milled or turned, six holes |
| two plates, aluminium, 90 × 85 × 4 and 60 × 60 × 4 | sawn, bored, eight holes each |
| cover, polycarbonate, 132 × 70 × 3 | sawn, four holes |
| posts, wood; four strips of hard urethane, 1.5 thick | by hand |

**A guess: about half a day** with a mill. **G10 dust is harmful,** so wet or with extraction, and some shops don't take it.

**It isn't the same plate as in the 60 V test.** That one is 140 × 140 × 8 aluminium and would cool the motor far better than the ankle does. Only the trip to the shop is shared.

**RS02 and RS06 later (34 and 72 N·m):** same layout, but bigger, with their own frame, lever and disc. At 72 N·m each of the RS06's six M4 takes about 1,000 N, so its three pins have to share the load. Not drawn.

### Input capacitance of a motor
Not done yet. **For the two RS00 it becomes a step in `mini/FRICTION-TEST.md` ,** same motors, same afternoon (coordinator, 2026-12-22). An RS02 later gets the same step.
- **At 3 V at most, no bench supply:** two AA cells and 10 kΩ, or a capacitance meter. That the drive stays off at 3 V is my assumption. 10 kΩ instead of the 1 kΩ first planned, because that would be too fast to time by hand.
- **The figure may be too high for 48 V, hardly too low:** ceramic capacitors lose capacitance as the voltage rises, electrolytic ones hardly. For nerv's transistors that's the safe side. **Where the motor's capacitance would help, don't count on it.**

The scripts in `../../../arm/build/measure/` were written for earlier arms and haven't been checked against this one.
The kit-frame build plan this replaces is in git history (last at 8f7bb7f).
