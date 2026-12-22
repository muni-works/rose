# nogn: shutdown latch, fan detector and ESTOP toggle

2026-12-22. Behaviour first, so it can be checked before parts are drawn. The ESTOP detector is in the netlist. The latch, the fan timer and the temperature cut aren't. Times and levels are starting points, set by resistors and capacitors.

## What the latch switches

When set, it turns off the module's switch, `U6`, `U7`, the charge switch and the 48 V to 12 V converter. ESTOP then goes to stop, because the module has no power.

**Supply:** two sources, joined with diodes, so either one keeps the latch's memory:

- a small linear regulator straight from 48 V, under 1 mA and about 50 mW at most. The port gives 51.6 V steady, and 60 V is the design value. Its short peak isn't calculated yet: assume 100 V for a few µs. Candidate: TPS7A4001, 7 to 100 V, 105 V absolute maximum, 25 µA typical and 65 µA maximum (TI). It gets a series resistor and a capacitor in front.
- a small regulator from the pack side (TPS709 family, 30 V, about 1 µA)

A capacitor holds the latch for more than 1 s without power, so a bouncing contact can't clear it. 100 µF ceramic, about 70 µF at 3 V, holds it for about 18 s at 5 µA, from 3.1 V down to 1.8 V **[C]**.

**Drawn:** `U26` TPS7A4001 from the 48 V input, in front of the switch, and `U27` TPS70933 from the pack, joined by `D22` into `LATCH_3V`, 2.8 to 3.1 V. Pin check still to come.

If the regulator doesn't fit, the fallback is to leave the converter running. That needs its unloaded heat, and what happens if its FET shorts while the head is latched off.

## What sets it

| Cause | Condition | Restart allowed when |
|---|---|---|
| Shutdown request | `SHUTDOWN_REQ*` low while the module's supply is good | the 48 V or pack rule is met |
| Too hot, level 2 | sensor above 60 °C | the same, and the sensor is below the restart level |
| Fan | no speed signal for 45 s while the module is on | the same |
| Empty pack | `VSYS_OR` below 7.1 V (`U23`) with no 48 V | the same, and `VSYS_OR` is above 10.2 V. The software then applies its own, higher limit |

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

## Temperature cut

Not drawn: it runs from the latch's supply, which comes first.

- A thermistor and two comparators (TLV7042), whose outputs have to be pulled up to say "cool". No supply means "hot".
- One comparator cuts at 60 °C and lets go at 50 °C. The second sees an open thermistor. A shorted one reads as hot.
- With a 10 kΩ, 0.5 % thermistor it cuts between 58.7 and 61.3 °C **[C]**, from TI's ±8 mV offset and 25 mV hysteresis. A 100 kΩ type would save current and still has to be calculated.

## Fan supply

One adjustable supply for both heads, 4.5 to 12 V. It has to go to the full 12 V with no firmware running or with the control line broken. The fan must be shown to start at the lowest voltage used, hot and aged. Not designed yet.

## Fan

Each pulse from the fan restarts a 45 s timer. It must never run out before 40 s at any tolerance, because the software needs that time for a clean shutdown. The detector ignores the fan until 45 s after the module's supply comes up. A signal stuck high or low counts as stopped.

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
- **Not checked:** stock, price, how parts get programmed before assembly, and whether the rules fit its logic blocks.
