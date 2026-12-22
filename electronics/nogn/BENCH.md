# nogn: bench list

Nothing here has been measured. "Expected" is calculated unless marked as a guess.

**Bench rule: power the board only through the keyed lead, never with loose wires on a bench supply.** Reverse polarity has no other protection.

## Before first power, on every board

1. **Meter in diode mode, board unpowered, nothing plugged in.** Measure each supply input to ground in both directions: 48 V (`J800`), pack (`J12` VBAT), charge contact, USB-C VBUS. Red on the supply, black on ground: no short, and no steady 0.3 to 0.8 V. Leads swapped: one diode drop is normal.
2. If red on the supply reads like a diode, a clamp or FET is in backwards. **Don't power it.**
3. First power on a current-limited supply, 100 mA, one input at a time, through the keyed lead.

Reason: `D17` and `D808` were drawn backwards until 2026-12-22, and KiCad can't see that. Each would have shorted its supply.

## Tests

| # | Test | Expected | Pass |
|---|---|---|---|
| 1 | 48 V switch: load step 15 to 76 W at 37 V input | peak 3.1 A, over 2.2 A for 0.04 ms | no trip in 100 steps |
| 2 | 48 V switch: current limit | 2.2 to 2.8 A | inside that range, cold and hot |
| 3 | 48 V switch: short on the board side at 60 V, FET at 100 °C | off for good within 0.82 ms, FET margin 1.6 × | FET still works after 10 shorts, stays off until reset |
| 4 | 48 V switch: turn-off time in a short | 3.3 µs | 5 µs or less |
| 5 | 48 V switch: start-up into the empty converter input | 27 to 60 ms, 37 mA at most | no trip in 100 starts, cold and hot |
| 6 | 48 V switch: spike at the plug, once nerv gives its size | 87 V or less at the switch for 100 V, 10 µs, one clamp removed; the switch trips and stays off | 90 V or less, starts again after `CHUK_EN` drops |
| 7 | 48 V switch FET temperature at 40 W, 35 °C room | 94 °C at worst | under 100 °C |
| 8 | Module: power-on to first report sent and saved | not known | under 40 s, worst of 20 starts, fan unplugged |
| 9 | Module: clean shutdown | not known | under 20 s, worst of 20 runs |
| 10 | Aged pack at its calculated limit, cold and warm, 15 W mode, load step to 47 W, then sit and clean shutdown | cells stay over 2.985 V | no reset, no pack trip, shutdown completes |
| 11 | ESTOP detector: last edge to stop | 37 to 90 ms, the 37 is a guess | under 100 ms on 5 boards, over 25 ms |
| 12 | ESTOP detector: output while the board powers up and down | no pulse | no pulse in 50 cycles, or shorter than nerv's 150 ms |
| 13 | Temperature cut | 58.7 to 61.5 °C, restart at 48 to 50.5 °C | inside that range; open and shorted sensor both cut |
| 14 | Fan stopped to power off, cold and hot | 45 s | 40 to 54 s |
| 15 | Each fan starts at the lowest voltage used, hot and aged | not known | starts 50 times out of 50 |
| 16 | Charging an empty, sleeping pack | wakes, replies, charges | works without pressing the button, unless in ship mode |
| 17 | 10-way pulled while charging | charge off at once | under 10 ms |
| 18 | hart's charger on a weak source: 1 kΩ from 12 V and 20 V | may switch on and off | the pack still wakes and replies within 2 s |
| 19 | Latch memory with 48 V and pack gone | 18 s | over 1 s, under 60 s, cold and hot |
| 20 | Both fans blocked by hand for 5 min: pulses on the speed wire | short bursts | off after 40 to 54 s anyway |
| 21 | `U26`: output against input while 48 V is unplugged, with and without a pack, at 0 and 25 °C | under 0.3 V | never over 0.3 V |
| 22 | Longest gap between heartbeats: full load, a program restart, CAN errors, bus-off | 10 to 12 ms | never over 30 ms |
| 23 | Longest gap in the module's own reports, same conditions | not known | sets the limit for "main computer is slow" |
| 24 | Neck contacts with 20 AWG, 1.27 mm wire: crimp pull test | in Molex's range, under the recommended size | Molex's pull force |
| 25 | Module temperature with the fan stopped, highest load, until the cut | not calculated; the module also protects itself | under NVIDIA's limit |
