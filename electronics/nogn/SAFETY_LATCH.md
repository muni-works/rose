# nogn: shutdown latch, fan detector and ESTOP toggle

2026-12-22. Behaviour first, so it can be checked before parts are drawn. The ESTOP detector is in the netlist. The latch supply, the temperature cut and the fan timer are too. The latch itself isn't. Times and levels are starting points, set by resistors and capacitors.

## What the latch switches

When set, it turns off the module's switch, `U6`, `U7`, the charge switch and the 48 V to 12 V converter. ESTOP then goes to stop, because the module has no power.

**Supply:** two sources, joined with diodes, so either one keeps the latch's memory:

- a small linear regulator straight from 48 V, under 1 mA and about 50 mW at most. The port gives 51.6 V steady, and 60 V is the design value. Its short peak isn't calculated yet: assume 100 V for a few µs. Candidate: TPS7A4001, 7 to 100 V, 105 V absolute maximum, 25 µA typical and 65 µA maximum (TI). It gets a series resistor and a capacitor in front.
- a small regulator from the pack side (TPS709 family, 30 V, about 1 µA)

A capacitor holds the latch for more than 1 s without power, so a bouncing contact can't clear it. 100 µF ceramic, about 70 µF at 3 V, holds it for about 18 s at 5 µA, from 3.1 V down to 1.8 V **[C]**.

**Drawn:** `U26` TPS7A4001 from the 48 V input, in front of the switch, and `U27` TPS70933 from the pack, joined by `D22` into `LATCH_3V`, 2.8 to 3.1 V. The audit checked the pins and found one fault: `U26`'s output could end up over its input when 48 V goes, and TI allows 0.3 V. Now `D24` keeps 48 V from pulling the input down, and `D25` lets the output empty into the input. To be measured.

If the regulator doesn't fit, the fallback is to leave the converter running. That needs its unloaded heat, and what happens if its FET shorts while the head is latched off.

## What sets it

| Cause | Condition | Restart allowed when |
|---|---|---|
| Shutdown request | `SHUTDOWN_REQ*` low while the module's supply is good | the 48 V or pack rule is met |
| Too hot, level 2 | sensor above 60 °C | the same, and the sensor is below the restart level |
| Fan | no speed signal for 45 s while the module is on | the same |
| Empty pack | `VSYS_OR` below 7.1 V (`U23`) with no 48 V | the same, and `VSYS_OR` is above 10.3 V. The software then applies its own, higher limit |

**No supply at all, for longer than the memory lasts:** with both 48 V and the pack gone, the latch forgets after about 18 s (calculated, not measured), and the head starts fresh when a supply returns. **This is also how a person clears it: unplug everything, wait a minute, plug in again.** It clears the count of hardware cuts and report mode too. It can't start a hot head, because the temperature sensor is checked at every start. A gap between 1 and 18 s counts as a normal return of the supply and clears nothing else.

**After a heat stop** the pack stays off until its button is pressed (hart, rose#98). A charger never restarts it.

**Second heat stop in a row:** the module boots only to report, then waits for a person.

**48 V rule:** 48 V arrives after at least 1 s without it. **Pack rule:** the pack's voltage arrives after at least 1 s without it.

## Power-up

1. The latch supply rises first. The latch starts in "run".
2. The converters still wait for `U23`'s delay, 1.7 s at least.
3. **They also wait until the sensor reads below the restart level.** This doesn't depend on the latch's memory, so a hot board never starts, even after a total power loss.
4. The module's supply comes up. From then on `SHUTDOWN_REQ*` counts.
5. `SYS_RESET*` goes high, and `U6` and `U7` start.

**A broken sensor must read as hot,** both open and shorted.

**Restart level:** below 57 °C. skul has to say how far.

## ESTOP

**What it does on the robot (coordinator):** asserted, broken or silent all mean stop. nerv cuts the neck motors in hardware. On the limb ports nerv first lowers the robot with damping, and a separate timer on nerv then cuts them even if its firmware hangs. The physical E-stop button is separate.

ESTOP is at "run" only while edges keep arriving from the module, and the board's own supply is good. It goes to stop 100 ms at most after the last edge, at every tolerance. So the typical time has to be about 70 ms, and the software has to toggle at least every 20 ms.

The software toggles it only when the motion control loop completes a cycle.

**Drawn:** `U25`, a SN74LVC1G123. Each rising edge from the module (pin 87) restarts a 61 ms pulse, 37 to 90 ms at the extremes **[C]**. No edges means stop, whether the line is stuck high, stuck low or the 1.8 V is gone. The software needs one rising edge at least every 20 ms. The audit's pin check passed. TI gives no minimum pulse, so the 37 ms is only my estimate: measure a few boards.

**One edge is enough for up to 90 ms of "run".** Pin 87 is GPIO00, which NVIDIA's dev kit uses for USB power, so boot software may drive it once. A dip on the 1.8 V while the line is high does the same. So nerv must see "run" for clearly longer than one pulse before motors may enable: 150 ms proposed. Still to check: the pin's state at reset, whether its own pull-up beats `R873`, and `U25`'s output on a scope at power-up.

## Heartbeat microcontroller

Coordinator's rules, 2026-12-22. Not drawn. nerv and rose may still object with numbers.

1. If the module is quiet, the robot sits, even when the microcontroller is fine. It must never hide a hang.
2. Limit: 50 ms while the motors are enabled, as for a silent head. If the full-load test shows longer pauses, the measured spread goes to the coordinator; the limit isn't simply raised.
3. "Alive" is a counter from the control loop itself. It advances only when the loop has read fresh sensor data and sent its commands. A separate timer or thread doesn't count.
4. The microcontroller drives ESTOP too, at "run" only while that counter is fresh. Blank, missing, resetting or hung means stop, by the hardware's resting state and its own watchdog.
5. nerv decides the action: the stored sit first, with its backup timer behind it. No instant power cut from this signal.
6. No restart by itself. A person has to enable again, even if the module comes back.
7. Each message carries the counter, how long the module has been quiet, and a checksum.

The microcontrollers on our other boards don't fit: STM32H723 has CAN but measures 14 × 14 mm, and RP2350 and STM32G031 have no CAN. STM32G0B1 is the G031's larger relative with CAN. Its sheet isn't read yet.

## Temperature cut

**Drawn, pin check still to come.** `TH1` (100 kΩ thermistor) sits by the fan, `U28` (TLV7042) compares.

- **Cuts between 58.7 and 61.5 °C, lets go between 48 and 50.5 °C [C]**, worst case over 1 % thermistor, 0.1 % resistors, TI's ±8 mV offset and 3 to 25 mV hysteresis.
- **`U33` holds the signal at "hot" until the supply has been over 2.25 V for 0.2 s.** Below 1.6 V `U28` lets go of its output, which would read "cool" (audit).
- After every supply dropout the head therefore starts only below about 50 °C, not 60 °C.
- "Cool" is a high level. No supply, or the sensor open or shorted: low, so off. Below about −24 °C it also reads as open.
- **It cuts by itself:** `Q40` feeds the module switch and the 5 V and 3.3 V converters' enable only while the signal says cool. The latch chip is not needed for that. It hears about it and turns off the rest.
- **It has its own supply diode, not the latch's.** It draws 40 to 75 µA, which would empty the latch's memory in a few seconds instead of 18.
- So with both supplies gone it reads "hot". **The latch must ignore "hot" and "fan stopped" until a supply has been back for 0.3 s.** The model caught this: otherwise 50 short dropouts counted as heat stops.
- Single faults that defeat it: `R889` open, `Q40` shorted, `U28` stuck high. The latch doesn't help there, because it uses the same signal. The module's own overheating request and the software do.

## Fan supply

One adjustable supply for both heads, 4.5 to 12 V. It has to go to the full 12 V with no firmware running or with the control line broken. The fan must be shown to start at the lowest voltage used, hot and aged. Not designed yet.

## Fan

**Drawn, pin check still to come.** Fan pulses hold `U29` in reset, a CD74HC4060 counter with its own RC clock. Without pulses it reports "stopped" after 43 s, **40.3 to 50.8 s** over 5 % capacitor, 1 % resistors, 30 to 70 % switching level and 1 µA leakage **[C]**. It never fires before 40 s, because the software needs that time for a clean shutdown. 0.13 to 0.25 s later `Q42` cuts the enable by itself.

It runs from +5V and is reset by `C906` at power-up, so it starts from zero when the module starts, and the fan has 40 s to begin. A signal stuck high or low counts as stopped. **It isn't complete without the latch:** its cut also removes its own supply, so after about a second the head would start again for another 43 s. The latch's "run" signal has to keep it off. If +5V fails, the timer is dead and only the temperature cut is left.

**A blocked fan twitches, so a few pulses must not count.** Each pulse puts a little charge on `C900`, which drains in about 1.5 s, and `U31` lets the counter reset only above a level. From `tools/fan_timer_model.rs` **[C]**, over tolerances:

- up to 25 Hz (750 rpm) counts as stopped, from 40 Hz (1,200 rpm) as running. **Never run a fan on purpose below 60 Hz, 1,800 rpm.**
- a burst of up to 26 pulses, 13 turns, doesn't reset it. Bursts of 2 to 20 pulses every 2 to 10 s are all reported as a stopped fan.
- a running fan that stops is reported after 40.4 to 52.7 s, a little later than above, because `C900` drains first.

**It can't tell a slow fan from a healthy one.** The software has to check the speed, and level 2 covers the rest.

## How to build it

**Approved: one configurable logic chip for the latch, restart rules and timers.** Two functions stay outside it as separate parts, so no single chip can keep a hot head on or hold ESTOP at "run":

- the level 2 temperature cut
- the ESTOP toggle detector

**Conditions before it goes in the netlist:**

1. A blank, wrongly loaded or unpowered chip means head off and ESTOP at stop. Pull resistors have to do that, not settings.
2. Programmed once. The design source, a readable truth table and a timing table are in the repo, and the version is on a label. How the parts get programmed before assembly, and the cost, are written down.
3. A test of the truth table: every restart rule, start-up, brown-out, and each input stuck high or low.
4. Real stock and price, and the audit's pin check.

**Open:** "the latch starts in run" and "a blank chip means off" have to hold together. The pull resistors say off, and only a correctly programmed, powered chip can drive "run".

## The rules as a runnable test

`tools/latch_model.rs` holds the rules, prints the full truth table and tests them. All 45 checks pass. Rules broken on purpose, or taken out, were each caught. **It tests the rules, not a chip:** the chip's own design has to be tested against it, including brown-out.

**What a stuck input does** (starting on 48 V):

| Input | Stuck low | Stuck high |
|---|---|---|
| 48 V present, pack present | that supply no longer restarts the head | the same |
| Too hot | the separate cut turns it off at 60 °C, and the latch keeps it off | head stays off |
| Supply low | an empty pack isn't latched | head stays off |
| Shutdown request | head turns off after each start | **a clean shutdown isn't latched** |
| Module supply good | **a clean shutdown isn't latched** | normal |
| "Fan stopped", from the timer | the timer cuts the power itself after 45 s, and the latch keeps it off | head stays off |

No stuck input keeps the head on at 60 °C, because the temperature cut is a separate part. None hides a stopped fan for more than 45 s either. With the timer taken out, the test fails.

**Decided by the coordinator:**

- 48 V that returns while the head is still hot counts. The head starts once it has cooled. Only the head's computer starts: neck and body stay off until someone re-enables them. It reports why it had stopped. If hart's pack stopped for heat, its button rule wins.
- **Any hardware cut counts:** heat, a stopped fan, or the module losing its supply while the latch says "run" and a supply is there. After the second in a row it starts only to report. An empty pack doesn't count, because that is normal use. A supply dropout doesn't either.
- The risky stuck inputs are accepted (two are left: shutdown request stuck high, supply good stuck low), if the module checks at every start that each input has been seen in both states where possible, and reports a stuck one.
- A stopped fan must be caught by a path that doesn't share an input with "shutdown request" or "supply good". The fan timer is therefore a separate part, powered by the module's own supply. It tells the latch, and 0.2 s later it also cuts the power itself.

**To confirm:**

- The restart level is set to 50 °C in the model. skul has to confirm it.
- The count of heat stops is lost after about 18 s with no supply at all. The pack's button also clears it, because a person pressed it.

## Report mode, and the way out

After the second hardware cut in a row the head starts, but the latch raises a "report" signal. The module runs normally and can send its report. Neck and body stay off. The temperature cut still works.

**A person gets out of it in one of three ways:**

1. **On the head pack:** switch it off with its button, wait 1 s, switch it on.
2. **On screen or in the app:** confirm. The module then holds a "confirmed" line high for 5 s. It counts only if the line was low first, the head is cool and the fan turns. A line stuck high does nothing.

3. **Unplug everything,** 48 V and the pack, and wait a minute (the memory lasts about 18 s).

The software must never confirm by itself. The latch can't check that.

**Limits:**

- With a dead fan the module has 45 s to start and report. How long it takes to start isn't measured. So sending the report comes before anything else at start-up, and it is also saved, before the first shutdown and again at start.
- Without a pack, about 18 s with no 48 V also clears it, on purpose or not.

## The sit time

One setting, in one place in the software, left open until nerv and rose have an answer. The hardware cut doesn't depend on it: it fires 40 to 50 s after the last fan pulse, whether the robot is down or not.

## Candidate chip: TI TPLD1202

From TI's sheet SCPS289B: one-time programmable, 1.71 to 5.5 V, -40 to 125 °C, all pins high-impedance until it has started. Unused pins get a 1 MΩ pull-down.

- **Fits exactly:** 8 inputs and 2 outputs on its 10 pins, with none left over.
- **Version:** printed on a label and checked at programming. No readback over I2C (coordinator).
- **Caution:** TI says the outputs are unpredictable until start-up is done. `U23` keeps the converters and the module's switch off for 1.7 s at power-up. The charge switch and the 48 V converter need the same protection.
- **A wrongly loaded chip** could drive "run" high, and a pull resistor can't stop that. A second condition outside the chip is required.
- **Before choosing it:** a simple bench test has to find a wrongly programmed part, because it can only be programmed once.
- **Blocks:** one 8-state machine with two ways into each state, about 15 small logic or memory cells, and six 8-bit timers. The rules need four timers, about eight memory bits beside the state machine, and the logic for five causes. **By my count that is tight, and I can't prove it fits:** TI's design tool hasn't been used here.
- **Programming:** TI programs parts from 3,000 up, and samples of 20 to 200 after a review of about five working days (search results of TI's pages). Otherwise with TI's programmer, 7.5 to 8 V, once per part. No price or stock found.

## Decided: a microcontroller for the latch

The coordinator chose a microcontroller over the TPLD1202 on 2026-12-22, separate from the heartbeat one. The run path below is drawn, the chip isn't.

**Conditions (coordinator):** the main loop makes the wave itself, one step per complete pass, never a timer, DMA or an interrupt. Watchdog and brown-out reset on. After any reset the output stays off until the inputs are read and the memory is known good. Memory in two opposite copies or with a checksum; damaged or unknown means latched off. Programming only through debug pads. The main computer may read version and state, and no message from it may clear a latch. The same Rust source for the tests and the chip.

**Clash to settle with the coordinator:** "confirm on screen" in report mode lets the module clear the count of cuts. That conflicts with the rule that no message from the main computer clears a latch.

**Chip: TI MSPM0L1306.** The STM32G031 fails on its current at rest:

| | Current at rest, 25 °C max | 85 °C max | Stops at | Memory at 85 °C **[C]** |
|---|---|---|---|---|
| STM32G031, Stop 1 | 16 µA | 120 µA | 2.08 V | 0.4 s |
| MSPM0L1306, standby with its timer | 1.7 µA | 6.2 µA | 1.61 V | 13 s |

From the makers' sheets, with `C890` at 70 µF real (estimate) from 2.8 V, without the short wake-ups. The memory has to last over 1 s. **Its watchdog is started by the program, not by a setting,** so a chip that hangs before that has no watchdog. The run path covers this: no wave, no power.

### Run path

**Drawn, pin check still to come.** `RUN_WAVE` goes through a low-pass and a charge pump (`R932`, `C913`, `C911`, `D34`) into `RUN_OK`. `Q52` then allows the module, 5 V and 3.3 V, and `Q53` the 48 V switch. Without `RUN_OK` both are off. All values calculated, nothing measured.

| Wave from the chip | `RUN_OK` | Head |
|---|---|---|
| 300 Hz to 2 kHz | 1.7 to 2.0 V | on |
| about 20 to 200 Hz, or 3 to 5 kHz | 0.4 to 1.6 V | not defined, may be on or off |
| 10 kHz and up, or none, or stuck high or low | 0 to 0.15 V | off |
| wave stops | under 0.6 V after about 0.1 to 0.2 s | off |

**One part failing:**

| Part | Effect |
|---|---|
| `D34` open or shorted, either half | off |
| `C912` open | still on with a wave, off without |
| `C911` shorted | works, but a pin stuck high would then count as run |
| `R930` or `R933` open | off takes twice as long |
| `C913` open | fast oscillation would count as run |
| `Q53` shorted | 48 V switch stays on, module and 5 V still go off |
| **`Q52` shorted** | **the latch can't switch the head off. The temperature cut still can** |
| **`Q40` shorted** | **neither the latch nor the temperature cut can switch the module off** |

The chip can find the last two: after it stops the wave, the module's supply has to disappear. If it doesn't, it reports a fault. It can't remove the power then.

**What only the chip's code catches:**

- A stopped fan: the fan timer cuts by itself, but without the latch the head starts again after about a second, for another 43 s, over and over. The temperature cut limits the heat.
- A clean shutdown: the module is off, but 5 V and 3.3 V stay on until the pack is empty.
- An empty pack: the head can start and stop repeatedly until the pack cuts itself off.
- The second hardware cut in a row: no report mode.

None of these can overheat the head as long as the temperature cut works.

**Charging doesn't depend on this chip.** `U34` ends it within 0.1 s without the module's toggle, `U19` limits current and voltage, and the pack has its own protection. The links aren't fitted yet either.
