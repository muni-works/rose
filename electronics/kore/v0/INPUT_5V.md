# kore's 5 V input: a cut-off instead of the clamp

*kore, 2026-12-23. **On paper only,** by hand from the makers' sheets. Nothing is drawn, simulated or measured. The module stays do-not-order. Stock isn't checked. Why it's needed: [PINS_NOGN.md](PINS_NOGN.md), "OPEN".*

**Result: TPS259474A works on paper, with three changes round it.** One number is open, the divider. It needs an answer from nogn.

## What has to be protected
| Behind `U4` | Works up to | Breaks above |
|---|---|---|
| 3 x RK860 | 5.5 V | **6.0 V** |
| 2 x SY8089 (`U8`, `U10`) | 5.5 V | **6.0 V** ([sheet](https://static.chipdip.ru/lib/930/DOC012930027.pdf)) |
| RK806 | 5.5 V | 6.5 V |

The RK860 has an overvoltage stop of its own at 6 V (typical). That's its breaking limit too, so it doesn't count.

## Changes
| | Now | New | Why |
|---|---|---|---|
| `U4` | TPS259472A, clamps at up to 6.12 V | **TPS259474A,** switches off | same package, same pins except 2 |
| Pin 2 | open | **divider from `VDD_IN`, before the switch,** see below | sets the cut-off |
| `C19`, start-up slope | 22 nF | **3.3 nF** | 22 nF takes about 55 ms, up to 150, not the 2 ms in the generator's comment. Above 10 nF TI also wants 100 ohm in series |
| `R42`, current | 825 ohm, 1 % | stays | opens above 4.0 A, 3.6 to 4.4 with tolerances. *The module is planned for 3 A at most, not measured* |
| `C20`, how long | 10 nF | stays | 8 ms, about 5 to 15 |

**With too much current it now switches off** and tries again after about 110 ms. The old one limited the current.

## The divider
| Upper over 10k, 0.1 % | Opens at | Closes again below | |
|---|---|---|---|
| **36.5k,** read by audit | 5.49 to 5.70 V | 5.00 to 5.20 V | up to 5.70 V can stay on for good. No chip breaks, but above 5.5 none is promised to work right |
| **34.8k,** *proposed now* | **5.29 to 5.49 V** | 4.81 to 5.01 V | **all chips stay in their working range.** Only 0.19 V above nogn's highest normal voltage, 5.10 |

**34.8k only if nogn's 5 V stays below 5.25 V when kore's load suddenly drops.** Otherwise kore could switch off for no reason. nogn is asked. Until then 36.5k holds.

**After a cut-off kore may stay off,** with either divider: nogn's normal 4.90 to 5.10 V can lie above the point where it closes again. nogn then has to take the 5 V away and bring it back. For a fault that's fine, a silent head makes the robot sit. nogn's program has to know it.

## How far the voltage gets before it opens
nogn's converter shorted gives about 6.6 V. The chip needs 1.2 us to open (typical, **TI gives no maximum**). Behind it sit 371 uF by their labels. At 5 V I count 130 (assumed, the makers' curves aren't read).

| | Rise | From 5.70 V (36.5k) | From 5.49 V (34.8k) |
|---|---|---|---|
| 8 A, just below its fast stop, for 1.2 us | 0.07 V | 5.77 V | 5.56 V |
| 32 A, all that 28 mohm let through, fast stop after 0.5 us | 0.12 V | 5.82 V | 5.61 V |
| 32 A for the whole 1.2 us, if the fast stop fails | 0.30 V | **6.00 V, nothing left** | 5.79 V |

**So 34.8k is the better one here too.** Not in it: short peaks at the chips' pins from the tracks' inductance. That needs a simulation or a measurement on the board.

## Start-up
- **Slope with 3.3 nF:** about 0.5 to 0.6 V per ms, so 5 V after about 9 ms, 5 to 27 with tolerances.
- **Charging current:** 0.2 A, at most about 0.5 A with all tolerances. Far below the 3.6 A.
- **Open:** what the chips draw while the voltage is still rising. The RK806 works from 2.7 V. Measure on the first board: current and 5 V while starting, cold and warm.

## Before nogn's 5 V goes on
1. nogn's answer on the 5.25 V, then settle the divider.
2. Draw it, together with TI's right pads for `U4` (`OPEN.md`, point 11).
3. **Test without the module's chips:** raise the input slowly and in a step to 6.6 V, look at the output with a scope. Pass: never above 6.0 V, and it opens within the table's range.
