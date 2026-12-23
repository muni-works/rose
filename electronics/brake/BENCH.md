# Bench: motor temperature, and what the drive does at 60 V

Written before any hardware is here, so that it can be run the day a motor is on the bench. **Not run, nothing bought. Limits are calculated or chosen, none is the maker's.** rose's list with the order of all motor tests: `body/BENCH.md`.

**Nothing with power runs without the coordinator's and Cam's yes.** Audit, 2026-12-22, on paper: **test 1 passed at `fb214462`, only for this:** RS00, motor B first, from cold, 5 N.m for 5, 10 and 15 s, then the slow rise. Not for motor A before audit has seen B's results, not from warm, not for RS02 or RS06. Any changed limit goes back to audit. **Test 2 and the load box: not passed.**

**New from hart, audit still has to confirm it: no powered test with a battery on nerv, at any temperature.** Neither test here uses one, both run on bench supplies.

**Before the first run:** the coordinator and audit have read this page, and Cam has said yes. For the two RS00 already here, the coordinator allowed 4 kg and **no supply** so far (`arm/build/BRAKE-TEST.md`). Both tests below need a supply. **That isn't approved** (coordinator, 2026-12-22): first this page as a procedure, then the coordinator takes it to Cam. **And before every test with power, nerv's `Q1` is measured by hand if nerv is part of the set-up** (it isn't in either test here).

**Only the RS00 is here: which test first? Test 1, the temperature.** It stays within the maker's times, needs no second motor, and the rule for ending a walk hangs on it. The ankle is also the joint that runs out first by calculation. Test 2 can destroy the drive, so it comes last, on **one** of the two. The other drives it, from its own supply, so the 60 V don't reach it. **A fail in test 2 already decides:** the RS00 isn't allowed in the robot with a single brake channel. A pass counts for the RS00 only.

**Needs no power, so it can come before both: friction of the leg joints** (hart's wish too: cold, warm, new and after some running). Steps and limits are in `body/BENCH.md`, section 2, step 4, not here. No pose may rely on it (coordinator).

## What blocks what (kept current, it's the order money gets spent in)

| Order | Test | Has to be there | Blocked by |
|---|---|---|---|
| 1 | Friction, RS00 and input capacitance, RS00 (`body/FRICTION-TEST.md`) | board, bar, bottle, scale, multimeter, two resistors, two AA cells | nothing but Cam: audit passed #240 at `f3f7d5e3` |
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

0. **The stop:** drawn by lymb on paper, `arm/build/MINI-BUILD.md`, "Stop for the RS00's temperature test", on `claude/j1-rs02`. **Passed by audit on paper for 28 N.m at `aa0d2d58`, for this commit only** (2026-12-22). It may be made once Cam agrees to the build. Its screws: 3.0 mm in the output, 3.8 in the housing. (Older versions had them up to 4.0 mm deep in the output, over the limit of 3.5.) The 4 mm plates and the 5 mm disc are fine with audit. **Two metal plates to swap, 4 mm aluminium:** 90 x 85 mm, the size of the maker's own test plate, and 60 x 60 mm, about one ankle motor's share of the 4 mm shin rose plans (not drawn yet, turned edges left out). **Write the plate's size next to every result.** The stop's frame costs the large plate about a tenth of its cooling, the small one a seventh (lymb's estimate), so the slow rise reads slightly warm.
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

**No fast rise from a warm motor.** That's the case of a real sit after a walk, but the margins above don't cover it. It comes as its own step once audit has seen the cold results.

**Pass:** in every run the reported value is never more than **10 C** below the **hottest phase,** worked out as above, not below the mean. That's the 10 points of reserve in nerv's rule: 10 % of 120 - 25 C.

**Fail, or calculated with a long lag: tell the coordinator the same day.** Then the rule for ending a walk doesn't work as written, and nerv has to add up the heat itself or limit the torque while standing. audit thinks it possible that no motor passes.

## Test 2: what does the drive do at 60 V?

**THIS CAN DESTROY THE DRIVE. One motor only, after everything else on that motor is done and written down. NOT APPROVED:** the coordinator takes this page to Cam first, together with the supply's real limits.

**The procedure passed audit on paper on 2026-12-23 (at `4264411e`), for the RS00 marked B only, up to 13 rad/s. The box's sums weren't recalculated. It isn't released.** First: the box's open points (`LOAD-BOX.md`, "Open"), read together at one commit; the closed cover drawn; the relay's release time measured. Then the coordinator and Cam.

**It decides which motors may be in the robot with only one brake channel** (audit). **The energy limit hangs on how nerv's clamps share the load,** see "Pass".

### How it's held

- **A second motor as the drive, no falling weight** (agreed with lymb and rose, `arm/build/BRAKE-TEST.md` at `9327ab81`). With a weight it would land with 40 to 144 J at the very moment the test succeeds. Two motors face to face, bolted by their front faces to one stiff plate, outputs joined by a coupling. Nothing falls when the tested motor goes limp. The torques cancel out inside the plate, so nothing pulls on the bench. The plate itself is clamped to the bench in two places.
- **Plate, screws and coupling hold twice the highest torque:** 14 N.m for the RS00 pair, 22 for RS02, 34 for RS06. Drawn by lymb on paper: `arm/build/bench/` on `claude/j1-rs02`, its screws passed by audit on paper at `dc6fb7a0`. **After every run at full torque: check all coupling screws for tightness** (audit), with both supplies off and unplugged, the shaft at rest and the bus below 5 V. Two plates face to face with four spacers, a coupling that forgives a small offset.
- **A closed cover over both motors and the coupling,** screwed on. It has to hold a coupling that breaks at 14 rad/s and a bursting capacitor. **Not drawn yet: material, thickness and why it holds are missing** (audit). The box and the wiring sit under their own metal lid.

| Under test | Drive | Highest torque | Comes back at 3 / 7.6 / 13 rad/s | Drive's supply takes at most |
|---|---|---|---|---|
| RS00 | second RS00 | 7 N.m | 2 / 16 / 46 W | 2.9 A |
| RS02 | RS00 | 11 N.m, 1 s at most (maker: 10 s at 12). 13 N.m is the end of its torque curve at this speed (lymb), and brings only 2 W more | 5 / 29 / **83 of 85 W** | 5.6 A |
| RS06 | RS02 | 17 N.m, 1 s at most (maker: 10 s) | 9 / 55 / **146 of 162 W** | 7.9 A |
| EL05 | RS00 | 1.6 N.m | 0.5 / 3.5 / 10 W | 0.5 A |

Damping to set in the tested motor, the one that returns the most: RS00 0.54 N.m.s/rad, EL05 0.12, RS02 1.0 (0.85 at 13 rad/s), RS06 1.9 (1.3 at 13 rad/s with the RS02 as the drive).

### Where the energy goes

- **The motor under test hangs on its own supply:** 48 V, **limit 3 A,** a fuse, and a 10 A 100 V diode in the plus lead, so that nothing gets back into the supply. That stands for `Q1`.
- **If the drive doesn't switch off, the [load box](LOAD-BOX.md) takes it.** Highest bus voltage 65.0 V, 69.1 if channel 1 is dead. It then cuts the drive motor's supply by itself. **No test without the box, and none without its own test passed that day.**
- **The drive motor has a second, separate supply:** 48 V, limit 4 A for the RS00 pair, 10 A for the others. **Never the robot's battery,** it can't be limited. In speed mode: in torque mode it would run away as soon as the tested motor goes limp.
- **The tested motor gets the same torque limit `0x700B`,** also read back (audit).
- **Limits in the drive motor, all set and read back before every run** (lymb): speed `0x7017` = 1 rad/s above the test speed, 14 at most. Torque `0x700B` = the table's value. Timeout `0x7028` = 2000, that's 100 ms, **off by default.** Run time 1 s in the program.
- **If all of that fails, the drive keeps pushing up to about 220 W.** That gets cut with the switch, not waited out. The box takes it for 3 s and longer.
- **To stop, the drive motor goes limp. It isn't braked,** or it feeds back into its own supply.
- Bus capacitor: 50 uF in all for RS00, RS02 and EL05, 150 for RS06. The motor's own capacitance counts and is measured first, unpowered.

### Who stands where

- **One switch cuts both supplies' outputs, within reach of the person running it.** The drive motor's is the one that counts. Pressed once before every run to see that it works. The box stays connected to the motor and needs no supply: as long as the motor feeds the bus, the box works. When the shaft stands still, the bus empties by itself.
- **Nobody in the plane in which coupling and motors turn, all the way round,** also above. The person running it sits in line with the shaft, behind the drive motor, at least 2 m away, with the closed cover between. Eye protection.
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
| Speed goes up | drive motor not in speed mode | switch |
| Noise, smell, smoke, coupling running out of true | mechanical, or a burnt part | switch, stay away for 5 minutes |
| No CAN answer | drive reset or dead | switch, treat it as dead |

### Steps, for each motor type

Oscilloscope on the bus and the motor current, checked against a meter at 60.0 V to 0.1 V. CAN log on the same time base. Commands go to the tested motor every 5 ms the whole time, as from nerv. **Never the stop frame with byte 0 = 1:** that clears the fault (manuals, lymb).

**What the manuals say about it** (lymb): fault at 60 V, no tolerance and no delay given, which is also the highest supply the maker allows. Not stated: what the motor does then, and whether it clears by itself. No setting found. The drive's own bus reading: `VBUS`, 0x701C.

1. Write down type, serial number, **firmware version** and the overvoltage setting, if it can be read.
2. Test the box, all steps (`LOAD-BOX.md`). **Then set the supply back for the motor: rewired, 48 V, at most 62 V in step 4, and checked with a meter,** because the box test went up to 70. A written tick for it, every time. Only then connect the motor and check the joints.
3. Cover on, everyone in place. **Switch and timeout tried at 3 rad/s, box at 54 V:** once cut the supplies with the switch, once stop the commands. The shaft has to stop both times.
4. Shaft at rest, motor enabled at zero torque: raise its supply slowly from 48 to 61 V, box held at 64 V. **That needs longer than the window, so this step uses channel 2 alone,** with S2 on TEST (called jumper here). Conditions (audit): **drive motor's supply unplugged and locked out by the relay while the jumper is in,** tested motor's supply at 0.5 A at most with its own cut-off at 62 V, steps of 0.1 V above 58. **Stop raising as soon as it reports the fault,** and note that voltage. The 61 V are for RS00 B only, motors that are kept stop at 60.0. Back to 48 V, **jumper out, step 2 of the box test again.**
5. 3 rad/s, box at 54 V. The bus settles at 54 V, **measured at the motor's connector,** and the box's light is on. That proves the joint under load. **Without that no 64 V window, in any run** (audit). Stop after 1 s. S1 off.
6. The same with S1 on. **The box starts the 64 V window by itself,** 0.14 to 0.24 s after the bus reaches 54 V, for 0.2 to 0.4 s. The bus climbs from 54 to 60. Record for 10 s, commands keep coming. Then the drive motor goes limp.
7. Does the tested motor come back by itself during those 10 s, with the bus at 48 V again?
8. Does it still run normally at 48 V? Then steps 6 to 8 four more times, with 2 minutes in between.
9. The same at 7.6 rad/s, then at 13. **Go up only if the lower speed passed,** with the coordinator's yes to each step. 13 rad/s is a careful guess for a fall, not a proven maximum; the software limit is 7.6 (rose).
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

**Where the energy limit comes from:** 4 RS00, 9 RS02, 6 RS06 and 2 EL05 at their limit together give **0.11 J,** all audit allows until the clamps are measured: multisim's 0.14 J less a quarter, because the temperature limit behind it is read off a graph. multisim, 2026-12-22 (predicted, 1.9 kW for 0.15 ms from 60 V, clamps at 85 C, nerv `cc9e3c3a`): seven clamps count, and they share only partly. If one conducts earlier than the other six, it takes most of it. **Every one survives up to 0.14 J with nerv's own 25 uF, 0.24 J with four times 20 uF more.** The first limits here (10, 10, 25 and 5 mJ, 0.29 J in all) aren't proven.

**Between the new and the old limit a motor has neither passed nor failed.** The recording then waits for one of two measurements of the clamps. The motor doesn't have to be tested again for it.

| Clamp measurement (SMBJ58A, no motor) | How | Then |
|---|---|---|
| 1. Voltage at 1 mA of all seven, before they're fitted | **about 80 V** with a current limit, and a resistor: they start at 64.4 V or more, so one 60 V supply isn't enough (nerv). Steps: nerv's `FIRMWARE.md`, "Before the clamps are fitted" | within 1 V of each other: 0.29 J passes, with little margin (limit about 0.31) |
| 2. Slope of one | charge a capacitor, 5 to 15 A for about 50 us through the diode, read volts and amps | 1.5 ohm or more: just alive at 0.29 J, no margin |

Not covered: a second pulse before they've cooled, a damaged clamp, drives that don't switch off. Highest bus voltage with the clamps alive: 80 to 90 V in this pulse. **A drive may switch off within 57.5 to 61 V and still fail on energy: the stricter one counts.**

**Switching off below 57.5 V** isn't dangerous, but too close to normal strong braking (57.6 V as drawn, 56.1 with the changes): report it, the robot could go limp for no reason. **Is 57.5 V far enough away?** (`channel.ts`, `chain.ts`, by hand, at the motor's connector, all tolerances) With the small channel on nerv yes: 55.9 to 56.7 V, if its capacitors have at most 0.2 ohm. With today's board at 1000 W hardly: 56.8 V with nerv's new coil, up to 57.5 in the older sum.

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
- **Several drives on one bus:** they don't switch off at the same voltage, so the last one decides. On paper the 0.11 J in all covers it. Shown once on the robot: hanging in the strap, brake channel unplugged, slowly, one limb first and then all. **Its own procedure, not written yet.**

**Not covered:** a drive whose switch-off breaks later.

## Brake board: the start block for worn or cold capacitors

Part of the protection (audit, 2026-12-23): **no run with motors before this has passed.** Needs the finished board and its firmware, neither exists. Also needs the yes for a powered run. No motor connected, resistors on their plates.

1. Four new capacitors at room temperature, resistance measured first with an LCR meter at 100 kHz and written down.
2. Self-test ten times, both channels pulsing together, ports off. U20's value and an oscilloscope on the bus at the capacitors, both written down.
3. The same with a resistor in series with **each** capacitor: 0.068 ohm (about 0.10 in all), 0.13 (0.165, the limit), 0.22 (0.25). Non-inductive, measured beforehand. Before every change: board off, bus below 5 V.
4. The same with 0.13, 0.5, 1, 2 and 5 ohm in one capacitor's wire only, and with one capacitor open. Shows from where on a single bad one is noticed (calculated: about 1 ohm at full capacitance, 5 at half).
5. With the sense line to U20 open, and shorted to ground. With one channel kept from pulsing, first A, then B. With the stored sag erased.
6. Steps 1 and 3 again with the board cold and hot (temperatures open).

| Case | Pass, every one of the ten |
|---|---|
| New, room temperature | start allowed, U20 within 0.034 ohm of the measured value (calculated: 0.013 to 0.058) |
| **0.13 or 0.22 ohm added in each** | **no start** (calculated for 0.165: reads 0.134 to 0.203, block from 0.11) |
| 0.068 added in each | value only, either result is fine |
| One with 0.13 to 5 ohm added | value only, the lowest one that blocks is written down |
| One open, sense line open or shorted, one channel silent, no stored sag | no start |

Also to be shown in the firmware, by a second person: no program path reaches "start allowed" without a fresh, passed measurement.

## Resistor cover and printed skin: does anything burn?

**Before the first run with this chest (audit, 2026-12-23). Fire risk: needs its own written procedure and its own yes from audit and Cam. This is only what it has to show.** Nothing here is approved.

- **Set-up:** one plate, deliberately loose (1 mm of air to a piece of rail), the real cover connected to the frame, 4 mm behind it a piece of the real skin in the real material and thickness. Sensors on plate, cover and inside of the skin. No battery, no robot.
- **Place:** outdoors or under an extractor, on something that can't burn, extinguisher ready, nobody in front of the cover, supply switched off from a distance.
- **Warm-up:** plate to 127 C.

| Run | Load | Why |
|---|---|---|
| 1 | 490 J in 0.9 s (about 540 W, 51 V at 4.7 ohm) | touch at the end of the film |
| 2 | about 1,000 J in 0.9 s (about 1,110 W, 72 V, 15.5 A), new plate | touch in the middle, whole film loaded. It may burn open: time and energy until then are written down |
| 3 | film really touching the rail in the middle, plus end on 52 V, a source that gives 30 A, cut after 0.9 s, new plate | the real case: does it burn open, does it arc, does it spit |

**Order: 1, 2, then 3. Run 3 is the dangerous one, only after 1 and 2 have passed (audit).**

**Pass, every run:** nothing burns, nothing spits out of the cover, nothing smokes at the skin. The skin's temperature is measured. Watched for 20 minutes after each run.

**Runs 1 to 3 once more, cut after 30 ms like the fast cut-off:** the same, and skin inside at most 70 C.

**The fast cut-off in the firmware (BRAKE.md, "Heat around the plates") is a condition for the first run with this chest in any case (audit).** Tested here once per channel, on the finished board: X held on, a real current of about 20 A past the shunt, `BRK_CUT` falls at most 30 ms later. And the other way round: one shunt amplifier without supply during real braking must not trip it.

## Brake board: how exact is the bus reading?

For the fast cut-off (audit, 2026-12-23). Needs the finished board, its firmware and the yes for a powered run. No motor, resistor wires off.

1. Calibrate at about 50 V against a multimeter good to 0.1 %. Then read 48, 50, 51, 52 and 53 V.
2. The same with the board at -10 C, at room temperature and at the hottest value it reaches in the chest (open).
3. **Pass:** never more than 0.5 V off, calibration included. More: back to audit.
4. Stored value deleted, one digit changed, and 5 % off: no start each time.

**Pack and wires, on the real pack before the first run:** voltage at the brake board without load and with about 10 A for a second, full pack, warm. Gives the resistance for the plug test (50 to 130 mohm assumed) and for the 50.9 V. **Under 50 mohm: back to audit.** nerv's diodes are in that figure, so their drop is measured separately. Needs its own yes, as every test with a battery (hart's rule).

## Brake board: the plug's measuring resistors

**Not approved, nothing runs from this text.** Audit has read the first version (`c50b50b6`) and wanted the changes that are in now. Needs audit's, the coordinator's and Cam's yes, on the bench list first. Needs the finished board and a service mode in U20's firmware. Not tried, by hand from the circuit.

When: before the first run, after the first 10 hours with motors, then at every service.

**The idea: 10 A only run in a loop of under 2 V, never across the bus.** The bus itself gets 20 V from a second, small supply. The brake starts at 52.8 V, so it stays off.

**Why 20 V and not 35** (audit's wish): the capacitors then hold 0.4 J instead of 1.2. The contact amplifiers' own supply needs about 30 V to be certain, so at 20 V it gets help from three AA cells through 1 kohm at TP6. The monitor's supply should manage 20 V by hand (4.8 kohm in front of a regulator that wants 7 V), step 3 shows it.

| | |
|---|---|
| **Taken off** | both cables to nerv, **both brake resistors' wires (J3, J5),** no motor, no pack. The capacitors stay |
| **Supply 1, bus** | 20 V, limit 0.1 A, plus to PLUS2 and minus to MINUS2 with thin leads |
| **Supply 2, loop** | limit 2 V, 0 to 10 A, **output isolated** from earth and from supply 1 |
| **Three AA cells** | plus through 1 kohm to TP6, minus to TP5 |
| **Meters** | loop current good for 0.5 %, a voltmeter with 0.01 mV steps |
| **Leads** | two finished test plugs, labelled. Loop leads 2.5 mm2, **a 15 A fuse in each one, right at the test plug.** The fuses are extra: a capacitor's short burst may not blow them |
| **Emptying** | 1 kohm, 5 W across the bus |
| **People** | safety glasses |
| **U20** | service mode: X and Y stay off, no self-test, contact amplifiers on, mean of at least 100 readings. **It ends by itself when the power goes, and no normal start can get into it** (audit) |

**The rule that protects: leads and test plugs are only connected or moved while the bus is under 5 V, measured.** So between runs: supply 2 off, supply 1 off, 1 kohm across the bus, about 5 s, measure.

1. **Before every use, with a meter:** supply 2's output has no connection to earth or to supply 1.
2. Without supply: F11, F12, F21, F22 each 2.5 to 6 ohm at room temperature, at most 10 mA. The same was done once before fitting.
3. Leads for run 1 on. Supply 1 on. **Bus 19 to 21 V, at most 10 mA once the capacitors are full, +2V85 at TP4 between 2.8 and 2.9 V, TP6 at least 2.9 V.** Otherwise off. Board at 20 to 30 C, note it.
4. Each run with 5 A, then 10 A, at most 10 s each.

| Run | Loop: supply 2 plus to | minus to | Read |
|---|---|---|---|
| 1 | PLUS1 | PLUS2 | RS1 through U22 |
| 2 | PLUS2 | PLUS1 | RS2 through U23 |
| 3 | MINUS2 | MINUS1 | RS7 through U24. RS8 by voltmeter at its small pads |

5. Value = (reading at 10 A - reading at 5 A) / difference of the measured currents. So every zero error drops out. The amplifiers read in one direction only, that's why runs 1 and 2 are turned round. The idle one then sees -20 mV, TI allows that (audit).
6. First time: each within 3 % of 2 mohm, then stored with board number, date and checksum. RS8's value goes on paper with it. Later: **more than 3 % off the first value (audit, 2026-12-23): replaced, and audit is told.**
7. Everything off, bus under 5 V, cells off.

**Stop at once:** bus over 25 V, supply 1 at its limit after the first 2 s, loop at 2 V without 5 A flowing, anything smells or gets hot.

## Brake board: how fast does the short-circuit comparator react?

**Yes on paper from audit (2026-12-23, at `f0ac2d82`), nothing runs from this text.** Still needs a finished board and the coordinator's and Cam's yes. For U35 and U55. No real short, no motor, no resistors, bus only from a small supply with a current limit. Limits from audit (2026-12-23).

Pulse: generator through 1 kohm to the comparator's side of R320 (R520), minus at TP5. Step of 0.5 V (open), 10 us long, once. With R320 that makes 0.25 V behind the filter, and it climbs about as fast as in a hard short. Never above 1 V. **A sharper step would make the chip look faster than it is in a short.**

Measured with two probes: from the moment the filter crosses the threshold (measured first, 79 to 86 mV) until the comparator's output passes 2 V. The board's supply goes off after each pulse, because the channel then stays off.

| | When | At most |
|---|---|---|
| First board, both channels | -10 C, room temperature, 85 C at the chip | 0.6 us |
| Every further board, both channels | room temperature, once | 0.6 us divided by how many times slower the first board gets at its worst temperature, minus the measuring error |

**A board over its limit isn't used, no exceptions by calculation** (audit). If the filter (R320, C320) or the threshold changes, both the 0.6 us and the 0.5 V of the pulse have to be set again.

Audit's check by hand: the filter climbs about 0.22 V/us at the threshold in this test, 0.20 to 0.22 in a hard short from zero current. A short during braking climbs slower, about 0.15, but its current ends lower.

## Capacitor vents: does the splash sheet work? (hart and audit, before anyone is near a robot with this chest)

**Only an entry, no procedure, not approved.** Needs a written procedure first, then audit's and Cam's yes. One capacitor of the real type is made to open on purpose in the real holder, no battery nearby, in a copy of the corner with sheet, shield, plug, cables and a dummy board.

Pass (hart): nothing wet on board, plug or cables, and at least 1 Mohm between the board's edge pads at 100 V. The other capacitor still holds its value (audit).

## Brake board: inductance of the measuring resistors RS3 and RS5 with their tracks

**Draft, not approved, not read by audit yet. Not tried, by hand from the circuit.** Needs the finished board with its resistors and wires in place, a service mode in U20's firmware, and audit's, the coordinator's and Cam's yes. Every board, both channels, before the first run. No motor, no pack.

**Limit: 3 nH at most, measuring error included.** Tracks and what the air coil couples into them count too, that's why the real coil has to carry the current. More: the board isn't used, back to audit.

**The idea:** the same current rises through the air coil and the measuring resistor. So the voltages at the first moment are in the ratio of the inductances. 220 nH in the coil (2 %) and 3 nH in the resistor make 1.36 %.

1. Bus 20 V from the small supply, limit 0.5 A. The capacitors then hold 0.4 J. Probes go on and off only with the bus under 5 V.
2. Probe 1 across the coil L3 (L5), differential. Probe 2 from R320's (R520's) input to **C320's (C520's) ground pad,** not the shunt's: the comparator sees the ground between them too (audit), with the shortest ground spring there is, at least 200 MHz.
3. **First the zero check:** probe 2's tip on its own ground point, same pulse. What it still shows is pickup of the probe. **More than 0.23 % of probe 1 (0.5 nH): better probe. What's left is added to the result,** never subtracted (audit).
4. Service mode: X on, 10 us later Y on for 20 us, once. About 8.5 A flow, under 0.01 J in the resistor.
5. Read both at the same moment, while the current rises (the first 0.1 us or so). Take off 2 mohm times the current at that moment, at most 17 mV.
6. **Inductance = 220 nH x probe 2 / probe 1.** **3 nH are 1.36 % of probe 1.** The coil doesn't get the full 20 V, resistors and wires have inductance too, so only the ratio counts (audit): with 0.26 uH there it's about 9 V, and 3 nH make about 125 mV. Five pulses, the highest counts. Plus zero check, 2 % for the coil and the probes' error: the sum at most 3 nH. With another coil the percentages change.

**Cross-check:** the filter's peak (comparator's side of R320) in the same pulse. It has to fit multisim's model run at 20 V, which doesn't exist yet.

**Stop at once:** supply stays at its limit longer than 2 s, more than 15 A, anything smells or gets hot.
