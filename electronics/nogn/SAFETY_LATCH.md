# nogn: shutdown latch, fan detector and ESTOP toggle

2026-12-22. Behaviour first, so it can be checked before parts are drawn. The latch, detectors and temperature cut aren't in the netlist. Times and levels are starting points, set by resistors and capacitors.

## What the latch switches

When set, it turns off the module's switch, `U6`, `U7`, the charge switch and the 48 V to 12 V converter. ESTOP then goes to stop, because the module has no power.

**Supply:** two sources, joined with diodes, so either one keeps the latch's memory:

- a small linear regulator straight from 48 V, under 1 mA and about 50 mW at most. Its rating has to cover the port's highest voltage, which nerv still has to give.
- a small regulator from the pack side (TPS709 family, 30 V, about 1 µA)

A capacitor holds the latch for more than 1 s without power, so a bouncing contact can't clear it. At 10 µA, 22 µF loses about 0.5 V in 1 s **[C]**.

If the regulator doesn't fit, the fallback is to leave the converter running. That needs its unloaded heat, and what happens if its FET shorts while the head is latched off.

## What sets it

| Cause | Condition | Restart allowed when |
|---|---|---|
| Shutdown request | `SHUTDOWN_REQ*` low while the module's supply is good | the 48 V or pack rule is met |
| Too hot, level 2 | sensor above 60 °C | the same, and the sensor is below the restart level |
| Fan | no speed signal for 40 s while the module is on | the same |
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

Each pulse from the fan restarts a 40 s timer. The detector ignores the fan until 40 s after the module's supply comes up. A signal stuck high or low counts as stopped.

**It can't tell a slow fan from a healthy one.** The software has to check the speed, and level 2 covers the rest.

## How to build it

**Approved: one configurable logic chip for the latch, restart rules and timers.** Two functions stay outside it as separate parts, so no single chip can keep a hot head on or hold ESTOP at "run":

- the level 2 temperature cut
- the ESTOP toggle detector

**Conditions before it goes in the netlist:**

1. A blank, wrongly loaded or unpowered chip means head off and ESTOP at stop. Pull resistors have to do that, not settings.
2. Programmed once. The design source, a readable truth table, a timing table and a checksum or version that can be read on the board are in the repo. How the parts get programmed before assembly, and the cost, are written down.
3. A test of the truth table: every restart rule, start-up, brown-out, and each input stuck high or low.
4. Real stock and price, and the audit's pin check.

**Open:** "the latch starts in run" and "a blank chip means off" have to hold together. The pull resistors say off, and only a correctly programmed, powered chip can drive "run".

No part is chosen yet.
