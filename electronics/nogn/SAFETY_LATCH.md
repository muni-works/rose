# nogn: shutdown latch, fan detector and ESTOP toggle

2026-12-22. Behaviour first, so it can be checked before parts are drawn. The latch, detectors and temperature cut aren't in the netlist. Times and levels are starting points, set by resistors and capacitors.

## What the latch switches

When set, it turns off the module's switch, `U6`, `U7`, the charge switch and the 48 V to 12 V converter. ESTOP then goes to stop, because the module has no power.

**Supply:** two sources, joined with diodes, so either one keeps the latch's memory:

- a small linear regulator straight from 48 V, under 1 mA and about 50 mW at most. The port gives 51.6 V steady, and 60 V is the design value. Its short peak isn't calculated yet: assume 100 V for a few µs. Candidate: TPS7A4001, 7 to 100 V, 105 V absolute maximum, 25 µA typical and 65 µA maximum (TI). It gets a series resistor and a capacitor in front.
- a small regulator from the pack side (TPS709 family, 30 V, about 1 µA)

A capacitor holds the latch for more than 1 s without power, so a bouncing contact can't clear it. 100 µF holds it for about 30 s at 5 µA, from 3.3 V down to 1.8 V **[C]**.

If the regulator doesn't fit, the fallback is to leave the converter running. That needs its unloaded heat, and what happens if its FET shorts while the head is latched off.

## What sets it

| Cause | Condition | Restart allowed when |
|---|---|---|
| Shutdown request | `SHUTDOWN_REQ*` low while the module's supply is good | the 48 V or pack rule is met |
| Too hot, level 2 | sensor above 60 °C | the same, and the sensor is below the restart level |
| Fan | no speed signal for 45 s while the module is on | the same |
| Empty pack | `VSYS_OR` below 7.1 V (`U23`) with no 48 V | the same, and `VSYS_OR` is above about 9.5 V |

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

ESTOP is at "run" only while edges keep arriving from the module, and the board's own supply is good. It goes to stop 100 ms at most after the last edge, at every tolerance. So the typical time has to be about 70 ms, and the software has to toggle at least every 20 ms.

The software toggles it only when the motion control loop completes a cycle.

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

`tools/latch_model.rs` holds the rules, prints the full truth table and tests them. All 32 checks pass. Five rules broken on purpose were each caught. **It tests the rules, not a chip:** the chip's own design has to be tested against it, including brown-out.

**What a stuck input does** (starting on 48 V):

| Input | Stuck low | Stuck high |
|---|---|---|
| 48 V present, pack present | that supply no longer restarts the head | the same |
| Too hot | **the head restarts by itself after cooling.** The separate cut still turns it off at 60 °C | head stays off |
| Supply low | an empty pack isn't latched | head stays off |
| Shutdown request | head turns off after each start | **a clean shutdown isn't latched** |
| Module supply good | **a clean shutdown isn't latched** | normal |
| "Fan stopped", from the timer | with a stopped fan the head runs 45 s at a time, over and over | head stays off |

No stuck input keeps the head on at 60 °C, because the temperature cut is a separate part. None hides a stopped fan for more than 45 s either. With the timer taken out, the test fails.

**Decided by the coordinator:**

- 48 V that returns while the head is still hot counts. The head starts once it has cooled. Only the head's computer starts: neck and body stay off until someone re-enables them. It reports why it had stopped. If hart's pack stopped for heat, its button rule wins.
- After a second heat stop in a row it starts only to report.
- The three risky stuck inputs are accepted, if the module checks at every start that each input has been seen in both states where possible, and reports a stuck one.
- A stopped fan must be caught by a path that doesn't share an input with "shutdown request" or "supply good". The fan timer is therefore a separate part, powered by the module's own supply. It tells the latch, and 0.2 s later it also cuts the power itself.

**To confirm:**

- The restart level is set to 50 °C in the model. skul has to confirm it.
- The count of heat stops is lost after about 30 s with no supply at all. The pack's button also clears it, because a person pressed it.

## Candidate chip: TI TPLD1202

From TI's sheet SCPS289B: one-time programmable, 1.71 to 5.5 V, -40 to 125 °C, all pins high-impedance until it has started. Unused pins get a 1 MΩ pull-down.

- **Fits:** 7 inputs and 2 outputs on its 10 pins.
- **Version:** printed on a label and checked at programming. No readback over I2C (coordinator).
- **Caution:** TI says the outputs are unpredictable until start-up is done. `U23` keeps the converters and the module's switch off for 1.7 s at power-up. The charge switch and the 48 V converter need the same protection.
- **A wrongly loaded chip** could drive "run" high, and a pull resistor can't stop that. A second condition outside the chip is required.
- **Before choosing it:** a simple bench test has to find a wrongly programmed part, because it can only be programmed once.
- **Not checked:** stock, price, how parts get programmed before assembly, and whether the rules fit its logic blocks.
