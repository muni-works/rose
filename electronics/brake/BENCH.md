# Bench: motor temperature, and what the drive does at 60 V

Written before any hardware is here, so that it can be run the day a motor is on the bench. **Not run, nothing bought. Limits are calculated or chosen, none is the maker's.** rose's list with the order of all motor tests: `body/BENCH.md`.

**Before the first run:** the coordinator and audit have read this page, and Cam has said yes. For the two RS00 already here, the coordinator allowed 4 kg and **no supply** so far (`arm/build/BRAKE-TEST.md`). Both tests below need a supply, so that needs a new yes.

**Only the RS00 is here: which test first? Test 1, the temperature.** It can't damage the drive, needs no falling weight, and the rule for ending a walk hangs on it. The ankle is also the joint that runs out first by calculation. Test 2 can destroy the drive, so it comes last, on **one** of the two; the other stays untouched. **A fail in test 2 already decides:** one type failing is enough for the third channel. A pass counts for the RS00 only.

## Test 1: is the reported temperature real?

**Needs:** supply with adjustable current limit, USB-CAN adapter, meter for the supply's voltage and current, thermometer on the case, a stop that blocks the output and stands twice the torque below.

**The winding's real temperature without opening the motor:** with the output blocked, everything the motor draws becomes heat. Winding loss = supply power - power when enabled at zero torque. At the same torque it rises with the winding's resistance, 0.39 % per C from 20 C. This gives the mean of the three phases; **the hottest one is above that.**

| | RS00 | RS02 | RS06 |
|---|---|---|---|
| Fast rise: hold | 7 N.m, 20 s | 13 N.m, 10 s | 17 N.m, 10 s |
| Maker allows, from cold | 43 s | 22 s | 15 s |
| Steady state: hold | 3 N.m | 5 N.m | 7 N.m |

1. Write down the motor's type, serial number and firmware version. Read `mcOverTemp`. Bolt it to a plate as large as the real mounting.
2. Motor at room temperature for 2 hours. Read the reported temperature, `motorTemp` (0x3006), `mcuTemp` (0x3005) and `boardTemp` (0x301F). All four within 3 C of the thermometer, or note the offset.
3. Enabled at zero torque: note the supply power.
4. **Fast rise** by the table. Log all four values, voltage, current and torque at least 10 times a second, and for 5 more minutes after switching off. **Stop at 100 C reported, or when the power is 35 % above its first value** (about 90 C more in the winding).
5. Let it cool, then twice more.
6. **Steady state** by the table until nothing rises by more than 1 C in 5 minutes. Then straight into step 4, for half the time.
7. Which value is it? The same as `motorTemp` the whole time: the sensor. If it differs: calculated.

**Pass:** in every run the reported value is never more than **10 C** below the winding's temperature from the supply power. That's the 10 points of reserve in nerv's rule: 10 % of 120 - 25 C.

**Fail, or calculated with a long lag: tell the coordinator the same day.** Then the rule for ending a walk doesn't work as written, and nerv has to add up the heat itself.

## Test 2: what does the drive do at 60 V?

**THIS CAN DESTROY THE DRIVE. One motor only, after everything else on that motor is done and written down.**

**It decides whether the third brake channel in nerv gets built** (coordinator).

### Set-up

- Motor, 100 mm drum, cord, weight, closed box, distances and release pin as in lymb's `arm/build/BRAKE-TEST.md`. Its rules count here too. **A drive that switches off lets the weight fall freely, that's what a pass looks like.** So box and sand have to take the full drop.
- **Supply:** 48 V, 3 A limit, a 10 A 100 V diode in the plus lead, so that nothing gets back into it. That stands for `Q1`.
- **Bus capacitor,** 100 V type, measured before: 50 uF in all for RS00, RS02 and EL05, 150 uF for RS06. The motor's own capacitance counts and is measured first, unpowered.
- **Dump:** 10 ohm, 100 W for the short pulse, with its own switch and supply. Two settings: **54 V while the weight picks up speed, 64 V for the test.** It takes 400 W at 64 V, the worst motor returns 162. *Not designed yet, brake does that. It gets tested with the supply alone first, at both settings.*
- One SMBJ58A across the bus as a last resort, and a fuse in the plus lead.
- Oscilloscope on the bus and on the motor current, checked against a meter at 60.0 V to 0.1 V. A CAN log with the same time base.
- Commands keep coming every 5 ms the whole time, as from nerv.

### The damping that returns the most, by calculation

| | Damping to set | Weight on the drum at 3 / 7.6 / 13 rad/s | Comes back |
|---|---|---|---|
| RS00 | 0.54 N.m.s/rad | 1.7 / 4.2 / 7.2 kg | 2 / 16 / 46 W |
| RS02 | 1.0 | 3.1 / 7.8 / 13 kg | 5 / 29 / 85 W |
| RS06 | 1.9 | 5.9 / 15 / 25 kg | 9 / 55 / 162 W |
| EL05 | open, gryp has the motor's data | | about 2.5 W |

Friction comes on top of the weight (`body/BENCH.md`, section 2). **25 kg on a cord is a lot: rose and lymb decide whether the RS06 gets a second motor as the drive instead.** Above 4 kg the RS00 needs a separate yes too.

### Steps, for each motor type

1. Write down type, serial number, **firmware version** and the overvoltage setting, if it can be read.
2. Without the motor: dump at 54 V and at 64 V, five times each.
3. Without a weight, motor enabled at zero torque: raise the supply slowly from 48 to 61 V. Note the voltage at which it reports the fault. Switch off, back to 48 V.
4. 3 rad/s, dump at 54 V only. The weight comes down evenly and the bus stays at 54 V.
5. The same, but once the speed is steady, the dump goes to 64 V. The bus climbs from 54 V to 60. Record until the weight lands and for 10 s after.
6. Step 5 four more times.
7. After the landing keep sending the normal commands for 10 s, bus at 48 V again. Does the motor come back by itself?
8. Steps 4 to 7 at 7.6 rad/s, then at 13. **Go up only if the lower speed passed.** 13 rad/s is a fall.
9. The highest speed once more with the motor warm, 80 C reported.
10. After every speed: does the motor still run normally at 48 V?

### Pass, for each type: all six, in every run

| | Pass |
|---|---|
| 1. It switches off by itself | between 57.5 and 61 V |
| 2. **Energy into the bus after 60 V,** 1/2 x C x (peak² - 60²) | **RS00 and RS02 at most 10 mJ, RS06 25 mJ, EL05 5 mJ** |
| the same as a peak | 63.2 V with 50 uF, 62.7 V with 150 uF, EL05 61.6 V |
| 3. Afterwards nothing comes back | the bus doesn't rise again while the shaft still turns |
| 4. It stays off | 10 s, with commands still coming and the bus back at 48 V |
| 5. The dump at 64 V never switched on | |
| 6. The drive still works | |

**Where the energy limit comes from:** 4 RS00, 9 RS02, 6 RS06 and 2 EL05 at their limit together give 0.29 J. That's half of what **one** of nerv's clamp diodes takes, in case one gets all of it. Then the clamps live, and only then is 94 V really a ceiling.

**Switching off below 57.5 V** isn't dangerous, but too close to normal strong braking (57.6 V as drawn, 56.1 with the changes): report it, the robot could go limp for no reason.

### What the result means

| Result | Then |
|---|---|
| **All four types pass** | no third channel. `BUS_VOLTAGE.md`: a short peak with a known end, 94 V at most. The robot still goes limp and falls |
| **One type fails** | the third channel gets built. The other types don't have to be tested for this decision |
| Only some types tested, all passed | **not decided.** The 6 cm2 stay free |
| Other firmware on a drive later | that type again |

**Not covered:** one drive whose switch-off is broken, several drives at once on one bus, and spread between motors of the same type.
