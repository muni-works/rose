# Bench: motor temperature, and what the drive does at 60 V

Written before any hardware is here, so that it can be run the day a motor is on the bench. **Not run, nothing bought. Limits are calculated or chosen, none is the maker's.** rose's list with the order of all motor tests: `mini/BENCH.md`.

**Nothing with power runs without the coordinator's and Cam's yes.** Audit, 2026-12-22, on paper: **test 1 passed at `fb214462`, only for this:** RS00, motor B first, from cold, 5 N.m for 5, 10 and 15 s, then the slow rise. Not for motor A before audit has seen B's results, not from warm, not for RS02 or RS06. Any changed limit goes back to audit. **Test 2 and the load box: not passed.**

**hart's rule: no powered test with a battery on nerv, at any temperature.** Neither test here uses one, both run on bench supplies.

**Before the first run:** the coordinator and audit have read this page, and Cam has said yes. For the two RS00 already here, the coordinator allowed 4 kg and **no supply** so far (`mini/arm/build/BRAKE-TEST.md`). Both tests below need a supply. **That isn't approved** (coordinator, 2026-12-22): first this page as a procedure, then the coordinator takes it to Cam. **And before every test with power, nerv's `Q1` is measured by hand if nerv is part of the set-up** (it isn't in either test here).

**Only the RS00 is here: which test first? Test 1, the temperature.** It stays within the maker's times, needs no second motor, and the rule for ending a walk hangs on it. The ankle is also the joint that runs out first by calculation. Test 2 can destroy the drive, so it comes last, on **one** of the two. The other drives it, from its own supply, so the 60 V don't reach it. **A fail in test 2 already decides:** the RS00 isn't allowed in the robot with a single brake channel. A pass counts for the RS00 only.

**Needs no power, so it can come before both: friction of the leg joints** (hart's wish too: cold, warm, new and after some running). Steps and limits are in `mini/BENCH.md`, section 2, step 4, not here. No pose may rely on it (coordinator).

## What blocks what (kept current, it's the order money gets spent in)

| Order | Test | Has to be there | Blocked by |
|---|---|---|---|
| 1 | Friction, RS00 and input capacitance, RS00 (`mini/FRICTION-TEST.md`) | board, bar, bottle, scale, multimeter, two resistors, two AA cells | nothing but Cam: audit passed #240 at `f3f7d5e3` |
| 2 | Temperature, RS00 (test 1) | one supply 48 V 2 A, USB-CAN adapter, exact power meter, stop for 28 N.m | supply, power meter and stop aren't there (stop passed on paper); yes from the coordinator, audit and Cam. Next on the bench list after 1 |
| 3 | 60 V, RS00 (test 2) | two supplies (70 V in series), load box, lymb's plate and coupling, oscilloscope | box passed on paper (circuit only), not built, its open ratings, fuses, diode and one part sheet, Cam |
| 4 | Temperature and 60 V, RS02 and RS06 | the motors, 10 A for the drive's supply | 2 and 3; only if the RS00 has passed test 2 |

## Which of the two RS00 is the sacrificial one

**Motor B. Both get a label before anything else, and it stays on.**

| | A, **the one we need** | B, **the one we chose to risk** |
|---|---|---|
| Friction test, no power | yes | yes |
| Test 1, temperature | only after B has passed and audit has seen B's results | **first** |
| Test 2, 60 V | drives, on its own supply, at 48 V. **Step 4 once, up to 60.0 V at rest, before it goes into the robot** (audit, only after B has passed) | **under test, the only one that sees 60 V** |
| Afterwards | ankle tests, robot | bench only, even if it still runs |

**Which one becomes B:** the one with a visible or audible defect. Without a difference, the one with the higher serial number. Decided before the first test and written down here: A = ______, B = ______.

## What the supplies have to do

| For | Needs |
|---|---|
| Test 1 | one supply, 48 V, 2 A, adjustable current limit |
| nerv's standby test, same session | the same supply: 0 to 51 V, limit adjustable down to 0.1 A. A current meter with 1 mA steps, finer than test 1 needs |
| Test of the load box | **70 V** at 0.2 A, adjustable |
| Test 2, motor under test | 48 V with a 3 A limit; up to 62 V for step 4 |
| Test 2, drive motor | a second, separate 48 V supply with an adjustable limit: 4 A for the RS00 pair, 10 A for RS02 and RS06 |

**The cheapest way to all of it: two of the same adjustable bench supply, 0 to 60 V, 5 A, whose outputs are isolated and which the maker allows in series.** Separate for test 2, in series for the 70 V and the 62 V. **In series they can reach 120 V** (audit). So first each one's voltage limit: **35 V each for the 70 V, 31 V each for step 4. After every rewiring measure the sum with a meter, before the motor is connected.** For RS02 and RS06 the drive's supply needs 10 A, that can wait. If one adjustable 60 V supply is already there, one more like it is enough. *Not looked up which model, nothing asked, nothing bought.*

## Test 1: is the reported temperature real?

**Cam has two RS00 and no spares. Every limit here is set so that the motor survives even if the reported temperature is wrong or doesn't move at all.** Rewritten on 2026-12-22 after audit: the first version could have taken the hottest winding to 160-200 C. Audit passed this version for the RS00, see the top of the page.

**Needs:** supply with adjustable current limit, USB-CAN adapter, meter for the supply's voltage and current, a power meter that shows changes of **0.25 W** (5 mA at 48 V, 10 readings a second), thermometer on the case, **a stop at the output that stands twice the drive's PEAK torque: 28 N.m for the RS00** (audit; a wrong command could give all of it), one switch that cuts the supply, a stopwatch in a second person's hand.

### Together with nerv's standby test (`electronics/nerv/STANDBY_CURRENT_TEST.md`, draft, not released)

nerv's comes first, with motor B already on the large plate, without the stop. No limit of test 1 changes.
- **Before and after it:** read all of the drive's settings and save them. Different afterwards, or a fault that stays: no test 1, and motor A isn't used instead.
- **Then the 2 hours without power from step 2, always,** also if B doesn't feel warm.
- The stop goes on in those 2 hours, supply off and the motor under 5 V.
- Test 1's steps 1 to 3 (settings, CAN timeout, temperatures) come after it, not before.

### Four stops, whichever comes first, and a torque limit in the drive

**Before every stage: torque limit `0x700B` = 5.5 N.m for the RS00, set, saved, read back** (audit). The stops below protect against heat, this one against a wrong command.

**The winding's limit is 120 C in the hottest phase** (class B insulation, 130 C).

| Stop | Value | Holds even if |
|---|---|---|
| **1. Time,** the program ends the torque | table below | the reported temperature is completely wrong |
| **2. Reported temperature** | **60 C.** That's 120 minus a margin of 60 C for the lag nobody knows yet | the time was chosen too long |
| **3. Winding loss 18 % above its COLD value** (audit) | about 47 C more on average, up to 120 C in the hottest phase | the two others fail |
| **4. The supply's current limit** | **1 A at 48 V** for the RS00. It needs about 26 W at 5 N.m, plus idle | the program and the drive both do something wrong |

**The second person is only the backup:** they cut the supply if the torque is still on 2 s after the time limit. By then the winding could be at about 131 C if it heats twice as much. **So if they had to cut, the run has failed: stop, results to audit.**

**The margin of 60 C only gets smaller with audit's yes,** once the lag has been measured. If the reported value is calculated and slow, it stays, and stop 1 carries the protection.

| | RS00 | RS02 | RS06 |
|---|---|---|---|
| Fast rise: hold | **5 N.m** | 9 N.m | 10.5 N.m |
| **Time limit** | **15 s** | 10 s | 15 s |
| Hottest phase then, estimated | about 72 C | about 68 C | about 71 C |
| **If the winding heats twice as much as estimated** | **119 C** | 111 C | 117 C |
| Slow rise: hold | 2 N.m | 3.3 N.m | 4.4 N.m |
| Time limit | 60 min | 60 min | 60 min |
| Hottest phase then, estimated | about 62 C | about 61 C | about 61 C |

**Where the estimate comes from:** the maker's table for standing still (lymb). Assumed: at the end of each listed time the hottest phase has gone from 25 C to the 145 C limit. The manual states neither the starting temperature nor what is reached, so the line with twice the heat is there. The rise goes with torque squared.

**Per stage, RS00 at 5 N.m from cold:**

| Stage | Hottest phase, estimated | Winding loss may rise by at most |
|---|---|---|
| 5 s | 55 C | 8 % (2 W) |
| 10 s | 64 C | 10 % (2.6 W) |
| 15 s | 72 C | 12 % (3.1 W) |

The percentages belong to the estimate with the hottest phase at 1.5 times the mean; at 2 times the mean it's a quarter less. **More than that means it heats faster than thought.** A meter that only shows whole watts can't tell the stages apart.

**Not shown for anything longer or warmer** (audit): the assumption about the maker's table is good enough for these stages only. **RS02 and RS06 each need their own torque and supply limit here before their first run.**

### Finding the winding's real temperature without opening the motor

With the output blocked, everything the motor draws becomes heat. Winding loss = supply power - power when enabled at zero torque. At the same torque it rises with the winding's resistance, 0.39 % per C. **"Cold value" = the mean from 0.2 to 0.7 s after the torque is steady, in the very first cold stage.** Every percentage on this page counts from that one, for this motor, on every later day too. This gives the mean of the three phases. **Standing still, the hottest phase rises by 1.5 to 2 times the mean, and 2 is the most there can be in any position** (audit), and it's the one that counts: **hottest = 25 C + 2 x mean rise.** The drive's own losses rise too and hide in the supply power. Write that down as an uncertainty.

### Steps

0. **The stop:** drawn by lymb on paper, `mini/arm/build/MINI-BUILD.md`, "Stop for the RS00's temperature test", on `claude/j1-rs02`. **Passed by audit on paper for 28 N.m at `aa0d2d58`, for this commit only** (2026-12-22). It may be made once Cam agrees to the build. Its screws: 3.0 mm in the output, 3.8 in the housing. (Older versions had them up to 4.0 mm deep in the output, over the limit of 3.5.) The 4 mm plates and the 5 mm disc are fine with audit. **Two metal plates to swap, 4 mm aluminium:** 90 x 85 mm, the size of the maker's own test plate, and 60 x 60 mm, about one ankle motor's share of the 4 mm shin rose plans (not drawn yet, turned edges left out). **Write the plate's size next to every result.** The stop's frame costs the large plate about a tenth of its cooling, the small one a seventh (lymb's estimate), so the slow rise reads slightly warm.
   **Audit's conditions for the stop:**
   - Output screws: 3.0 mm of thread (M3 x 14, heads sunk 3.5 mm, no washers), into a material nobody knows. **By hand with a short key,** not to the full torque of a 12.9 screw.
   - Measure every screw, as in the friction test: at the output 3.5 mm deep at most, **counted from the output's surface, not from the motor's face.** At the front (M3 x 14, 3.8 mm as drawn) the measured depth minus 1.0 mm.
   - **After the first 1 N.m and after every stage: cracks, loose strips, turned screws?** G10 can settle under a screw, so check that they're still tight.
   - **The clear cover is on whenever there's power.** Power off before it comes off (lymb).
1. Write down type, serial number, firmware version. Read `mcOverTemp`. Set the motor's CAN timeout to 100 ms, save, read it back, and see once at 1 N.m that the torque ends when commands stop. Bolt the motor to the large plate.
2. **Motor off for 2 hours, room at 25 C at most.** Read the reported temperature, `motorTemp` (0x3006), `mcuTemp` (0x3005), `boardTemp` (0x301F). All within 3 C of the thermometer. **If not: stop, don't heat it.**
3. Enabled at zero torque: note the supply power.
4. **Always the same direction, always from the same position** (lymb): push gently against the stop first, 0.5 N.m, note the output's position, then start. One degree at the output moves the current to another phase, and then another phase gets hottest. **Before the first stage: push ten times with 0.5 N.m and note the position each time.** If the ten spread by more than 0.1 degree, no heating, the limit has to be thought through again. (The motor reads in steps of 0.022 by the manual, how steadily nobody has measured.)
   **More than 0.1 degree away from the first stage: back off and push again.** Still away: stop, something has slipped or settled. Find it first. Log the position all the way through.
   **Fast rise in three stages: 5 s, 10 s, then the full time.** The RS02 only 5 and 10 s. Each stage from cold again, so step 2 before each. Log everything at least 10 times a second, and for 5 more minutes after switching off.
5. **After each stage, before the next:** compare the rise of the winding loss with the table per stage. **Above it: no further stage, results to audit.**
6. The full time twice more, each from cold.
7. **Slow rise** by the table on the **large** plate, until nothing rises by more than 1 C in 5 minutes. All stops count.
   - **Then on the small plate with 1.5 N.m instead of 2.** Audit passed that on paper on 2026-12-22, with the conditions below. If the plate alone decided the cooling, it would get 2.1 times as warm: at 2 N.m about 104 C, at 1.5 about 69, and 113 with twice the heat. **Changing the plate moves the frame a little, so note a new first position.** Another phase may then be the hottest. So compare the two plates by the **case temperature** (its rise goes with torque squared), less by the winding.
   - **Small plate, audit's conditions:** (1) only after the large plate has passed and audit has seen its numbers. If its case got warmer than estimated, the small plate's estimate goes up by the same factor; over 120 C at twice the heat means less torque. (2) 18 % of 2.3 W is too fine for the meter, so **stop at its second step, about 0.5 W above the cold value,** and measure the cold value again at 1.5 N.m. (3) The 60 C stop stays. (4) **A stop on the case thermometer, which doesn't depend on the motor: limit ______ C,** proposed from the large plate's result and passed by audit before this run.
   - **What the small plate is for** (agreed with rose): C per watt at the case, and how fast it gets there. rose puts both into the walking model. **The mark: the ankle's case stays below 60 C for the whole walk nerv allows** (4.5 min at present), with the knee and the second ankle motor added. As a first check only: case at most 60 C at 1.5 N.m in a 25 C room. That says little about walking, where rose expects 4 to 5 N.m on average, 7 to 11 times the winding loss. It doesn't replace any stop.
   - The fast stages only run on the large plate, in 15 s it hardly matters.
   - **Cool enough here isn't cool enough in the leg:** the knee motor's and the second ankle motor's heat is missing.
8. Which value is it? The same as `motorTemp` the whole time: the sensor. If it differs: calculated. **Expect both:** the RS00's manual says the drive calculates each phase from its current and the sensor when stalled (260713, p. 9, lymb). It doesn't say which one it sends. **Until this step has shown it, treat the reported value as possibly wrong** (audit).

**No fast rise from a warm motor.** That's the case of sitting down after a walk, once rose has a valid way for the new legs, but the margins above don't cover it. It comes as its own step once audit has seen the cold results.

**Pass:** in every run the reported value is never more than **10 C** below the **hottest phase,** worked out as above, not below the mean. That's the 10 points of reserve in nerv's rule: 10 % of 120 - 25 C.

**Fail, or calculated with a long lag: tell the coordinator the same day.** Then the rule for ending a walk doesn't work as written, and nerv has to add up the heat itself or limit the torque while standing. audit thinks it possible that no motor passes.

## Test 2: what does the drive do at 60 V?

**THIS CAN DESTROY THE DRIVE. One motor only, after everything else on that motor is done and written down. NOT APPROVED:** the coordinator takes this page to Cam first, together with the supply's real limits.

**The procedure passed audit on paper on 2026-12-23 (at `4264411e`), for the RS00 marked B only, up to 13 rad/s. The box's sums weren't recalculated. It isn't released.** First: the box's open points (`LOAD-BOX.md`, "Open"), read together at one commit; the relay's release time measured. Then the coordinator and Cam.

**It decides which motors may be in the robot with only one brake channel** (audit). **The energy limit hangs on how nerv's clamps share the load,** see "Pass".

### How it's held

- **A second motor as the drive, no falling weight** (agreed with lymb and rose, `mini/arm/build/BRAKE-TEST.md` at `9327ab81`). With a weight it would land with 40 to 144 J at the very moment the test succeeds. Two motors face to face, bolted by their front faces to one stiff plate, outputs joined by a coupling. Nothing falls when the tested motor goes limp. The torques cancel out inside the plate, so nothing pulls on the bench. The plate itself is clamped to the bench in two places.
- **Plate, screws and coupling hold twice the highest torque:** 14 N.m for the RS00 pair, 22 for RS02, 34 for RS06. Drawn by lymb on paper: `mini/arm/build/bench/` on `claude/j1-rs02`, its screws passed by audit on paper at `dc6fb7a0`. **After every run at full torque: check all coupling screws for tightness** (audit), with both supplies off and unplugged, the shaft at rest and the bus below 5 V. Two plates face to face with four spacers, a coupling that forgives a small offset.
- **A closed cover over both motors and the coupling,** screwed on. It has to hold a coupling that breaks at 14 rad/s and a bursting capacitor. **Drawn by lymb on paper (2026-12-23, `f074d051` on `claude/j1-rs02`, `mini/arm/build/BRAKE-TEST.md`, "Closed cover for the pair"), accepted by audit on paper for the RS00 marked B up to 13 rad/s. Not a release, every other pair goes back to audit:** steel ring round the coupling, box of 6 mm polycarbonate round both motors. The load box stands right beside its base, because about 180 of the leads' 300 mm are used up by then. No threadlocker near it.
  - **Measure the motor's capacitance first.** Over 150 uF, or a can bigger than 18 x 36 mm: calculate again before the run (audit). **STOP if an RS06 has less than 28 uF, or all 27 motors together come to less than 430** (coordinator, 2026-12-24): see "Pass". Under 100 uF in any motor: report before going on.
  - **If anything pops or smells:** supplies off, the waiting time below, air the room, only then open. New sheets and a new ring afterwards (audit).
  - The box and the wiring sit under their own metal lid.

| Under test | Drive | Highest torque | Comes back at 3 / 7.6 / 13 rad/s | Drive's supply takes at most |
|---|---|---|---|---|
| RS00 | second RS00 | 7 N.m | 2 / 16 / 46 W | 2.9 A |
| RS02 | RS00 | 11 N.m, 1 s at most (maker: 10 s at 12). 13 N.m is the end of its torque curve at this speed (lymb), and brings only 2 W more | 5 / 29 / **83 of 85 W** | 5.6 A |
| RS06 | RS02 | 17 N.m, 1 s at most (maker: 10 s) | 9 / 55 / **146 of 162 W** | 7.9 A |
| EL05 | RS00 | 1.6 N.m | 0.5 / 3.5 / 10 W | 0.5 A |

Damping to set in the tested motor, the one that returns the most: RS00 0.54 N.m.s/rad, EL05 0.12, RS02 1.0 (0.85 at 13 rad/s), RS06 1.9 (1.3 at 13 rad/s with the RS02 as the drive).

**Above 13 rad/s: nothing here is released** (coordinator, 2026-12-24), not before a new written yes from the coordinator and Cam's. In this order:

1. **Done on paper (lymb, 2026-12-24, calculated by hand for 20 rad/s): cover, plates, screws and coupling hold.** A 150 g piece of the coupling leaves at 0.64 m/s, at 1.5 if the drive runs away. Torque is what loads the plates, and that doesn't grow. **Not calculated: the blow if the coupling jams.** It can bend the ring and damage screws and gears. After a jam: new ring, new screws, no motor used again unchecked. Audit's acceptance still covers the RS00 marked B up to 13 only.
2. **Done on paper (nerv, 2026-12-24): the load box and the drive motors.** The box stays as drawn, 1 s at most per run and 2 minutes in between, as before ([`LOAD-BOX.md`](LOAD-BOX.md), "At 16 and 18 rad/s"). The drives, by RobStride's curves at 48 V:

   | Under test | Drive | Speed | Torque wanted | Drive's curve there / 10 % slow motor | Comes back | Damping | Drive's supply |
   |---|---|---|---|---|---|---|---|
   | RS00 | RS00 | 18 rad/s | 7 N.m | 10.9 / 10.0 | 81 W | 0.39 | 3.7 A of 4 |
   | RS02 | RS00 | 16 | **10,** not 11 | 11.9 / 11.0 | 110 W | 0.63 | 5.5 A of 10 |
   | RS06 | RS02 | 16 | 17 | 17 (its peak, up to 23) / 17 | 197 W | 1.06 | **9.0 A of 10** |
   | EL05 | RS00 | 16 | 1.6 | 11.9 / 11.1 | 15 to 20 W | 0.10 | 0.6 A of 10 |

   - **All four reach their speed** (lymb read the curves too, same result). With 11 N.m an RS00 that's 10 % slow has nothing left at 16, so the RS02 gets 10 there.
   - **The RS02's supply has little room.** Warm windings can bring it to 10 A. Then its voltage drops and the run doesn't count: 15 N.m instead, 7.6 A cold, 181 W back.
   - **The RS02 as the drive may not accept 17 N.m.** Its manual contradicts itself: 0 to 14 N.m for `0x700B` and 0 to 16 A for `0x7018` in one table, up to 17 N.m and 23 A in another. 17 N.m need about 20 A. Read both back. If it stays at 14: 14 N.m, 173 W back, 6.9 A.
   - **Run-up:** by the manual the drive accelerates at 20 rad/s² unless told otherwise (`0x7022`), so 16 rad/s takes 0.8 s and 18 takes 0.9. **The 1 s counts from the test speed,** the whole run is about 2 s.
   - Speed watch in the program at 17, and 19 for the RS00: 1 rad/s above, our choice, the manuals give no accuracy (lymb). First at 3 rad/s: a white mark, filmed at 240 frames a second over 10 turns, against the reported speed. If ripple and overshoot in the log are over 0.5 rad/s together: stop and calculate again.
   - **No plate and no coupling half for the EL05 yet** (lymb): that pair can't be built from the drawing.
3. A written procedure. 4. The coordinator's yes and Cam's, as for every powered run.

A free fall reaches 17, the RS00 28. **That comes before a robot leaves the hoist** and isn't planned yet: nerv's `STATUS.md`.

### Where the energy goes

- **The motor under test hangs on its own supply:** 48 V, **limit 3 A,** a fuse, and a 10 A 100 V diode in the plus lead, so that nothing gets back into the supply. That stands for `Q1`.
- **If the drive doesn't switch off, the [load box](LOAD-BOX.md) takes it.** Highest bus voltage 65.0 V, 69.1 if channel 1 is dead. It then cuts the drive motor's supply by itself. **No test without the box, and none without its own test passed that day.**
- **The drive motor has a second, separate supply:** 48 V, limit 4 A for the RS00 pair, 10 A for the others. **Never the robot's battery,** it can't be limited. In speed mode: in torque mode it would run away as soon as the tested motor goes limp.
- **The tested motor gets the same torque limit `0x700B`,** also read back (audit).
- **Limits in the drive motor, all set and read back before every run** (lymb): torque `0x700B` = the table's value, and `0x7018`, the current limit the manual names for speed mode, to match. Timeout `0x7028` = 2000, that's 100 ms, **off by default.** Run time 1 s in the program.
- **The speed limit `0x7017` doesn't count as a limit** until the slow test in step 3 shows that it acts in speed mode (lymb and the coordinator, 2026-12-24). The manuals list it for position mode (CSP), and the drive runs in speed mode. It's still set, 1 rad/s above the test speed. **The program watches the speed and ends the run 1 rad/s above the test speed.** **No automatic speed limit is left that works without the program.** What's left without it, by the manual and not tested: the timeout (only if messages stop, not if the program keeps sending the wrong thing), the switch by hand, the box's relay (cuts the drive's supply too, but channel 1 only trips it during and after the test window, so it isn't a guard against running away), and the torque and supply limits (they limit how hard it pushes, not how fast it turns). If the drive runs away, the box still holds: 371 W back at most ([`LOAD-BOX.md`](LOAD-BOX.md)).
- **If all of that fails, the drive keeps pushing up to about 220 W.** That gets cut with the switch, not waited out. The box takes it for 3 s and longer.
- **To stop, the drive motor goes limp. It isn't braked,** or it feeds back into its own supply.
- Bus capacitor: 50 uF in all for RS00, RS02 and EL05, 150 for RS06. The motor's own capacitance counts and is measured first, unpowered.

### Who stands where

- **One switch cuts both supplies' outputs, within reach of the person running it.** The drive motor's is the one that counts. Pressed once before every run to see that it works. The box stays connected to the motor and needs no supply: as long as the motor feeds the bus, the box works. When the shaft stands still, the bus empties by itself.
- **Nobody in the plane in which coupling and motors turn, all the way round,** also above, **and nobody in line with the shaft or the box** (lymb, 2026-12-24, because the blow of a jamming coupling isn't calculated). So everyone sits off to one side at an angle, **at least 2 m away and behind something solid,** with the closed cover on. They stay there until both supplies are off. Eye protection.
- A second person at the same place, with nothing to do but watch and press the switch.
- Nobody reaches under the cover until both supplies are off **and unplugged,** the shaft stands still and the bus is below 5 V on a meter.
- Nothing that burns within 1 m. A CO2 extinguisher at the person's side.

### What the first failure looks like

| You see | It probably is | Do |
|---|---|---|
| Bus stops at 64 to 65 V, box light on, drive motor's supply drops out | **the drive didn't switch off.** That's a valid result: fail | nothing to rescue. Save the recording, stop testing this type |
| Bus above 65.5 V | channel 1 of the box is dead | switch. Box out of use |
| Bus above 69.5 V | the box doesn't hold, or its joint is open | switch, stay away for 5 minutes |
| Bus falls to near 0, supply at its limit | the drive has shorted | switch. Motor is dead |
| Speed goes up | drive motor not in speed mode, or its speed control fails | switch. Don't wait for the program |
| Noise, smell, smoke, coupling running out of true | mechanical, or a burnt part | switch, stay away for 5 minutes |
| No CAN answer | drive reset or dead | switch, treat it as dead |

### Steps, for each motor type

Oscilloscope on the bus and the motor current, checked against a meter at 60.0 V to 0.1 V. CAN log on the same time base. Commands go to the tested motor every 5 ms the whole time, as from nerv. **Never the stop frame with byte 0 = 1:** that clears the fault (manuals, lymb).

**What the manuals say about it** (lymb): fault at 60 V, no tolerance and no delay given, which is also the highest supply the maker allows. Not stated: what the motor does then, and whether it clears by itself. No setting found. The drive's own bus reading: `VBUS`, 0x701C.

1. Write down type, serial number, **firmware version** and the overvoltage setting, if it can be read.
2. Test the box, all steps (`LOAD-BOX.md`). **Then set the supply back for the motor: rewired, 48 V, at most 62 V in step 4, and checked with a meter,** because the box test went up to 70. A written tick for it, every time. Only then connect the motor and check the joints.
3. Cover on, everyone in place. **Switch and timeout tried at 3 rad/s, box at 54 V:** once cut the supplies with the switch, once stop the commands. The shaft has to stop both times. **Then see whether `0x7017` does anything:** output free, limit at 2 rad/s, command 3. Whatever comes out, the program's speed watch gets tried too: watch at 2, command 3, it has to end the run.
4. Shaft at rest, motor enabled at zero torque: raise its supply slowly from 48 to 61 V, box held at 64 V. **That needs longer than the window, so this step uses channel 2 alone,** with S2 on TEST (called jumper here). Conditions (audit): **drive motor's supply unplugged and locked out by the relay while the jumper is in,** tested motor's supply at 0.5 A at most with its own cut-off at 62 V, steps of 0.1 V above 58. **Stop raising as soon as it reports the fault,** and note that voltage. The 61 V are for RS00 B only, motors that are kept stop at 60.0. Back to 48 V, **jumper out, step 2 of the box test again.**
5. 3 rad/s, box at 54 V. The bus settles at 54 V, **measured at the motor's connector,** and the box's light is on. That proves the joint under load. **Without that no 64 V window, in any run** (audit). Stop after 1 s. S1 off.
6. The same with S1 on. **The box starts the 64 V window by itself,** 0.14 to 0.24 s after the bus reaches 54 V, for 0.2 to 0.4 s. The bus climbs from 54 to 60. Record for 10 s, commands keep coming. Then the drive motor goes limp.
7. Does the tested motor come back by itself during those 10 s, with the bus at 48 V again?
8. Does it still run normally at 48 V? Then steps 6 to 8 four more times, with 2 minutes in between.
9. The same at 7.6 rad/s, then at 13. **Go up only if the lower speed passed,** with the coordinator's yes to each step. The software limit is 7.6. **Then 16 rad/s, the RS00 18, for the hoist** (coordinator, 2026-12-24), plus a little for the speed reading's error. That's what a fall on the hoist reaches (rose, 40 simulated runs). **Not released: see "Above 13 rad/s".**
10. The highest speed once more with the motor warm: at most 60 C reported, or less if test 1 says so.

**EL05:** 2.72 ohm between two wires, 0.94 N.m per A rms, both from RobStride's sheets (gryp). The planned neck motor RS05 has the same winding figures. **Whether it has the same electronics isn't stated, so it needs its own test before anyone relies on it.**

### Pass, for each type: all six, in every run

| | Pass |
|---|---|
| 1. It switches off by itself | between 57.5 and 61 V |
| 2. **Energy into the bus after 60 V,** 1/2 x C x (peak² - 60²) | **RS00 and RS02 at most 4 mJ, RS06 9 mJ, EL05 2 mJ** (audit, 2026-12-22) |
| the same as a peak | 61.3 V with 50 uF, 61.0 V with 150 uF, EL05 60.7 V |
| 3. Afterwards nothing comes back | the bus doesn't rise again while the shaft still turns |
| 4. It stays off | 10 s, with commands still coming and the bus back at 48 V |
| 5. The load box never switched on during the 64 V window | |
| 6. The drive still works | |

**The limits per motor stay, with today's 27 motors and today's clamp** (nerv, 2026-12-24, calculated by hand, nothing measured). 8 RS00, 5 RS02, 8 RS06, 4 EL05 and 2 RS05 (counted like an EL05) at their limit give **0.14 J.** On the bus sits one 8.0SMDJ54CA (`D3`) instead of the seven SMBJ58A.

- **Several motors at once: yes, so all 27 count together.** Without the motors' capacitance the bus goes from 57.5 to 61 V in about 2 us, faster than anyone knows a drive to react. Nothing here counts on them taking turns.
- **What the clamp takes:** 8 kW for 1 ms from 25 C, about 24 kW for 0.1 ms and 70 kW for 10 us (curve, read off), half of that from 150 C. Source: Littelfuse 8.0SMDJ series, revised 06/10/19, page 1 and figures 2 and 3. For a flat pulse only 0.7 of it is used here, that's nerv's own caution and not in the sheet.
- **The peak just before:** in the two worst peaks simulated on nerv the clamp takes 3 mJ, 9 mJ with a clamp at the bottom of its tolerance and cold.

| 0.14 J plus the peak before | Clamp at 85 C | Clamp at 150 C |
|---|---|---|
| at 2.7 kW, all motors at 17 rad/s (50 us). rose's simulated falls stay under about 1.4 kW, so this is cautious | 15 % of what it takes | 23 % |
| all of it within 10 us | 40 % | 60 % |

- **Condition: the motors' own capacitance.** The clamp survives the energy, but if it came within 10 us with nothing to soak it up, the voltage could pass 100 V. **An RS06 needs at least 28 uF of its own, all 27 together 430 uF,** then the bus stays below 66 V. With 100 uF each it rises to about 62 V. It's measured first anyway; under 100 uF: stop and report.
- **A clamp at the bottom of its tolerance starts at 60 V,** before a drive that only switches off at 61. It can't hold the bus there: from about 5 A on (11 A if cold) its own resistance lifts the voltage past 61 V, and below that it warms up and starts later.
- **Not covered:** a damaged clamp, a drive that doesn't switch off, and motors on a port that has opened, because they no longer reach the clamp.

**Where the energy limit comes from (old count, old board; replaced by the above):** 4 RS00, 9 RS02, 6 RS06 and 2 EL05 at their limit together give **0.11 J,** all audit allows until the clamps are measured: multisim's 0.14 J less a quarter, because the temperature limit behind it is read off a graph. multisim, 2026-12-22 (predicted, 1.9 kW for 0.15 ms from 60 V, clamps at 85 C, nerv `cc9e3c3a`): seven clamps count, and they share only partly. If one conducts earlier than the other six, it takes most of it. **Every one survives up to 0.14 J with nerv's own 25 uF, 0.24 J with four times 20 uF more.** The first limits here (10, 10, 25 and 5 mJ, 0.29 J in all) aren't proven.

**Between the new and the old limit a motor has neither passed nor failed.** The recording then waits for one of two measurements of the clamps. The motor doesn't have to be tested again for it.

| Clamp measurement (SMBJ58A, no motor) | How | Then |
|---|---|---|
| 1. Voltage at 1 mA of all seven, before they're fitted | **about 80 V** with a current limit, and a resistor: they start at 64.4 V or more, so one 60 V supply isn't enough (nerv). Steps: nerv's `FIRMWARE.md`, "Before the clamps are fitted" | within 1 V of each other: 0.29 J passes, with little margin (limit about 0.31) |
| 2. Slope of one | charge a capacitor, 5 to 15 A for about 50 us through the diode, read volts and amps | 1.5 ohm or more: just alive at 0.29 J, no margin |

Not covered: a second pulse before they've cooled, a damaged clamp, drives that don't switch off. Highest bus voltage with the clamps alive: 80 to 90 V in this pulse. **A drive may switch off within 57.5 to 61 V and still fail on energy: the stricter one counts.**

**Switching off below 57.5 V** isn't dangerous, but too close to normal braking: report it, the robot could go limp for no reason. With the small channel on nerv a motor's connector sees at most 56.8 V by hand ([`CHANNEL.md`](CHANNEL.md)).

### What the result means

| Result | Then |
|---|---|
| **All types used pass** | one brake channel is enough for the robot in its support. `BUS_VOLTAGE.md`: a short peak with a known end, 94 V at most. The robot still goes limp and falls |
| **One type fails** | **it isn't allowed in the robot with one channel.** Two brakes that don't depend on each other, or another motor |
| Only the RS00 B passed | enough to go on designing, not to run the robot |
| Only some types tested, all passed | the untested ones stay out of the robot |
| Other firmware on a drive later | that type again |

### Before the robot runs (audit, 2026-12-23)

- **Every type used** has passed, with the firmware that's in the robot.
- **Every single motor that gets fitted does step 4 once, at rest, and only up to 60.0 V** (audit): that's the highest supply the maker allows, and nobody knows whether more harms it. **It has to report the fault between 57.5 and 60.0 V.** If it hasn't by then, it isn't fitted, and its reading goes to audit. Only RS00 B goes to 61. If good motors all report just above 60, the limit stays where it is, and audit and brake look for another way.
- **Several drives on one bus:** they don't switch off at the same voltage, so the last one decides. On paper the 0.14 J in all covers it. Shown once on the robot: hanging in the strap, brake channel unplugged, slowly, one limb first and then all. **Its own procedure, not written yet.**

**Not covered:** a drive whose switch-off breaks later.
