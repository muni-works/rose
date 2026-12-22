# When a converter's upper transistor shorts

One row for every converter and regulator on every board. The question is always the same: the transistor between input and output fails as a dead short. What reaches the low side, how long does it stay, what stops it, and what is the weakest part there?

**This is a first version with gaps. A row marked "gap" or "not stopped" is not a pass.** Nothing here has been measured. Read by loon-sot on 2026-12-22 from the Loon files at the commits named, for the next boards, not for boards already built.

- **Covered:** the board survives it apart from the converter, or stops safely. The reason is in the row.
- **Not stopped:** nothing ends the overvoltage.
- **Gap:** something in the row isn't known yet.

## nerv (`6ee38245`)

| Converter | Highest on the low side | How long | What stops it | Weakest part there | State |
|---|---|---|---|---|---|
| `U5` 48 to 5 V | 18-20 V ahead of `U58`; 5.61 V behind it (calculated, worst corner) | until `F3` opens | `D86` clamps, `U58` opens, `Q56` switches `U5` off, `F3` | 5 V parts behind `U58` | covered on paper; bench must show 5.7 V at most, warm and cold |
| `U63` 48 to 5 V, panel | under 20 V ahead of `U64`; 5.53 V behind it (calculated) | until `F4` opens | `D122`, `U64`, `Q58`, `F4` | panel and its blowers | covered on paper, same bench test |
| `U6` 5 to 3.3 V | 5.1 V | stays | nothing ends it. `U60` stops latch 2 from about 3.7 V within about 1 ms | processor, `U4` (latch 1), `U21`, `U42`, `U43`, `U44` | the robot stops; those chips can die. Accepted by the coordinator, 2026-12-22, because latch 2 still stops the robot |
| `U54` latch 2's 3.3 V (shunt, fed through 20 kΩ) | shorted: 0 V, latch 2 stops. Open: `D94` holds 5.1 V nominal | stays | `D94`, 20 kΩ | latch 2's chips, 5.5 V | covered; `D94`'s highest voltage still to be entered |
| `U37` 2.5 V reference from 5 V | 5 V | stays | nothing | the parts survive | **gap:** `U38` then trips at about twice the voltage. The lock against arming above 51.8 V and the cut-off of port 5 at 54.8 V are gone, and I found nothing that reports it |

## nogn (`05c065d0`; `U3` at `8acf6032`; `U9` at `082a1ebb`; `U811`, `U51` at `1e6732e5`; `U706`, `U26`, `U27` at `3e589bd4`)

| Converter | Highest on the low side | How long | What stops it | Weakest part there | State |
|---|---|---|---|---|---|
| `U3` with `Q1`, 48 to 12 V | 21.06 V on the rail, 21.40 V at the pack's contact, 20.67 V at hart's output: two clamps, coil fully saturated, 58 V in (multisim `d14b59e`, simulated). With one clamp 23.02 V | until `Q15` opens | `D39`, `D47`, `D64` clamp, one of them may be open; `Q15` opens | 21.5 V, the limit nogn set for this rail; 21 V at hart's output | **gap:** the third clamp is drawn (`8acf6032`), but not simulated as drawn |
| `U6` 12 to 5 V | 13.6 V ahead of `U45`; behind it 6.0 V at 1.2 µs, 7.6 V at 5 µs | µs behind `U45`; stays ahead of it | `U45` opens at 5.50 to 5.69 V | 5 V parts, 7 V holds up to 3 µs | **gap:** `U45`'s longest delay isn't in its sheet, bench row 86 |
| `U7` 12 to 3.3 V, SSD | behind `U46` 4.1 V at 1.2 µs, 6.1 V at 5 µs | µs | `U46` opens at 3.66 to 3.80 V | SSD | **gap:** the same delay |
| `U8` 5 to 3.3 V | behind `U47` 4.0 V at 1.2 µs, 5.3 V at 5 µs | µs | `U47` opens at 3.66 to 3.80 V | `U12`, 4 V | **gap:** the same delay |
| `U9` 3.3 to 1.8 V, behind `U50` (2.15 V), both TPS7A91 | `U9` shorted: 2.19 V. `U50` shorted: `U9` keeps 1.8 V | stays | the other of the two regulators | the module's 1.8 V pins, 2.3 V (NVIDIA DS-10712-001 v0.4, preliminary, read by nogn) | covered on paper (loon-sot, 2026-12-22). The first fault shows nowhere, so both voltages are measured at every service |
| `U41` 3.3 to 1.8 V, charging | 3.3 V | stays | nothing; `D45` (4.7 V) doesn't act | `U34`, `U35`, 6.5 V | covered on paper by nogn: charging stops or goes on as commanded, it can't start or stay on by itself |
| `U706` 12 to 3.0 V, clock | 21.5 V ahead of `R1076`, at most 5.2 V at the module's pin | stays | `R1076` (10 kΩ) lets at most 1.9 mA through, `D56` clamps | the module's `PMIC_BBAT` pin, 5.5 V (same sheet) | covered on paper (loon-sot, 2026-12-22). `C795` ahead of `R1076` takes 50 V since `3e589bd4` |
| `U26` 48 to 3.3 V, latch chip | 5.6 V at `D37`, about 5.3 V behind the diodes | stays | `D37`; `R882` lets about 8 mA through | `U36` (latch chip), 4.1 V; `U33` 6.5 V, `U28` 7 V | `U36` can die. Its square wave then stops and the head goes off; the temperature cut doesn't need it (both read in the circuit by loon-sot). Accepted by the coordinator, 2026-12-22 |
| `U27` pack to 3.3 V, latch chip | 6.3 V at `D38`, about 5.9 V behind the diodes | stays | `D38`; `R975` lets about 18 mA through | as `U26` | as `U26` |
| `U811` 1.8 to 1.2 V, camera, TPS7A91 | 1.8 V, 2.19 V if `U9` is shorted too | stays | nothing | `U810`, limit not known | cameras lost, nothing else depends on it (nogn). Accepted by the coordinator, 2026-12-22, if missing cameras end walking |
| `U51` 5 to 1.8 V, camera, **not fitted** | 5.1 V at `U811`'s input | stays | nothing; `U811` keeps making 1.2 V or switches off when hot | `U811`, 6.5 V | covered on paper (loon-sot, 2026-12-22) while only one of `R1089` and `R1090` is fitted: with both, 5 V reaches +1V8. `electronics/nogn/tools/fit_check.ts` has to pass on the parts list that goes out. Cameras lost at worst |

## hart HV (`c41d6a5c`, new circuit, not placed yet)

| Converter | Highest on the low side | How long | What stops it | Weakest part there | State |
|---|---|---|---|---|---|
| `U7` 50 to 5 V | about 16 V ahead of `U11`; about 5.5 V behind it if `U11` takes twice TI's typical time, about 6 V at three times (calculated) | until `F1` opens | `D40` clamps, `U11` opens, `Q38` switches the FETs off, `F1` | `U1` (`REGIN`) and `U6`, 6 V | covered on paper (loon-sot, 2026-12-22). Bench test, warm and cold, before `U1` is fitted |
| `U9` 5 to 3.3 V | 5 V | stays | nothing. The processor dies, then the gauge's own watchdog opens both FET banks after 5 s | `U3` (RP2350), 3.63 V | **Accepted by the coordinator, 2026-12-22, on five conditions, all still to be shown:** the firmware sets the watchdog and reads it back before the FETs may close; the bench shows it with a halted processor; hart lists every processor pin that could hold the FETs on; the pack takes those 5 s; the gauge's own short-circuit and overcurrent trips work in that time without the processor |
| `U6` isolated 5 V | no direct path from input to output | | the transformer inside | `U5`, bus side | **gap:** output with a failed control loop |

## hart LV (`12a3affb`; `U1` at `a244fdd2`, new circuit, not placed yet)

| Converter | Highest on the low side | How long | What stops it | Weakest part there | State |
|---|---|---|---|---|---|
| `U7` pack to 3.3 V | up to 12.6 V ahead of `U8`; 3.58 V behind it (calculated by hart, `U8` at three times TI's typical time) | stays ahead of `U8` | `R59` limits it to 0.4 A, `U8` opens and stays open, then both FETs go off | `U3` (RP2350), 3.63 V | covered on paper (loon-sot, 2026-12-22): two capacitors in series (`C69`, `C70`), so one that shorts doesn't move the trip point. Still needed: the start-up test for `R83`, and the bench |
| ~~`Q10`~~ pack to the gauge's `REGIN` | none | | | | **gone in `12a3affb`.** The diode `D35` feeds `REGIN` from the gauge's own `BREG` pin, no part from the pack leads there any more. Right on paper; TI only shows a transistor there, so the bench has to show that it's steady, with `D35` bridged too |
| `U1` itself, broken inside from its supply to a data line | up to 12.6 V through `R11` (100 Ω) | 0.23 to 0.6 s by hand | a heartbeat that needs neither chip: if the processor's pulses stop, `U9` lets go and both FETs switch off. If `Q2`'s gate stands too low above the output, `U9`'s second comparator does it within about 10 ms | `Q1` and `Q2`, half on and hot | **open, drawn at `a244fdd2`.** The heartbeat is right on paper, the gate check needs changes (loon-sot, 2026-12-22): its release pin can switch the FETs off when it falls. `Q1`'s driver alone isn't watched. Still needed: multisim's hold time and the FETs' heat, the start-up test in the firmware, and the bench. A broken gauge that puts pulses of 12 V on the pin about 10 times a second or more can keep the FETs on |
| `U5` charger (not fitted on mini) | not worked out | | | | **gap** |

## badj (main, `6aef201f`)

| Converter | Highest on the low side | How long | What stops it | Weakest part there | State |
|---|---|---|---|---|---|
| `U2` 5 to 3.3 V | 5 V | stays | nothing; nerv limits the panel's current to 0.66 A | `U1` (STM32G031) | the display is lost. **gap:** the button line has to end in "stop" with a dead `U1`. nerv or badj has to show it |

## kore (`a378be12`)

| Converter | Highest on the low side | How long | What stops it | Weakest part there | State |
|---|---|---|---|---|---|
| `U5`, `U6`, `U7` 5 V to the processor cores | about 5 V | stays | nothing; `U4` limits the current to about 4 A | RK3588 cores | **not stopped.** The module is lost |
| `U_PMIC` (10 converters and its regulators) | about 5 V | stays | as above | RK3588, memory | **not stopped.** The module is lost |
| `U8`, `U10` | about 5 V | stays | as above | parts on their rails | **not stopped** |

**The coordinator accepts a lost module (2026-12-22) on two conditions, both still to be shown:** nothing gets hot enough to burn, and no 5 V goes back into nogn.

`U4` limits the module's own 5 V to 6.2 V at most: `OVCSEL` open sets 5.25 to 6.2 V (TI SLVSFC9C).

## torc (`bd24e63`, A27)

| Converter | Highest on the low side | How long | What stops it | Weakest part there | State |
|---|---|---|---|---|---|
| `U6` 48 to 5 V | the full bus voltage, above 6 V within a few µs | stays | nothing: no clamp, no fuse | `U5`, 6.0 V; `U4` (CAN); the LED | **not stopped.** The processor behind `U5` is lost. `U4` hangs on the CAN pair. With USB plugged in, `D2` (40 V) blocks towards the computer and can break down |
| `U5` 5 to 3.3 V | 5 V | stays | nothing | `U1` (STM32G431) | **not stopped** |

nerv's port switch and STOP still take the power away from outside. Until this is fixed, no USB while the bus is live.

## Not in the table

- Converters inside a chip that only feed the same chip: RP2350, LAN7801, MAX9296, BQ76952, the gate drivers. If they fail, the chip is lost.
- Boards without an owner: brain, limb-controller, the old carrier.
- Shorts of the lower transistor, open parts and shorted coils. A shorted coil on `U6`/`U7` of nogn is covered by `U45`/`U46`.
