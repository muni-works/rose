# nogn: bench list

Nothing here has been measured. "Expected" is calculated unless marked as a guess.

**Bench rule: power the board only through the keyed lead, never with loose wires on a bench supply.** Reverse polarity has no other protection.

**The very first test needs no board of ours:** the computer on a bought carrier, [BENCH_ORIN.md](BENCH_ORIN.md), rows 96 and 115.

## Before first power, on every board

1. **Meter in diode mode, board unpowered, nothing plugged in.** Measure each supply input to ground in both directions: 48 V (`J800`), pack (`J14`, plus), charge contact, USB-C VBUS. Red on the supply, black on ground: no short, and no steady 0.3 to 0.8 V. Leads swapped: one diode drop is normal.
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
| 19 | Latch memory with 48 V and pack gone | 13 s at 85 °C, longer when cool | over 1 s, under 2 min, cold and hot |
| 20 | Both fans blocked by hand for 5 min: pulses on the speed wire | short bursts | off after 40 to 54 s anyway |
| 21 | `U26`: output against input while 48 V is unplugged, with and without a pack, at 0 and 25 °C | under 0.3 V | never over 0.3 V |
| 22 | Longest gap between heartbeats: full load, a program restart, CAN errors, bus-off | 10 to 12 ms | never over 30 ms |
| 23 | Longest gap in the module's own reports, same conditions | not known | sets the limit for "main computer is slow" |
| 24 | Neck contacts with 20 AWG, 1.27 mm wire: crimp pull test | in Molex's range, under the recommended size | Molex's pull force |
| 25 | Module temperature with the fan stopped, highest load, until the cut | not calculated; the module also protects itself | under NVIDIA's limit |
| 26 | Fan blocked and the latch chip held in reset after a start: highest temperature over 30 min of repeated 43 s runs | the head can't start without the chip, so force `RUN_OK` and `LATCH_EN2` | the temperature cut acts before any part reaches its limit |
| 27 | Latch chip blank, missing, held in reset | off | head never starts, `SYS_PU` 0 V |
| 28 | Latch chip's clock stopped while running; `RUN_WAVE` held high, held low | off in 0.1 to 0.2 s | under 0.3 s |
| 29 | Test programs that loop too fast, too slow, or skip the watchdog's start | reset, or no wave at all | head goes off, stays off |
| 30 | `Q40`, `Q41`, `Q52`, `Q54`, `Q55`, `Q56` bridged one at a time | start refused | all six refused, and the reason reported |
| 31 | `SYS_PU`, `SYS_EN` and the module's supply during a good start test, on 48 V and on the pack | 0 V | nothing over 0.3 V before the start |
| 32 | `U23`: start and stop voltage, cold and hot; pack's rebound without load after an empty stop | 10.3 V, 7.15 V; rebound 0.85 V warm, up to 2 V cold | no repeated starts |
| 33 | Dips of the latch chip's supply, 1 ms to 60 s, while on and while latched off | the reset table | never starts from a latched state |
| 34 | `TH1` against `TH2`: start, full load, fan blocked, hot restart | not known | never over 10 °C apart in normal use; then set the limits |
| 35 | `U28` output lifted ("cool" for good), slow heating | off at 61.4 to 68.8 °C, "sensor fault" | under 69 °C |
| 36 | `RUN_OK` at 60 °C with the wave at 320 and 640 Hz | 1.5 to 1.85 V | over 1.4 V |
| 37 | Pack plugged in while switched on | pack trips, depends on hart's new limit | no damage; pack starts by its precharge or button |
| 38 | "Pack present" forced high while latched off (known limit) | one start | one start, then heat and fan cuts still work |
| 39 | `TEMP_OK` with `TEMP_3V` between 1.1 and 2 V | low; TI only gives 50 µA at 1.1 V, `R893` asks for 0.23 mA | head stays off |
| 40 | `TH2` shorted and hot (over 80 °C) at a reset, configured chip | program runs, head off | reason reported at the next start |
| 41 | Weak pack, 0.5 Ω in series, start at 10.8 V | no drop-out | starts, or one try and off |
| 42 | Heartbeat chip: blank, missing, in reset, clock stopped, program stuck | ESTOP at stop, bus quiet | within 20 ms of the fault |
| 43 | `Q800` and `Q59` bridged one at a time | found by the start test | never "run" for over 100 ms at nerv |
| 44 | Bus shorted, and the module's transmitter held low | silence, ESTOP at stop; the second frees itself in 3.8 ms | counted and reported afterwards |
| 45 | Heartbeat spacing at nerv with the module sending at full allowed load | 10 ms, up to 0.3 ms late | never over 12 ms |
| 46 | Control loop halted under full load | stop 40 ms after the last counter | under 50 ms at nerv, message included |
| 50 | `U26` bridged from input to output on a spare board, 48 V on | about 5 V at `LATCH_3V`, comparator still cuts | under 7 V at `TEMP_3V` |
| 51 | Pack connected without precharge, 12.6 V, ten times | up to 202 A for a few µs, `Q15` unharmed | `Q15` leakage and resistance unchanged |
| 52 | `Q1` bridged on a spare board, 48 V from a supply with a 5 A limit | `V12` at most 21.5 V, `Q44` open either within 1 ms with the latch set, or by `U32`'s timer after about 5 ms with it not set; both are good. Still off after 1 minute. First with a test program in the latch chip that ignores the fault and keeps `RUN_WAVE` going, so only the hardware latch acts, then with the real program; the pack contact under 15 V throughout, with the pack out, asleep and on | the same. With the real program also no restart after a 48 V cycle; the hardware latch alone clears then |
| 47 | Module toggles ESTOP before the heartbeat chip asks for it | start refused | never "run" |
| 49 | Each soldered pack wire pulled with 20 N at the clip (skul) | nothing moves | joint doesn't move |
| 48 | Path resistance to the pack, 8 starts, then 10 and 20 mΩ added in the lead | 27 mΩ, then +10 and +20 | within 5 mΩ, at the same pack temperature |
| 53 | Empty pack, no 48 V, USB-C plugged in | `U12` gets 5 V, loads `U13`, then 20 V. The head stays off and the pack isn't charged: only the neck starts it | 20 V without the settings, or a hot part |
| 54 | dropped: USB-C carries no power any more | | |
| 55 | Fan stopped, full power, 30 °C room: air at `TH1`, `TH2`, cells, module outside, for 120 s | skul's estimate: board 55 to 63 °C and module 84 to 89 °C after 40 s | module over 91 °C before the fan timer cuts |
| 56 | Air at `TH2` in normal use, full power, 30 °C room | sets `TH2`'s limit; about 44 °C expected in the free air there |  |
| 57 | Screw rings of `H1` to `H4` against GND | open, over 10 MΩ | any connection: the frame may touch GND only on nerv |
| 58 | Start on the pack, `Q15` good, then bridged with 0, 1 and 30 Ω | good: starts. Bridged: runs without 48 V and says so, off with 48 V | starts on 48 V with the bridge in |
| 59 | `Q44` bridged, 48 V, no pack; then with a pack at 11 V | no start | starts |
| 60 | `U6` at 2.2 A and `U7` at 3 A for 30 min, board at 85 °C | under 130 °C at the package | shuts down, or over 130 °C |
| 61 | USB-C at 20 V, `Q19` bridged, board at 85 °C | `V12` stays under 13 V with the neck in | the latch `Q60`/`Q61` trips |
| 62 | Neck Ethernet over gryp's strip, robot rolling through its whole range | link stays up, no errors | errors counted in `U851` |
| 63 | Air at the step sensor heated by 5 °C at full fan | sensor follows with 10 s or less (63 %) | slower |
| 64 | Power after an air step | lower within 5 s | later |
| 65 | `L1` alone, one capacitor-discharge pulse, inductance at 100 A and above | 1 µH or more left | less: `V12`'s fault peak is higher than calculated |
| 66 | Neck contact opened for 0.05, 0.25, 1 and 10 ms at 5 W and 41 W, no pack. Record the 48 V reading | from about 0.25 ms on: head is back by itself, three times at most. Shorter: runs on, or off for good | more than three starts, or 1 ms isn't seen |
| 67 | Voltage at the open 48 V contacts after the head leaves the neck at 54 V, full pack in, head idle | under 5 V within 3 s | higher or later: `Q3`, `U4` or a divider |
| 68 | Charging must stay off, before `R847` and `R913` are fitted: `CHG_FULL` and `CHG_ALIVE` on a scope with a USB-C source plugged in, at power-up, with the module off, and through ten module boots | `CHG_FULL` never high, `CHG_ALIVE` at most one pulse of 0.1 s | anything else: both stay out |
| 69 | Computer's power-down, from the last command until the head draws under 100 mA, ten times | under 20 s | longer: hart raises the 30 s |
| 70 | Neck off suddenly at 47 W and 71 W, cold aged pack, with the pack's charging blocked and not blocked | `VSYS_OR` stays over 7.5 V, head runs on | lower: no walking while charging is blocked |
| 71 | `V12` raised slowly and in 1 V steps from a bench supply, 48 V input fed separately | latch trips between 13.27 and 13.61 V, within 20 µs | anything else |
| 72 | Flat cable missing, half in, shifted by one, mirrored, and pulled while running at 41 W | no start, red light; pulled: everything off within 0.3 s, nerv reads "stop" the whole time | any start, or "run" at nerv |
| 73 | Each supply contact shorted to ground at the second board | under 0.6 A in the contact, main board's own rail stays in range | more |
| 77 | 12.6 V from a bench supply on +5V, second board connected through the cable, CAN running from a second node | `+5V_S2` stays under 7 V, the bus keeps working for the other node, ESTOP goes to stop | the bus stops, or a CAN chip dies |
| 78 | Flat cable plugged into the main board only, the far end open and lying on metal (audit) | `RUN_OK` stays low, no start | any start |
| 79 | Pack in, `V12` shorted, neck contact opened and closed by a relay, 3 s on and 0.3 s off, for 10 minutes | `Q44` closes 4 times at most, head runs on, message appears | more, or the head goes off |
| 80 | Trip test (`SAFETY_LATCH.md`): good board; `U42`'s output lifted; `R1004` bridged; `Q44` bridged; with a pack in and without | good: passes, head starts, 48 V back within 0.1 s. Each fault: found, 48 V held off | a fault isn't found, or a good board fails once in 100 starts |
| 81 | `U8` bridged from input to output, second board connected | `+3V3_S2` stays under 4.0 V | more: capacitor or resistor at `U44` |
| 82 | Head at 48 W with a pack at "no new step", cold and aged if possible: at the head's plug: 30 min at 32.0 V, then 48 V dipped to 30.8, 28 and 0 V for 0.3 s, 100 times each, back to 33.0 V each time. Steps 15 to 58 W at 32.0 V, 100 times. Then lowered slowly until the head changes to its pack, and raised until it comes back. Note both voltages | at 32.0 and 30.8 V it stays on the neck, changes at 27.4 to 30.7 V, back by 33.0 V, no on-off loop. `VSYS_OR` stays over 7.5 V, no gap on ESTOP at nerv, no "held open" | any gap: 35 V at nerv's plug stays the limit |
| 83 | Module pin 97 (`TRIP_OK_1V8`) recorded with a scope from power-on until the program runs, 20 cold and 20 warm starts, also during a software update | never six changes in a row at 30 to 80 ms | it happens: another pin or a slower code |
| 84 | `C958` and `C959` on a meter at 3.3 V DC, or Murata's curve | 15 µF or more together | less: more capacitance |
| 85 | `C790` bridged, then `C24`: 47 W, then 20 W, temperature of the FET | told after 1 s, loads off, FET under 150 °C until the shutdown, cut at 75 s if the computer does nothing | not told, or over 150 °C before 75 s: shorter times |
| 86 | Real opening time of the TPS259474L: one loose part wired as `U45`, one as `U46`, input stepped from 5.0 (3.3) to 12.6 V through 3.3 (2.2) µH, one as `U47`, from 3.3 to 5.7 V through 2.2 µH, 25 and 85 °C; also with `U44`'s values | time from the trip point to open written down. `U45`: output under 7.0 V. `U47`: output under 4.2 V. All stay open. `U46`: write the peak down. The SSD's 3.465 V (M.2, 3.3 V ± 5 %) can't be held in this fault, it may die | higher: a faster switch or a clamp |
| 87 | `U12` running from USB-C and from the head, 0 °C and 60 °C, voltage at its pin 38 | 3.0 V or more | less: a diode with a lower drop |
| 88 | `Q1` and `Q15` bridged, `Q15` only once the head runs, lightest load, pack asleep and pack out, scope on the pack's contact; then 48 V off for 12 s and on again, with a full pack in; current into the pack recorded too | under 19 V here and under 21 V at hart's output, that one over 19 V for 50 µs at most, under 15 V again within 1 ms (5 ms once hart's exception is valid) | more |
| 89 | Head on its pack, 48 V off for 5 ms, 50 ms and 2 s and on again: good `Q15`, `Q15` bridged with 0 Ω and with 50 mΩ, at 5 W and 40 W, pack at 9 and 12.6 V, 100 times each | good: 48 V back in use each time, no gap at the module. Bridged with 0 Ω: `Q44` never closes and the head says why. 50 mΩ: found at 40 W, at 5 W write down how often. `Q3` bridged: `Q44` never closes, own text | a good one is refused, or the bridge isn't found |
| 90 | No pack, load that kills `V12` 2 s after each start, 48 V off for 14 s in between. Again with a load that keeps `V12` at 2 V. Again with 36.5 V at the plug | off for good after the tenth, also after an hour without power. A pack's button brings it back. At 36.5 V: no start at all | an eleventh start after the tenth failure |
| 91 | No pack, good head: plug pulled at 40 different moments of the start, also slowly and crooked | count in the chip's flash stays 0 | it counts: longer than 0.5 s |
| 92 | USB-C, service only: 20 V through 100 Ω on each data and CC pin of the socket, head off, on, and while its supply rises and falls slowly. Then a laptop plugged in with the head off | module side under 3.6 V, no rail over 0.1 V with the head off | more: another protection part |
| 93 | **Charger stops,** on a pack simulator (`R1062` fitted only for this): data wire cut, pack line cut, chip erased, chip held in reset, computer frozen, `U48` bridged, `U54` input lifted, each before and during a charge | no current into the pack within 1.1 s, within 10 ms if the pack's line goes; `U54` opens at 10.81 to 11.05 V and stays open; never a charge with `U48` bridged or `U54` dead | any other |
| **94, first (coordinator)** | Inductance of `L1` at 5, 10, 20, 50, 100 and 150 A, single short pulses, -20, 25 and 100 °C, five parts of each type. Loose coil, no board needed, see "Coil at 100 A" below | written down; more than 1.0 µH at 100 A if nothing else changes (multisim, one clamp open at 58 V) | less: damping at hart's output, a stronger clamp or another coil |
| 95 | SSD pulled while the robot stands under the support, motors on, 20 times; then the graphics driver frozen (`HEAD_SUPERVISOR.md`, test 1b) | controlled sit, no missed count; if the computer hangs altogether, nerv acts at 50 ms | a missed count without a hang, or no sit |
| 96 | `tools/loop_test.rs`, steps in `BENCH_ORIN.md`. Walking network's time: about 80 inputs, layers of 512, 256, 128, on one reserved core of the real module, 20 W mode, cameras, speech and disk at full load, one hour (rose). Also the longest pause of the whole 5 ms loop, over the same hour | network 1 ms or less, loop never pauses over 20 ms | longer: smaller network, or fallback B in `HEAD_SUPERVISOR.md` |
| 97 | **Load after the 48 V goes** (coordinator, hart): first record the highest current peaks with everything on, 1 ms steps, because 7.8 A is an estimate and hart cuts at 8 A for 10 s. Then head at its highest load, 40 W mode, speakers loud, Wi-Fi sending, then 48 V off, 20 times. First on a lab supply at 9.0 V at `J12`, then on a real pack near empty with its cells at 10 °C, then at 0 °C, at -10 °C (working limit) and at -20 °C (margin, hart), each in the highest mode the cold rule in `HEAD_POWER.md` allows, with the cells just above its limit. Current at `J12` recorded with 1 ms steps. Once more with the software frozen | under 7 A within 3 s and it stays there; never over 10 A for 1 s or over 8 A for 10 s; the pack doesn't switch off. Software frozen: write down the current and what switches off first | over 7 A after 3 s: speakers off in hardware first, then a lower limit for the module |
| 98 | **CAN FD through the real neck contacts** (nerv, rose): 1 Mbit/s and 2 Mbit/s for the data, with the choke, fuses and protection as drawn, contacts new and worn, neck turning, motors loaded, one hour each | no lost frame, error counters stay at 0, eye and edges written down | packed classic CAN at 1 Mbit/s: 18 frames every 5 ms, about 47 % load by rose's calculation, before status, pack, arms and repeats |
| 99 | **Speakers without 48 V** (`Q69`): loud music, then 48 V off, 20 times; head started from the pack and from 48 V; module held in reset with +1.8 V on. Enable pins and speaker wires on the scope | enable pins under 0.08 V within 50 ms after `DOCK_OFF` rises; no sound during any start; left and right not swapped | a loud pop, or a sound while the module boots. **To be repeated at every service:** it finds a shorted `Q69`, which nobody notices otherwise (audit) |
| 100 | **What the head does at 7 A or more** (row 97 with a load that can't be switched off): nerv says "legs have power", says "no power", is silent; pack's data wire cut. Then gaps of 0.2, 0.9 and 1.1 s in nerv's messages, one way and both ways, feet side by side and apart | sit and then shutdown; shutdown at once; shutdown after 1 s; cut wire counts as 7 A or more. Gaps under 1 s: no shutdown. nerv sits or damps as in `HEAD_POWER.md` | any other order, or a sit without power in the legs |
| 101 | **Mode rule in the cold:** current at the pack from power-on to the running system, with 0.1 ms steps, also the module's short peaks in each mode. Then the pack's data at each limit in the table, 0.05 V above and below, frame missing, resistance read too low. Shutdown level: one odd frame, two, three in a row, with and without the 20 W mode read back | lowest mode from the first moment the system runs; down within 0.3 s; up only after 60 s with 0.10 V to spare; no jumping back and forth in 10 minutes; shutdown starts after the third low frame, not before; peaks under the table's currents | higher peaks: the table's currents go up. Too much before the system runs: no takeover during boot |
| 102 | **Warning without the robot's pack:** head muted, robot on the support, then the pack's lead pulled (coordinator; panel board, nerv) | heard by a person behind the robot, for at least as long as the legs need to give way and a person to get there | not heard: no walking and no sitting without the support |
| 105 | **Clock supply when hot:** current into `D56` at 2.0, 2.5 and 3.0 V at 25, 60 and 85 °C, five parts; then the voltage at `PMIC_BBAT` with a module in, warm | 44 µA or less at 2.0 V and 85 °C; at least 2.0 V at the pin | more leakage, or under 2.0 V: another clamp |
| 104 | **Wrong-module lock,** before the first module goes in, socket empty: pin 217 open, then to ground through 0 Ω, 10 kΩ and 47 kΩ, at 9.0 and 12.6 V, cold start each time, 20 times | open: `VMOD` comes, `D61` off. To ground: `VMOD` stays under 0.5 V the whole time, `D61` on | `VMOD` rises, even for a moment |
| 103 | **New system with the head closed:** SSD erased, head on the neck, recovery button held at power-on, image written over the service USB-C, three times. Then power cut three times in the middle of writing, once each in the boot memory and the SSD part, and written again. Then once with the button held closed for good: its light, nerv's display and the legs. Temperatures, fan and the latch chip's messages recorded | the head starts from the new image each time; with the button stuck: light on, nerv shows it, legs off; fan at full speed; no cut and no restart pulse during writing | any other: the SSD can't be locked away behind the board |
| 106 | **Current from +1V8 and out of `U8`** (coordinator), new since the camera receiver is gone: both cameras streaming, module and second board busy, at 25 °C and with the board at 60 °C; also the first 100 ms after the cameras switch on. Voltage at `TP9` and `TP10`, also with the module asleep | `U8` under 0.9 A in all, short peaks too; `TP10` over 1.77 V | more: the cameras get their own converter from +5V |
| 107 | **48 V on the ESTOP wire** (audit), through a 1 A fuse, 54 and 58 V, 20 times: head at "run", then before the start, then with `Q59` bridged. Current through `R837` recorded | current gone within 10 ms, fault reported, nerv sees stop the whole time, `R837` still within 1 % | over 10 ms, or `R837` changed. With `Q59` bridged: the module stops its toggle within 0.2 s |
| 108 | **Dead 12 V converter on the pack** (audit): `U3` replaced by a 47 Ω resistor from `VWIDE` to its "power good" pin, pack in, 48 V on | 48 V switch open within 4 s and stays open, "48 V good" gone with it, head runs on, no new steps meanwhile | the signal stays at "good", or a step starts |
| 109 | **48 V on a seat wire** (coordinator), 58 V for 1 hour on `SEAT1`, then on `SEAT2`, board at 60 °C; nerv connected and not | with nerv: 48 V off within 1 ms on port 5, 5 ms on port 6, and it stays off. Without: pads of `R838` and `R839` under 130 °C, `U37`'s surface under 85 °C, resistance still within 1 % | hotter, or 48 V stays on: more copper, or a resistor pair |
| 110 | **`U52` at start:** current into `U851` from switching on until the link is up, 50 starts, cold and at 60 °C. Also the head switched off and on again within 5, 20, 50 and 200 ms, because `C860` empties only through `R860` (22 ms) and `U850` might miss its reset (audit). Current and voltage on `U850`'s transmit pins while it is held in reset. Then 22 Ω from `T1_3V3` to ground | never over 110 mA for more than 1 ms, link up every time; with the resistor off within 11 ms, `U850` gone from the bus, `U37` runs on | trips at start: smaller `C985`, or a higher limit |
| 111 | **Gaps between motion targets on Ethernet** (nerv): one hour at full load, longest gap at nerv; then the Ethernet pair pulled with the head running, robot on the support, feet side by side | longest gap under 25 ms (nerv agrees); nerv sits after 50 ms | longer gaps: fix the program, don't raise nerv's 50 ms |
| 112 | **Neck contact,** see [NECK_CONTACT_TEST.md](NECK_CONTACT_TEST.md) | no break in 300,000 steps for tests in the support, none in 3 million before walking freely | decides on nerv's seat filter and the refill current |
| 113 | **Hung head on its cells, no neck:** Orin frozen on purpose, then the supervisor alone, then a stuck boot; `U37` held in reset for one round. Also boot time, 20 starts, and a new system written over USB-C with the recovery button | reset 30 s after the freeze; with `U37` dead or a stuck boot the supply goes off for 10 s; off after the third round. No reset while the system is being written. No pin over 0.5 V while `SYS_RESET*` is low | step 1 dropped, only the supply is cut |
| 114 | **nerv off and on with the head awake,** robot on the support: off for 0.1, 1 and 60 s, a movement running and more queued. Also voltage on every neck contact with nerv dark, and with `Q3` bridged | nothing moves until a person presses; the old movement never comes back. 48 V pins under 0.5 V; with `Q3` bridged nerv refuses to start | not without the support |
| 115 | **Module mode while running,** `tools/power_mode_test.rs`, Orin NX 16GB on the dev kit or a lab supply, normal system image, **never in a robot.** No `jetson_clocks` since the start. First add our own 20 W mode to a copy of `/etc/nvpmodel.conf`, with the same `TPC_PG_MASK` as NVIDIA's 25 W mode (number 3) and a free number, and measure its power at full CPU and GPU load for 10 minutes. Then GPU load by hand in a second terminal and `sudo /tmp/power_mode_test --high 3 --low <own number> --limit-w 20 --rounds 50 --load 4`. Repeat with cameras, speech and disk running | own mode stays at 20 W or less on average. Program says PASSED: no restart asked for, right mode read back every time, power under the limit within 3 s, a 5 ms loop never pauses for 20 ms | mode too high: lower clocks. Needs a restart or pauses: one mode for good |
| 116 | **Reading of 48 V by the latch chip** with its final program: 27.0, 28.9, 31.0 and 48 V at `V48F` from a lab supply, checked with a good meter, all other channels at their highest and lowest, -20, 23 and 60 °C, on every board | within 3 % | thresholds up, `U32` checked again |
| 117 | **Camera on its long cable,** dev kit first: both cameras, 200 mm sensor cable and the short one, bent as in the head, Wi-Fi sending beside it, one hour each | no lost or broken picture in the driver's counters, both cameras found at every one of 20 starts | tell the coordinator before the board changes |
| 118 | **Pack drops out on the neck:** 47 W load, 48 V, charging at 0.7 A, pack disconnected by a fast switch, ten times; then the opening after an empty pack. Scope on `V12`, `VBAT`, +5V, the module's supply | module and `U37` run on, `V12` stays over 11.4 V and under 13.3 V, `VBAT` under 16 V; `U54` may trip and stay off, `U36` releases it three times at most | hart's `Q1` rule doesn't hold |
| 119 | **Charger by itself,** TI's evaluation board or the first build: 5.9, 7.1, 7.5, 9.0 and 10.65 V, 0.65, 0.75 and 2.5 V on the pack's line, 11.7 and 12.3 V in, 25 and 60 °C. `ACDRV` open. Then `R1098` bridged at 5.9 V | 1.5 A or less at 7.5 V; about 0.07, 0.2 and 0.7 A; 10.58 to 10.73 V at the end; starts without the input FETs | new values, or another chip |
| 120 | **First camera cable,** before any camera is on it: cable in `J812`, cameras switched on, meter at the free end. Then the same at `J813`; then the trigger at both contacts of `J814` and `J815` with a scope | 3.3 V only where the camera board expects its supply, ground where it expects ground; privacy light on with the supply; trigger 1.75 to 1.9 V and 3.2 to 3.4 V, both plugs within 1 µs | other cable type. Never a camera on it first |
| 121 | **`U54` really sees the pack** (agreed with audit, 2026-12-22). **First build,** before the pack is soldered on, and after any repair at `U54` or its divider: `VBAT` raised slowly from a lab supply to 11.2 V, limit 0.1 A, charger on by the programmer's tool (not written). **Every battery service:** head off its neck, pack on, multimeter from `VBAT` to ground and across `C997`. Not with bare probes beside a live pack: two pads with a series resistor each, 10 kΩ or less at `C997` (**not drawn yet**) | first build: `U48` opens between 10.81 and 11.05 V and stays off, ratio written down (3.66 % by the divider). Service: within 2 % of the first build's ratio, never outside 3.5 to 3.8 % of `VBAT`. **Not checked at a service: the voltage at which `U54` acts.** audit accepts that, the charger's own limit and the pack's chip are still in front of the cells | near 0 V: `R1112` or `R1113` open, `R1114` or `R1115` shorted. About double: one of the others. No charging |
| 122 | **Cameras' supply:** current of each camera streaming at full rate, then at the cable's end, 20 times each, scope on +3V3: a dead short, and a load of 0.6, 0.8 and 1.1 A for 5 ms (audit) | both together under 0.4 A, their own peaks don't open `U814`; on a fault `U814` opens and stays off, +3V3 stays over 3.0 V, module and `U37` run on | smaller limit, or the cameras get their own converter |
| 123 | **The pack's button after a stored hold,** 12 V rail shorted on purpose behind `U3`, then good again. Healthy pack, pack too low for output, pack restarted by its watchdog, data line cut, head cold. With only 48 V there: scope on `L_HDQ` and +3V3 | one closing of `Q44` for each press, none without one; line over 2.5 V when high, +3V3 under 0.5 V | rules or line changed before a pack is charged |
| 124 | **Is `Q1` shorted, `Q1Probe`:** good board first, 48 and 58 V, cold and hot, 100 starts, with and without a pack. Then `Q1` bridged from `VWIDE` to `WB_SW` with 0, 1, 10 and 30 Ω, 48 V from a lab supply limited to 1 A. Then a loose plug, moved by hand for 10 minutes. Then the plug pulled during the pulse, 50 times. Then `Q1` and `Q2` both bridged with 0, 5, 15 and 60 Ω, then with a string of clamps that conducts from 30, 45 and 57 V and 2 Ω in series. Then `Q76` open, then bridged. Then `CHUK_EN` cut and tapped. Scope on `VWIDE`, `V12`, `SW_HOLD`, `WB_UVLO`; with a pack also its noise at `VBAT` over 1 s | `WB_UVLO` stays low, also with the plug pulled. Noise at `VBAT` under 100 mV (the rule takes 150). Both bridged: four closings at most, then a failed start. Clamp string: never closed for good, under 0.6 J in it. `Q76` open: blocked, `V12` under 7 V. `Q76` bridged: 12 V never comes, a failed start. **Neck moving:** 48 V modulated by 0.2, 0.5, 1 and 3 V at 1, 2, 5 and 12 Hz, then recorded on the real robot while it stands and steps in its support: never a failed start. `CHUK_EN` cut or tapped: no closing until 3 s steady, not counted. Good: first pulse under 22 V, over 2.5 V 40 ms later, steps up to the full voltage, `V12` under 0.1 V during the question, no block, also with the loose plug. Bridged: three closings, `V12` under 7 V, blocked, `D70` blinks four, still after an hour without power and after the button. 40 kΩ entered: clears; bridge still there: blocked again | the converter runs during the question, a good board is blocked, or a bridged one starts |
| 125 | **Contact with the pack asleep** (hart: over 0.8 V may wake it, and only from under 0.8 V does a wake pulse work): with a real pack (its own switch `Q2` leaks into the contact too, hart), or none, 10 µF at `VBAT` and `Q2`'s leakage added by hand; head on the neck at 12.3 V, `Q15` at 25, 60 and 85 °C; then a start, and the pulses of row 124 with `Q1` bridged | under 0.5 V at `VBAT` all the time. With `R1147` 10 µA make about 0.15 V | over 0.5 V: a smaller `R1147` |
| 126 | **First power, no cells in the head** (coordinator, 2026-12-22), before anything else runs on 48 V: lab supply through the keyed lead only, `R1062` not fitted, no pack leads soldered, `VBAT` pads covered. **Step 1:** no module, no second board, 48.0 V, limit 0.3 A. **Step 2:** module in, limit 1.5 A, image written before, no updates. Thermal camera on `Q1`, `Q2`, `Q44`, hand on the switch. Supply's output capacitor noted: the limit doesn't hold that back | step 1: 12 V comes at the first try, `D70` dark, supply never in its limit. Step 2: under 41 W, supply never in its limit, `VBAT` under 0.5 V | supply in its limit, `D70` blinks, or a part over 85 °C: off, look for the reason. Don't simply try again: failed starts are counted |
| 127 | **Burn-through test,** outdoors or in a fire-safe box, never with cells: a scrap board with `Q1` and `Q2` destroyed on purpose, 130 W from a supply for 1 s and for 10 s, the wall from `SAFETY_LATCH.md` 9 mm away (2 mm mineral, 0.5 mm steel), a piece of the shell and a dummy cell 3 mm behind it, thermocouples on both. Then the same without the wall, the shell piece at 27 mm. Three each, filmed | behind the wall nothing over 80 °C, no spark gets through, no hole in the wall, **the dummy cell itself under 80 °C at its hottest spot after the 1 s run, starting from 50** (hart, audit to confirm; the 10 s run is only to learn from), no flame stays on the board after the power is off | wall or distance not enough: new layout before any cells go in |
| 128 | **`Q44` stuck on, cut in hardware** (coordinator, hart, before any cells; circuit proposed, not drawn), head and nerv together: `Q44` bridged, 26 Ω behind it, 33, 48 and 58 V. The same with 5 Ω instead of the bridge. Then `Q46` taken out. nerv's processor running, then held in reset, then with a program that ignores everything. Then the same with our 3.3 V taken away. Then 50 normal starts, 20 plug pulls and an hour of steps in the support with good parts | port 5 under 1 A within 1.0 s (0.25 to 0.55 s expected) after `Q44` is told to open, every time, and off until a person clears it. No cut with good parts | later than 1.0 s, comes back by itself, or a cut without a reason |
| 129 | **Head lifted off while it runs,** no cells: a bench supply at the pack's leads, current limit 1 A. Voltage at every open neck contact at 0.1, 1, 3 and 10 s. Then again with `Q3` bridged | under 5 V after 3 s. With `Q3` bridged: the same once the second blocking FET is in, today 7 to 11 V | more |
| 130 | **How little the head draws** (hart, coordinator: decides cells or capacitors), 10 V at the pack's leads, no cells: 20 W mode idle, 10 W mode, asleep; each with cameras, hub, Ethernet, SSD and Wi-Fi off one after the other. Current every ms while going to sleep and waking up, 100 times. **Then the supply cut hard while asleep, 100 times,** after everything was saved, file system and SSD checked each time (hart) | asleep 5 W or less, awake again within 5 s, 100 of 100; after the hard cuts it starts every time and no file is missing | more than 7 W, or it doesn't wake once |
| 131 | **Hard switch-off, does it do harm?** (hart; the first heads have no store and go dark at once when the neck fails) 48 V cut at a random moment, 100 times each: idle, writing logs and camera pictures, in the middle of the emergency saving, disk already read-only. | starts every time, file system clean or repaired by itself, no older file damaged, SSD reports no fault. | one start fails, or an older file is damaged |
| 132 | **How fast does the head get down to 25 and 18 W?** Real module on the dev kit or first board, 11 V from a supply that gives 26 W for 1.1 s and then switches off over 20.8 W, 10 and 15 mF at `VSYS_OR`. All cores and the GPU busy, SSD writing, cameras and Wi-Fi on. 48 V taken away 100 times each: 20 W mode and own 14 W mode; system hung on purpose, clocks lowered by a driver, by a normal program. **Then the swap mode for 5 minutes, 20 times:** average, and every peak over 18 W with its length (hart refuses a swap over 20 ms). Then booting from 11 V alone. Current and voltage every 0.1 ms | 14 W mode: rail over 8.5 V every time for the first second, **also with the system hung**. With the driver under 20 W after 0.5 s, 100 of 100. **Swap mode: 15 W or less on average, no peak over 18.8 W longer than 0.03 s.** **Longest gap between two cycles of the control loop while the clocks drop, 1,000 switches or more, other cores busy (rose): never over 20 ms.** | rail under 8.5 V once in the 14 W mode: more capacitors or a larger battery |
| 133 | **Does the head stay on after being seated?** (hart, nerv, audit) Bench supply with hart's limits instead of the cell, head really set on the neck, 100 times: slow, fast, crooked; head running and just starting. **Head taken off again in the middle of the 10 s.** Then a minute of full load | stays on every time, also a minute later. "You can let go" never before `Q44` is closed and `V12` up. Taken off in between: stays on, and hart's lower limit is back within 0.2 s | dark once, or "let go" too early once: no swap is shown to anybody |
| 134 | **Heat line,** no cells. `Q1`, `Q2`, `Q44` and `Q78` heated one at a time through the part itself: 130, 50, 21, 10 and 5 W, steady and in pulses with half the time on. Then the longest full load at 35 °C with an aged fan. **`Q44` half on, about 150 W in it, also from -10 °C** (audit: only with that does this row cover the cut's named gap; and every power the cut doesn't see) | `Q44` open and `SEAT2` low after 1, 2.6, 6, 13 and 26 s at most, **150 W in `Q44` after 1 s, port 5 off at nerv and stays off.** Full load stays 15 K or more below the trip | one is later, or a false trip: other sensors or another place |
| 135 | **Leakage at the two small FETs that hold `Q44` and `Q78`** (audit), 5 parts each, at 25 °C and at the hottest board temperature. DMN62D0U: gate at 2.5 V, source and drain at ground. BSS123N: 67 V from drain to source, gate at source | DMN62D0U 1 µA or less at its gate; BSS123N 5 µA or less | one is over: other part. 10 µA at the gate would move the switch-off by 0.7 V of neck |
| 74 | Load step from the computer, head on the pack alone, charging paused, 20 times | record how much the current moves at constant load, as peaks and as 130 ms average; steady within 150 mA for 1 s, step of 1 A or more, steady for 1.5 s, `rint_updates` goes up each time | not steady enough: hart checks whether the pack can measure with less, or the board gets a load resistor |
| 75 | Test before the first walk, `HEAD_POWER.md`: once good, once with a pack that sags under the first step, once with `Q44` bridged | good: 8 readings, "48 V gone" within 0.5 s. Sagging pack: head starts again by itself. Bridged: still "48 V good" after 1 s | head stays dark, or a bridged `Q44` isn't found |
| 76 | `U24` bridged from input to output, then the latch says off, and once more by heat | `POWER_EN` under 0.3 V within 0.3 s, module's current falls to its off value | module keeps running |

## Coil at 100 A (row 94)

**Question:** how much inductance does `L1` keep when `Q1` shorts? The answer goes into multisim's curve. Can be done now, without a board. Nothing is bought until Cam says so.

**Circuit:** capacitor bank, 0.1 Ω resistor, coil, transistor to ground, with a current shunt in the ground lead. A diode across the coil and the resistor takes the current when the transistor opens. One pulse at a time.

| Part | What it has to do |
|---|---|
| Coils | 5 × Coilcraft XAL7070-103MEC (10 µH, drawn), 5 × XAL7030-472MEC (4.7 µH, planned) |
| Lab supply | current limit 0.1 A, through 47 Ω, set so that the bank reads 30 V. It may stay connected: if the transistor sticks, it adds only 0.1 A |
| Bank | 2 × 1000 µF, 63 V, low resistance, plus 4 × 4.7 µF, 100 V ceramic right at the circuit |
| Resistor | 0.1 Ω, wire-wound, Vishay AC05. **With 30 V it holds the current to about 250 A, even if the transistor stays on.** It then takes about 0.75 J **[C]**. The maker's pulse curve allows about 170 J per ohm at 0.1 Ω, so about 17 J **[D]**, read off the graph (document 28730, 05-Dec-2024, page 6). Its own inductance isn't in the sheet. It only slows the current: the coil's voltage is taken at the coil's pins |
| Transistor | CSD19532Q5B, the same as `Q44`: 100 V, 400 A pulsed **[D]**. With a gate driver chip, on a small copper board |
| Diode | Schottky or fast type, 100 V, 200 A or more for 20 µs |
| Current | coaxial shunt, about 5 mΩ. An ordinary one reads too high, because the current rises by up to 330 A/µs |
| Scope | 100 MHz, 4 channels: coil voltage with two probes **directly at the coil's pins**, shunt, gate |
| Pulse | generator with single shot, 0.5 to 20 µs |
| Heat and cold | small oven and freezer, thermocouple on the coil |

**Expected [C], with an assumed coil curve:** 100 A after 2 to 7 µs and 150 A after 2 to 11 µs, depending on what the coil keeps. The coil hardly warms up in one pulse.

**Steps**
1. Fire into a short piece of thick wire instead of the coil, at 5 V. That gives the setup's own inductance and shows the shunt reads right.
2. Coil at 25 °C: start at 0.5 µs, go up in steps of 0.5 µs until 150 A. Wait 5 s between pulses.
3. Repeat at 100 °C and at -20 °C, then with the other coils.
4. **Evaluate:** coil voltage minus current times resistance, summed up over time, gives the flux. Its slope against current is the inductance. Repeat one point at 20 V: the results have to agree within 15 %.
5. Measure each coil at 1 A before and after. A change of more than 5 % means it was damaged: write it down, don't use its later values.

**Result to use:** the lowest of the five at each current and temperature, less 10 % for five parts being few **[E]**.

**Safety**
- 30 V isn't dangerous to touch, but the bank holds about 0.9 J and can throw hot metal. Safety glasses, a clear cover over the circuit, no rings or metal watch.
- **Nobody touches the bank or the circuit until a meter across the bank shows under 1 V** (coordinator). Supply off first. The meter stays connected all the time, so nobody has to reach in to measure.
- **A 1 kΩ, 2 W resistor stays across the bank for good.** It takes about 7 s to get under 1 V. The wait doesn't replace the meter: the resistor may have come loose.
- After a stuck transistor: replace the transistor and the 0.1 Ω resistor before the next pulse.
- Trigger from outside the cover. Nobody reaches in while the bank is charged.
- Coils out of the oven only with gloves. No robot battery anywhere in this test.

### Shopping list for the coil test

**Nothing is ordered.** It goes to Cam in one piece with the other bench lists. Prices are single-unit prices in US dollars from search results and shop pages on 2026-12-22, without shipping, tax or minimum quantities. **Stock and price have to be checked again before anyone buys.**

**To buy**

| Part | Number | Needed | Buy | Each | Sum | Source, 2026-12-22 |
|---|---|---|---|---|---|---|
| Coil, 10 µH, drawn | Coilcraft XAL7070-103MEC | 5 | 5 | 3.25 | 16.25 | [Coilcraft](https://www.coilcraft.com/en-us/products/power/shielded-inductors/molded-inductor/xal/xal7070/xal7070-103/), in stock |
| Coil, 4.7 µH, planned | Coilcraft XAL7030-472MEC | 5 | 5 | 2.55 | 12.75 | [LCSC C19191671](https://www.lcsc.com/product-detail/C19191671.html), 1,744 in stock; "from" price |
| Bank, 1000 µF, 63 V | Panasonic EEUFC1J102U | 2 | 2 | 3.09 | 6.18 | [Newark 62W7790](https://www.newark.com/panasonic/eeufc1j102u/cap-alu-elec-1000uf-63v-radial/dp/62W7790), 8,401 in stock |
| Ceramic, 4.7 µF, 100 V | TDK C3225X7S2A475K200AB | 4 | 5 | 2.13 | 10.65 | Findchips; DigiKey 1.34 but out of stock |
| Resistor, 0.1 Ω, 5 W, takes the pulse | Vishay AC05000001007JAC00 | 1 | 2 | 1.40 | 2.80 | Findchips, DigiKey; 524 to 899 in stock |
| Transistor | TI CSD19532Q5B | 1 | 4 | 2.00 | 8.00 | LCSC C473333, 620 in stock; DigiKey out of stock |
| Gate driver | TI UCC27517ADBVR | 1 | 3 | 0.56 | 1.68 | LCSC C2653784, 26,584 in stock |
| Diode, 100 V, 450 A for 10 ms **[D]** | ST STPS61H100CW | 1 | 2 | 3.80 | 7.60 | LCSC C154529 |
| **Sum without the shunt** | | | | | **about 66** | |
| Coaxial shunt, 5 mΩ, 400 MHz, 3 J | T&M Research SDN-005 | 1 | 1 | **no price found** | open | sold on quote; [maker's list](https://www.ib-billmann.de/bilder/pdf/shunts_tech.pdf) |

- **The shunt is the open item.** Probably the dearest part of the list. In a normal pulse of 20 µs at 150 A it takes under 1 mJ, with a stuck transistor about 0.04 J **[C]**, of 3 J allowed. The 10 mΩ SDN-414-01 (6 J) works too. Borrowing one is enough: the test takes a day or two **[E]**.
- **Not the low-inductance versions of the resistor:** AC04-NI has 12 nH, but the maker's pulse curves are only for AC and AC-AT, and I found no seller. Not a thick-film type either: Bourns' curve for a similar one ends at about 0.3 J for this pulse length.

**A normal bench has it already**

| Item | Needs |
|---|---|
| Lab supply | 30 V, limit at 0.1 A; a second output of 10 to 12 V for the gate driver |
| Multimeter | stays connected across the bank |
| Scope with probes | 100 MHz, 4 channels |
| Pulse generator | single shot, 0.5 to 20 µs |
| Small parts | 47 Ω, 1 kΩ 2 W, gate resistor, 1 µF for the driver, copper board, thick wire |
| Thermocouple and its meter | -20 to 100 °C |
| Safety glasses, clear cover, gloves | |

**Not on every bench, please check:** an oven for 100 °C, a freezer for -20 °C, and an LCR meter for the check at 1 A in step 5. Most LCR meters can't put 1 A through the coil. Without one, a small pulse on this same circuit does that check.
