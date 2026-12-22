# nogn: shutdown latch, fan detector and ESTOP toggle

2026-12-22. Behaviour first, so it can be checked before parts are drawn. Nothing here is in the netlist. Times and levels are starting points, set by resistors and capacitors.

## What the latch switches

When set, it turns off the module's switch, `U6`, `U7` and the charge switch. ESTOP then goes to stop, because the module has no power.

**The 48 V to 12 V converter keeps running, unloaded.** With only 48 V connected it is what powers the latch. Turning it off would make the latch forget and start the head again. Its unloaded heat has to be calculated.

**Supply:** a small regulator from `VSYS_OR` (TPS709 family, 30 V, about 1 µA), then a diode and a capacitor. The capacitor has to hold the latch for more than 1 s without power, so a bouncing contact can't clear it. At 10 µA, 22 µF loses about 0.5 V in 1 s **[C]**.

## What sets it

| Cause | Condition | Restart allowed when |
|---|---|---|
| Shutdown request | `SHUTDOWN_REQ*` low while the module's supply is good | the 48 V or pack rule is met |
| Too hot, level 2 | sensor above 60 °C | the same, and the sensor is below the restart level |
| Fan | no speed signal for 20 s while the module is on | the same |
| Empty pack | `VSYS_OR` below 7.1 V (`U23`) with no 48 V | the same, and `VSYS_OR` is above about 9.5 V |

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

Each pulse from the fan restarts a 20 s timer. The detector ignores the fan until 20 s after the module's supply comes up. A signal stuck high or low counts as stopped.

**It can't tell a slow fan from a healthy one.** The software has to check the speed, and level 2 covers the rest.

## How to build it

| | Separate logic chips | One configurable logic chip |
|---|---|---|
| Parts | about 10 chips and 40 small parts **[E]** | 1 chip and about 15 small parts **[E]** |
| Board area | about 120 mm² **[E]** | about 35 mm² **[E]** |
| Changing a rule | new board | new chip setting |
| Risk | more parts to place in a full board | its settings are loaded before assembly, and one chip fault can affect several functions |

**Recommended: the configurable chip for the restart rules and timers, with two functions kept outside it as separate parts:**

- the level 2 temperature cut
- the ESTOP toggle detector

Then no single chip can hold the head on when it is too hot, or hold ESTOP at "run". The configurable chip has no processor and runs no program. A likely family is Renesas GreenPAK. No part is chosen, and its stock, temperature range and programming route aren't checked.
