# nerv firmware interface

**This nerv is for the mini only** (coordinator, 2026-12-22). The full body needs more ports and a bigger input, and gets its own design.

What the firmware must do, the limits, and what the hardware does if the firmware is dead or wrong. **No nerv firmware exists yet (2026-12-22).** Values marked *proposed* have no bench data behind them. Net names are from `nerv.loon`.

**Rule:** nothing safety-critical may depend on firmware alone. The places where that isn't true yet are listed under "Gaps".

## No panel, no head at first, no warning counts (Cam, coordinator, audit, 2026-12-23)
**This section beats everything below it.** The back panel is retired, no board replaces it. Lines below that name the panel, its button, light or sounder, "panel lost", two blowers or the old brake board are old and get cleaned out when the program is written. Circuit drawn (`J5`, `U56`, `U105`, `J22`, `J23`, `D1501`), nothing written or measured. **`START` isn't drawn yet, so this board can't arm.**

- **Start: only with the start button on the stop box.** Stop pressed, start pressed once and let go (press test), support attached, everyone outside the 1.5 m, stop released, start held for 1 s within 2 minutes. No mark at the robot. Nothing starts from a computer. Stored faults are cleared by service, never by the start button.
- **Press test light `D1501`:** blinks slowly only when both contacts were seen open, each by itself, and the same program does the reading and the blinking (audit). Quick = only one, or a fault. Dark or steady never counts. Read at the robot only with stop pressed and motors off.
- **Blower:** always on while the robot is on. Start test: off = `BLW_VS` under 1 V, on = 2.3 to 2.75 V, then speed. **Speed lost for 5 s = arms down and sit.** After a block `BLW_EN` low and high again, three tries. No power to the legs without speed.
- **Neck air `NTC1`, neck plate `NTC2`:** limits as below. Open or shorted counts as too hot = sit.
- **Motors on for at most 20 minutes at a time, 15 with an aged pack, standing included,** then sit. nerv counts. **After any restart the time counts as used up.** Next start only when pack and neck air are no warmer than the start values from the heated box.
- **"No head":** a plug in the head's port with a mark of its own: seat contacts outside both windows (*proposed* 20k at `SEAT1`, about 2.2 V, 3.9k at `SEAT2`, about 0.9 V), `ESTOP` to ground through 2.2k, otherwise the backup timer cuts the limbs after about 60 s. The seat check keeps ports 5 and 6 off in hardware. Counts for one start. Mark plus a head's message = fault. **It allows only this:** a short fixed list of slow movements, one joint and one limb at a time, robot hanging in its strap, started at the stop box, ends by itself. Limits (audit): 0.5 rad/s, 15 degrees either way, 60 s per start, torque at most 1.3 times the need and never above 20 N·m, both limits held by the drive and read back, 100 ms timeout in the drive. No arms for now. USB still blocks arming.
- **Pack (hart, first robot):** no start below 15 °C, below 45.0 V at rest or above 190 mohm. `sit_now` at 44.0 V at rest.

**What ended only in a warning, and what it ends in now** (*proposed by nerv, audit decides*):

| Case | Until now | Now |
|---|---|---|
| Contact 2's resistor shorted, `STOP_R2` 1.56 to 1.90 V, while running | warning | **sit,** no new start |
| Stop plug loose, contact 1 opens for a moment three times a minute | warning | **sit,** no new start |
| Contact 1's filter missing, or slower than 1.3 times its first value | warning, no block | **no start** until service |
| Voltage on a port that should be off, while others run | message | **all motors off:** something there can't be switched off |
| A sit that can't finish or is in doubt: legs stay on, a person comes | loud warning | **all motors off after 60 s,** only in the strap. Before free walking this needs another answer |
| A leg motor gets limp from heat, from 90 °C | warning | **all motors off,** as for any failed leg motor |
| Neck sensor broken | arms down, sit after 15 minutes | **sit at once** |
| Blower lost | other one to full speed, sit within a minute | **sit after 5 s** |
| nerv at 70 °C, neck air 45, plate 55, board's edge 52 | warning, arms down | stays: **harmless as a first step,** the sit follows at 80, 48, 60 and 55 |
| Less than 5 minutes of pack left | warning | stays, the sit follows by itself |
| A port above 14 A for 0.6 s | load gets lowered | stays, the hardware trips behind it |
| `START` high while running | warning | harmless, no new start until it's low |
| A knock or free fall in nerv's own sensor | logged | harmless in the strap. **Open before free walking** |
| Press test older than 3.5 hours | warning | falls away, a session is 20 minutes and every start has its own test |

## Must do

| # | Task | How | Limit |
|---|---|---|---|
| 1 | Stay stopped at power-up | Both STOP latches power up stopped. Only a **new press** of the power button can arm: the button itself is the clock, the MCU has no pin on it. Pull `ARM_HOLD` low to allow it | `ARM_HOLD` high again right after the self-test, and high for the whole run (audit 2026-12-22): no bounce can arm anything after a stop |
| 2 | Precharge the bus | Wait 150 ms after the breaker chip gets its enable (its gate supply takes about 77 ms), then `HS_INP_G` high, wait for VBUS48 (INA228) to come within 2 V of the pack, then `HS_INP` high | **First the bus must be discharged: below 5 V within 10 s** (*to be measured*). With `HS_INP_G_M` low it must stay there: otherwise `U34` or `Q4` is stuck, no arming. **Once it's up, test `BUS_CUT`:** raise it, the bus must fall (audit); then precharge again after `U34`'s pause. Not up after **70 ms** (*proposed*, was 100; `U34`'s pulse is over by then, and 19 W in `R10` stay at 1.3 J): **`BUS_CUT` high,** which opens `HS_EN`. Taking `HS_INP_G_M` away does nothing if `U34`'s output is stuck high (audit). Then wait 10 s (*proposed*). `R10` takes about 25 W into a shorted bus |
| 3 | Enable ports one at a time | **First the brake bus** (`U94` AIN5, x 32.5, drawn 2026-12-23): at most **9 V below the pack** (audit agrees; normal about 6 to 7, about 14 if brake's `Q3` sticks on). **Not there yet: look again for up to 20 s, then report,** no port until then (brake: its self-tests pull it to 11 V below, about 5 s to come back, about 15 s from empty). Then `P1_ENM`-`P4_ENM`, a limb port first, watching `PORT_FLT` | At least 20 ms apart (*proposed*) |
| 4 | Check port 5 is off before each enable | `P5_VS` must read near 0 V. If not, **both** `Q15` and `Q38` have failed: latch a fault, don't enable. **One of them shorted isn't noticed today** (the other still switches off). Next version, not drawn: measure `P5_IN` too, on a free input of the second ADS7128. After the port test has charged it: voltage before the test = `Q38` shorted, falls together with `P5_OUT` = `Q15` shorted. Either one: port 5 stays off | Every enable |
| 5 | Enable port 5 only when seated | `SEAT_OK` high, and `SEAT1_F` and `SEAT2_F` in range | 0.95-1.35 V and 1.50-1.90 V for 100 ms. Off at once if either leaves |
| 6 | Warn before cutting the bus | Tell the motion controller, let it put the robot down, then raise `BUS_CUT` | Skip the wait only for a short or an E-stop |
| 7 | Budget the current (**mini**) | Set every motor's torque limit in advance so the sum of the port shares stays inside the pack's limit. See "Pack limits" | Reacting to a measured peak is too late: the pack can trip on undervoltage after about 0.25 s |
| 7a | Pack warning | On hart's CAN warning, cut the load at once | The pack opens about 3 s later |
| 7b | Limit joint speed, stop a joint that exceeds it | nerv first, then nogn. The drive's own speed limit (RobStride `0x7017`) only counts once a bench test shows that it works in our control mode; write it and read it back anyway. **Reaction: ["Which reaction in which case"](#which-reaction-in-which-case), row 1.** Never damping alone | 7.6 rad/s mini. Never hold, never push in the direction of motion. Limp only if the bus keeps climbing with the brake on (voltage to be set, below 60 V) |
| 8 | Low pack | Sit the robot down and open the ports at hart's 36 V cutoff | hart's firmware will open the pack at 36 V (not written yet), with its 30.4 V hardware trip behind it. This only makes it orderly |
| 9 | Send torc a regen limit | From **brake health**, not from the pack: both channels good = normal, one = reduced, failed = zero. See "Limb messages" | Never relay hart's `charge_limit_A` as torc's limit. nerv's input diode keeps regen out of the pack, so that limit doesn't apply and would switch the brake's energy source off |
| 9a | Own each limb port's current budget | Measure the port, send each torc its share, subtract the RobStrides on that port. See "Limb messages" | 17 A for 0.6 s and 10 A averaged over 10 s, for the **whole port** |
| 9b | Set and check RobStride's CAN timeout | It is **off by default**: a motor then stays on its last command. Set parameter `0x7028` to 2000 (100 ms), save it (type 22), read it back | Every arming. **Turn motor: 600 (30 ms),** *proposed* (gryp). Refuse to arm unless **every** motor reads back its value |
| 10 | CAN interrupts | Set the MCP2518FD INT pins to open-drain (IOCON): three share `CANX_INT` | At boot |
| 11 | Current sense | INA228: `ADCRANGE` 0, `SHUNT_CAL` 2097 | See `VALUES.md` |

## If the firmware is dead or wrong

| Function | Hardware behaviour | Firmware needed? |
|---|---|---|
| Blank or reset MCU | Hot-swap inputs, all port enables, `NECK_EN` and `BUS_CUT` have pull-downs: bus and ports off | No |
| Port short | Limbs: off within about 1.6 us of crossing 39-50 A. Head 7-9.1 A, neck motors 6.1-7.9 A (TPS48111) | No |
| Port overload | Limbs: off after about 1.6 s (0.85-2.4 s) above about 16 A (*proposed*). Head and neck motors after about 0.22 s, at 3.7 A and 4.8 A | No |
| Input overload | Off after about 0.69 s (at least 0.44 s) above about 32 A, instantly at 70-90 A | No |
| E-stop | The latch cuts the hot-swap and the four limb ports. It also cuts port 6 (neck motors) and port 7 (waist) directly. Port 5 (the head) stays on, so the brain survives a STOP. **A press of the power button while both latches are armed does nothing** (`Q57`, *not signed by audit yet*); with one latch stopped and `ARM_HOLD` high it stops the other one too. A stuck power button, a shorted button wire or a hung MCU can't re-arm it. A second contact has its own latch of another part type, which also cuts everything | No |
| Head asks for a stop, or its line opens | Neck motors off at once. Ports 1-4 stay on for the damped sink; a backup timer (about 60 s, `R172`) then sets the STOP latch | No |
| No sign of life from the MCU for 71-142 ms | `U46` sets the STOP latch, opens the input breaker and resets the MCU. Everything stays off until a deliberate arm | No |
| Low voltage | Hot-swap off at 26.4-28.2 V, logic off at 26.0-28.8 V. hart's 30.4 V trip is hardware too; its 36 V cutoff is firmware that isn't written yet | No |
| Head not seated, or a torn neck strip | An open `SEAT` holds ports 5 **and 6** off whatever the MCU asks (`U33`, `D41`, `D49`). Both breakers get their off signal within about 5 ms at worst (corrected 2026-12-22, see `VALUES.md`). Both need a fresh enable. The neck goes limp; gryp's friction ring holds the nod. Port 6 feeds nothing else | No |
| 5 V supply fails | See "5 V faults" | No |
| Brake board silent | `BRK_BAD` starts the 60 s backup timer | No |
| MCU hangs with ports on | **MCU hang: the robot may fall.** Ports stay on. Motors stop on their own CAN timeout, and only if it was set (task 9b). RobStride's timeout stops the motor; it is not a damping mode | Yes, see gaps |

**Every port and the input latch off after a trip** (coordinator 2026-12-22). ~~Firmware may try again twice.~~ **Changed for ports (audit 2026-12-23): no try by itself. Off until a person acts, at least 30 s between two tries, after three failed ones only after a restart.** Port 6 needs a fresh enable after any loss of head power, head stop or E-stop.

## Stop path
**Accepted again (audit 2026-12-22), after reading multisim's gate clamp** (`VALUES.md`, "a clamp at each gate pad"). The share is now 1.43 to 1.54 with 45 °C of rise and 79.6 V. **Audit adds a condition: after every trip the breaker has to show that it can open, before anything is armed again.** See the next list. The conditions below stay.

**After every trip of the input breaker, and before every arming: show that it can open** (*agreed with audit 2026-12-22, nothing written or tested*). **Steps 1 to 4 at every start. Step 5: both copies after a trip, one per normal start, taking turns.** Flash stores which one was last; if that's missing, both. A person starts it, all ports stay off the whole time. **A failed, missing or implausible reading: no arming, stored in flash, only a person clears it.**
`Q2` and `Q3` are **in parallel**, not in series. So each one has to block the full voltage, and one shorted transistor alone brings the bus up. That's why step 1 covers both.
1. **Blocks?** Breaker and precharge off, bus emptied below 5 V. For 2 s the bus must not rise by more than 1.5 V (the holds let about 1 V through). Finds `Q2`, `Q3` or `Q4` shorted.
2. **Refuses an empty bus?** Breaker commanded on, bus empty: both gate taps stay at the source's level, the bus stays down. Finds both holds dead, not one of them.
3. **Precharge:** the bus reaches 90 % in its usual time. Too slow or not at all: short or load on the bus.
4. **Closes?** Both gate taps read about 12 V above the source, within 10 % of each other. Finds a broken gate line.
5. **Opens?** `FT1_T` high: both gates down before the latch acts (two stored bits, 5b below), latches stopped, and the bus falls with its known time. Then the same with `FT2_T`, which stops latch 2 only.
   - **Correction, nerv 2026-12-23, with audit: step 5 does NOT find a loose PNP base, a missing PNP or an open collector resistor.** The strike goes straight to each pad (`R971`, `R991`, `R972`, `R992`) and empties the gate without the PNP.
   - ***Proposed* instead, two tests at every start, each gate by itself:**
     - **Breaker off for at least 5 ms before every switch-on** (nerv 2026-12-23): a slow PNP can stay on for up to about 210 us after a switch-off (audit). **Only the program does that. In hardware nothing holds the breaker off after a short supply dip under 27.2 V:** `HS_EN` falls, comes back, and `U2` switches on again by itself. multisim runs that case.
     - **5a, ordinary switch-off** (`HS_INP` low, no strike, no latch), before any port is on: 40 ms later each gate has to read empty, under 0.26 V above the source after the zero is taken off. **Agreed with audit 2026-12-23,** the readback as drawn is enough. The 70 % rule isn't needed with the zero (audit).
       - **Since 2026-12-23 two PNPs per gate, so 5a only sees when both are gone.** So once per board, before its first powered test: measure each PNP by itself, together with the doubled traces, and write it down with the board's number (audit). *Board without voltage, method from audit:* **never probe on the PNP's own pins,** that presses a loose joint together. Diode test from the pad to the copper at that PNP's own base resistors, and from the copper at its 10 ohm collector resistor to the same base point. Pass: within 30 mV of the other three. A loose base reads clearly higher, because the current goes through the neighbour's resistors.
     - **5b, strike, drawn 2026-12-23, by hand, not simulated:** two stored bits say whether each pad was empty **before the latch opened U2** (`U96` to `U98`, read at `U94` AIN3 `GS2_Q` and AIN4 `GS3_Q`). Agreed with audit, one change: the clock is `STOP_KILL` falling (about 8 us), not `HS_G`, because a strike pulls `HS_G` down together with the pads.
       1. Ports off, bus charged, `HS_INP` low: that clears both bits. Close the breaker, wait 100 ms.
       2. **Both bits must read 0,** otherwise no arming. So an old "good" can't stay.
       3. `U94` AIN6 (`FT1_T`) or AIN7 (`FT2_T`) high. Both bits must then read 1 and the latches must have stopped. Anything else: no arming.
          **`HS_INP` stays high until both bits have been read** (audit): taking it low clears them, and a good breaker would then look broken.
       4. Test line low again. The next test needs a new press of the start button.
       - **A test line left high by a hung I2C bus ends by itself after about 1 to 3 ms:** only its edge gets through 10 nF. The strike is ready again after that.
       - *Not seen:* one of a strike's two branches (`R971`/`R972`, `R991`/`R992`) open. The other one pulls the shared line and the pair of PNPs empties that pad just as fast. It takes both PNPs gone as well, and 5a finds that at every start and at the latest after 2 hours. **Accepted by audit 2026-12-23 for the first robot in its support.**
       - **Once per board, on the bench, before its first powered test** (audit): a trip of 2 us has to stop both latches from copy 1, and latch 2 from copy 2. The start test can't show that, its strike lasts 60 us. *Proposed:* logic powered, pack side at 12 V, latches armed, one pulse of 10 V for 2 us through 1 kOhm onto `FT1_SG`, then `FT2_SG`. Write it down with the board's number.
       - *multisim still has to show:* the bits' margin with the smallest gate voltage and the slowest strike, and that an ordinary switch-off without a strike never gives a 1.
     - *Left over:* an open collector resistor only makes the PNP slower, by hand a few us. multisim has to show whether that matters.
   - **Start test again after 2 hours at the latest** (audit), because these faults stay hidden in between.
- **Each test in step 5 stops a latch, so each needs a new press of the start button:** three presses after a trip, two at a normal start.
- **Not found (multisim runs the first one, audit):** one of the two transistors open, one hold dead, a shorted strike diode, shorted turns in the choke, a shorted gate-clamp TVS.

**Accepted by judgement, not a pass (coordinator 2026-12-22):** a gate line of the input breaker breaks **in the same microseconds** as a dead short, hot. The transistors' share is then **0.93 to 1.4 against our limit of 0.70** (multisim, predicted), 300 °C and 90 V hold.
- **Why it's accepted:** the dangerous case is a line that broke minutes or days earlier and then meets a short. That one is refused, and the readback of both gates closes it. Both within the same microseconds is a different order of likelihood.
- **Only valid because of the readback. If the readback isn't built, the acceptance is void** and 0.70 has to hold here too, with a stronger holding circuit.
- **Open until all three are done:** the readback is drawn (done 2026-12-23), multisim has passed the "broke earlier" case with margin, audit agrees.
- **Gate check, drawn 2026-12-23, not simulated, not written:** `U94` (ADS7128, I2C address `0x11`) reads `Q2_RBA` (AIN0), `Q3_RBA` (AIN1) and `HS_SRC_RBA` (AIN2) every 5 ms. Whole gate: about 0.52 V above the source, empty: about 0. Limit 0.26 V, five in a row (*proposed*), about 50 to 75 ms.
  - **Breaker on and a gate empty:** motors to zero, then breaker open, no new arming (audit 2026-12-22, replaces "finish the step, sit"). **Motors first:** opening at 64 A with a broken line isn't covered. So the robot goes down; only in the overhead support.
  - **After every switch-off, a gate still full:** its PNP or that PNP's base has come loose. That transistor is still on and the bus stays live. Both STOP latches off, all ports off, no new arming, stored (audit 2026-12-23: enough for the first robot in the support).
    - **Read after 40 ms** (audit): a full gate only empties through the taps, 23 M and about 16 nF, 0.37 s. After 40 ms about 10 % is gone, hot leakage faster. A healthy one reads empty by then: the filter has 10 ms.
    - **Limit 0.26 V after the zero below has been taken off** (audit; the 70 % rule isn't needed with the zero).
    - *Left over, accepted in the support:* hidden until the first switch-off. The ports and the strikes still switch off.
  - **At every start:** both gates have to read empty before and full after closing. Finds a stuck reading.
  - Reading outside 0 to 0.8 V above the source, or five missing in a row: counts as an empty gate.
  - **Not seen, accepted by audit (2026-12-23) for the first robot in the support:** one of a gate's two doubled traces broken. Also not seen: one of the two base resistors open (multisim runs it).
  - **Zero at every start** (audit agrees): after the precharge **and with the breaker commanded off for at least 1 s,** otherwise a full gate gets learned as zero. All three taps then sit at the bus voltage. What they differ by is resistor and buffer error: stored for this run and taken off. More than 0.15 V: no arming.
  - Stored in flash, a power cycle doesn't clear it, only a person after the repair.
- Numbers and circuit: `VALUES.md`, "each gate is held at its own pad".

**Two latches, and motor power needs both armed** (coordinator 2026-12-22). `U4` is set by contact 1, the watchdog and an input trip. `U48`, another part type behind its own Schmitt buffer `U51`, is set by contact 2. `J7`, the backup timer and a sagging 3.3 V (`U52`) set both. Either one stopped cuts the input breaker and ports 1-4, 6 and 7.

**How fast:** contact 1 has a filter against plug bounce, two 680 nF in series from `Q7`'s gate to ground (`C219`, `C220`; coordinator 2026-12-22). From opening the contact to latch 1 (audit, calculated): 1.1 ms ordinarily, at least 0.37 ms, at most 2.5 ms at 4.75 V and -10 C, 3.1 ms at -40 C, 5.2 ms at 2.87 V and -10 C, where `U52` has already stopped both latches. With one capacitor shorted about twice as long; the stop still works. Contact 2 alone takes about 5 to 8 ms (`C185`); that only matters when contact 1's path is the broken one.

**The stop button has its own plug, `J4` (JST GH-4, back): 1 STOP2_RET, 2 STOP_NC, 3 STOP2_NC, 4 GND.** Two separate normally closed contacts at 5 V, about 2 mA each. The button box has 60 ohm in contact 1 and 150 ohm in contact 2; kore's lead board adds a 62 mA fuse and 43 ohm in each stop wire, a 62 mA fuse and 16 ohm in the ground wire, and one clamp per wire (`electronics/stop-cable`). A crushed cable, or the two loops shorted together, trips `U48`. `J7`, klik's extra stop input, goes with the next circuit version.

**The E-stop always drops the robot.** Use it only under the overhead support or with people clear.

- **Arming needs a person, in hardware.** The latches arm on the *start* of a press (`U50`, `U55`; hold it for 0.4 s): of the power button as drawn today, **of the start button on the stop box in the next version**, and only with `ARM_HOLD` low, the pack voltage right and the brake board answering.
  - A stuck button or a shorted button wire gives no edge, so it can't arm.
  - A press that began before the stop cause cleared can't arm either. Nor can one within about 1 s of clearing (`STOP_CLR_M` low): let go and press again.
  - `ARM_HOLD` low only after the button has read released for 1 s. High again at any stop, before anything else.
  - A wire that shorts *intermittently* looks like presses. So arming alone must not move anything: firmware enables ports only after the button has been held for 1 s **and let go** within 5 s, with a fresh reading from the panel, and only while the panel can be read.
  - No remote arming.
- **Start for the first runs: stop stays pressed while anyone is near the robot** (coordinator 2026-12-22, *circuit not drawn, firmware not written; the order is signed by audit on paper at `df8abc94`*). **Only the start button on the stop box makes the arming edge.** The power button on the robot loses that ability in the circuit, see `VALUES.md`.
  1. **At the box:** stop pressed, start pressed once and let go while stop is held. nerv must see, with both contacts open the whole time: `START` near 0 V, then 4.2 V or more on the wire (was 4.3; good at least 4.38, wrong at most 4.08, so at most 0.12 V of reading error, audit), then near 0 V again. 3.6 to 4.1 V with start let go = short to `STOP_NC`. `STOP2_NC` at 3.0 V or more with both pressed = short to `STOP2_NC` (audit). That proves the cable is plugged in.
  2. **At the robot:** power button held 1 s and let go sets the mark. Refused if stop doesn't read pressed, during the 30 s block, or with any fault.
  3. **Stop released:** from step 1 until here both contacts must read open without a break, then close together (*time from a measurement of the real button*). One alone is a fault. If latch 2 reads armed now, stop it, read it back as stopped, end the start. `ARM_HOLD` stays high until stop has read released **and** `START` low for 3 s without a break. `STOP_CLR_M` must come back in 1 to 3 s: later or **earlier** is a fault (`C11` open, audit). *Limits only after measuring over temperature,* otherwise a good board refuses. `START` high at the release is a fault. Then the light, and `ARM_HOLD` low.
  4. **Start pressed:** the latches arm at the beginning of the press. **`ARM_HOLD` goes high as soon as latch 1 reads armed (`STOP_Q`), not when `START` rises:** the edge comes 50 to 70 ms after `START`, and with `ARM_HOLD` already high it would load "stopped" (audit). Not armed within 0.2 s (*to be measured*): `ARM_HOLD` high, both latches stopped. Latch 2 follows by about 0.5 s (audit, by hand) and has its own limit, inside the 1 s. `START` must stay high for 1 s and be low again within 5 s of the press. Otherwise both latches stopped.
  5. **Beeps from here until the ports come on, at least 5 s:** precharge, `BUS_CUT` test, all tests that don't need motor ports. **Every motor port must read 0 V the whole time,** otherwise both latches stopped. The panel's last good answer is at most 0.5 s old (kore), the head's heartbeat is there.
  6. **Ports on one by one, motors not enabled. No motor is enabled before every motor on the list has answered** (brake: a brake cable may fit the loose end of a limb cable). Arm joints must read as hanging down (*limits from lymb*). Then the brake board's plug test, **only once all four limb ports are on, the brake bus is within 9 V of the pack again and the 2 to 4 ms ramp of the last port is over** (agreed with brake).
  7. **Motors enabled.** First movement at most 0.5 rad/s (*proposed*), until the first target is reached.
  - **2 minutes** after the power button was let go the mark expires. nerv counts them, and `START` must be pressed before.
  - **Anything wrong ends the start: both latches stopped, `KILL_R` read low, mark gone, back to step 1.** So do stop, a lost head, and a press on the robot after step 2 (kore).
  - **Every restart of nerv stops both latches before anything else runs,** and clears the mark. A hang must end the same way, through the watchdog.
  - **`START` high while running:** changes nothing (`Q57` reloads "armed"). Warn, no new start.
  - **What only firmware holds:** from step 4 to the end of the beeps, the ports. By then everyone is outside.
- **Required at every power-up:** both contacts must have been seen open, then closed again (a real press and release) before the first arm. Nothing else finds a jumper left on `J4`.
- **Which stop, when** (coordinator 2026-12-22):
  - **All first runs: the stop button on the support stand, on its cable** (`electronics/stop-cable`). As long as it is the only stop, **the robot stays in its support.**
  - **Press test before each use, both contacts one by one,** as part of the start routine. One press opens both, so nerv has to see each of them open and close again by its own reading. Either one missing: no arming.
  - **Walking without the support is a gate of its own.** To settle first:
    - a stop on the robot's back, a wireless stop, or both. Cam chooses then
    - a short right at a port plug, with a short battery lead, takes the whole robot down instead of one limb. Accepted only for runs in the support
- **Switching off until the 3 s hold is programmed** (coordinator 2026-12-22): lower the robot into its support, then press stop, then switch off the pack. The 3 s hold with the sit is **unwritten firmware.**
- **Read both contacts with COMP2 and a DAC step:** `STOP_R1` (PE11) and `STOP_R2` (PE9), each 47k / 33k 0.1 % = x 0.4125 of the wire. PE9 is a 3.3 V pin (4.0 V at most), so never enable a pull-up there. Correct the DAC with the processor's factory-calibrated reference. The latches never depend on these readings.

  | State (kore, calculated, +5V at most 5.1 V) | STOP_NC | STOP2_NC |
  |---|---|---|
  | Closed | 0.24-0.34 V | 2.96-3.34 V |
  | Pressed | 4.51 V or more | 0 V |
  | Loops shorted together | up to 0.94 V | up to 0.76 V |
  | Contact 2 shorted | as closed | 3.18-3.57 V: **overlaps "closed"**, only the press test finds it |
  | `R188` shorted | as closed | 3.98-4.41 V |
  | `R188` and contact 2 shorted | as closed | up to 4.82 V |
  | Pack voltage on the wire through 10k | as closed | 4.53 V or more at 36 V, 5.09 V at 48 V (audit) |

  - **Limits at the pin, for 0.2 s:** `STOP_R2` above **1.56 V** = `R188` shorted: warning while running, no new arming. Reliable only while the 5 V is above 4.72 V (audit). Above **1.90 V** = foreign voltage: arms down, controlled sit (audit 2026-12-22, was 2.12 V). It trips from 4.45 V on the wire at the earliest and for certain from 4.76 V. For a 10k leak that means a pack above 41.0 V, or 38.2 V if the fuse is open but still conducts 10k. Below that, down to 36 V, the 1.56 V warning still comes. `R188` shorted alone (4.41 V at most) can't trip it; `R188` and contact 2 shorted together can, which is the safe side. All errors added up are about 65 mV at the pin (list below); from `R188` shorted, both limits are about 80 mV away before those errors, so about 15 mV after them. If the bench shows less room, the second becomes a warning only (coordinator).
  - **What the 65 mV is made of** (ST DS13313 for the processor): DAC +/-23 steps of 4096 after factory trimming = 19 mV (Table 87); COMP offset +/-20 mV (Table 96); the reference after factory calibration (Table 17); divider resistors 0.1 % and pin leakage (Table 51). Added up, not averaged.
  - **Limits for open and closed** (*proposed*, all settings). The latches never wait for these; they only tell firmware to drop the ports as well.

    | Contact | Closed when | Open when | For |
    |---|---|---|---|
    | 1 (`STOP_NC`, `STOP_R1`) | below 1.0 V on the wire, 0.41 V at the pin | above 2.0 V, 0.83 V at the pin | 5 ms |
    | 2 (`STOP2_NC`, `STOP_R2`) | above 1.6 V, 0.66 V at the pin | below 1.2 V, 0.50 V at the pin | 5 ms |

    Between the two limits the last state stays; longer than 0.2 s there counts as open.
    **No false stop:** at the lowest healthy 5 V (4.75 V) contact 1 reads at most 0.34 V and contact 2 at least 2.96 V, so 1.66 V and 1.76 V away from "open" on the wire, against 0.16 V of reading error (65 mV at the pin). Contact 2 still reads 1.85 V with 3.0 V of supply, and at that point `U52` has already stopped both latches.
  - **Press test, in this order** (audit, kore, coordinator 2026-12-22). Both readings from the same press, with the 5 V moving less than 50 mV in between:
    1. **Pressed:** both contacts must read open. If contact 2 doesn't: "contact 2", no arming.
    2. **5 V check:** `STOP_R1` while pressed is the 5 V itself. Below **1.77 V** (4.3 V on the wire): "5 V too low", no arming. It refuses for certain below 4.25 V and never above about 4.7 V.
    3. **Only then the ratio:** `STOP_R2` closed divided by `STOP_R1` pressed. Above **0.77**: "`R188` shorted", no arming. Healthy at most 0.71, `R188` shorted 0.845 or more, both before reading errors. Works at any 5 V above 4.25 V.
  - **What of the 65 mV can differ between the two readings:** about 13 mV each, 26 mV together, against the 40 mV allowed. DAC non-linearity 4 + 2 steps, one DAC step, pin leakage 250 nA into 19.4k (Table 51), divider 0.1 %. Shared: reference, DAC offset and gain, comparator offset. Even if the comparator's whole 20 mV differed between the two readings, that is 13 + 20 = 33 mV, still under 40 mV (audit). **Void if the two readings ever use different comparators or DACs.**
  - **5 V while running, no new parts:** `STOP_R2` closed follows the converter's 5 V. More than 10 % below its value right after the press test, for 1 s: warning and controlled sit. A worn contact gives the same warning. The button still works.
  - Refuse to arm unless both read closed.
- **Press test** (coordinator, audit 2026-12-22): before every start, after every plugging in of the stop cable, and after 4 hours switched on. Unplugging looks like a press to nerv, so the test also needs `START` to go high while stop is pressed. Motors off, person holds the button until the panel says which contacts opened. Warn from 3.5 hours: two beeps every 5 minutes, then "Sitting soon" for the last 5 minutes. At 4 hours a controlled sit, or hold and call for help if the feet aren't side by side. **A shorted contact isn't noticed until the next press test.**
- **Pack silent on CAN for 300 ms** (6 missed messages at one every 50 ms; *proposed* 2026-12-22, was 1 s; a counter that stands still counts as missed; no checksum of its own, CAN's is enough). hart's pack cuts off 20 to 24 s after its last message when its processor hangs, only while driving (2026-12-22). The sit takes about 6 to 10 s, with arms that have to come down first about 14 s (lymb). Start after 300 ms and don't wait for a late message. **Report "sit not finished" after 15 s,** not 30. Controlled sit, no new arming. The pack stays on. Shorter gaps are only logged. Counts only after its first valid message; before that nerv doesn't arm.
- **As soon as either contact reads open, `KILL_R` reads low or `VBUS48` falls,** drop `HS_INP`, `HS_INP_G` and every port enable, and stay off until a complete new arming (**required after every stop,** coordinator 2026-12-22). **Why `KILL_R`** (audit): if contact 2 alone opens briefly within 0.39 s after a press, latch 2 stops and its delayed edge arms it again.
- **`STOP_T1`/`STOP_T2` stay inputs except during the self-test.** With a shorted diode, a wrong level there would hold one contact closed.
- **Self-test at every start, before ports may enable.** Arming takes a press, so the test uses the presses a start needs anyway:
  1. First press with `STOP_T2` held **low**: only `U4` arms. `STOP_Q` must read high and `KILL_R` low (proves `U48` stopped and `Q52` conducting).
     - **Then `ARM_HOLD` high for 1 ms:** `ARM_D_M` must read high. Low = `Q57` shorted, no arming.
  2. `STOP_T1` **high** for 4 ms, then back to input: `STOP_Q` must fall. **Then wait until `STOP_CLR_M` reads high,** 3 s at most, otherwise no arming: `Q7` stays on for up to about 17 ms and partly empties `C11`, which can take about 1.4 s to refill (audit).
     - **First a 20 us pulse** must not trip latch 1. If it does, the filter is missing: warning, no block.
     - **Time from `STOP_T1` high to `STOP_Q` falling** (`PC8`, timer capture), compared with this board's own first value, taken on the bench with both capacitors measured and never overwritten. Correct for temperature: about -3.4 mV per C at `Q7`; `U42` sits by the battery plug, so only compare at a cold start. **From 1.3 times the first value: "filter on contact 1 damaged", a warning, never a block.** It finds many shorted capacitors, not all.
  3. Second press with `ARM_HOLD` low and both test pins as inputs: `KILL_R` must read high. Both latches are armed.
     - **Then `ARM_HOLD` high, and leave it high:** `ARM_D_M` must stay low. High = the button would stop a running robot: no arming.
  4. At every normal shutdown, ports already off: hold `STOP_T1` high for 4 ms. `STOP_Q` must fall and `KILL_R` read low with `U48` still armed (proves `Q6`). Store a failure in flash and refuse the next arm.
- **Press test:** read `STOP_Q` no earlier than 10 ms after the press.
- **Loose stop plug:** count each time contact 1 goes above 2.0 V on the wire and back without a stop. *Proposed:* from three in a minute, "stop button plug loose" on the panel and no new arming until a person confirms. `C209` hides openings under about 0.25 ms.
- **What the self-test misses:** the button and its cable (the press finds those), and `D9`, `D82` or `D83` open, because each has a parallel path. Those are bench tests.
- **The MCU can't set or clear a latch through `STOP_CLR_M`:** it's a readback behind 470k.
- **Power button while the robot is on** (kore, rose; *proposed*):
  - **Short press, under 3 s:** nothing, only logged. Light steady yellow and one beep per second while held; back to what it was when released (kore). The panel has no text; the words are printed next to the button.
  - **The hardware ignores it too** (coordinator 2026-12-22; *not signed by audit, not tested*). Until now a press with the pack side above 51.8 V, a brake fault or `ARM_HOLD` high stopped the robot at once and it dropped. Now `Q57` and `D113` hold latch 1's input at "allowed" while **both** latches are armed. With either one stopped, all three conditions count again. The stop button works on another input of the latch and isn't touched. **Until audit has signed and the bench has shown it, the panel's warning stays and the robot runs only under the overhead support.**
    - **Why it matters:** `U38` measures ahead of the input diode (`VIN_F`). That's at most 50.4 V while running, but after a sudden drop in current it can pass 51.18 V for up to a few milliseconds (about 56 V, estimated).
    - **Latch 1 sees a press before latch 2,** by at least 17 ms (`C222`, audit). A press that should arm must last **0.4 s** (0.39 s at worst): put that in the manual.
  - **Held for 3 s:** switch off. Feet side by side, controlled sit, "sit finished", motors off, then the head shuts itself down. At 3 s the light blinks yellow as for "Sitting soon", with one longer beep, then slow beeps. Letting go before 3 s cancels it.
  - **Not able to sit** (feet not side by side, fallen): hold and call for help, never a power cut.
  - **No hard cut after 10 s.** Whoever needs the power off at once uses the stop button. nerv itself stays on until the pack is unplugged or switched off.
- **Backup timer (about 60 s, `R172`):** starts when the head asks for a stop or goes silent on `ESTOP`. It then cuts ports 1-4, 6 and 7 whatever the firmware does. It listens to the `ESTOP` wire, not to the CAN pair: with only the data line open it starts when the head shuts down. *Proposed* (nogn): the panel's warning "support the robot" starts at once when the head goes silent or a sit isn't finished after 30 s. Warn with sound and light for the last 20 s: nerv has no room for a sounder, so it goes on the panel (`J5`). If head and panel are both gone there is **no audible warning**: to be solved before walking without the support. Test it at start: armed, ports off, `STOP_Q` must fall by itself.
- **Watchdog:** toggle `WD_KICK` from the control loop, never from a free-running timer output. After a trip its output stays low 140-280 ms, and the first kick must come within 71 ms of release or the board resets forever.
- **Too much current on a port** (coordinator 2026-12-22), three layers. (1) rose's controller acts first, at 5 A averaged over 10 s on the left arm. (2) nerv is the backstop at 10 A averaged over 10 s: command that port's motors to stop moving, go slowly to the stored low-torque pose, tell the head. Never RobStride's stop frame, which lets the arm fall. Lower the limits only if the current stays too high. If the arm doesn't move, hold and report. Still too high after a short fixed time, or a motor doesn't follow: port off. (3) The port breaker never waits for either.
- **Mini arm low-torque pose** (lymb, calculated): J1 0, J2 -20 (outward), J3 0, J4 0 degrees. In the squat J2 -45 instead, never -20: the hand would touch the floor.
- **Order blocker:** the stop path isn't approved until the audit has reread it and the bench test below has passed.

## 5 V faults (calculated 2026-12-22, audit has not signed it)
| Fault | What happens | Robot |
|---|---|---|
| `U5` shorted from VIN to SW | `U58` opens. Peak behind it about 5.3 V, see below. `D86` holds the converter side at 18-20 V until `F3` opens | stops |
| `U5` loses its feedback | `U58` opens. `D107` and `Q56` switch `U5` off above 7-8 V, so `D86` stays cool. `F3` stays closed | stops |
| `U5`, `F3` or `U58` stop giving 5 V | Contact 2 is fed from `+5V_BK`, ahead of the USB changeover: it reads open and latch 2 stops, with or without a USB cable. Without USB the logic dies too and `U52` stops both | stops |
| The same, **USB plugged in** | `U28` changes to USB, so the logic stays alive and can say what happened. Only latch 2 is stopped; that is enough to cut the breaker and ports 1-4, 6 and 7. Port 5 stays under firmware control | stops |
| +5V shorted behind `U28` | `U28` or `U58` limits, +3V3 falls, `U52` stops both | stops |
| **+3V3 lost or shorted, +5V stays** | Processor dead, ports off. `U52` sets both latches; the input breaker may stay closed for a moment, the E-stop still works. Latch 2 can't arm itself: its data input hangs on +3V3 (`R311`, `R312`) | stops |
| `U6` shorted **or `R26` open**, 5 V on the 3.3 V rail | Processor, latch 1, the tilt sensor `U26` and the Ethernet chip `U21` may be destroyed; the stop needs none of them (audit accepted both faults for this board, 2026-12-22). **The board is scrap afterwards, not repaired.** `U60`'s cut-off is tested on the bench before the first powered run with motors **and at every service, every 100 h or 6 months** (steps: "Voltage watch" in the bench tests). STOP still works in this fault through contact 2 and latch 2. **Next board:** `U60` sees the rail above about 3.7 V and stops latch 2 within about 1 ms, from latch 2's own supply `U54` (audit, on paper). Boards up to now have no `U60`: they run until the button is pressed, or the watchdog acts | stops (next board) |
| Latch 2's supply lost or shorted | `R187` turns `Q52` on | stops |

- **Peak behind `U58` with `U5` shorted: 5.61 V at worst,** if the fast current trip does nothing and only the over-voltage input acts. With the fast trip at most 5.33 V. Calculated by audit from Samsung's curves (`nerv-5v-samsung.ts`): 5 x 22 uF ahead of `U58`, 4 x 100 uF behind it, `R316` 50 mohm, pack 54.8 V, coil saturated down to 1 uH, the worse of -11 and 85 C, lowest tolerance, 10 % ageing assumed. With hardly any ripple on the capacitors, the strictest reading of the curves, it is 5.71 V. **Assumed, not from the sheet:** both reaction times at twice TI's typical value (2.4 and 1 us), because TI gives no maximum. multisim's own model agrees within about 0.1 V. **Accepted by the coordinator only together with bench test 15.**
- **`R316`:** Vishay `WSL1206R0500FEA`, 50 mohm 1 %, 0.25 W (Vishay 30100). Lasting load 0.05 W at 1 A and 0.2 W at 2 A. In the cut-off it takes up to about 40 A for 3 us, some 0.1 to 0.2 mJ. Calculated for a metal strip of about 1 mg, that warms it by less than 1 C. Vishay's sheet has no pulse numbers and points to an online tool, so **this is a calculation, not the maker's curve.**
- **Highest allowed voltage of every chip on these rails** (makers' absolute maximum): on `+5V_BK` `U28` TPS2116 6 V. On `+5V` `U6` TLV62569 6 V, `U29`/`U31` TCAN1044AV 6 V, the MCP2562FD transceivers 7 V, `U30` TCAN1042HGV 7 V, `U37` REF3325 7.5 V, `U38` TLV3202 7 V, `U56` TPS2553 7 V. Capacitors 10 V or more. `PANEL_5V` follows `+5V`, so **every part on kore's panel must take 6 V too.**
- **Start-up** (calculated for the smallest limits and the largest capacitors; `U5` delivers at least 1.04 A at 295 kHz; steps 1 to 2 were calculated with 0.95 A):
  1. `U5` fills 132 uF ahead of `U58` in at least 1.75 ms: 0.4 A. Nothing else is connected yet.
  2. `U58` raises `+5V_BK` at 0.07 to 0.38 V/ms (`C208` 10 nF; TI: 2000 / pF, spread as its current of 0.81-3.82 uA). 480 uF take at most 0.18 A. `U28` keeps every load off until 4.0 to 4.6 V. `U58` gets at most 0.9 W, falling to nothing, and about 6 mJ in all. Even lasting, that would be under 70 C of warming at TI's 74.5 C/W; it shuts itself off at 154 C.
  3. `U28` then switches `+5V` on: capacitors 0.09 A, 3.3 V side about 0.4 A, still 0.18 A for the ramp: about 0.7 A. With the planned 22 uF more on the 3.3 V it's about 0.77 A (`U6` ramps in 0.8 ms, TI typical, no limits given; audit). **The panel (up to 0.37 A; `U56` may pass 0.52 A for about 1.2 ms while kore's capacitors charge: now 33 + 22 + 2 x 22 uF, 109 uF at most; calculated with 120) waits** for at least 18 ms (`R317`, `C215`). The fastest ramp is over in 4 ms. The slowest takes about 18 ms, but then the capacitors need only 0.03 A. The sum with 0.52 A is then 0.95 A, against at least 1.04 A at 295 kHz. Without the delay it would be about 1.1 A or more.
  4. Everything on: 0.82 A of at least 1.04 A, table below. Firmware raises its clock and wakes the CAN chips only 100 ms after its own start.
  - **No bouncing:** when `U28` connects, `R316` drops at most about 5 mV during the 1.7 ms soft start, while the ramp gains at least 110 mV. TI gives no hysteresis for `U28`, so watch it on the bench.
  - **No latch can arm:** `U59` holds both STOP latches for at least 120 ms after latch 2's supply is good, and starts again after every dip. After that, arming still needs a new button press.
- **Lowest 5 V** at 1 A with every part at its worst: 4.81 V at `+5V_BK` (contact 2's feed, `R188`), 4.75 V at `+5V` (contact 1's feed, `R90`), about 10 mV less with copper (estimated). The stop itself works far below that; the CAN chips need 4.5 V.
- **5 V budget** (coordinator 2026-12-22: at least 20 % reserve): the converter delivers at least **1.04 A** (`R22` 42.2k = 295 kHz, coil 20 % low). Load with the makers' highest values, at 400 MHz:

  | Load on 5 V | A | Source |
  |---|---|---|
  | Panel, both fans at full speed | 0.27 | kore, calculated (0.37 while they start) |
  | Processor at 400 MHz, all peripherals on, 85 °C | 0.17 | ST DS13313 table 20: 230 mA at 3.3 V |
  | `U21` Ethernet | 0.07 | TI: 63 + 23 mA at 3.3 V |
  | Three `MCP2518FD` | 0.05 | Microchip: 20 mA each |
  | Six CAN transceivers, buses dominant 40 % of the time (assumed) | 0.21 | TI, Microchip: 70 to 80 mA dominant, up to 10 mA recessive |
  | Rest of the 3.3 V side | 0.05 | estimated |
  | **Total** | **0.82** | reserve 27 % |

  The 3.3 V converter is counted with 88 % efficiency (assumed). Test 21 measures it. A HAT on `J7` gets nothing until then.
- **Processor clock: 400 MHz at most (VOS1), from power-up on.** After a reset it runs at 64 MHz by itself; no code, bootloader included, may set more than 400. **Requirement:** once the firmware exists, show with worst-case times that the control loops, CAN and the safety checks have time to spare at 400 MHz.
- **Noise at 295 kHz:** compare the current and stop readings with the converter at light and full load before relying on their limits.
- **Hidden faults: nothing notices them.** `U58` shorted, `R293` shorted or `R292` open: the cut-off is gone and the robot runs as before. The processor can't test it, because the test switches the processor off. **A person checks it:** robot disarmed, bridge `TP1` to `TP2`; every light on 5 V must go out. *Proposed:* at first power-up, every 3 months, and after any 5 V fault. **Afterwards 5 V usually stays off until the pack is disconnected and connected again** (audit): the OVLO input lets go at 4.82 to 5.00 V, and `U5` makes 4.91 to 5.07 V. Same after a short overvoltage, and for `U64` with `TP5`. That's safe and stays so.
- **`U37` shorted from input to output** (audit, `CONVERTER_FAULTS.md`): `HV_REF` goes from 2.5 to 5 V. The arming lock above 51.8 V and port 5's cut-off at 54.8 V are gone, and **nothing notices it today.** Next board (*proposed, not drawn*): the readback chip for the charger inputs becomes one with measuring inputs (like `U65`) and also reads `HV_REF` through a divider, at start **and while running** (coordinator). Off at start: no arming. Off while running: report it, no re-arming. The window follows from the tolerances, including the 3.3 V's (audit: 2.45 to 2.55 V would be too tight). An open divider or a dead chip counts as "off". audit accepts the 3.3 V as the comparison. The processor and `U65` have no free input. About 7 mm² more. For the boards up to now: a person measures `HV_REF` at first power-up and at every 5 V test.
- `F3` is Bel `0685F1250` (C1F, 1.25 A, 63 V DC, breaks 50 A at 63 V DC, melts at 0.023 A2s). With `R200` and the fuse's own 0.21 ohm the fault stays near 35-42 A. Charging `C12` and `C186` takes at most 0.004 A2s.
- After a trip, +5V returns only once the converter side has fallen below 4.8 V: switch the pack off and on.
- **USB power present (`USB_SEEN`, PC7, high): refuse to arm and say why. Plugged in while running: warning and controlled sit** (coordinator 2026-12-22). 10k / 15k from the USB plug, 2.6-3.3 V. High for 50 ms counts; it also sees a charger that never talks.
- The Ethernet chip's interrupt line gave up its pin for this: read its state over MDIO.

### Each supply alone, dying and coming back
| Supply | Dies | Comes back |
|---|---|---|
| +3V3 | `U52` stops both latches from 2.93 V down to about 1 V. The processor's own brown-out reset has to be set to its highest level. **Not covered: 5 V sagging to between about 3.5 and 4.5 V.** The 3.3 V still holds, but the CAN chips aren't guaranteed, and only the motors' own timeout stops them (nerv 2026-12-23, asked by audit). Latch 2's data input falls with +3V3, so the false arm edge from the button line stops it too | `U52` holds both stopped for at least 140 ms; the button line rises, which is not an arm edge |
| Latch 2's supply | `U59` stops both; without supply `R187` turns `Q52` on. On a hard short `U59` may be too slow for latch 1, `Q52` still cuts | `U59` holds both stopped for at least 140 ms, whatever state `U48` wakes in |
| `+5V_BK`, no USB | +3V3 follows: as +3V3 | as +3V3 |
| `+5V_BK`, USB in | Latch 2 stops. **Latch 1 stays armed** | Latch 2 stays stopped until a new press. A press can't arm while firmware refuses because of USB |
| Pack | everything | as all of the above |

### Can a port come up without a person arming it?
For audit. Read from the circuit 2026-12-22, **nothing tested. As drawn the answer is yes, in five rows.** Ports 1-4, 6 and 7 only; port 5 is meant to stay on. "Off" needs one of: latch 1 stopped (`Q6`), latch 2 stopped (`Q52`), both through `STOP_KILL` and a diode per port. Each latch also opens the input breaker. Both only arm on a fresh press.

**Four additions, *proposed*** (audit 2026-12-22, by reading: (a) and (b) yes on paper; without (d) not enough):
- **(a) `U35`'s outputs open = both latches stop.** One transistor from `PORT_OEN` to `STOP_BOTH`, about 10 us of filter at its gate: `PORT_OEN` gives a short spike each time the hold starts, and latch 1 would trip on it.
- **(b) The watchdog stops latch 2 as well.** One diode from `WD_OUT` to `STOP2_CLR`, a 100 V type like `D88` and `D93`, because it joins two supplies. `WD_OUT` then also has to empty `C185`; its low level under that load isn't checked, the STWD100 sheet is missing (audit). Today only `D75` to latch 1.
- **(c) The shared trip cell** (`VALUES.md`, "Ports"). With (a) it no longer has to stop the latches itself.
- **(d) Motor bus gone = both latches stop.** A comparator watches `VBUS48` at about 20 V. When it falls below, one short pulse on `STOP_BOTH`. Only the falling edge counts, so an empty bus before arming blocks nothing. About 11 small parts. In running nothing is lost by it: without the bus the legs have no power anyway.
  - **Requirement (coordinator): "A short at one leg must not drop the whole robot."** (d) only passes once multisim has shown that a dead short at any single port, at the lowest and the highest pack voltage, trips that port and neither of the two latches.
  - **Starting values, *proposed*:** falling 22 V, rising 25 V, so the output edge is fast however slowly the bus falls. Filter about 10 us. By hand the bus takes 20 to 60 us from there to 3 V, a port short should be over in a few.
  - **All delays count, not only the filter** (audit). By estimate, no comparator chosen: comparator 1 to 5 us, filter 10, emptying `C185` through its diode 2 to 10, latch under 1. **13 to 26 us together, against 20 us in the worst case: not enough. Goal (audit): the slowest sum is at most half the fastest collapse, so 10 us.** First a shorter filter and a faster emptying of `C185`, then the threshold as high as a single port short allows. `C11` doesn't add to it: its 470 ohm sits between it and the latch.
  - **For multisim** (audit): longest dip in a port short against the fastest collapse of the bus down to 3.1 V, where the port chips forget. If they overlap, raise the threshold: a dip that stays above 3.1 V does no harm. **Also true today: does the tripped port's own chip keep its trip when the short pulls its supply below 2.65 V?** If not, it comes back into the short.
  - **multisim, 2026-12-22 (rose `e93babae`, predicted): as drawn no pair of threshold and filter works.** Longest dip from a port short 8.2 us below 22 V, fastest collapse from there to 3.1 V only 5.2 us. **Way out: every port chip gets its own supply filter, 100 ohm and 1 uF** (`VALUES.md`, "Ports"). With 0.5 uF left the chips outlive the bus by at least 120 us. **OPEN AGAIN (audit 2026-12-22), and the condition isn't met:** with the real clamps a dead short pulls the bus to -14 V and a port's `CS-` to -24 V for 1.5 us (multisim, rose `ab1a61e8`, predicted), and the port chips' sense pins allow -1 V. Needs a measurement, `VALUES.md`, "Below ground". **The values stay as the plan: falling 22 V, filter 20 us, all delays together at most 36 us.** They replace the 10 us above. **Condition: the supply filters are fitted, and the 120 us are shown with the real comparator.** Without the filters this row isn't met. Not run: this comparator with its real parts.
  - **Pulse:** long enough to empty `C11` through 470 ohm and `C185`, coldest and with the largest values.

| Event | What holds the ports off | As drawn | With a, b, c, d |
|---|---|---|---|
| Pack connected | `U52` and `U59` hold both latches stopped, then a press is needed | off | off |
| 3.3 V dips or fails | `U52` stops both from 2.93 V; `U60` stops latch 2 on its own supply | off | off |
| 5 V dips, no USB | as 3.3 V | off | off |
| 5 V dips, USB in | latch 2 | off | off |
| Latch 2's supply dips | `U59` stops both, or `R187` and `Q52` | off | off |
| Watchdog restarts the processor | `D75` stops latch 1 | off | off, both latches |
| **Program restarts itself, longer than the 0.2 s hold** | **only the program** | **FAILS** | off (a) |
| Program restarts itself within the hold | ports never went off. The program may switch them off, not on | program | program |
| **A port has tripped, program takes its enable low and high** | **only the program** | **FAILS** | off (c) |
| **After a trip the pack sags below about 27 V and recovers, 3.3 V stays** (audit): the bus collapses, the port chips forget the trip, the breaker closes again by itself | **nothing** | **FAILS** | off (d) |
| **After a trip the program pulses `BUS_CUT`** (audit): the same | **nothing** | **FAILS** | off (d) |

| One failed part | Together with | What still holds | As drawn | With a, b, c, d |
|---|---|---|---|---|
| **`U4` stuck at "armed", or `D75` open** | watchdog restart | latch 2 through (b) | **FAILS** | off |
| `U48` stuck at "armed" | any row above except 5 V with USB | latch 1 | off | off |
| `Q6` open | latch 1 stops alone | `D83` keeps the breaker open, no supply at the ports | off | off |
| `Q52` open | latch 2 stops alone | `D82` opens the breaker, no supply at the ports | off | off |
| `D11`-`D14`, `D16`, `D17` open | latch stops | the breaker | off | off |
| `R307` and its twins (22k) open | program restarts itself | latches through (a), `D11` pulls the enable down | fails | off |
| `U35` output stuck high | trip | the enable never falls, so the port chip stays latched | off | off |
| `U52` dead | 3.3 V dips | `U60` stops latch 2 | off | off |
| `U59` dead | power-up | `U52` stops latch 1 | off | off |
| Port switch or port chip shorted | - | the breaker; found by the test of each port at start | off | off |
| `Q2` or `Q3` shorted | - | each port's own switch | off | off |
| Start button stuck | - | a latch needs an edge, not a level | off | off |
| (a) open | program restarts itself | **only the program.** Test **at every shutdown,** ports off, both latches still armed: let the hold run out, both latches must stop, each read by itself (audit: `STOP_CLR_M` shows only latch 1, an open `D93` would stay hidden). At the start both are stopped anyway, so a test there shows nothing. Not passed: stored, no next arming | - | tested |
| `U41` stuck low | program restarts itself | the same: the hold never ends. Found by measuring the hold time at every start | fails | tested |
| (c) stuck at "clear" | trip | **only the program.** Test at every start, latches stopped: the processor pulls the shared fault line low, then changes one enable. It must not come through `U35`, read back at its output (one more input needed). Release the line: now it must come through. **At every shutdown,** ports off, latches still armed: a short pulse on the fault line, the enable must stay frozen until the latches stop. That tests the memory itself | - | tested, *proposed* |
| (d) dead | trip, then bus gone | **nothing.** At every shutdown: open the breaker with `BUS_CUT`, both latches must stop | - | tested, *proposed* |

**A shorted `Q1` isn't found by anything today.** Head and panel rely on it.
- **Next board, *proposed*:** `U1` has an input for exactly this (OFF, pin 3, today on its ground). Pulled high for a moment before arming, `Q1` switches off and the current goes through its body diode: `VIN` must drop about 0.5 V below `VIN_F`. No drop = shorted, no arming. It also finds one of two parallel ones. Needs a level shift, because `U1`'s ground moves in a spike, and both voltages read to about 0.1 V.
- **Until then a person measures it: a required step before every powered test,** see "Required before every powered test" below.

**The "tested" mark** (audit): erased at every arming, written again only after a complete, passed shutdown test. That test runs at every disarming, not only at switching off. No mark at the start, for example after a power cut, a crash or a watchdog restart: the test runs once before arming and needs an extra press of the start button. With all this every row closes on paper (audit). One cell per port stays an option until (d) is drawn with values and simulated.

**An enable already high at arming: refuse.**

**Not covered:** a wrong program that switches a port off and on again while a person has armed it and nothing has tripped.

## Robot frame (coordinator 2026-12-22)
The metal frame is tied to pack minus **only on nerv**: 1.41 Mohm to minus, 0.94 Mohm to 3.3 V, and 2 x 22 nF 1 kV in series for static. `H1` and `H2` touch the frame through their screws, `H3` and `H4` are insulated. Washers 6 mm at most.
- **Read `FRAME_X` (PB2, COMP1):** normal 0.66 V (frame at about 2.0 V). Frame on minus, or a screw contact missing: near 0 V. Frame on 48 V: 3.3 V or more. *Proposed* limits 0.45 and 1.0 V, for 0.2 s.
- **This reading is a safety duty** (coordinator 2026-12-22). A first frame fault does no harm, but only because it is noticed, blocks arming and ends operation. A second one can put the pack across the frame and the neck strip's thin trace.
- **Test the reading at every start,** before arming: pull-up on PB2 must read above 1.0 V, pull-down below 0.45 V, both off again 0.45-1.0 V. Wait 50 ms after each change. Failed or stuck: no arming.
- The bonding wire between insulated frame parts is **1 mm2 or more**, wherever a wire does it.
- **Not normal:** no arming, and say why. While running: warn, controlled sit, no new arming.
- A person touching the frame while one tie resistor is shorted gets at most 0.13 mA. **If a 48 V wire touches the frame, the frame is at pack voltage and the tie doesn't limit that current.**
- **Hidden ties, one owner each:** motor housings (**nerv, bench**; the RS00, RS02, RS03, RS05 and EL05 manuals don't say), USB-C shell `J3` and the klik HAT's holes (nerv), Ethernet, camera, speaker and compute module (nogn), stop cable shield and panel (kore), pack case (hart), neck parts (gryp). The frame plan isn't finished until every motor type has been measured.

## Panel (kore)
- **Blowers off when a cell vents** (rose, hart, coordinator; *proposed*): when the pack reports a cell or heat fault, or its messages have been missing for 1 s, nerv sets both blowers to 0 over I2C, by itself, without the head. The robot sits as for a silent pack. This beats "full speed when the head is silent". **Limits:** it is firmware. If nerv or the I2C bus is dead, the fan chip's watchdog runs the blowers at full speed. In hardware it would take a 48 V switch for the second board on nerv, which would also darken the panel: not drawn, for the coordinator to decide.
- **Air at nerv's edge** (rose; next board, not drawn): second TMP102, away from the hot parts. *Proposed:* warning and no new walk from 52 °C, controlled sit from 55 °C. No reading counts as too hot.
- **I2C behind `U57`** (kore's `electronics/panel/PLAN.md`, "What nerv reads and writes", rose#231 `d5fd042a`): `0x20` button, lights, blower switches, gas latch, `0x2F` fan chip, **measuring chip `0x49`, not `0x48`** (changed by kore in `5ddea861`). `0x48` is taken by nerv's own plug temperature sensor `U42`, and `U57` joins both sides into one bus. The second air sensor on nerv's next board gets `0x4A` (address pin to SDA). Read at least every 0.5 s.
  - **Order at every start and after every reset of the panel's chip: first the output values, then the directions.** Its outputs start as 1. Directions first would switch both blowers off (P05, P06). Read the values back before the directions are written.
  - **Gas needs two ports: P07 high and P15 low** (kore `5ddea861`), so neither a reset nor one wrong write sets the latch, which only unplugging the pack clears. Set: P07 high, wait 5 ms, P15 low, read P10. **Always otherwise: P15 high, P07 low.** At the start the very first write is output register 0 with P07 low, then register 1 with P15 high, then read back, then the directions (audit).
  - **After about 1 s without clocks the panel's chip is held in reset and doesn't answer the first message** (kore, audit). Repeat it once; that alone isn't "panel lost". The same at every start.
  - **Read the directions back in every round.** Not as written = the chip was reset: write everything again.
  - **A round only counts if the contents are right, not because something acknowledged** (nerv, kore 2026-12-23): directions as written, P13/P14 as agreed, panel's 3.3 V between 3.0 and 3.6 V. A dead panel holds the wires low or in between, a low line looks like an acknowledge, and then every byte reads 0. All zeros and all ones both fail this.
  - **The panel's 1 s timer doesn't notice a stuck panel program.** It runs on the clock wire, and nerv's own chips (`U3`, `U27`, `U42`, `U65`, next board two more) keep that moving. `U57` also sends up to 16 clocks by itself when the bus hangs. **So the control loop itself (accepted by audit 2026-12-22) watches the age of the last complete panel round. Older than 0.5 s = "panel lost",** and the robot sits. **Not through the watchdog** (nerv's first version, wrong): that takes the legs' power, and a standing robot falls. If the control loop hangs too, the watchdog acts 71 to 142 ms after the last kick, as for any hang. During that sit **don't count on the fan chip going to full speed after 4 s** (kore): by its sheet other traffic on the bus may reset its watchdog too. At worst the blowers keep their last speed. *Bench, on kore's list.*
  - **Which panel:** P13 low and P14 high = gas block, P13 high and P14 low = none, anything else = no arming. P16 and P17: outputs, low. P15: output, high, see "Gas".
- **Panel's own 5 V converter** (next board): dead, shorted or missing, the stop button still stops and the robot still sits. The warning light may be off then, but nerv must report it.
- **Panel lost: last complete round older than 0.5 s** (one missed answer alone isn't it). At once arms down, no new movements, warning, **and the controlled sit starts right away** (*proposed by kore and nerv 2026-12-23, replaces "2 s, then 10 s"; audit reads it*). The reason is stored.
  - **The reason also has to show on the computer at the stop box** (audit, through kore: the brake board may have burned). ***Not planned until now, and not built.*** *Proposed:* nerv sends "panel lost" on port 5's CAN to the head, the head passes it on by radio. **Those wires run through the opening in the brake board, so the same fire can cut them.** So the computer also has to warn by itself when nothing has arrived for 1 s: "no contact, support the robot". Silence is the only sign that always gets through.
- **Two blowers on the panel** (coordinator; rose, kore, gryp 2026-12-22, *proposed*; needs more 5 V than today's board gives):
  - **Lost** = below half its set speed for 5 s.
  - **One lost:** the other to full speed, arms down, warning, no new walking, feet side by side, sit within 1 minute, sooner at a temperature limit.
  - **Both lost:** arms down, sit 10 s later.
  - **After "sit finished":** leg motors off. If the sit isn't finished they stay powered. Two minutes later port 6 off: first the head to the middle and level, slowly, 10 s at most. Off at once if a neck motor is limp or only holds, a reading is missing, the head is silent or something blocks.
  - **Head silent:** nerv commands full speed itself.
- **Tilt motor of the neck** at 80 °C with the head still, 85 °C while it moves: arms down. A missing reading counts as hot.
- **After any gap in the answers, however short:** write all settings again (lights, fan, temperature chip) and read them back. The chips may have restarted.
- **Fan chip watchdog:** switch on its continuous mode at every start and after every gap; it is off after power-up. Then the fan runs at full speed if nerv goes silent. **Order: continuous mode first, then the speed.** The chip also has a watchdog of its own right after power-up: nobody sets a speed for 4 s = full speed (Microchip DS20006532A, 4.11.1). Writing a speed ends that one for good, so a nerv that dies between the two steps would leave the fan at whatever it had.
- **First robot: one blower, on nerv's 5 V** (kore's way 1, coordinator's working plan until the heated box has passed, 2026-12-23). Where this text says "both blowers", it means the one, and one dead counts as both dead. Always at full speed. *Proposed:* its plug, limiter and speed signal on nerv.
- **No power to the legs until both blowers report speed** (rose, kore, coordinator 2026-12-22; **a requirement, not written yet**). Before arming, and in this order:
  1. The panel answers, its settings are written and read back, the last good answer is at most 0.5 s old.
  2. Both blowers have run at half their set speed or more for 5 s.
  3. nerv changes the set speed once, and both readings follow. That catches a reading that is stuck.
  - One missing: no arming, and say which blower. **There is no way round it in the robot.** A bench test without a panel needs its own bench program.
  - It is firmware. **nerv dead from the moment of switching on:** every port enable has a pull-down and arming needs `ARM_HOLD` and enables from the program, so ports 1-7 stay off (read from the circuit, not tested). That doesn't cover a shorted port transistor.
- **Panel's 3.3 V:** read it every round on the third input of the measuring chip. Below 3.0 V or above 3.6 V counts as panel lost.
- Never add a pull-up to 5 V on the panel's side of `U57`.
- **Temperatures** (rose, provisional; all four are settings): neck air 45 C arms down, 48 C sit; **neck plate 55 C for one minute = arms down and warning, 60 C = sit** (hart's limits, 2026-12-22; they replace 65/70 and 60/63). **As read: 53.7 and 58.7 C,** because that sensor can read up to 1.3 C too low (kore, calculated). The robot has to be down before 65 C. False warnings are possible, the heated-box test decides. Sit 10 s after the limit. Use the ratio to the third input. A missing or shorted sensor counts as too hot.
  - **The plate's sensor stays on the panel** (nerv 2026-12-22). nerv reads it straight over I2C, without the head, so it works with the head silent. If the panel is lost, the robot sits anyway. The sensor stays on the plate even if the supply's module moves.
  - **Broken or shorted plate sensor** (rose, hart 2026-12-22, `battery/HEAD_LFP.md` 6b on #221). **No cell in the head:** arms down, warning, no new walk, no new arming; sit after 15 minutes at the latest (hart's guess), and at once if a blower or another chest sensor is bad too. **With a cell in the head, or if nerv can't tell for certain:** counts as too hot, with a sit.

- **Panel's blowers** (kore, next board): after three failed restarts of one, switch that one off for good until the next start, and say so. **The same when both are lost: both off, panel stays on** (kore 2026-12-22), and the sit starts 10 s later as above. The fan chip's watchdog must not start them again: keep serving it.
- **Panel's 5 V** comes from its own converter on the next board. If it fails, treat the panel as lost; the board's own 5 V stays. **The sit starts after the three missed answers, at the latest 2 s after the last good one** (coordinator), **and never waits for a temperature** (audit): without blowers the breaker heads for the 95 °C stop, and then the robot drops.

### Pack switches off within a minute
Announced by the pack (hart). Panel: red, slow blink, **four quick beeps every 3 s,** then the last 20 s as they are (kore, nerv 2026-12-22). One beep per second was taken: button held while running.

### When does port 6 lose its voltage?
Asked by hart for a lock of the head's nod (`battery/HEAD_LFP.md` 6b). Read from the circuit and calculated, **nothing measured, the motors' capacitance is unknown.**

| Case | Port 6 goes off |
|---|---|
| Stop button, or a stop latch for any reason | at once, in hardware (hung processor: after 71 to 142 ms) |
| Head stop, or its line open | at once, in hardware |
| Head taken off, seat open | within about 5 ms, in hardware |
| Overload or short | overload after about 0.22 s, a short at once |
| Planned head swap | by the program, before the head is released |
| **Controlled sit, also after a fault** | **stays on, on purpose:** during the whole sit and up to 2 minutes after. Unless the head has stopped it, see above, or "nod locked" is missing 1 s after the sit began |
| **Power button held 3 s** | off right after "motors off" (hart agrees), by the program. nerv itself stays on |
| Pack unplugged or off | falls with the bus, off below 26 to 28 V |
| Both port transistors shorted | **never,** until the main breaker opens |

- **How fast it falls after that:** only about 32k empty the motors' capacitors. From 54.8 V with 100 uF (assumed): 3.3 s to 20 V, 5.5 s to 10 V. With 300 uF three times as long. The motors' own electronics speed it up while they run, how much isn't known.
- **Energy fed back:** the port's two transistors block both ways and each limb has its own diode to the brake bus, so other limbs can't lift port 6. A neck motor turned by hand gives about 0.8 V per rad/s (gryp), so about 6 V at most: it can't hold port 6 up, only lift it over 5 V.

### Nod locked by default (hart, coordinator)
Circuit in the head, nogn's board; `battery/HEAD_LFP.md` 6b (#221, `7bb94763`). **The lock doesn't hang on port 6's power alone** (coordinator 2026-12-22). nerv's part, *not written*:
- **"Lock the nod", also called "sit has begun": `0x013` byte 4, bit 3.** Sent at once at the start of every controlled sit, also one ordered by a fault. Format below. A program may lock, never unlock.
- **No "nod locked" within 1 s of "sit has begun": port 6 off at once,** not after 2 minutes (hart, audit; `9d4d0053`). For nerv that works from the start of the sit: a locked nod has no motor power either, so the only extra loss is the turn motor. *Condition:* rose checks that a loose turn axis and a head held by the friction ring alone don't upset the sit. **First result (rose 2026-12-22, simulated): 12 of 12 slow sits hold,** neck motors off from the start, level and 1° slope, with a 0.4 N·m ring and without any. More runs follow. Without a ring the head falls to its rear stop: a danger for fingers there, not for the robot. Head silent: the same 1 s.
- **Backup without any program:** port 6 below 30 V locks in hardware, on the stop button at once.
- **No arming before the head has reported "nod locked" at least once since port 6 was last on.** Read with port 6 off, so without the start test: bit 0 = 1, bit 4 = 0, nerv's own bit 6 = 1. A dead detector is found by the start test after port 6 comes on (nogn, audit 2026-12-22). It isn't "locked at the moment of arming", because a person may enable the nod just before, while port 6 is still dead.

#### Messages for the nod lock, for `U37`'s program (nogn writes it, coordinator 2026-12-22)
*Agreed with nogn 2026-12-22, both checksum examples recalculated there. Nothing programmed. Both boards' next version only, because today's nerv can't measure port 6.* CAN on the neck, 11-bit identifiers, 8 bytes, numbers with the low byte first.

**`0x013`, nerv to head: every 50 ms, and at once on a change** (replaces "every 100 ms")

| Byte | Content |
|---|---|
| 0-1 | start number, one higher at each start of nerv |
| 2-3 | valid presses that enabled the robot since that start |
| 4 | bits 0-2 port 5 (0 on, 1 off, 2 trying again, 3 off until a person comes). **Bit 3: lock the nod.** **Bit 4: both chest blowers lost.** **Bit 5: both seat wires good** (nogn 2026-12-22, *proposed*, for later heads with a cell): 1 only if nerv has just read both in their window; open, low, 48 V or not measured = 0. A message for comparing, not a protection. Bit 6: port 6 off and below 5 V, **0 whenever nerv doesn't know,** also after a restart until port 6 has been measured. Bit 7: port 5 under 20 W |
| 5 | format version, 1 |
| 6 | sequence, +1 per message, wraps |
| 7 | checksum |

- **Checksum** in both: CRC-8, polynomial 0x07, start 0, no reflection, no final XOR, over the identifier (low byte first) and bytes 0-6. Test, identifier first: `13 00 02 01 03 00 08 01 05 -> 0x67`.
- **Bit 3 is 1** from the start of a sit until port 6 has been below 10 V for 1 s, and for at least 1 s. **Then it goes back to 0,** otherwise a person couldn't enable the nod for the next start. The head's memory stays locked by itself.
- **After a restart of nerv:** new start number, sequence from 0, bit 3 is 1 until port 6 has been below 10 V for 1 s. **A new start number means: lock,** like bit 3.
- **Longest normal gap: 60 ms,** 110 with one lost message. **Locking after 0.3 s of silence is right and never happens in normal use:** that takes five missing in a row. It does happen when nerv restarts, when the pack is pulled and when the neck is opened. Locking is right each time. nerv never erases flash while a motor is enabled, so that makes no gap.
- Wrong checksum or version, or a sequence that stands still: counts as missing.
- **On the desk there is no nerv.** nogn's rule (`U37_NOD_LOCK.md`) decides: "robot" at every start, "base" only with the base's level on `SEAT1` for 2 s and no nerv message, back to "robot" at once with one valid `0x013`.

**`0x016`, `U37` to nerv: every 50 ms, and at once on a change** (agreed with nogn 2026-12-22)

| Byte | Content |
|---|---|
| 0 | bit 0: **nod is locked,** read from both memories and from the voltage behind both switches, under 10 V. **With port 6 on it stays 0 until the start test is through.** Bit 1: nod is enabled. Bit 2: neck switch open, motors still fed. Bit 3: a cut-off has tripped, a person has to look. Bit 4: start test passed since port 6 came on, always 0 while it's off. Only the electrical part: both switches, both measuring inputs, and the discharge once it exists. **Bit 5: I hear nerv right now,** last valid `0x013` at most 0.3 s old. **Bit 6: clutch check passed,** 0 = not checked, always 0 until that check exists. Bit 7: 0 |
| 1 | why it was locked last: 0 unknown, 1 start, 2 port 6 gone, 3 bit 3 from nerv, 4 nerv silent or restarted, 5 button, 6 time over, 7 too fast, 8 too much current, 9 current without movement, 10 the computer, 11 test failed, 12 the two memories differ or one doesn't lock (a fault, bit 3 is 1 with it, only a person clears it), 13 undervoltage threshold or motor voltage doesn't fit the place, neck or desk (wrong for over 100 ms: bit 3 too, until the supply was off), 14 undervoltage on the neck motors' supply, only a person clears it (reserved, no circuit yet; nogn `920a515e`, 2026-12-23, *not read by audit*) |
| 2 | low byte of the start number last heard from nerv: shows that `U37` hears nerv |
| 3 | **position after a slip** (nogn, *proposed*): bits 0-1 nod, bits 2-3 turn, each on its own: 0 not known, 1 known, 2 slipped, 3 not used, counts as not known. Bit 4 nod, bit 5 turn: slip test running. Bits 6-7: 0. After every start 0, and an older program sends 0 too |
| 4 | 0 |
| 5-7 | version 1, sequence, checksum. Test: `16 00 01 02 02 00 00 01 09 -> 0xF7` |

- **With port 6 on, "locked" only counts if `U37` has seen voltage behind each switch once in the start test** (audit): otherwise a dead reading looks like "off". Every time port 6 was off, that proof is void.
- **nerv counts it as locked only if** bit 0 is 1, bit 1 is 0, bit 5 is 1, byte 2 is right and the message is at most 150 ms old. Anything else = not locked.
- Not locked 1 s after bit 3 went to 1: port 6 off. **Also while the start test is still running.** Not seen locked since port 6 was last on: no arming.
- **After port 6 comes on nerv accepts bit 0 = 0** (nogn, audit 2026-12-22; otherwise nothing could ever arm):
  - **nerv doesn't enable the nod motor and sends it no movement until bit 4 is 1.** The turn motor isn't affected.
  - **The nod is enabled (bit 1) and bit 4 still isn't 1 after 2 s** with port 6 on (*proposed until the real start test has been timed;* nogn and audit agree on paper, filling the motor's capacitors takes up to 0.35 s each time): port 6 off, reported, no second try without a person.
  - **Nobody enabled the nod:** no time limit, it stays locked. The buttons only work while port 6 is under 10 V, so it stays that way until the next start. "Locked" is then never proven, so a sit switches port 6 off after 1 s. Harmless by rose's first runs.
  - Bit 4 falls back to 0 while port 6 is on: nod motor off, then the same 2 s.
  - `U37`'s start test also has to have measured the undervoltage threshold, 28 to 32 V, again each time port 6 was on (nogn 2026-12-23). Missing: the nod stays locked. Nothing changes in nerv's order of steps.
- **Bit 6 of `0x016` is 0:** nerv reports "clutch not checked" and lets the nod make the check's own movement and nothing else (*proposed*). **Bit 4 is never proof of the clutch** (audit). `U37` can't see the clutch, so whoever moves the nod for the check reports the result to it. Who that is stays open until the nod has its new shape.
- **Port 6 is never switched on again before bit 6 of `0x013` has been 1 in at least three messages.** Otherwise a short off would keep an old test result alive.
- At least 5 ms between two `0x016`.

**`0x017`, head to nerv: a person's answers before arming** (agreed with nogn 2026-12-22), every 100 ms while valid. Bytes 0-1: nerv's start number. 2-3: number of valid presses at the moment of the answer, both copied from `0x013`. 4: bit 0 floor checked, bit 1 support confirmed. 5-7: version, sequence, checksum as above. **Good for one arming only:** the next press raises the number, so an old answer no longer fits. Missing or not matching = "no".

**Port 6's voltage while the nod is on** (nogn asked for at most 0.05 V per ms): **nerv can't promise that.** Port 6 is on long before anybody can enable the nod, so switching on is no problem. But it follows the motor bus, and that moves by volts when the legs take or drop 30 A, faster than 1 V per ms. So the current limit has to leave out what the capacitors take, or tolerate it.

### Nod too fast: cut-off in hardware (coordinator 2026-12-22, with gryp; for audit)
**Paused (coordinator 2026-12-22): the head's nod protection gets a new shape from skul and audit. No further sizing of parts until then.** The figures below stay as they are.

**Required: no torque about 5 ms after the nod goes over 110° a second, without any program. Until it exists, no powered nodding near adults.** **Joint proposal by gryp and nerv, by hand, nothing measured. audit (2026-12-22, judged from the message): the principle passes on paper for a clutch that slips, nogn can plan the space, not ready to draw.** Needed before drawing:
  1. **The RS05's capacitance and the voltage where its torque ends.** Its manual gives no capacitance and an undervoltage fault below **12 V,** without saying how fast (gryp). Until measured, calculate with 300 uF and 12 V: 1.5 time constants, 2.3 ms at 5 ohm, so 5.2 ms in all. **That's over the 5 ms,** so 300 uF would need about 4 ohm or less. The second one needs power, so it's a later bench test with the coordinator's and Cam's yes.
  2. **Start test of the whole chain** (audit): a test mode with a lower limit, about 30°/s, and one slow nod that has to trip it. Stuck in test mode it trips too early, the safe side. *nerv adds:* then unlock, one nod at about 50°/s that must **not** trip, which shows that the test mode is off again. gryp fits it into the clutch check: head at 30°/s, limit at about 20.
     - **How the limit switches so that a fault can't raise it** (nerv, *proposed*, for a circuit with a timer): one resistor always sets the low limit, a second one, two in series, is switched in beside it for the normal limit. Its switch dead or open: the low limit stays, trips too early. Switch stuck on: the start test doesn't trip, no enabling. The timing capacitor is used in both, so its fault shows in the test.
     - **The test at 30°/s doesn't prove the 100** (gryp). *Proposed:* the program sends the timer one test pulse at every start and measures how long it runs. That checks the 100 without moving the head.
  3. **A head creeping just above the limit has to trip, stopping and turning round must not.** By the logic: three gaps in a row shorter than the fixed time trip at any acceleration, after 2.4 ms at the limit; a gap that's too long or a change of direction starts the count again. To be shown on the real circuit.
  4. **Magnet's position and gap with play in the axis.** Lost pulses make the speed look lower, the dangerous side.
  5. **Peak force on a gauge at full speed: a condition.** The averages leave 14 to 16 N up to 40, a peak can use that up.
- **The rest of the proposal:**
- **It sits in the head, not on nerv,** because the desk base has no nerv. Cut at nogn's two switches in front of the nod motor. **Board space on nerv: none.** Built on nerv instead it would take about 1 cm2 and a wire through the neck that doesn't exist: all 12 pins of `J15` are used.
- **Sensor:** a magnetic encoder at the nod axis, head against neck, on the head's side of the clutch, plain pulses, about 4,000 per turn. At 110°/s one every 0.8 ms. A gyro would also see the body move, the motor's own sensor needs a program.
- **Trip:** a timer chip compares each gap between pulses with a fixed time. Three short ones in a row, **in the same direction,** = too fast. Both tracks are counted with their direction, otherwise shaking around one edge looks like fast motion (audit). Then a memory locks the nod until a person enables it again. **Motor current without pulses for a set time, in hardware: locked** (audit); that also finds a loose magnet. A wire open: locked. The program also locks if no pulses come while the nod is commanded to move, as an extra. Tested at every start.
- **The motor's capacitors go on driving it after the cut.** 100 uF (assumed) hold 0.15 J, the head has only 0.01 J at 110°/s. So a resistor empties them when the switches open, 5 to 10 ohm for a pulse. **It must not become the fault itself** (audit): with a shorted switch 48 V at 10 ohm are about 230 W. It only comes on once both switches are measured open, ends by itself after a few ms, and is a type that opens safely when overloaded.

| Time from 110°/s, estimated | 100 uF, 10 ohm | 300 uF, 5 ohm |
|---|---|---|
| Sensor | 0.3 ms | 0.3 ms |
| Three pulses | 2.4 | 2.4 |
| Memory and switches | 0.2 | 0.2 |
| Capacitors down to 15 V | 1.3 | 1.9 |
| **Sum** | **4.2** | **4.8** |

- **Healthy clutch (slips at 2.5 N·m), cut at 110°/s at the latest, 5 ms:** about 240°/s, 48 mJ, about 24 N on a finger on average over 2 mm. The motor's own push comes on top.
- **Stuck clutch (5.5 N·m): 5 ms are too slow.** About 390°/s, 131 mJ, about 65 N; an adult's limit is 40. **It needs about 3 ms.** By hand that may be within reach, because a head that speeds up gives its pulses faster (1.7 ms instead of 2.4) and 5.5 N·m end at a higher voltage (about 27 V, guessed): 2.9 to 3.3 ms, about 32 to 37 N. If the torque only ends at 15 V it is 3.5 to 4.1 ms and 40 to 50 N. **So not shown.** So: pulses that keep getting shorter trip sooner (gryp), a finer encoder if there is one, and the clutch is checked in service. With 15 V and 300 uF it's 4.1 ms and 50 N, a fail. **Decided (coordinator 2026-12-22): not accepted, it has to stay under 40 N with a stuck clutch too.** A hidden fault plus an active one counts as one. The clutch check is required on top.
  - **Way (gryp and nerv, each on their own, by hand; audit: no hole in the principle, not solved until the speed circuit is shown and the values are measured): cut on current as well as on speed.** The windings take 4.6 W per N·m squared at 25 °C, so 140 W at 5.5 N·m, 126 at 0 °C, 210 hot. Normal nodding needs a few watts. The current cut catches full torque whatever the speed, the speed cut catches what stays below it. Same switches, lock and discharge resistor. In the head, so it works on the desk base too.
  - **One limit: 45 W at most, tolerance included, open within 0.3 ms, latched** (hart, gryp and nerv 2026-12-22; replaces 1.25 A, 0.9 A and 50 W). So 39 W go through for certain and 45 W are cut (nogn, hart). Power and not current, because 0.9 A is only 32 W at 36 V. As current: 1.2 A at 36 V, 0.94 at 48, 0.78 at 57.6; a current threshold that falls as the voltage rises is fine too. **At the lowest, 39 W,** gryp's program stays at 38 W, so its clutch check goes up to 2.2 N·m; not slipped by then = failed, and a jolt at 1.5 N·m takes 16 W hot. A jolt at 2.4 N·m with a hot winding takes 40 W and may trip it, so gryp's lower jolt limit is needed.
  - **Speed: normal 60°/s, cut-off at 70, never above 80** (working figures, coordinator 2026-12-22; they replace 100 and 110 above).
  - **40 N is the peak, not the average** (audit; `LOON.md`: "the highest force ever reached"). gryp: the peak may be twice the average, so **plan for an average under 20 N.** By hand from 80°/s, 300 uF, 4 ohm:

    | Case | Time | Average |
    |---|---|---|
    | Clutch stuck, full torque, current cut | 2.4 ms | 20 N |
    | Clutch stuck, just under 45 W (3.1 to 3.3 N·m), speed decided in 0.8 ms | 3.2 ms | 14 to 15 N |
    | The same with three counted pulses | 4.8 ms | 23 to 25 N, **too much** |
    | Clutch slips at 2.5 N·m | 5 ms | 18 N |

    So the speed has to be decided in a fixed, short time; counted pulses are out. The first row has no margin. **No more force sums until there's a real motor** (coordinator). The test decides: `head/NOD-PEAK-TEST.md`, branch `claude/nod-peak-test`.
  - **Test points on the head's board for it:** the cut-off's signal, the motor current, the supply voltage behind the switches.
  - **Steady pressing isn't covered** (hart). 45 W in a cold motor standing still are 3.1 to 3.3 N·m, with the head's weight about 62 N at the rear gap, until hart's slow step trips after about 1.7 s. So the rear gap needs room for a whole hand at the hard stop.
  - **Filling the capacitors** (hart): with a steady 0.1 A first, not through a resistor: that stops working once the motor's electronics wake up (nogn). The switches close after that. Then the limit is never blind.
  - **To close (audit):**
    1. The start test measures how fast the voltage falls after a cut. Both cuts share the discharge resistor; if it's open, nobody notices otherwise.
    2. Both cuts are tested at every start, each alone.
    3. The torque that really comes with the limit's power is measured on an RS05, at the limit's upper tolerance. A better motor gives more.
    4. No false trips from the motor's current ripple within 0.3 ms, or in every stumble. gryp lowers the jolt limit to 1.5 N·m for that.
    5. Filling 300 uF never needs the protection off: see above.
    6. **The peak on the gauge decides,** with a stuck clutch too.
- **Place** (gryp): magnet on the end of the neck's bearing pin, right side, on the axis; sensor board opposite in the head, inside the wire loop, about 16 mm across and 5 to 8 mm deep. Wobble about 0.05 mm, estimated. **Room by skul, by boxes:** 16 mm across, but only 5 mm deep for certain, and a magnetic one needs about 5.5. 8 mm if the friction ring gets a hole of 17 mm or more (gryp, open). Flat cable only, about 0.3 mm.
  - **The nod motor's own magnets are about 10 mm away,** and their stray field turns with the speed to be measured. Bearing and ring spring (steel) are right beside it. **So no magnetic chip gets picked before that field has been measured on a real motor.**
  - **gryp's pick: inductive first, optical second, magnetic not at all.** Flat coils on a board against a copper pattern on the pin's end. Magnets, dust and grease hardly matter to it. The ring gets a 17 mm hole on paper, so there are 8 mm of depth.
    - **Chips exist** (sheets read 2026-12-22): TI LDC5072-Q1, 3 to 5 us of delay, reports broken and shorted coils; Renesas IPS2550, 4 us. Both give sine and cosine, both are stated to be immune to stray fields.
    - **Not shown: a coil of 16 mm.** Renesas calls 25 to 30 mm typical, smaller ones need more current. A test coil has to show it, with the bearing and motor metal beside it.
    - **Not shown: the speed circuit.** Sine and cosine aren't pulses. At 100°/s the head turns 0.25° in 2.5 ms, with four periods per turn that's 1° of the signal, under 2 % of its size. Either a converter chip without a program that gives pulses, or an analogue circuit; none chosen.
  - **Play is as big as what's measured** (gryp): 0.05 mm sideways at 6 mm radius looks like about 0.5°, and at 100°/s that's 5 ms of movement. One jolt can hide a measuring window or trip it for nothing. So a bearing pressed together without play, and a sensor that reads all the way round. **The size of the two signals is checked in hardware:** wrong size = locked. No lost pulses then.
- **After the cut the friction ring stops the head** (gryp): from 110°/s within about 5°, from 249°/s within 15 to 30°. Upright it then holds if it has at least 0.4 N·m, which isn't proven. With the body leaning far over it doesn't hold (0.65 N·m).
  - *Idea from hart and gryp:* a contact that is closed without power shorts the motor's plus and minus once the resistor has emptied it, and brakes a falling head from about 13 to 4 rad/s (by hand). Electrically it works through the drive's own diodes. **Conditions:** it only closes after both switches are open and the voltage is down, it must be seen open before the switches close, and a stuck one must end in hart's current limit. A relay takes ms to drop, so it doesn't replace the resistor.
  - **One 4 ohm resistor for both jobs (hart's question): only half works.** By hand, with about 2.9 ohm of winding: a head pushed by 0.65 N·m settles at about 5 rad/s with a plain short and at 9 through 4 ohm. And one part would then carry both protections, always connected when the contact sticks: 48 V at 4 ohm are 580 W. **So: resistor with its transistor for the discharge, the contact straight across for the brake.**
  - **Contact stuck closed and switches closed:** a short behind nogn's switches. The 45 W limit should open them first. If it doesn't, port 6 trips and stays off. **By design the rest stays on and the robot sits; not simulated for port 6.** One shorted switch alone does nothing, there are two in series.
- **Turned by hand the motor gives about 0.8 V per rad/s,** a quick hand about 6 V. It can't hold port 6 up, but it can lift it over the 5 V limit of a head swap: bit 6 in `0x013` then waits until nobody turns the head.
- **With a runaway at 2.5 N·m the head gains about 130°/s in 5 ms** (from audit's 9 rad/s in 20 ms). So it reaches about 240°/s before the torque is gone. audit: roughly 24 N on a finger on average, under 40 for an adult; the peak is higher and has to be measured.
- **Open:** the RS05's real capacitance and the voltage at which its electronics stop, room at the axis, tolerance of the timer (10 % is a guess until the parts are chosen; cut nominally at 100, never above 110, normal nodding below 90), the friction ring.

### Gas from the head
**Only for a head with a cell. Gas goes before "no contact means full speed"** (coordinator 2026-12-22, kore `00ce9480`, *not written, not drawn*). Once gas has stopped the blowers they stay off until a person unplugs and replugs the pack. The panel has a latch for it.
- **nerv, on `SEAT1` = gas:** set the panel's gas output and switch both blower supplies off, repeated in every round. Then no full speed because of a silent head and no restarting of a lost blower. Sit down.
- **Without firmware, *proposed*:** pin 6 of `J5` (today `ARM_STAT`, not used by the panel) carries "`SEAT1` below 0.8 V" directly from the comparator, for as long as it lasts. **nerv needs no memory for it, the panel's latch keeps it.** Low = gas, open = no gas, the pull-up is on the panel, which counts a low after 20 to 80 ms. **Next nerv board only:** today pin 6 is low whenever the robot is stopped, so the panel leaves it unconnected there. **A broken wire reads as "no gas" and nobody notices. That is only acceptable because the program sets the panel's gas output as well, so it takes two faults** (audit). Service check B covers the wire: every 3 months **and every time that plug was opened.**
  - **So that a broken wire shows** (audit's idea; kore `f5b9a7c1`, nerv; *on paper*): 20k to 5 V on the panel, 10k to ground on nerv. **Healthy 1.4 to 1.8 V, gas 0 to 0.2 V, wire open 4.1 to 5 V.** Open = "wire fault": no arming, the blowers keep running. The panel reads half of it with its TLA2024. **The same reading shows the panel's 5 V being too high** (kore `0fa0cf6f`): 0.7 to 0.9 V healthy, **above 0.92 and below 2 V "5 V too high"** (about 5.6 to 5.8 V or more), 2 V and more wire open. In every reading for 1 s (audit): sit, report, no new start until a person has switched the pack off. **nerv can't end it by itself:** the panel's 48 V come from ahead of the breaker through a fuse, without a switch, and nerv has no way of its own to switch the pack off. The pack's switch-off on nerv's word isn't enabled yet and is a program. So the panel's supply cuts itself off (kore `81054212`, drawn, not read by audit): above 5.49 to 5.70 V (**now 5.29 to 5.49 V with a 5.0 V module, decided by audit 2026-12-22**) within about 40 us, and after 0.27 to 0.86 s it stays off until the pack has been off for about 10 s. nerv then sees "panel lost" and sits, both blowers are off for good. **nerv's message names both causes:** 5 V too high, or a corroded plug on the panel cable. Boards without the gas circuit read the panel's 5 V directly on the same input: 2.3 to 2.7 V healthy, above 2.78 V for 1 s too high, below 2.25 V too low. The plug as a second cause doesn't apply there; a strap says which kind it is (kore sends pins and ranges). A comparator with its limit at about 0.8 V sets the latch, after 27 to 67 ms. The pull-up isn't on the panel's 3.3 V, because a dead 3.3 V must not look like gas.
  - **nerv's end is its own 30 V transistor (NTR4003 type) with a gate pull-down, never a chip's pin,** and nothing else hangs on pin 6; `R68` and `ARM_STAT` go. With the 10k open the pin sees up to 5.25 V, 6.2 V in a fault, also while nerv has no supply.
  - **The program must know which nerv it runs on:** on today's board pin 6 is unconnected at the panel, so "wire fault" is only checked from the next board on. Read from two pins with fixed levels on the next board, *proposed*; anything unknown = no arming.
  - **Named gap: gas while nerv has no 3.3 V isn't covered** (audit).
  - nerv without supply: open. While nerv starts it may be low for a moment, so the panel only counts 20 ms or more.
- **Two service functions** (steps: `electronics/SERVICE_CHECKS.md`), not armed, robot in its support. **A:** the program sets the panel's latch, then takes the signal and its own switch-off away. **B:** the program pulls the filtered `SEAT1` low for 200 ms and tells the panel nothing, so only the wire acts. In both the blowers must stop and stay at 0. **Clearing after B:** `SEAT1` low also locks ports 5 and 6 in hardware. Unplug the pack, wait until the panel is dark, plug it in again. In a service function nerv writes no gas lock to flash, so nothing else has to be cleared.
- **After real gas** the lock is in flash as well: unplugging isn't enough, a person clears it on purpose.

## Brake signal missing while running
Stop walking at once, no fast moves, then sit or hold by rose's rules. The 60 s timer is only the backup. rose: a sit or hold returns about 0.02 J, but a caught fall with every joint braking up to **170 J at 750 W** (a ceiling, `body/power/POWER.md`). 1 J already needs 1.9 mF to stay below 60 V, so capacitors can't solve it. **What nerv does when the bus climbs: ["Which reaction in which case"](#which-reaction-in-which-case), row 6.** Less damping is wrong, it returns more.

## Neck motors (with gryp and nogn) *proposed*
- Tilt torque (gryp 2026-12-22, replaces 1.5 and 2.0; design figures, nothing measured): clamp every command to **2.4 N·m**, and write the drive's own limit (`0x700B`) to 2.4 and read it back. Off at 2.8 N·m for 50 ms, 3.0 N·m for 10 ms, or no replies. The head can give way slowly with the body leaning about 75° forward, or 45° back looking fully down: a position error there is not a motor fault. Slow nods down while the body leans far forward.
- **The nod must not pinch fingers** (coordinator, gryp 2026-12-22; target below 50 N at first touch, calculated, not measured):
  - **Range: 30° down, 20° back. Fixed, not a setting.** A mechanical stop is planned about 1.5° behind each limit.
  - **Near the ends, closing** (from 15° down, from 12° back): at most **0.3 N·m above** what ring and load need at that moment, and at most **10° a second.** Opening isn't limited by this.
  - **In between:** 0.4 N·m above need, 30° a second. Start slowing down at 13° down and 10° back. Braking isn't limited, but it only works against the movement and ends at standstill.
  - **Send a torque with a ceiling near the ends, never a position:** against a finger, or if this program hangs, the torque then can't climb.
  - **Need** = load from nod angle and body tilt (nerv's own motion sensor `U26`, not the head's) plus friction. Friction from the nod check at every start, less 0.1 N·m, never more than 0.77 N·m until the bench has numbers. 0.1 N·m too much costs a finger up to 9 N.
  - **Nod angle, body tilt or the friction check missing or not plausible: no closing torque** towards either end.
  - **Reading above 33° down or 23° back:** the zero or the stop is wrong. Fault, no closing torque.
  - The trip at 2.8 N·m is only the second net: at 2.8 a finger would get 86 to 114 N.
- **Test of the seat check before every arming** (audit, nerv 2026-12-22, *not written yet, needs the circuit fix in `VALUES.md`*): hold `SEAT_OK` low, raise `P5_ENM`, then `P6_ENM`. Each port must stay off, also after `SEAT_OK` is let go. Otherwise no arming.
- **Lab supply instead of the pack: a setting for bench tests only** (audit 2026-12-23, *not written, not drawn*). **The robot runs on hart's battery** (Cam 2026-12-23); without the mark a missing pack message is a fault, as always. Nobody imitates the pack's messages.
  - **A resistor in a small plug on the supply's own cable is the mark.** Only its one value counts; open, shorted or anything else = no mark. No mark and no pack message = no arming. Mark and a pack message together = fault.
  - Counts for this start only, isn't stored, the panel shows it. A person confirms every start and the support.
  - **Arming only between 46 and 50 V.** Stop at once below 44 V for longer than the dip filter, or above 52 V while no motor brakes. The fixed limits in hardware stay.
  - One fixed limit for the whole current, below what the supply gives. No charging, nothing back into the supply. Every other start test stays.
  - **The supply has to switch off on overcurrent, not only limit,** and stay off until a person switches it on: otherwise it keeps feeding a short in front of the breaker and `F1` never opens. Its trip lies above the robot's limit and below what the cable stands for good. Tried with a load before every session, before the robot is connected.
- **Stop box without a chip** (coordinator, audit 2026-12-23): no "no contact" warning. When the panel goes silent, nerv sits down and switches the motors off. **Rule for the person: "If the robot sits down or goes quiet by itself: press stop, switch the supply off, wait until the voltage is gone, and don't go near until the cause is found."** A broken wire or a pulled plug at the box is a stop in hardware, the button is tried at every session, the supply's switch is within reach.
  - **How to see that it's gone** (audit 2026-12-23): multimeter between the **brake bus and ground,** not across the brake resistor. Two touch-proof sockets, about 10k behind each one right at the board. Read it while the supply is on, switch the supply off, watch it fall. **Below 10 V = gone. The reading counts, never a time.** About 4 s per 100 uF at a port (calculated, 22k). Before anything is unplugged or opened: measure at that very place. Sockets not drawn yet.
  - **After a stop with the pack still on it does not fall:** the precharge keeps the brake bus up. The pack has to be off first. So the pack needs a second way to be switched off from outside the 1.5 m that doesn't go through nerv (audit; hart and nerv, open). The meter's leads reach that far too. **Until that way exists the stop box without a chip is only accepted on the lab supply.**
- **Instant trip at a limb port: all motors off, arms included** (audit 2026-12-23, *not written*). **Only for the first robot in its support.** A short at one limb can trip a healthy one too (`VALUES.md`).
  - **Within 50 ms of the first trip.** By program is enough in the support. Audit prefers a STOP latch set directly by the trip; nerv looks at that together with the dip latch.
  - Nothing comes back by itself. Every port that tripped stays stored until a person has measured it for a short without power and confirmed it, not only the obvious one.
  - No cause found: the port is **not** used again as a "false trip". Tell audit.
- **Every motor gets its highest current in advance** (hart, nerv 2026-12-23), so that all together stay under `discharge_limit_A`, never above 55 A, and at most 28 A after `sit_now`, also for 0.2 s. Lowering it only when the voltage falls is too late: nerv reaches the motors over CAN in milliseconds, and its capacitors carry 40 A too much for about 15 us.
- **Breaker too warm: less load first, then sit** (rose, coordinator 2026-12-22, *proposed, not written*). Two sensors at `Q2`/`Q3`, the higher one counts:
  - **70 °C:** warning, arms down slowly, head's charging off, both blowers at full speed, no new walk and no getting up. A walk that is under way slows down and ends within 30 s, feet side by side. **The 30 s are a requirement for the walking software, not a fact** (rose): stopping from a walk isn't simulated yet, only the sit from standing (198 of 210 runs, with enough friction). Not ended after 30 s: nerv keeps waiting for a standing pose until 80 °C, then the rules under "Head goes silent" apply.
  - **80 °C, or still rising 60 s after the warning by more than 3 K:** sit at once. It starts from the feet side by side; from a step, finish the step first.
  - **After the sit:** leg motors off. New start only below 60 °C and by a person.
  - **95 °C:** hardware stops both latches, without firmware. The robot then drops. Everything above exists so that this never happens.
  - A sensor missing, or the two more than 10 K apart: like 80 °C.
  - How much current each step saves isn't known before the bench. Standing takes nearly as much as walking (370 against 406 W, rose), so **standing still doesn't cool the board: only sitting does.**
- **Head draws too much, or draws while it says it doesn't** (nogn 2026-12-22, *proposed, not written*). The head's own 48 V switch can fail closed with a short behind it that takes less than port 5's 3.46 A trip, up to about 130 W. nerv switches port 5 off, and it stays off until a person has looked, also across a restart:
  - above **90 W for 50 ms** (nogn's guess, the real peak has to be measured), or
  - the head reports "48 V held off" and more than 0.3 A flows for 0.3 s, or
  - no valid head message and more than 0.3 A for 1 s. **At start 3 s, counted from the moment more than 0.3 A flows** (nogn, until the chip's start time is measured). Test pulses of up to 100 ms before that don't count.
  - **Test at every start,** before the head's computer runs: port 5 off, `P5_VS` below 10 V within 5 s, port 5 on again and left on; the head confirms once its 12 V are up. The power reading must then be above zero and roughly fit what the head is doing: the head has no current reading of its own.
  - **Lock across a restart** (audit, coordinator): written to flash as soon as it happens and read before `P5_ENM` may go high for the first time. Unreadable, half written or empty counts as locked. Only a person's action meant for exactly this fault clears it, not the start button. **Reading it first matters:** the port hold (`U35`, `U36`) can keep port 5 on through a reset, and a program that sets it again within that time never lets it go off.
  - **Hung processor, read from the circuit 2026-12-22 (not tested).** The old sentence "a hung processor leaves port 5 on" was wrong:
    1. No edge on `WD_KICK` for 71 to 142 ms: `U46` pulls `NRST` low through `D76`. All processor pins float.
    2. `PORT_LE` falls through `R160`. `U35` keeps its last state and `U36` holds the outputs on for about 200 ms (up to about 300 with tolerances, estimated).
    3. Then `U35`'s outputs go open and `P5_EN` falls. **Port 5 is off at most about 0.45 s after the hang.** If the hold was already used within the last minute it's off at once.
    - `PORT_LE` stuck low: the outputs are already open, port 5 is off. `P5_ENU` stuck high or low: same as above. It stays off until the program sets it again.
    - **As drawn it isn't sure on a hot board:** 22k alone leaves `P5_EN` at up to 1.45 V, off is only sure under 1.1. The planned 4.7k at `P5_ENM` (0.58 V) is needed.
    - **Not covered:** a program that is wrong but still kicks the watchdog, a dead `U46` or an open `D76` (hidden, needs a start test), `U35` or `P5_EN` stuck high.
  - **Hidden faults that leave port 5 on for good after a hang** (audit): `R161` open, `U36`'s output stuck high, `U41`'s output stuck low. So measure the hold time at every start: `PORT_LE` low with port 5 disabled at its latch, time until the outputs go open.
  - **Path without firmware: goes into the first version of both boards** (coordinator, for hart's 1 s; signal agreed with nogn `4dac6ed1`; **accepted by audit on paper with everything below, not signed, not drawn**):
    - **The head asks by pulling `SEAT2` to 0 V, with `SEAT1` left good.** nogn's circuit does it 0.58 to 0.93 s after the fault, without a processor, and holds on for 128 to 572 ms after the 48 V has gone. An open wire reads 3.3 V, so a loose contact can never look like the request.
    - **`U33` is split like this:** `SEAT1`'s two outputs and **`SEAT2` too high** (pin 13: wire open, bolt torn, head off) stop ports 5 and 6 as today. Only **`SEAT2` too low** (pin 14) goes to a new net for port 5 alone, with its own pull-up, to `U43`'s clear. `SEAT_OK` low and `P5_OVN` each pull that net low directly, never through two diodes in a row.
    - **So the neck motors stay on when the head asks.** gryp's bolt wire still stops them in hardware.
    - **Latch:** `SEAT2` or `SEAT1` under **0.8 V** for 20 ms sets it (audit: nogn pulls to 0.3 V, plus 0.25 V of ground lift; the next real level is 1.29 V) (`SEAT1` = gas, both ports off). The processor can read it and set it for the test, never clear it. Flash is written as soon as it's set, because a dip of the 3.3 V loses it.
    - **It acts on both switches separately:** one transistor on `P5_EN`, a second on `P5_SB`. So `P5_EN` stuck high can't beat it. `Q38` then opens slowly through 47k: check its safe area.
    - **`R133` 47k -> 22k:** otherwise `Q38` may stay on hot (0.58 V at `P5_EN` still gives `Q39` some 30 uA or more). When on, `Q39` gets about 23 uA warm and 11 uA at the lowest 3.3 V and cold (by hand, `P5_EN` is only about 1.9 V, not 3.3). It then needs a gain of 24 for 12 V at `Q38`'s gate; its sheet has to confirm that at -10 °C.
    - **Broken `SEAT2` wire:** reads as "not seated". No start, and while running both ports go off, without the lock.
    - **`SEAT2` chafed to ground:** port 5 off and locked, neck on. The robot sits at once, then the program switches port 6 off, because a torn bolt isn't seen any more.
    - **Cleared** by unplugging the pack, and flash still asks for the person.
    - **Start test 1, the latch** (audit): 3.3 V comes up, latch clear, ports off. The program pulls the filtered `SEAT2` low for 30 ms, reads "set", raises `P5_ENM` and checks that `P5_EN`, `P5_SB` and `P5_VS` stay low. About 2 s after the 3.3 V came up one pulse from the supply's rise clears it, once. A watchdog reset doesn't. A program that comes too late must not enable port 5.
    - **After start test 2** (nogn 2026-12-22): `SEAT2` stays low for 78 ms up to about 0.6 s after port 5 has gone off. nerv waits until it has been back in its window for 100 ms, then `HEAD_EN` goes high and port 5 on. Not back after 1.5 s: test failed, no walking. Until then a low `SEAT2` belongs to the test and isn't written to the flash lock.
    - **Start test 2, both boards** (nogn, audit agrees on these conditions): port 5 on with `HEAD_EN` low, the head fakes a stuck `Q44`, `SEAT2` must go low within 1.2 s and port 5 must fall by hardware. The lock is held off while `HEAD_EN` is low. Then port 5 on again with `HEAD_EN` high. **Conditions:** the port goes off all the same; after a fault `HEAD_EN` stays high until the lock has had its second; `SEAT2` low with `HEAD_EN` low outside the test goes into the flash lock. **No answer: no walking.** Price: a program that wrongly leaves `HEAD_EN` low gets no lock, only a cut within 1 s each time.
    - **First heads have no store** (nogn): port 5 off means dark, `HEAD_ESTOP` rises and `Q47` stops port 6 as well. The split only helps once a store is in.
    - At every service once for real: the head asks, port 5 off, latch set, pack unplugged.
- **Gas from a cell in the head** (hart, nogn 2026-12-22, *proposed, not in firmware*): one valid CAN message, or `SEAT1` at 0 V with `SEAT2` still at 1.65 V, or the head silent within 1 s after "maybe gas". Ports 5 and 6 off within 0.2 s and off for good, across a restart too, until a person clears it. No retries of port 5. Then stop walking, arms down, sit. Both body blowers off. Panel: own light and beep pattern (kore). A seat wire chafed to ground looks the same and is treated the same.
- **Worn neck strip:** finish the walk, no new start until a person has confirmed the repair. Also when nogn reports a dead half.
- **Head in 25 W mode** (up to 53 W at the plug, nogn): no walking, over the 48 W limit.
- **`J17` is live as soon as the pack is connected,** through the precharge. Never plug or unplug the brake board unless the pack is out **and** the brake bus measures below 5 V, about 5 minutes with four capacitors (kore, audit).
- **Brake board says 5-12 % on `BRK_STAT`** twice in a row (resistor touching ground, or U20 not sure): all ports off at once. Switch X stuck on alone comes as a failed channel: finish the step and sit, no new start.
- **`BRK_OK` or `BRK_STAT` missing for more than 20 ms while running** (brake 2026-12-22, *not written yet*): the monitor chip is dead (the brake still works) or the plus of the brake board's `J1` is open (nothing brakes). Assume the worst: limbs stay on, finish the step, arms down slowly, **slow sit** (["Which reaction in which case"](#which-reaction-in-which-case), row 5; it replaces the fixed 0.25 rad/s), then off, no new start until a person has checked. **Stored at the first miss,** also across a restart and if the signals come back (audit). **Until it sits, port 5 stays on and the input breaker closed.** The head takes none of the returned energy, because it hangs ahead of `Q1`. Only nerv's own load counts, about 5 W. *Bench:* its lowest value; it should be at least twice what comes back. With the brake board's `J1` open it takes about 70 ms, because that board waits 50 ms. Same as "Brake fault while moving". 80 % on `BRK_STAT` with `BRK_OK` stopped = not connected, both silent = monitor dead (brake agrees).
- **72 % on `BRK_STAT`: one of the brake plug's contacts is open** (agreed with brake, *not written yet*). A failed channel's value goes first.
- **Brake plug test before every start:** ports on, motors not enabled, only after the beeps of the start. The pulse draws 9 to 15 A in all for about 0.2 ms (brake, calculated). No test pulses with the motors enabled. **`BRK_TEST` high for 5 to 20 ms = self-test, 35 to 70 ms = plug test** (brake `ddc58411`, *proposed*), at least 2 s apart. The test starts when the line goes low again. Any other length: no test and no 35 % until a valid one has passed. **Longer than 100 ms = stuck, 20 % for as long as it lasts. While running: same as 72 %.** The motors may only be enabled after the long pulse was followed by 20 % and then a fresh 35 %; an old 35 % doesn't count.
- **58 % on `BRK_STAT`: brake capacitors too cold or worn, no start** (brake, *proposed, not written*). Only after a self-test, before the start; ±3 points, twice in a row. A failed channel, 72, 8 and 90 % go first. New self-test allowed after 2 s, nothing stored. While running it's a fault: like 72 %. Panel: code 4 (Brake). Computer and head: "Brake cold or worn: no start".
- **Reaction to 72 %:** braking still works, so finish the step, sit, no new start. Its neighbours, 65 and 80 %, lead to the same, so a misread value does no harm. 28 % would sit next to 35 % = good. Each value counts within +/-3 points, twice in a row; anything else = no answer.
- **90 % on `BRK_STAT`** (resistor hot, or 30 s of cooling after a fall): a running robot carries on. Longer than 35 s: finish the step and sit. Blocks arming.
- **30 s before every new arming: a hard block, not advice** (kore, coordinator 2026-12-22, *not written yet*), so the brake board's switches cool down. Counted from the moment all ports read off, and from zero after every restart of nerv, whatever caused it (power, watchdog, update). So nothing has to be remembered. No button, command or service mode skips it. The panel shows "Stopped" until it is over, the computer shows the seconds (kore). Its self-test runs before every start, and only "both good" allows arming. A second fall without a stop in between isn't covered by this.
- **One failed part in the brake board's cut-off can drop the robot while running.** Accepted for work in the overhead support (coordinator); open for free walking, see `STATUS.md`.
- **Targets from the head** (rose, 40 simulated sits): up to 10 ms late is fine (35 of 40 good), 30 ms late is a fault (3 of 40 fall forward).
- **Both neck motors are RS05** (gryp 2026-12-22), before that the turn was planned as an EL05. From the maker's manuals (260713), compared:

  | | RS05 | EL05 |
  |---|---|---|
  | Rated / peak torque | 1.6 / 5.5 N·m | 1.8 / 6 N·m |
  | Gear | 7.75:1 | 9:1 |
  | `limit_torque` range | 0 to 5.5 N·m | 0 to 6 N·m |
  | `limit_cur` range, torque constant | 0 to 11 A, 0.94 N·m/A rms | same |
  | Supply, undervoltage, overvoltage | 15 to 60 V, 12 V, 60 V | same |
  | Addresses of `run_mode`, `limit_torque`, `limit_spd`, `limit_cur`, `canTimeout`, `zero_sta` | same | same |

  **The limits nerv sets are ours and lie far below what the motor can do.** They follow from the slip clutch and the speed near people, see the next point.
- **Turn motor: RS05, with gryp, *proposed*:** position mode CSP (`run_mode` 5), values from gryp 2026-12-22, by hand, nothing measured: `limit_spd` 0.7 rad/s (40°/s; normal is about 25), `limit_torque` 0.45 N·m, soft stop at 90° each way (hard stops drawn at 95°, strength not calculated). Written and read back before every enable; everything is lost when port 6 loses power. **Own 5 ms cycle:** every write is answered with the speed. Above 1.0 rad/s in two readings in a row: `P6_ENM` low (gryp agrees; was 4). **Only an extra layer, never counted for a finger:** 12 ms are too slow, a runaway program is long past 75°/s by then (gryp). nogn's hardware cut-off is for that, on the desk at 30°/s at most, and it trips first there. That takes about 12 ms, calculated. The end stop has to survive a hung processor and a motor that ignores one of its limits by itself; gryp is designing it so that it gives way. **Bench:** are the limits kept if they are written before the enable, and what does the head do when the 100 ms CAN timeout strikes in CSP?
  - **Why 0.45 N·m:** the weakest clutch slips at 0.32 and about 0.13 are lost in the motor. Turning may need up to 0.35, so it's tight both ways: if less is lost in the motor, a weak clutch slips in normal use, and port 6 goes off.
  - **Slip test: up to 0.85 N·m,** only while it runs and only against the stop (table under "How the position is found"). Both are software settings and don't replace the clutch.
- **Turn motor hot** (simplified for the RS05 at 0.45 N·m, nerv and gryp 2026-12-22, *proposed*). nerv does this alone, whatever the head asks for:

  | Motor's temperature (type 2 answer) | nerv | Way back |
  |---|---|---|
  | below 80 °C | 0.45 N·m, 0.7 rad/s | |
  | from 80 °C | half speed, 0.35 rad/s | normal once it has cooled down to 70 °C, starting from the head's real position |
  | from 85 °C (head battery above it, skul: motor case at most 75 °C) | holds only: the target angle stays still | half speed below 81 °C |
  | from 90 °C | limp, warning on the panel | holds only below 81 °C |

  - **Touch limit for the outside of the neck** (audit 2026-12-22, CENELEC Guide 29, table A.1, bare metal; paint doesn't raise it): **at most 48 °C in normal use and 51 °C in any single fault,** in the warmest room allowed. No higher value for brief contact, because people hold the head by its neck.
    - *Next to people:* applies fully, and the program can't be the only protection. On the desk the hardware power limit is the second one, so it has to stay under 51 °C at that limit too.
    - *First robot in the support:* the steps above may stay for now, because nobody is within reach while the motors are on. **Before anyone touches the neck: outside at 48 °C or below, measured.**
    - *gryp measures* inside and outside at the full power limit and for 30 minutes after switching off. If heat from elsewhere is enough by itself, the steps don't help and shape or cooling has to change.
  - Held for ever at 0.45 N·m the winding gets only about 20 K warmer by hand, and nothing pulls on this motor while the robot stands upright. So these steps are mainly for heat from outside. The former steps with 0.4 N·m, giving way, the centring budget and the cold start rule are out.
  - Reading missing or not plausible (outside -20 to 120 °C, or a jump of more than 10 °C) five times in a row: holds only at once, limp after 1 s.
  - **After any restart of nerv or the motor:** before every enable write `limit_torque`, `limit_spd` and the CAN timeout and read them back; no match, no enable. The first reading counts at once: from 90 °C no enable, no reading counts as hot.
  - **A temperature sensor stuck at a low value isn't noticed.** The former check compared it with the estimate, but at 0.45 N·m the motor hardly warms itself. By hand its own heat isn't dangerous; heat from outside would go unnoticed. Open.
  - **Bench (gryp):** loss inside the motor, cold and warm, together with the clutch. Less than 0.13 N·m: a weak clutch slips in normal use. More: the head may not turn at all at 0.45. Also the cooling time and, in the real neck, how hot the outside gets.
  - **Heat estimate, for reference only** (gryp 2026-12-22, by hand from the two tables on page 10 of the RS05 manual; the old "72 K, 24 s, 90 s" is out). Rise above the surroundings = torque² x (fast part + slow part):

    | | fast | slow | for ever |
    |---|---|---|---|
    | standing still | 8 K per (N·m)², about 2 s | 75 K per (N·m)², about 240 s | 83 K per (N·m)² |
    | turning | 6 K, about 4 s | 41 K, about 240 s | 47 K per (N·m)² |

    Fits the tables to about -17 / +16 %, so add 20 %. Cooling isn't in the manual: at least 240 s. The tables hold for a 70 x 70 mm aluminium plate at 25 °C, up to 145 °C; in the neck the slow part gets larger, by an unknown amount. **Don't build in until measured in the neck.**
  - **Motor restarted by itself:** every answer carries the running state in bits 22 and 23 (0 reset, 2 running) and undervoltage in bit 16 (same in the RS05 manual). Not running, or three answers in a row missing (about 15 ms): disable it, start again as above. Type 18 writes are lost with the power. **Bench:** pull its supply for 1 ms to 1 s and see what it answers.
  - `0x015` to the head every 20 ms: state, real turn and nod angle (layout from nogn, *proposed*; was wrongly called `0x013` here).
- **After every seating of a head, not only at the robot's start: start test 2** (nogn, *proposed*; audit still to agree), because a head can come with a stuck `Q44`. Robot sitting, all motors off. The head lives from its cells for 5 to 10 s meanwhile. Not passed: no port 6, no arming.
- **Test of the head's switch for the neck motors through `SEAT1`** (nogn, *proposed*): the head does it itself, `SEAT1` stays good for nerv, port 5 stays on. Port 6 off, the motors' capacitors still full, so bit 6 in `0x013` must be 0 first. The switch opens, the pads fall below 5 V, bit 6 goes to 1. Port 6's voltage can only be read on the next board.
- **Restart pulse for the head** only above 41 V at port 5; below that sit and report "battery too low to restart the head" (nogn: without a pack it starts from 40 V). `HEAD_EN` goes high before or with port 5; low for more than 3 s: port 5 off first.
- **The limits in the next point belong to the former neck with the ring, don't build them in.** New: soft stop 90°, hard stops drawn at 95° (gryp 2026-12-22). From which angle a stop counts as damaged comes from gryp once its strength is calculated.
- **Turn past 60°:** store it in flash and don't enable port 6 until a person confirms that the end stop was replaced (gryp). From **58.5°**: store it and report "check the end stop", no block. Normal is 50°, 57.5° by hand (stop fully squeezed); beyond that the ring slips, solid end at 66.5°. nerv only sees it while it and the motor have power; otherwise only the wire over the stop, in `SEAT2`, shows it. **Open:** does the RS05 know its true angle after a power cycle? The manual says "14bit (absolute turn)", not on which side of the gear.
- **`zero_sta` (`0x7029`) = 1 on the turn motor,** saved with type 22 and read back before every enable: otherwise a head at -5° reads 355° after power-on. **Bench:** switch off, turn by hand to several angles, switch on, compare. Until that passes, the 60° memory doesn't count as protection.
- **J1's end stop, broken ring** (lymb, coordinator 2026-12-22, *proposed, not written*). Per arm, a lock in the separate flash chip that survives a restart:
  - **While the motor answers, enabled or not** (every 5 ms; a hit of about 0.1 s gives some 20 readings, enough for entry speed, furthest angle and time to turn back). Store all three. Into the stop (begins at -80 / +185°):
    - up to 3°: nothing. 3 to 10°: lock until checked. **More than 10°: lock, and one hit counted.** Bouncing back in counts again.
    - Unlocking needs a person's "J1's rings checked", by a step meant for exactly that, not the start button.
  - **Hits are counted per ring set,** reset only by a person who fitted new rings. The limit is a setting. **0 until the bench has given a number (coordinator): with rings fitted J1 then isn't enabled at all.** The count lives on nerv. If it isn't carried over for certain when an arm or nerv is swapped, both rings are replaced: a new or empty count with "rings fitted" asks for that and never starts at 0 hits by itself.
  - **Second setting, by a person:** *no rings, bench only:* the count doesn't apply, J1 -60 to +60° and 1.5 rad/s, elbow strapped, padded block. *Rings fitted:* the count applies, J1 -75 to +90°. *Not set or unreadable:* J1 isn't enabled.
  - **Is a ring missing, judged from the hit:** only a note in the report, never an unlock.
  - **Pressing on the stop slowly and measuring** (5 N·m more from -79 to -83° with both rings, 2.4 with one; lymb, calculated): **later, not for the first tests.** It's past the -75° limit and may need more than the 8.5 N·m allowed. In and out at the same slow speed, mean of both, takes out the gear's friction; the arm's weight changes by only about 1 % over those 4°. Turn round at -82.5°, or it locks itself. **Whether the drive's torque reading can tell 5 from 2.4 isn't known:** the manual gives its resolution, not its accuracy. *Bench, with the luggage scale beside it.* Until then the scale decides.
  - **Hit nobody could see:** at every arming nerv writes "running". It's only cleared at a clean shutdown with J1 read within 10° of hanging. **Found at the next start: locked, one hit counted.** That covers a lost battery too, because nothing has to be written at the moment the power goes. After a stop or a tripped port nerv still has power: it stores J1's last angle, and more than 10° from hanging counts as one hit, once.
  - **After power-on the angle only goes from -180 to +180°** (`zero_sta` = 1), so +188 reads as -172. That still counts as a hit. An arm resting between +180 and +185 locks without need.
  - Without a passed bench test of `zero_sta` on J1 the lock doesn't count as protection.
- `damper` (`0x702A`) read back as 0, `0x7028` read back as **600 (30 ms)**, or don't enable. By gryp's calculation the head then brings 0.42 J to its stop if nerv hangs, instead of 1.5 to 1.9 J at 100 ms. nerv sends every 5 ms, so six missed messages in a row trip it.
- **No old message may go out while the program hangs:** motor commands are queued only by the control loop itself, never by a timer interrupt or DMA. At most one command waits in the CAN chip (`U19`, MCP2518FD), and its automatic repeats are switched off (`RTXAT` = 1, `TXAT` = 0). The other ports follow the same rule.
- **Never write or erase the processor's own flash while a motor is enabled:** the program can stand still meanwhile, longer than these timeouts. Faults go to the separate flash chip.
- E-stop: limp at once, by hardware. A stop the program or the head asks for: ["Which reaction in which case"](#which-reaction-in-which-case), row 3.
- **SEAT opens while running:** one open wire is enough to switch ports 5 and 6 off in hardware, and neither comes back by itself. nerv does the sit without the head, by the rules under "Head goes silent". **If the body already leans too far or has fallen:** ["Which reaction in which case"](#which-reaction-in-which-case), row 7.
- **Mini's flat lock, new use of the two wires** (gryp and audit 2026-12-22, `FLAT_LOCK.md` on #234, *nerv agrees, nothing drawn or written*): `SEAT1` = switch A, the latch is fully up. `SEAT2` = switch B, the last 3° of the turn. **Either one open: ports 5 and 6 off, no start.** Both only open their wire, they never pull it low, so the head's request on `SEAT2` stays unmistakable.
  - **Every swap has to show A open before B.** One of them not opened, or B first: no start until a person has looked. Stored in flash.
  - **Tear wire for a hard fall: in series with B** (nerv's proposal). Torn, B opens while A stays closed. A stuck A looks the same at that moment; both mean "person looks". Afterwards they differ: with the lock closed again a torn wire stays open, a stuck A doesn't.
  - **Head swapped without power** (accepted by audit): nerv can't have seen A and B. So at every start with a head serial number other than the stored one, or none, **or if it hasn't seen both open for 10 starts,** it asks for one press and turn with ports 5 and 6 off.
  - **20 ms from B opening to the first power contact parting: no current** (audit). Planned with 5 ms. **Voltage separately:** both ports' pads below 10 V within 1 s, before the head can be lifted off. Port 5: about 100 ms on nerv's side. **Port 6: open.** The neck motors' capacitors aren't measured. nogn assumes 300 uF, **on the head's side behind nogn's switch,** which opens by itself when port 6 goes off (not drawn). Then only nerv's own small capacitors are on the pads. **Switch shorted:** the motors' capacitors are on the pads; 19k there would take about 10 s and 0.17 W, 1 s would need 1.9k and 1.8 W all the time. *Proposed: 19k on the head's side, at the pads (nogn), not drawn;* on nerv's side it couldn't reach them once the head is off; **audit: 10 s are enough in that fault, 1 s otherwise.** **With the head off, nerv's own 2.2 uF empties only through 210k:** about 0.8 s from 58 to 10 V, up to 1 s with its tolerance, too close. **Drawn: `R716` 47k at `P6_OUT`,** then about 0.15 s, 72 mW; 150 V or more by its sheet, type open. gryp's bolt stays locked until then.
  - **On the head's side** (nogn, nerv agrees): a clamp SMBJ58CA on `SEAT2`; `U37` measures `SEAT1` through at least 470k, split into two resistors in series, never drives it.
  - The next point describes the older use of the wires and is replaced for the mini.
- **What opened it:** gryp puts the release button's lever in `SEAT1` and the bolt's tear wire in `SEAT2`; the strip has one wire along each edge. Store which opened first and what is open after 20 ms, and report the likely cause: only `SEAT1` = button, only `SEAT2` = bolt or end stop (part broke, replace it), both = lock turned, plug open or head off. **48 V on a seat wire** looks the same at first, because nerv reads 3.3 V for "open" and for 48 V. The difference comes after the switch-off: if the wire reads "seated" again once `P5_VS` and port 6 are empty, and nobody touched the neck, report "48 V touches a seat wire" and never try again by itself. A strip torn on one edge looks like the button or the bolt.
- **Every one of them** is stored in flash as "neck opened under power" and blocks arming, also after a power cycle, until a person confirms: "replace the shear pins and look at the chuk's claws". **If the plates came apart under power:** "replace all 48 V and ground pins and pads, both halves, head and neck motors" (gryp 2026-12-22).
- **The head restarts by itself** (nogn): after a short contact break it tries again after about 1 s, a few times. That gives no control back. A sit that has started is finished, and a person must enable again. More than 3 returns within a minute: neck fault, no arming, port 5 stays on (*proposed*). Port 5's trips are above the 2.2-2.8 A of such a restart.
- **Head's 48 V switch** (agreed with nogn 2026-12-22): if "48 V good" falls while `HEAD_EN` is high, **don't touch `HEAD_EN` for 20 s;** the head's switch retries by itself for about 15 s. Then, **only if the head is also silent,** one restart pulse: **port 5 off for 12 s, then on;** `HEAD_EN` stays high, because nogn's latch chip measures the 48 V ahead of that switch. A head that keeps sending without "48 V good" runs on its pack on purpose and sets bit 7 of byte 1 in the pack message: no pulse, no walking. **Normal:** "48 V good" goes away for about 0.3 s shortly after the head starts or port 5 comes back, because the head tests its switch (nogn). While the head is running the test waits until its battery is charged and warm enough, so it can also come much later. No walking before it has passed. That isn't a neck fault and doesn't count as one of the three returns. Under 10 s the head takes it for a loose contact and may ignore it. **One pulse only,** then stay off and report. **Never after a short on port 5** (its breaker tripped, or `P5_VS` didn't rise). More than three returns of "48 V good" in a minute = report a neck fault. **Only returns with `P5_VS` at 37 V or more just before the loss count:** below that the head's switch may open by itself (30.2-32.7 V), and an aged pack can swing through that range at every step. With a pack in, the head takes 48 V back only from **37 V at its plug** (nogn), about 37.8 V at nerv's. So a loose contact during a dip isn't counted (nogn); it's still stored in the log, and the seat contacts, a silent head and bit 7 of byte 1 stop the robot as before.

## Head goes silent *(simulated by rose, nothing tested)*
**The head's pack can cut off without warning** (hart 2026-12-22): when its processor hangs, at most of its restarts, and for good after three restarts without 10 clean minutes in between, until a person presses the pack's button. Drawn, not simulated. nerv treats it like any silent head: it never waits for the head, finishes the sit, and a head that comes back doesn't get control until a person has enabled the robot again. If only the head's pack goes and port 5 still feeds the head, "No pack, no walking" applies.
**If the body's pack cuts off, everything loses power and the robot falls.** nerv can't prevent that; only the support does.
**Walking only under an overhead support with a person there**, until the points below are solved.
- **Feet side by side and upright:** nerv plays rose's stored sit (2 s to a crouch). It works if it starts within 0.1 s, so nerv acts at 50 ms (below).
- **Only the Ethernet link gone** (nogn 2026-12-22, *proposed*): the heartbeat on CAN alone isn't enough. While the motors are on, nerv also needs a fresh, valid motion target, with a counter and a checksum. None for **50 ms** = head gone, the same sit. A head that still says "fine" on CAN doesn't prevent it. nogn has to measure that a healthy head leaves no gap near 50 ms.
- **Seat fault and still voltage on port 6** (its transistor shorted): stop everything, which opens the main breaker (*proposed*).
- **Port 5 tripped** (coordinator asked, *proposed* 2026-12-22, not tested). **That alone isn't "head gone":** what counts is 50 ms without a valid target. If targets keep coming, the head runs on its cells: finish the step, feet side by side, stand. **48 V back within 10 s: walking may go on. Otherwise sit in order and report it** (coordinator 2026-12-22). The same when only the head's own switch `U32` dropped out in a dip. Head's cells empty (bit 0 off): sit at once.
  - **Trying again:** only after the instant trip (`FLT` with no current above 3.4 A for 0.1 s before it), and only while `SEAT_OK` has been good for 1 s. Never after a slow timer trip, an open seat or 48 V on a seat wire.
  - **Three tries, 2, 10 and 30 s after the trip.** Before each: `P5_VS` near 0 V, then the test current (`PT_ON`, at most 200 ms): the output must rise above 5 V within 60 ms. If it stays low there is a short: no try.
  - A trip during a try counts. After the third, or three trips within 10 minutes, port 5 stays off until a person comes.
  - The neck motors' port 6 never comes back by itself.
- **Trigger, while motors are enabled:** the main computer has been quiet for 50 ms. A small microcontroller on the head sends every 10 ms a counter from the main control loop, how long that loop has been quiet, and a checksum (coordinator 2026-12-22; not drawn yet). nerv uses `quiet = reported quiet time + time since that message arrived`, so a dead microcontroller and a dead computer don't add up. nogn still has to measure that a healthy head never gets near 50 ms.
- **nerv sends every motor its command itself, at least every 10 ms,** and repeats the last target while the head is quiet. So the motors' own 100 ms timeout never runs because of the head. Worst case from the last good head loop to the last leg motor's first sit command, calculated: 50 ms + 5 ms control tick + 0.3 ms neck bus + 2 ms leg bus = **about 58 ms**. That is below 100 ms even if nerv repeated nothing.
### Which reaction in which case
**The only place for this** (audit, coordinator 2026-12-22). brake and rose link here. **Until every row is simulated by rose and checked by brake, nobody writes this part of the firmware.** *All rows proposed by nerv, none agreed yet.*

**Damping alone topples a standing robot every time,** within 0.6 to 1.6 s (rose, `body/sit/SIT.md`, "Damping only"). So the rule is:
- **Upright, feet side by side, nerv's own tilt sensor good: the slow sit.** Position control with damping on top, path stored in nerv, no head needed.
- **Otherwise no reaction is known that keeps the robot up. It falls, and the support has to catch it.**

| | Case | Upright, feet side by side | Leaning, half step or on one leg | Shown by |
|---|---|---|---|---|
| 1 | A joint is too fast | nerv takes over from the head, target = where each joint is now, then slow sit. **Still too fast after 50 ms:** that motor doesn't obey, switch it off, go to row 4 | as rows 7, 7b | nothing yet |
| 2 | nerv's processor hangs and is back within 50 ms | first command = hold the measured angles, so no torque step. Slow sit as soon as the tilt sensor is valid again. **Not back before the external watchdog (71 to 142 ms): the legs lose power, the robot falls** | hold the measured angles, then rows 7, 7b | nothing yet |
| 3 | Stop asked for by the program or the head | slow sit. The 1.0 s of damping is gone | as rows 7, 7b | as row 5 |
| 3b | Stop button, STOP latch | limp at once, by hardware. **Falls** | the same | doesn't need any |
| 4 | One motor or a whole bus fails: **arm or waist** | slow sit | as rows 7, 7b | the 2.8 s squat: 192 of 210 sat with the left arm and waist limp |
| 4b | The same, **in a leg** | **all motors off at once,** also during a sit (audit 2026-12-22). It falls in about 0.6 s either way. **Only under the overhead support: before the robot walks without it, this row is looked at again.** When a motor counts as failed: [below](#when-a-leg-motor-counts-as-failed) | the same | drop with all motors off: at most 50 mm of slack, lowest knee 119 mm above the floor (rose, simulated). With the others held stiff: not simulated |
| 5 | Brake board dead or one channel gone | slow sit, bus below 57 V, every motor within its maker's limits from a warm start (`BRAKE.md`) | as rows 7, 7b, **and the bus isn't protected** | 3 slow sits so far, 280 running |
| 6 | Bus voltage climbs | keep both gains, stop the targets: a joint that stands still returns nothing. Then slow sit. **Never less damping, never a lower torque limit:** both return more (brake) | as rows 7, 7b | nothing yet |
| 7 | Leans too far to be caught | - | damping only, at least the values below. **Falls** | falls, 7 starts |
| 7b | Half step or on one leg, for any reason in this table except 3b and 4b | - | **finish the step and stand still, without the head** (coordinator: a requirement), then the slow sit. rose makes the motion, nerv runs it from its own store with its own tilt sensor. From any point in a step, also with a brake fault. **Doesn't exist yet: open fault, the robot falls today** | nothing yet. Damping and the crouch both topple |
| 8 | nerv's own tilt sensor missing ([when](#when-the-tilt-sensor-counts-as-missing)), head still sending | **all motors off at once, as long as the robot is under the overhead support** (audit 2026-12-22). Also in a sit that's already running, if its path needs the sensor. *For walking without the support the crouch stays in the plan:* over 2 s by joint angles alone, powered until a person holds the robot, 60 s at most. Needs many more starts, pushes included, and audit looks again | off at once too | drop from standing: 48 falls, lowest knee 130 mm. From a sit: not covered. Crouch: 4 of 4 starts with the feet side by side, if it begins within 0.1 s; under the support it would sink into the strap halfway, not simulated |
| 9 | Head silent or dark | slow sit | as row 7b | as row 5 |

#### When a leg motor counts as failed
*Agreed with audit 2026-12-22, five is provisional; not written, not measured.* nerv sends every leg motor a command every 5 ms and expects an answer to each. **One missing answer is never enough.** Until it's decided the other motors hold.

| What nerv sees | Counts as failed after | All motors told to stop, at the latest |
|---|---|---|
| its port has tripped (`PORT_FLT`, port voltage gone) | two readings in a row, 10 ms | 15 ms |
| it answers, but says "not running" or reports a fault that switches it off | two answers in a row, 10 ms | 15 ms |
| no answer | **five in a row, 25 ms;** any good answer starts the count again | 30 ms |
| it answers "running" but doesn't follow: limp or jammed | *open:* angle and time from rose's runs, because a hard push must not count | open |
| **a whole leg bus is silent** | the same five, 25 ms | 30 ms |

- **Against the fall:** 30 ms is 5 % of the 0.6 s.
- **A silent motor isn't limp yet:** it keeps its last target until its own 100 ms run out (`0x7028`). The stop command may not reach it, **so its port is switched off as well.**
- **How "all off" goes:** stop command to every motor on every bus, 5 ms later ports 1 to 4 and 7 off by nerv's own order. The diodes to the brake bus stay, so motors that are being turned still have the brake.
- **A short at one leg only trips that port** (coordinator). The others go off because nerv decides it, not because of the short. The breaker stays closed.
- nerv stores which motor, which reason, and the time, **before the ports go off.** No arming until a person has cleared it.
- **To measure (audit's pass mark):** over at least 30 minutes of the hardest motion we have, a healthy motor never misses more than two answers in a row. Three or more: find and fix the cause first, don't raise the five.
- **Limp or jammed but still answering: a second way that doesn't need to know the motor** (audit): **`U26`.** The trunk leans further or tips faster than it ever does in the planned motion: everything off. Both this and the angle check per joint are wanted.
  - **rose's figures** (`body/sit/SIT.md`, #192, 2026-12-22; simulated, few runs, no sensor noise). **Walking isn't simulated: no limits for walking.** **Starting limits confirmed by audit** (2026-12-23, `892e5f87`), provisional, only for the robot in its support: standing, a held step, sitting down. They come on top of missed answers and a missing `U26`. *Not built in.* Any one of them switches all motors off:

    | | Limit | Highest in good runs, survivable pushes included |
    |---|---|---|
    | leg joint off target for 50 ms | 6° | 5.2° |
    | trunk off its **planned** lean, forward or back | 8.5° | 7.4° |
    | the same, sideways | 7° | 6° |
    | tilt rate forward / back / sideways | 70 / 47 / 36 °/s | 62 / 42 / 32 °/s |

    - **Limit to motors off within 20 ms** (rose's count). By hand yes, to be measured on the bench; "off" is the stop command arriving, the ports follow 5 ms later:
      - *Joint:* about 10 ms after the 50 are over (5 ms cycle, answer, command).
      - *Trunk and tilt rate:* about 17 to 18 ms: sensor and its filter 5, cycle 5, **a second reading over the limit** 5, command and motor 2 to 3. **So two readings in a row are all that fits.** More filtering would break the 20 ms. Whether two are enough against noise and knocks has to show on the bench. **30 ms pass in rose's simulation too** (2026-12-23), **and audit has accepted 30 ms** (through rose). So the trunk gets up to four readings in a row instead of two; how many it takes, the bench shows.
    - Every simulated fall after such a fault went past both, the knees still at least 168 mm up. Joint: after 0.3 to 1.0 s standing or sitting, up to 1.6 in a held step. Tilt: up to 1.9 s, once 2.5.
    - **Not seen by either:** a limp or jammed joint that doesn't topple the robot, mostly while it stands still. So the person with the stop button stays.
    - Little room between good runs and limits (joint 0.8°, sideways 1°), and the runs have no sensor noise. Measure on the real robot before relying on them.
  - **Check before every squat, sit or first step** (audit's idea, rose's figures; strap tight): both legs together, one joint alone hardly moves. Knees +4° and back (hips and ankles 2), hips sideways 2 (ankles against), both hips twist 2, 1.3 s each. Healthy joints move at least 1.0°, a jammed one at most 0.06. **Under 0.5°: no start.** It finds jammed joints, **not limp ones,** because the other leg moves them along.
  - **Open, rose's question: can nerv see a limp joint from the motor's own torque?** *Recommendation, by reading, nothing tried:* probably yes, as part of the same check, compared with the torque expected there.
    - *Motor drives weakly or not at all:* off target, but reported torque far below what stiffness times error should give.
    - *Broken between motor and leg:* the motor follows its target with almost no torque, although the knee should carry load. Comparing torque with the error alone misses this one.
    - *Weak points:* the reported torque comes from the current and its accuracy isn't in the manuals. Joints with little load in that stance (twist, sideways) may not show it. *Needed:* a bench test with one motor held, disabled and uncoupled.
    - **rose's figures** (2026-12-23, `body/sit/SIT.md`, #192 `cf1a2b47`, simulated):
      - The movement: 3° (knees 6°), one kind of joint at a time, one leg with the other, commanded by the check itself. Under 0.5° no start (audit agreed).
      - **Judge a joint only where stiffness times error gives at least 5 N·m:** about 1.0° at hips and knees (sideways and twist too), 1.1° at both ankle directions. Below that the result is **"not checked", never "good".** 5 N·m is rose's choice, higher if the real motor's reading is coarser.
      - Every limp knee, hip (forward) and ankle (forward) got at least 1.0° off, the smallest just 1.0. **Hip sideways, ankle sideways and twist only in about half the runs,** so those will often read "not checked".
      - Twist gets no limit while moving: healthy and failed overlap. **A limp twist joint nobody notices: accepted in the support, has to be solved before free walking** (rose).
      - Strap for this check: 50 to 150 N, aim for 100 (rose).
    - **A knee loose from its motor, seen only by the trunk:** slow sit, 24 runs: caught in 9, after 1.2 to 3.6 s, 8.5 to 8.7° backward. **In 15 no limit was passed.** Standing and in a held step after 0.5 to 3.2 s. The support caught all of them, knee at least 60 mm up, with 50 mm of slack standing and 10 mm sitting. So it doesn't replace the support or the person with the stop button.
- **The gap may stay open only for tests on the support, never for walking without it.** Until one of the two is there and tested, **the person with the stop button is the only one who notices.**

#### When the tilt sensor counts as missing
*Limit from audit 2026-12-22, details proposed by nerv; not written, not measured.* nerv reads `U26` every 5 ms. **One bad reading is never enough: six in a row, 30 ms, then off,** all motors told to stop after 35 ms at most. One good reading starts the count again. Until then nerv goes on with the last good turn rate.
- **Missing:** no answer, or the wrong chip number.
- **Frozen:** the sensor's own time counter (ISM330DHCX) hasn't moved on. Or it has, but all six raw values are exactly the same as before: a working sensor always has some noise, also when the robot stands still.
- **Impossible:** a value at the end of its range, or the lean has jumped by more than the measured turn rate allows. *Limits open:* a hard footstep or a push must not count, so they come from bench readings.
- nerv stores which of the three it was, before the motors go off. No arming until a person has cleared it.
- **Data rate at least 400 a second** (audit), twice what nerv reads, otherwise healthy values repeat and look frozen. Written and read back at every start; wrong or not readable: no arming.
- **Steadily wrong or slowly drifting: not caught by any of this.** Fine under the support, where the person with the stop button remains. **Open for walking without it** (audit):
  - *Before every walk:* robot still, both feet flat. The joint angles give the trunk's lean, gravity in `U26` gives it a second time. They disagree: no start. *Limit open:* the joint angles only know the lean against the floor, so a sloping floor shows up as a difference too.
  - *During the walk:* compare with the head's own motion sensor `U701` (nogn: also an ISM330DHCX, read by the head's computer, no program yet). **Wanted from nogn, *proposed*:** one message every 20 ms, bytes 0-1 lean forward and 2-3 lean to the side against gravity, both in 0.01° and in the head's own axes, byte 4 age of the reading in ms, 5-7 version, sequence and checksum as in the other messages. Identifier **`0x018`** (nogn, *proposed*; not used in this file), sent by the head's computer. nerv takes the two neck angles off.
    - **Only a comparison.** Missing, old or wrong checksum = "not compared", never "fine". It never switches anything off alone; what nerv does when they disagree, and from how many degrees, is open (audit).
    - *Weak points:* same sensor type on both boards, so a fault of the type hits both. Neck angles come from the motors, and a slip clutch at the nod can put them off.
    - **Only valid without a slip** (coordinator 2026-12-22, through hart; `HEAD_LFP.md` 6b): the nod gets a weak clutch, which by hand (gryp) slips at a body lean of about 17 to 29° or a jolt of 0.3 to 0.5 g. Accepted for the first robot, in the overhead support. nerv compares only while the head's board reports "position known". Slipped, not known or no message = "not compared". In a fall or a deep lean the comparison is probably worth nothing, so it can't replace `U26` there.
    - **Never proof for `U26`** (audit 2026-12-22): a slow slip can go unnoticed, and then head and body disagree although `U26` is fine, or a drifting `U26` looks like a slip. **A drifting `U26` stays open for walking without the support.** For the first robot in the support the present rules are enough: missing, frozen or impossible = all motors off, plus the lean check from the joint angles before the start.
  - **After a slip in the neck (audit 2026-12-22: yes for the first robot, with conditions below):** nothing in the neck moves by motor until the position has been found again. Nod and turn count separately, state from `0x016` byte 3. "Not known" also applies after every start, because a clutch can slip without power.
    - **Nod:** nogn's board holds the lock and opens its own switch. nerv sends no movement either.
    - **Turn: nerv holds the lock,** because on the robot that motor hangs on port 6 without a switch of nogn's.
      - *Not known:* nerv doesn't enable the turn motor and sends it no movement.
      - **Port 6 (audit 2026-12-22):** off after every start. On only once a person has enabled the head's start test by hand, before anything else moves. Off again if the test fails or is stopped, on a slip, or after 150 ms without a valid message.
      - **The start test has two parts, and is over only when both have passed** (audit):
        1. Nod, turn motor not enabled.
        2. Turn: its clutch has to slip once at every start too. Only with a plausible angle from its sensor, slowly, with the motor's lowest useful torque limit (values below). Everyone still out of reach.
        - **Part 2 can't run today:** the turn's sensor hasn't been chosen. Until then the turn motor stays unplugged.
        - **Slip on purpose** (agreed with nogn 2026-12-22, `U37_NOD_LOCK.md`): `0x016` byte 3, bit 4 nod and bit 5 turn = "slip test running".
          - While it's 1, "slipped" on that axis doesn't switch port 6 off; on the other axis it does.
          - It only counts in a start test a person has enabled, for at most **30 s (nod, gryp; was 20) and 45 s (turn),** *provisional, not timed; settings, easy to change*. After that: port 6 off.
          - In the message where it goes back to 0 the state must be "known". Anything else = test failed, port 6 off.
        - "Known" after a start only comes once the slip test has confirmed the position, also with an angle sensor.
      - *Slipped, or no valid `0x016` for 150 ms:* no movement at once and port 6 off. That takes the nod's power too. Port 6 comes back only after a person has enabled it, and the turn then starts at "not known".
      - **The breaker cuts the power in hardware, but only nerv's program decides to.** Audit accepts that for the first robot, in the support, nobody within reach of the head; 150 ms too (about 11° at 75°/s). **Next to people it isn't enough:** before that, port 6 needs a way off that doesn't depend on nerv's program. No new wire through the neck for now.
      - **Until gryp's turning clutch (at most 0.63 N·m) and end stops are fitted and tested, the turn motor is unplugged whenever port 6 has power** (audit 2026-12-22). Not enabling it isn't enough. The clutch and the stops are what's left if the program is wrong.
        - A person unplugs it with port 6 off and ticks that before every powered test with port 6.
        - nerv expects no answer from it then. **If the turn motor answers although it should be unplugged: port 6 off and reported.** Only an extra check; a silent motor is no proof that it's unplugged.
        - **Unplugging it alone: planned yes, wiring not drawn yet** (gryp 2026-12-22). One plug per motor with power and CAN; power goes from nogn's switches separately to the nod and to the turn. gryp makes that a condition for the wiring.
        - **CAN termination: already at both ends on the boards,** 120 ohm on nerv (`pcan 5`) and 2 x 60.4 ohm on nogn (`R834`, `R835` in `nogn.loon`). So none in a motor or on a motor's branch, and both motors only on short branches. *To measure on the real motor (gryp):* CAN H to CAN L without power, whether it has one inside. The manual only mentions one in the maker's USB adapter.
        - **For the first tests don't fit the turn motor's cable at all** (gryp): the plug sits inside the neck. A loose plug can carry voltage, so otherwise it needs an insulating cap and has to be fixed in place.
      - **After a restart of nerv or the head the position is unknown,** even if a valid message comes right away. Only the head's start test changes that.
      - **A repeated old message counts as missing:** the sequence has to move on, otherwise the 150 ms keep running.
      - **Only port 6 goes off.** The leg ports stay as they are, and a silent head doesn't stop a sit that's already running.
      - **Required test before the first run with the neck powered:** pull the head's data line; send a slip; send one old message again and again. Port 6 has to go off each time, stay off until a person enables it, and leave the leg ports alone. *Not done.*
    - **Nod and turn each get an angle sensor past the clutch** (audit 2026-12-22). For the turn the kind is open until a bench test (bench row 140), so the turn motor stays unplugged until then. Until the sensors exist both states stay at "not known" and **the neck doesn't move by motor at all.**
    - The angles in `0x015` are marked as not valid while the state isn't "known". Marked with the fixed value **`0x7FFF`** in place of each angle that isn't valid (nogn).
  - **How the position is found: decided** (audit 2026-12-22). The sensor gives the angle, but the position counts as **known only after the slip test at the stop,** not at the sensor's first angle.
    - **Fallback, for the nod only:** a slow run to both stops, on the robot only standing still in the support, started by a person, nobody within reach of the head, no new command to the leg motors. Light push, nod's torque value from gryp.
    - **None for the turn motor.** Its sensor missing or not plausible = it doesn't move.
    - **The slip test may move an axis before "known"** (nerv's proposal, audit agreed 2026-12-22), one axis at a time and only while all of this holds: a person has enabled the start test; its bit "slip test running" is 1; its sensor gives a plausible angle (turn: always; nod: except in the fallback); the time limit hasn't run out. One of them drops out, or the test ends without "known": port 6 off. Nothing else moves the axis before that.
      - **Two torques** (audit): on the way only what the head needs to move, so something in the way gets pushed gently. The higher test torque, enough to make the clutch slip, **only once the sensor shows the stop's angle.** As the motor's setting, gryp 2026-12-22, by hand from guessed clutch scatter, to be set again after measuring; about 0.13 N·m of each is lost in the motor:

        | | turn | nod |
        |---|---|---|
        | On the way, 5°/s | 0.35 N·m | 0.34 N·m |
        | The weakest clutch slips from | 0.45 | 0.39 |
        | **At the stop, slips for certain** | **0.85 N·m** | **0.70 N·m** (audit's limit for the nod test) |
        | The strongest clutch slips at | 0.76 | 0.63 |

        **The nod's stops have rubber** (gryp 2026-12-23, by hand, nothing measured). It starts at about 17.7° down and 16.7° back, steel comes at 20 and 19. The head first goes 1 to 2° into the rubber, then the clutch slips.
        - "The head stands still" is only checked once the torque has built up, not from the first contact.
        - *Proposed pass mark:* motor moves on by at least 5°, head by less than 0.5°. The 0.5 is a guess, to be set on the built joint.
        - Afterwards let the torque go slowly, otherwise the rubber throws the head back by up to about 3°.
        - **Both directions, at both stops, nod and turn, at every start and after 2 hours at the latest, nobody near** (audit, through gryp). The turn only passes with a sensor on the head's side; without it no turning near people.
        - **Slower on the desk** (audit, through gryp): nod about 10°/s, cut-off at 15; turn about 20°/s, cut-off at 25.

        The motor's current can be off by 10 %, that's in the 0.85 and 0.70. Slipping on the way = clutch too weak, test failed.
      - *Catch:* whether a new `limit_torque` acts while the motor is enabled in CSP isn't known (bench test above). If it doesn't: stop at the stop, disable, write the higher value, read it back, enable again.
      - **Speed 5°/s. The turn goes to the nearer stop:** at most 95° there and 95° back, about 38 s of the 45. The nod gets 30 s: about 16 to both ends, to find a broken spring, plus the slip test. **If it runs out in practice, raise the time, not the speed** (audit).
      - Sensor's angle at the stop still plausible: **±2° nod, ±3° turn** (gryp, *proposed*). More = axis stays locked. *nogn:* nod only provisionally, the chip (TMAG5170) alone is off by up to 2.1° in TI's example, about 1° after adjusting it per head, **so ±2° needs that adjustment.** The turn stays open until its sensor is chosen.
      - The higher torque at the stop is only what the program asks for. nogn's hardware limits are the same at every angle (audit).
  - **Nothing on the first robot may depend on the head holding its gaze.** Nothing in this file does so knowingly.
- **To measure:** at least 30 minutes of the hardest motion we have, never more than two bad readings in a row, as for the motors (audit agrees). And once with the robot standing still, that six equal readings in a row never happen.

**Gains** (rose's, at the joint; N·m/rad and N·m·s/rad):

| | Position | Damping | At least (brake, nothing comes back) |
|---|---|---|---|
| Hip, knee | 300 | 5 | RS06 3.8, RS02 2.0 |
| Ankle, both motors together | 268 | 6.7 | two RS00, 1.1 each |
| Waist | 90 | 5 | by motor type |
| Arms, J1 and J2 | 60 | 3 | by motor type. The other arm joints aren't in rose's model |
| Crouch, row 8 | 300, each ankle motor 200 | 5 | as above |

- **Before damping goes above 1.2 times the lowest values, count what it draws:** the old values (hip roll 12, hip pitch and knee 8) take up to 1.9 kW from the pack at 3 rad/s, more than the breaker allows. They're out.
- **What nerv can give rose for 7b** (from the plan, nothing written): a new target to every leg motor every 5 ms, joint angles and speeds from the motors' answers, lean and turn rate from `U26`. No sensor in the feet. The stored path may have a few thousand points, they fit into the processor's own flash. The last valid targets and the phase of the step only if the head sends the phase along: *to be agreed with nogn*.
- **Asked of rose:** rows 1, 2, 4b, 6 and 7b, each with the slow sit's path, **plus row 8 and 9 with a delay of 0.1 and 0.3 s.**
- **"Too far to be caught"** (rose, by hand, a parameter): lean + 0.24 s x turn rate, from the balanced stand. **Forward about 5°, backward about 11°.** Sideways no figure yet.
- **"Feet side by side"** (rose, proposed, guesses until simulated), from hip, knee and ankle angles: feet less than 20 mm apart front to back, less than 5 mm in height, soles parallel within 3°. **And both ankles and knees carry torque,** otherwise a foot may hang in the air. **Checked before every sit. Provisional limits, not safe ones** (rose, corrected 2026-12-22): 5 mm under the toes or a whole foot held in simulation, but **5 mm under one heel fell on a 3° slope to one side, 1 of 5 cases.** 10 mm isn't reliable. **5 mm and 3° are only a coarse check for big mistakes, like a foot on a step.** nerv can't see finer than that: from zero points, gear play and bending legs about 1° and 2 to 4 mm of error are usual, 3° and 6 mm or more at worst (rose, by hand).
  - **What counts is the floor: flat and level, checked by a person before each session** (rose, *proposed*): 1 m straightedge over the whole area, no edge, rug or cable over 2 mm, slope at most 1°.
  - **"Floor checked: yes/no" before arming,** asked through the head, only for a robot that is to stand or walk. No or no answer: no arming. Asked again after every start of nerv, never stored. It's an answer, not a measurement: nerv can't tell if it's true.
  - **More than 5 mm** (rose 2026-12-22): one step to a new place, at most twice, then stay standing and call a person. **That step doesn't exist yet,** neither simulated nor programmed. Until it does: no sit by itself, stay standing in the support, call a person.
  - **Exception: if standing isn't safe either, it sits anyway, with the warning.** That is every sit a fault orders (battery nearly empty, too hot, blowers or panel lost, motor fault, head silent). Only sits without a fault wait. In simulation 10 mm under one foot held on a level floor; on a 3° slope it fell in 2 of 4 directions.
- **Don't store any points of a sit yet:** the hip's end stop probably goes from 99 to 95° (rose, runs going).
- **Checked by brake for returned energy, with the brake gone** (by hand, `BRAKE.md`): rows 1, 2, 3, 4, 5, 6 and 9 standing are fine on paper, **only if the damping stays on top all the time and no torque limit is lowered.** 3b is fine if every motor really goes limp. **Rows 4b, 7 and, until its motion exists, 7b go over 57 V, because the robot falls.** Row 8 isn't shown: 2 s is about seven times faster than the slow sit.
- **Without commands** (rose asked): in our control mode a RobStride keeps its last target with its gains until `0x7028` runs out, 100 ms for us (30 ms for the neck's turn motor). Then it stops driving. So a restart within 50 ms is bridged, by the manual. *Bench tests 2 and 4.*
- **The slow sit, 8.4 s: this is the path nerv stores** (rose 2026-12-22, `body/sit/SIT.md` on #192, `98ce0b80`; a requirement, replaces the 2.8 s one). Degrees, hip negative = thigh forward, knee positive = bent, ankle negative = toes up. **Signs and zero points are the model's: check them on one leg first.**

  | s | Hip | Knee | Ankle |
  |---|---|---|---|
  | 0 | -18.1 | 25.0 | -12.5 |
  | 1.2 | -22.7 | 37.1 | -18.5 |
  | 2.4 | -27.5 | 49.3 | -24.8 |
  | 3.6 | -32.2 | 61.4 | -30.8 |
  | 4.8 | -48.9 | 73.6 | -32.0 |
  | 6.0 | -67.5 | 85.7 | -32.0 |
  | 7.2 | -85.3 | 97.9 | -32.0 |
  | 8.4 | -94.0 | 123.0 | -44.0 |

  - **Between two rows a and b:** a + (b - a) x u² x (3 - 2u). At most 31°/s, at the knee in the last piece (recalculated).
  - **Expected lean forward** = -(hip + knee + ankle), from the blended angles. **Added to both ankles:** 0.5 x (lean - expected lean) + **0.05 s** x lean rate. With 0.1 s it shook.
  - **Start from the real pose:** the difference to the first row is added to hip and ankle, the lean difference to the expected lean. All three fade out from 7.2 to 8.4 s. **The knee the same way, each leg with its own difference,** never past a stop (rose 2026-12-22). That isn't simulated, every run started at exactly 25°. **So the sit path is armed only with both knees between 20 and 30°** (rose's provisional choice).
  - **A sit is needed outside that** (rose 2026-12-22, none of it simulated): **start no path in any of the three cases until it has run.**

    | When | Planned later |
    |---|---|
    | feet side by side, a knee under 20° | first to the path's first row over 2.8 s, then sit |
    | feet side by side, knees over 30° | don't stand up; join the path at the row with that knee angle, differences per leg as above |
    | in the middle of a step | no path works, only the overhead support helps |

    **DECIDED for squat and sit (audit 2026-12-22, `DECISIONS.md` in #261, from rose's simulations in `body/SUPPORT.md` on #192; *not written, not tested*).** No powered run without the written procedure and both yeses.
    - **Stop always acts at once.** nerv never asks back and never waits.
    - **At every squat and every sit one person stands at the winch with the stop button in hand,** nobody within 1.5 m. That belongs in the procedure; nerv can't check it. The person tightens the strap, looks at the load cell and presses stop. nerv has no input for the load cell.

    | A sit that goes wrong | nerv does |
    |---|---|
    | head silent, or an arm or waist motor failed | finish the sit |
    | a leg motor limp or jammed | motors off at once. Knees may touch the floor, so only in squat tests with their own procedure, padded floor and dummy head (rose) |
    | all motors fine, but it can't go on | hold the last angles it measured itself, alarm **"tighten the strap, then stop"**, off after at most 60 s, earlier at a motor's heat limit or the pack's lower limit |
    | own readings not valid | off at once |

    - **Nobody comes within 60 s: motors off, also in a squat.** That drop isn't covered by the simulations and can damage the robot; it hurts nobody because nobody is near.
    - **A hold never starts again after its 60 s,** not until a person has cleared it. nerv stores why it stopped.
    - Never back up from halfway. Knees past 80° are never held on purpose; stuck there: the same hold and the same alarm.
    **Until then: hold, only under the overhead support** (audit 2026-12-22, *not written*). nerv ignores the head, holds the last angles it **measured itself**, alarm at once. Own readings not valid: switch off straight away.
    **At most 60 s,** earlier at a motor's heat limit or the pack's lower limit. A person pulls the support tight, then switches off, from outside the 1.5 m. Nobody reaches in. **Nobody comes: nerv switches the motors off after 60 s and the robot drops into the support,** so before the first walk the support is set and tested to catch it. Setting and drop test: rose's `SUPPORT.md` on #192, pass marks still need audit's yes. No support, no walk.
  - **Motors off 0.4 s after the last row,** so 8.8 s in all, once the sitting proof below has passed. Roll, yaw, waist, arms and stiffness as before, with their old times.
  - **Stored as data, not in the program:** path, times, gains and the end stops it was made for, with version and checksum. nerv compares the body's stops with its own setting. Checksum wrong, or path and body don't match: no arming.
  - **Only for the narrow body with the hip stop at 95°.** The last row is 1° before each stop.
  - **Simulated:** 105 random starts, none fell, 101 sit by the strict rule, the aim is 103. With 2 N·m of joint friction, a guess; **without friction 4 of 105 fell.** May change once friction is measured.
  - **Not on a real robot without a written procedure and the yes of Cam and audit.**
- **Ending a walk and sitting is about 10 to 15 s with it,** 3 s more if the arms are held out. That fits the 30 s for "sit finished" and the 60 s backup timer. **It doesn't fit yet:** the energy kept back for a low pack (it counts 2 s of sitting), and the breaker's own heat limit, if the sit starts at 80 °C.
- Check the tilt sensor (`U26`) at every start with its self-test and against gravity.
- **Once a sit has started, finish it.** Control goes back to the head only after it has ended and a person has re-enabled.
- **The crouch must stay powered** (150-220 W, about 6 A at 36 V). Without power it rolls back and the head hits at 4.2 m/s. The backup timer cuts after about 60 s. Goal: an end pose that stays put without power.
- **Low pack:** start the sit while the pack can still pay for it: 2 s of sitting plus 60 s of crouch is about 4 Wh. The voltage for that is to be agreed with hart.
- A bus that fails completely: its motors stop on their own 100 ms timeout. One missing motor: ["Which reaction in which case"](#which-reaction-in-which-case), rows 4 and 4b.

### Is the robot really sitting? (hart, coordinator 2026-12-22, *proposed, not written*)
Needed for: chest blowers dead, 48 V off 15 minutes after sitting down. **All of it, read by nerv without the main computer:**
1. nerv's own sitting motion has reached its end.
2. Hip, knee and ankle angles of both legs, from the motors, within 4° of rose's end pose (hip 99, probably 95 soon, knee 124, ankle 45°).
3. nerv's own tilt sensor: still, leaning as expected.
4. For 10 s no joint has moved more than 1°, hardly any current in the legs.
5. **Proof:** take the torque away slowly. Torque back at once, and "not sitting", at the first of these (rose, *proposed, not simulated*): hip pitch, knee or ankle pitch 2°, hip roll, hip yaw or ankle roll 4° (the seat's grooves have about 2° of play), trunk's lean 2° by the tilt sensor. The waist may turn. **Open: whether the motors can still catch the robot at that point.** rose simulates it with the slow release; until then this proof isn't used.

**In doubt: not sitting.** No timer, legs stay powered, loud warning, a person comes. A crouch held by the motors isn't sitting. The numbers in 4 and 5 are nerv's, rose has to confirm them. Point 5 needs about 2 N·m of friction per joint in simulation, not measured. nerv can switch off its ports and its breaker; the last few watts only the pack can cut.

**The pack's side** (hart, `PROTECTION_REVIEW.md` on #36, `a08ef36c`, not written): nerv says "sitting, breaker open", with counter and checksum, several in a row, and the pack itself has measured under **0.8 A** for 10 s. If nerv is dead: a cell at **48 °C** and under 0.8 A for 15 min. Last, whatever the robot does: **50 °C, except in the first 20 s after `sit_now`, and 55 °C at once** (hart `27dac951`). The pack announces it one minute ahead. **Panel, *proposed*, kore has to agree: red slow blink with one beep per second for 40 s, then the known "last 20 s" (red fast blink, fast beeps).** With nerv dead the panel can't warn, hart plans a sounder on the pack. **Without enough friction in the joints none of the first two works,** and the robot slumps at 50 °C. **Neither is switched on in firmware before both currents are measured** (coordinator). *Bench: current sitting with the breaker open (0.2 to 0.3 A estimated) and the lowest of a robot standing on its own, also leaning (3 A or more estimated).*

## Fallen: stays off until a person has checked it (coordinator 2026-12-22, mini; details *proposed*, nothing tested)
- **Who notices:** nerv, with its own motion sensor `U26`.
  - **Tilted more than 60° for 0.5 s,** in any direction. That's the one to rely on: a normal sit leans about 20° (rose).
  - **Knock or free fall** as a second sign: only logged with a warning until the bench has shown what walking, sitting down and being lifted look like. No threshold yet.
  - Sensor silent or frozen for 0.5 s: no new arming, but no "fallen" mark. The robot sits by the usual rules.
- **What happens:** first the mark goes to flash, in an area kept erased for it so that it takes well under a millisecond (*to be measured*). Then the motors go off: ports off and both STOP latches stopped. If writing fails, the motors go off anyway.
- **Reset:** the mark survives a power cut. Switching off and on, the power button or a message from the head don't clear it. Only a person does, by a deliberate step at the robot (which one: open, with kore).
- **What it doesn't catch:** a fall that ends below 60°, for example onto the knees. A dead processor doesn't notice a fall either, but then nothing arms again by itself.

## No pack, no walking (coordinator 2026-12-22; message agreed with nogn)
Without its own pack the head goes dark when the neck opens, and a controlled sit only works with the feet side by side.
- **Message from the head's computer, every 100 ms, 8 bytes,** separate from the heartbeat. Identifier `0x010` (*provisional*, to be checked against the motors' frames).

| Byte | Content |
|---|---|
| 0 | bit 0: pack in, switched on, not stopped, data fresh. Bit 1: may start walking. Bit 2: may take another step. Bit 3: battery swap wanted. Bits 4-6, why not: 0 nothing, 1 battery too low, 2 battery too cold (under 10 °C), 3 no pack, 4 pack stopped, 5 no valid data, 6 head's power limit not set |
| 1 / 2-3 | bits 0-6: charge in %; **bit 7: 48 V is there, but the head holds its switch open** (no 12 V, its switch failed the self-test, or 48 V was away for more than 10 s ten times within an hour: then only the button on the head's pack ends it, not nerv's 12 s pulse) / lowest cell in mV. Charge and cell for display only |
| 4 | age of the pack's last message in 10 ms, stops at 255 |
| 5 / 6 / 7 | format version / sequence / checksum as in the heartbeat |

- **"No pack"** = no message for 300 ms, byte 4 over 1 s, wrong checksum or version, sequence standing still, or bit 0 off. A lost pack shows after 1.3 s at the latest.
- **What the head puts into the bits** (nogn): bit 0 also needs the pack to say that it can take over the head right now; until hart's new message format is in use, bit 0 stays off, so no walking. Bit 2 contains bit 0, plus cells above "no new step", coldest cell at 10 °C or more, charging off, switch test passed and the 20 W mode read back.
- **Start walking** only with bits 0 and 1. The head works out the levels from hart's numbers; nerv has no table.
- **Bit 0 or 2 lost while walking:** finish the step, feet side by side, controlled sit, own reason on the panel ("head battery too low", "head battery too cold", ...). No new step.
- Walking comes back only when a person enables it again.
- **From "no new step" to "sit finished"** (rose): about 6 s, at worst 10 s; limit **30 s**. Finish the step 0.4 to 1 s, feet side by side 1 to 3 s, stand still 0.5 to 2 s (estimated), lowering 2.8 s with power on for 4 s (simulated; adjustable, 5 s may be needed). **With the slow sit 8.8 s instead of these 4, so about 10 to 15 s in all.** The 30 s stay.
- **Not standing still with the feet side by side after 10 s: don't sit.** Hold and call for help.
- **"Sit finished" missing after 30 s: a fault, but nothing is switched off.** nerv keeps the legs powered, lowering or holding with damping. The head stays on and says "sit not finished, support the robot".
- **Backup timer (60 to 69 s after the head goes silent) cuts the legs.** In the full squat on its end stops the robot stays seated in 198 of 210 simulated runs, but only with 2 N·m of friction in every joint, which nobody has measured (1 N·m: 65 of 210). Holding with the feet apart, it falls. **Only under the overhead support.**
- **Head's power** (nogn: walking only up to 47 W): nerv measures port 5 itself, `P5_IMON` x `P5_VS`, about +/-5 % (calculated: 23 to 33 mV at the shunt). Above **48 W** as a 1 s average for 5 s: no new step (*proposed*). That is 47 W at the pack behind nogn's converter. The head switches charging off while walking.
- Software on both sides. **The overhead support stays until bench test 25 has passed.**

**nerv's status for the head, every 100 ms, 8 bytes,** identifier `0x011` (*provisional*):

| Byte | Content |
|---|---|
| 0 | bit 0: sit finished. Bit 1: motors off. Bit 2: a person confirmed the support. Bit 3: neck below 10 V. Bit 4: port 5 held off for a swap. Bit 5: neck didn't fall below 10 V within 5 s. Bit 6: pack test running, port 5 off. Bit 7: getting up or walking, or about to: keep charging off. Set on request (`0x012`), at least 1 s before the first movement, and **kept until "sit finished" or "motors off"**, even if the request goes missing (*proposed*) |
| 1-2 | bits 0-9: port 5 power in 0.1 W (up to 102.3 W; higher values are sent as 1023). **Bit 15 of the 16-bit value: the legs have power** (nogn, *proposed*). 1 only if `VBUS48` behind the breaker reads above 36 V, both STOP latches are set to run, and leg ports are switched on with their measured outputs near `VBUS48`. Any missing or old reading: 0. **Bit 14: nerv can't measure the leg ports** (nogn): always 1 on the boards up to now. The head treats it like "no power" and shuts down cleanly, but logs the right reason. **Bits 10-11: the movement nerv runs itself:** 0 none, 1 running, 2 stopped halfway, 3 getting up finished. "Sit finished" stays byte 0, bit 0. Bits 12-13: 0, free |
| 3-4 | port 5 voltage in 10 mV |
| 5 / 6 / 7 | format version / sequence / checksum as in the heartbeat |

**Head swap, in `0x013` byte 4** (nogn 2026-12-22, *proposed*): **bit 7 = port 5 under 20 W** in every reading of the last 5 s, port on, none missing. **Bit 6 = port 6 off and measured below 5 V.** Missing or old reading: 0. The state in that byte uses bits 0-2 only.

**Test pulses of the brake while standing with the motors on** (coordinator, brake, *only in the support*): one right before every walk, at least every 5 minutes while standing, and a walk ends after 5 minutes. nerv starts ending it at 4.5 minutes, because ending takes up to 30 s. Failed or missing: no walk, sit.

**Second status message, `0x013`** (nogn, coordinator 2026-12-22; *identifier and layout proposed*), every 50 ms and at once on a change (full format: "Messages for the nod lock"): bytes 0-1 start number, one higher at each start of nerv, kept in flash; bytes 2-3 count of valid presses that enabled the robot since that start; byte 4 port 5's state (0 on, 1 off, 2 trying again, 3 off until a person comes); 5-7 as above. A new start number: the head throws away its targets and waits for a new press.

**Message from the walking software, every 100 ms, 8 bytes,** identifier `0x012` (*provisional, proposed*). Not part of the heartbeat, because a separate chip on the head builds that one:

| Byte | Content |
|---|---|
| 0 | bit 0: squatting. Bit 1: wants to get up or walk, set until the robot sits again. **Bit 2: arm blocked, don't sit** (rose, nogn, *proposed*). Others 0 |
| 1 | **word for the rise and the sit** (agreed with nogn, *proposed*): 0 nothing, 1 get up, 2 go on, 3 stop, 4 sit; anything else counts as 0. A new word is sent at once, then every 100 ms |
| 2-4 | 0, free |
| 5 / 6 / 7 | format version / sequence / checksum as in the heartbeat |

Missing for 300 ms, wrong checksum or sequence standing still: "wants to get up or walk" counts as no, so no getting up and no new step. "Squatting" counts as unknown, so nerv holds the arm still.

**"Arm blocked, don't sit"** (*proposed*, not simulated): **Changed 2026-12-22 (coordinator): it only counts while the head is alive and sending it.** Head silent: nerv sits, and an arm that is blocked goes limp. While the bit is set and the head is alive, nerv starts no sit of its own: it holds and calls for help. Only a valid message with the bit at 0, or a person, clears it. If nerv doesn't know the value after a restart, it counts as set. **No arming until a valid `0x012` has arrived** (nogn). **Unsolved:** the backup timer still cuts the legs of a standing robot 60 to 69 s later. For now the overhead support covers that.

**"Sit finished" clears in the same message in which bit 7 comes on** (nogn), so never both at once. It comes back only after a new sit has ended and the request in `0x012` is gone.

**Two cases:** nerv's own supply (`F3`) taps the pack side of the breaker. **Breaker open, pack still there:** nerv keeps sending, bit 15 is 0. **Pack or battery lead gone:** nerv goes silent. Nothing is designed to guarantee a last message. The head must treat silence as "legs without power". Until the output readings of the leg ports exist (next board), bit 15 stays 0 (*proposed*).

**Panel warning "support the robot" while the head runs on its own pack** (nogn; the coordinator decides): the panel hangs on the pack side too (`F4`). It can warn when the breaker or port 5 is off, but it is dark when the pack or its lead is gone.

"Sit finished" doesn't mean "motors off": the crouch still needs power. The head's own shutdown waits for "sit finished", 30 s at most.

## Battery swap (with nogn and hart; the full sequence is in `electronics/nogn/SWAP.md`) *proposed*
1. nerv sends "motors off" and "a person confirmed the support" (status message above). There is no sensor for the support.
2. A person chooses "battery swap" and the head asks. nerv accepts only with both bits set. It **first stores "battery swap" so that it survives a restart of the processor,** then switches port 5 off.
3. nerv reports "neck below 10 V" from `P5_VS`: about 1.1 s with nogn's 19.5 uF, up to 3.5 s when the head's converter isn't running (nogn `738d2856`), calculated. Not after 5 s: report a fault, and the head doesn't tell the pack to switch off. Port 5 then comes back only when a person asks for it.
4. Port 5 stays off, with no restart pulse and no "head doesn't start", until a person starts it or the robot is switched off and on.
- **Expected side effect:** without the head, port 6 goes off and the 60 s timer sets STOP.

## Pack test before the first walk (nogn, hart) *proposed*
nerv switches port 5 off for a while, so that the head runs on its pack and can measure it.
- Only with "motors off" and "a person confirmed the support", both seat contacts closed, port 5 not tripped before, and no swap running. Request: bit 7 of byte 0 in the pack message. The bit must have been 0 before; one request, one test.
- **Not stored,** unlike the swap: it ends by itself when the head clears the bit, after **40 s** in any case, and with every restart of nerv.
- **No heartbeat for 2 s: port 5 on.** No walking. **Port 5 stays off for at least 2 s in every pack test,** also when the head clears the bit early: nogn's latch chip only accepts a supply that was gone for 1 s.
- **After a restart of nerv** port 5 may come back sooner than that. If the head then stays dark, the one restart pulse is for that. A second try only when a person asks for it.
- No fault message. If the voltage doesn't come back: "neck supply doesn't come back", stay off.

**Service state for writing a new system into the head** (nogn, kore; coordinator agreed 2026-12-22; not tested). That can take up to an hour (nogn's guess) without a heartbeat, and the restart pulse would interrupt it.
- **Start:** the button's contact, read through the panel (`0x20`), is pressed in every fresh reading from the first valid one until 10 s after power-up. Failed readings before the panel has its 5 V don't count. No panel, no service state. A shorted `BTN_PWR` wire doesn't start it. A stuck contact does, and the robot doesn't move: that's the safe side.
- **A hold only counts as "switch off" or for arming after the button has been seen released once since power-up.** Letting go before 10 s: normal start, the press doesn't count for anything.
- **While on:** port 5 stays on, no restart pulse, no "head doesn't start", no "support the robot", no warning for the backup timer's last 20 s. A 3 s hold does nothing. Too much current, SEAT open and the voltage limits still switch port 5 off. Battery and heat faults still show their code. Blowers stay at full speed as for any silent head.
- **No arming, also in hardware:** nerv holds `ARM_HOLD` high, which keeps latch 1 stopped, and never drives `STOP_CLR`. A dead processor doesn't arm either.
- **End:** only by switching the pack off. It is never stored.
- **Panel (kore's proposal, accepted):** white steady while held; in the state white with two short gaps every 3 s, two beeps at the start, then two short beeps every 30 s.
- **If nerv restarts during a write:** it comes back normally with motors off. The hold-over latch (next board) keeps the ports as they are for about 200 ms, so a quick restart doesn't cut the head's 48 V; a slower one, or a second within a minute, does. **After every restart that wasn't a power-up, nerv gives no restart pulse until it has seen a heartbeat:** it only shows "Head doesn't start". So the write goes on if nerv was fast enough. Boards up to now have no hold-over: there the head loses power. A half-written head can then be written again by a person with the recovery button (nogn, from NVIDIA's design, not tested).

**"Module has no power: wrong module or fault"** (nogn): shown instead when the heartbeat arrives but its bit 4 ("module supply good") is 0.

**"Head doesn't start, look at the light inside":** both seat contacts closed, 48 V on, and no heartbeat after the 20 s and the one pulse. Never during a swap or a pack test.

## Brake channels
Test both at start and regularly while standing. A dead or stuck channel: no walking, controlled sit, and the status line names the channel. **Never cut the damping when the voltage rises,** that returns more (brake). Don't count on the RobStride drives limiting returned power.

## Bus load (calculated 2026-12-22, everything on the bus, worst bit stuffing on the right)
RobStride: one command and one answer per motor and cycle, 131-160 bits each.

| Bus | Content | Load |
|---|---|---|
| Leg, 6 motors at 200 Hz | 1 Mbit/s | 31-38 % |
| Left arm (6 with the gripper, lymb) and waist, 7 motors at 200 Hz | | 37-45 % |
| Right arm, 6 motors at 200 Hz | | 31-38 % |
| Leg at 250 Hz | | 39-48 % |
| Leg at 500 Hz | | 79-96 %, not possible |
| Neck: targets and joint data, 18 frames every 5 ms (rose, nogn) | shared with the neck motors | 49 % |
| Neck: two motors at 200 Hz | | 10-13 % |
| Neck: heartbeat at 100 Hz, three messages at 10 Hz | | about 2 % |
| **Neck, all together** | | **about 64 %, too much** |
| Pack, 250 kbit/s | | below 5 % |

- **So the limbs run at 200 Hz.** Reading extra values costs about 1-2 % more.
- **Neck, *proposed*:** the same 18 frames over CAN every 10 ms instead of 5 brings it to about 39 %. Ethernet carries them every 5 ms as well; nerv uses the newest valid one by its counter. The CAN copy always runs, so nothing has to switch over. rose: sitting down and standing up work with 10 ms in simulation (10 of 10 so far). **Finishing a step and walking aren't simulated, so no walking without Ethernet:** its targets missing = no new step, finish this one, stand, sit; only in the support until it's shown. nerv adds at most about 7 ms (5 ms cycle, 2 ms leg bus), covered by rose's runs with 10 ms extra for sitting and getting up. *Planned:* start the cycle when a target arrives, then about 2 ms. It waits for nothing else: the first copy of a new counter value counts. With 30 ms more delay the total current reaches the 22 A limit in rose's runs. **One counter for both ways,** plus the head's start number, so an old number can't win after a restart.
- CAN FD can't be used there while the neck motors share the bus.

## Pack limits (mini, 12S1P on a 30 A lead)
From hart, 2026-12-22 (rose#36, `PROTECTION_REVIEW.md`). Calculated, not measured. **Nothing in hardware enforces these**: nerv's own trips are at about 32 A after 0.44-0.69 s and 70-90 A at once.

| Limit | Value |
|---|---|
| Peak, up to 1 s | 55 A total, or the pack's `discharge_limit_A` if that is lower |
| Longer | never above 26 A for more than 4 s |
| Average | 25 A rms over 60 s |
| In any state (coordinator 2026-12-22) | never above 38 A for more than 1 s |
| Getting up | everything together below 26 A; the motors at most **22 A, 12 A per leg**. rose's simulated 3 s rise draws at most 15.4 A in all and 9.5 A in one leg at 36 V, limits agreed with rose |
| Sitting down | hart's value for the whole robot; for the first 20 s after `sit_now` (hart 2026-12-22): 19 A on average over 10 s, 23 A over 4 s, 26 A for up to 0.3 s, 28 A for up to 0.2 s; after that 15 A over 10 s. The pack's message only carries the 10 s value, 23 and 26 A are fixed in nerv. The 22 A of getting up don't apply. lymb's and rose's figures give about 13 A on average, 19 A for 0.3 s and 24 A for 0.2 s at 32 V: they fit. **Both arms jamming while the legs sit down would be about 32 A** (head and nerv at 70 W, not charging). **So the arms always run with low limits** (lymb, coordinator 2026-12-22): `limit_torque` (`0x700B`) J1 8.5, J2 4.5 per motor, J3 4, J4 4, J7 1, gripper 0.6 N·m, written before every enable and read back. **No match, no start.** Then about 23.6 A at 32 V. Raising them for a lift is a deliberate, checked step. Way down before a sit: J1 and J2 in the first 70 % of 6 s, J4 in the last 30 %, each with soft ramps (25 % of the time at each end). Head and nerv count as 74 W, 87 W at worst (nogn). Over it for a moment nothing opens, the voltage only falls further. Over the limit for 0.1 s (*proposed*, lymb): **once the legs move, the arms are neither slowed nor cut,** late arms hit the legs more often (17 of about 610 poses instead of 4). While the arms still come down first, nerv may slow them, as long as they're down within 10 s |
| hart's value missing | everything together at most 23 A, the motors 19 A or hart's last value less 4 A if that is lower, and only to sit down |

**Lowest voltage under load at nerv's plug.** 35 V came from the head's input switch. nogn has lowered it (`a1559099`, calculated, not built): at nerv's plug it now surely stays on down to 30.7 V and is surely on again from 33.0 V (before: 34.2 and 37.8 V). nerv's logic can go off from 28.8 V down, the input breaker from 28.2 V, and may need 30.0 V to start. hart's hardware trip is at 30.4 V. The motors are specified from 24 V.

| Case | With charged cells in the head (coordinator 2026-12-22, for planning) | Without, or empty |
|---|---|---|
| Walking, 0.3 s | 33 V, after bench row 82 | 35 V |
| Walking, standing, arm work, 1 s or longer | 33 V: the ports then get 29 A, 957 W | 35 V |
| Sitting down | 32 V | 35 V |
| Getting up | 33 V | 35 V |

**Until bench row 82 has passed, 35 V stays everywhere.** Row 82 now holds 32.0 V for 30 min, with dips to 30.8, 28 and 0 V. Below 36 V the head doesn't charge and takes at most 58 W.

**hart's overload stop** averages over about 3 s and opens somewhere between 38 and 45 A, without a warning and without the pack's processor. At about 94 A it can open after 0.69 s, before nerv's breaker. The whole robot then goes off. **hart proposes 35 A at the latest instead of 45** (not decided): then at most 29 A averaged over 3 s, so 55 A only for 0.3 s. An overloaded limb could then take the whole robot down before its own port opens.

- **Total means everything the pack delivers.** The head and nerv's own logic (up to about 4 A) bypass the input breaker and its current sensor, so the limb ports get 51 A at most, less nerv's reading error (about 0.6 A, estimated).
- **Longer than 0.4 s at a time** (calculated, all tolerances): the input breaker's slow trip starts somewhere from 29.8 A up, a limb port's from 14.9 A. So keep all ports behind the breaker together at or below **29 A** and each limb at or below **14.5 A**. Shorter peaks may go higher. The head and nerv's logic don't count towards the 29 A. **This holds while walking too:** hart's reserve of 1,300 W for 1 s only fits from about 43 V under load; below that, a stumble that long may open the breaker.
- **Catching a stumble** (rose, hart, *proposed*): 1,300 W for at most 0.3 s, about 38 A behind the breaker. **Limit 35 V under load at nerv's plug.** 33 V would do for nerv, and by nogn's calculation the head runs through it on its charged pack, but it's only allowed once the bench has shown it (nogn's row 82, with nerv recording gaps in the stop line). **Each leg aims for at most 32 A** until the limb ports' instant trip is raised (it may open at once from 38.6 A; rose's recordings show single 20 ms samples of 39 A without a limit). One such peak uses up to 68 % of the breaker's shortest trip time and up to 36 % of a limb port's. **Until bench test 22 shows that the timers empty between peaks, leave 5 s after such a peak** (rose: finish the step, stand, all motors under 28 A)**:** if only the 100k resistor empties the breaker's timer, a second one within about 2.7 s may trip it (calculated).
- **"48 V good" gone while walking, head still sending, its bit 7 clear:** the head runs on its pack alone. **No walking on the pack alone** (coordinator 2026-12-22): finish the step, feet side by side, stand still. 48 V back within 10 s and bit 2 of the pack message set: walking may go on. Otherwise sit. **Bit 0 off, so the pack can't carry the head: sit at once.** This fits inside the 5 s pause after a stumble.
- **Getting up slowly** (rose, on paper, not simulated): 1,000 W for 2 s including 54 W for the head and nerv, each leg at most 12.2 A at 35 V. The breaker allows that down to about 33 V: (1,000 - 54) W / 29 A. **The limit is 35 V under load** at nerv's plug, because the head needs it when it has no charged battery (34 V at its own plug). nerv's own logic and breaker need 30.5 V. One leg may carry at most 55 % of the load at 1.2x (rose). The rough rise (1,470 W, 18.5 A per leg for 0.91 s at 36 V) would trip the breakers and stays off.
- **While getting up, rose limits the torque from the start** (knee and hip pitch): each leg under 14 A and all motors under 28 A at the measured voltage. Stopping the rise doesn't lower the current: one leg at 1.2x and 35 V draws 13.0 A rising, 12.1 A standing still and 11.4 A sinking (rose, calculated). Over the limit for 0.1 s: rose lowers the torque limits in steps. If the torque isn't enough, the robot sinks onto its end stops and may tip: **only with the overhead support taking part of the weight** until it's simulated and tested.
- **Before getting up** (*proposed*, agreed with rose and nogn): the walking software asks with "wants to get up or walk" (message `0x012`). nerv sets bit 7 in its status message. After 1 s the walking software checks that port 5 draws less than 48 W and that the head's pack message allows walking; otherwise the robot stays seated.
- **If `discharge_limit_A` is missing,** use hart's table with the pack's voltage **at rest**. At 10 C or more: 55 A from 46 V, 48 A at 44 V, 40 A at 42 V, 31 A at 40 V, 23 A at 38 V, 15 A at 36 V. At 0-10 C it's far lower (24 A at 50 V down to 5 A at 36 V). Below 0 C there is no figure: don't walk.
- **Lower limits in this order** (rose): both arms, waist, the lighter leg, the loaded leg last. Never cut a port and never reduce the head's supply. If nogn doesn't say which foot carries weight, assume it's the leg drawing more current.
- **A single leg at low pack voltage** needs about a 35 A cap: at 36 V its peak would be 40 A, above the low end of the port's 39-50 A trip.
- **Hot battery plug:** `U42` next to `J1` reads the board temperature. Lower the current well before 90 C at the contacts; the offset between the two isn't measured.

**Cell temperature** (hart, *proposed*; hottest cell from `0x310`):
- **Heat reserve of the leg motors** (brake, audit, coordinator 2026-12-22; nerv agrees, *not written*): reserve = (limit - now) / (limit - 25 °C), the motor with the least counts. nerv decides, not the head. **End the walk at what the slow sit needs plus 10 points,** no new walk below that. **One setting per joint, not one number for all** (brake 2026-12-22). Worst start with the 14 s sit, simulated and a rough model, 10 points included: knee 52 %, hip pitch 33, hip yaw 27, **ankle 73**; typical start 29, 16, 14 and, corrected, 31 (`BRAKE.md`; the first three may be a bit low). **Not to be fixed yet:** rose is still running the 8 s sit. audit decides what counts as enough. **4.5 minutes of walking alone don't cover every start:** in the worst one the ankle only fits with at most 3.1 N·m on average, and rose expects 3.4 to 5.2. Missing, frozen or implausible reading: 0 %.
  - **What the motors report** (manuals of RS00, RS02 and RS06): every answer carries a value called "winding temperature", in 0.1 °C. The board's is a separate one (`0x301F`). **It comes from a thermistor.** The drive also calculates each phase's temperature from thermistor and current, but no manual says which of the two it sends. In a 14 s sit a thermistor may lag behind the winding, so nerv's estimate has to run beside it, as for the neck. *Bench.*
  - **Limit for this rule: 120 °C** (brake, as lymb). The drives' own switch-off: RS02 135, RS00 145. RS06 contradicts itself: 145 in two places, 135 as the parameter's default.
  - **Bench:** the reading against the winding's resistance, also while it rises fast.
- **Start walking** only at 45 °C or below, and only if at least 5 minutes of walking are expected.
- **While walking, 55 °C:** finish the step and sit. The same if it warms 1.5 times faster than expected over 3 minutes.
- **From 60 °C** the pack gives less current, but at least 20 A until the robot sits. No walking then, only sitting down from standing.
- **Missing, not plausible, or hart's measurement counter standing still for 2 s** counts as too hot. The counter goes up only when every fitted sensor was read fresh and plausible, about every 0.2 s (expected), and it wraps around.
- **Standing** (coordinator): keep calculating the time that's left. Below 5 minutes: warn, then sit down. Standing time from the average power of the last 60 s; walking time from the walking power (about 406 W, standing about 370 W, rose).

**Pack swapped without its plug check** (hart `c908f2a8`, *on paper, not written*): message `0x360 + n`, once a second and at once after waking. Bytes 0-3 serial, 4 state (0 unknown, 1 removed and checked fine, 2 not removed since the last start, 3 removed and the check failed), 5 running number, 6 checksum, 7 sent as 0 and not checked. **Checksum** (hart, `battery/BMS.md` section 6): CRC-8 with polynomial 0x07, start 0, no reflection, no final XOR, over the identifier (low byte first), then bytes 0-5. Test: `60 03 78 56 34 12 01 05` gives 0x72. **The same formula for nerv's "motors blocked", `0x378`:** identifier first, then all data bytes before the checksum. Start allowed: different pack or no serial stored only with 1, same pack with 1 or 2. 0, 3 or no message: never, with "unlatch the pack and latch it again". The new serial is stored only once a start was allowed. Never acts on a running robot. **Not covered:** the same pack pulled while asleep with a broken wake-up says 2.

**Pack service** (hart `12b635a0`, *on paper*). nerv sends `0x379` every second: bytes 0-1 days since 2026-01-01 (0xFFFF unknown), 2 crash number (0 none), 3-6 serial of the pack that was in at the crash, 7 checksum as above. Test: `79 03 63 01 05 78 56 34 12` gives 0x51.
- **Date:** nerv has no clock. The head sends it as `0x014` once a second (nogn, *on paper*): bytes 0-1 days since 2026-01-01, 0xFFFF unknown; 2 crash number, always 0, because nerv keeps its own; 3 running number, 4 checksum. 0xFFFF until the head's clock has been set since its start. Missing for 5 s: unknown.
- **Crash:** nerv's own "fallen" mark. Number and serial are stored in flash with it and sent until that pack confirms the number in `0x368 + n`. A person clearing the mark doesn't clear this report. A different pack in between isn't blamed.
- **Standing up only with service state 1 or 2** from the pack. 0, 3, 4, 5 or no message: the robot stays seated. Never cuts power on a standing robot.
- **State 6, "partial service: only in the overhead support"** (hart, coordinator): nerv can't sense the support, so a person confirms it at every start, and the confirmation is never stored. Without it: seated. Packs on today's boards never send 1 or 2.
- `0x368 + n` now has 8 bytes: a 16-bit "missing steps" field (bit n = step n) sits between the crash number and the running number. nerv only reports it.
- **First tests without a head battery** (coordinator): any break of the head's 48 V takes its computer down at once. The rules for that are under "Head goes silent". **None of them is programmed or tested, so until then the robot hangs in the support and its legs carry nothing** (hart's rule).

**Charger plugged in while armed** (hart, *proposed*): no new walk, sit, both latches stopped, then tell hart "motors blocked" (CAN message with running number and checksum; hart treats it as not blocked when missing for 300 ms). Only if both latches read stopped, `VBUS48` is near 0 V and every motor port reads near 0 V. After unplugging, a person arms again. **Rules for "motors blocked"** (coordinator): only from nerv's own readings (sit finished, both latches stopped, motor supply off), never because the sit command went out. After a restart it starts at "not blocked". Every 100 ms, identifier `0x378` to all packs (hart, *proposed*, `battery/BMS.md`).

**Getting up** (rose, simulated): 3 to 5 s, never faster. Never command a joint past its end stop.

**nerv runs the rise and the sit itself** (rose 2026-12-22, *proposed*, nothing programmed or tested):
- **The head sends no joint angles for them.** It only says "get up", "go on", "stop" or "sit". nerv plays the stored path and corrects the ankles with its own tilt sensor, as on the way back down. Angles from the head that arrive during this time are ignored and logged.
- **"Go on" must keep arriving.** The heartbeat shows a dead head within 50 ms. The word itself is in `0x012` (byte 1, *proposed*, being agreed with nogn), which comes every 100 ms: missing for 300 ms, back down the same path. So a wrong head can stop the rise, but not tip the robot over.
- **"Get up" counts only from sitting, and only after a 0 before it.** During the rise 0 or an unknown value counts as a missing "go on". "Arm blocked" beats "sit". **"Stop" halfway means back down the same path** (rose, simulated: no falls). Holding a half squat isn't simulated.
- **Why:** in rose's simulation wrong angles for 200 ms during the rise, plus a push of 10 N, made 42 to 60 of 100 runs fall. Even 5° is too much, so a limit on the size of the error doesn't help.
- **NO RISE YET (rose 2026-12-22):** the path below is the one for the narrow body, all 105 of rose's rises used it and stood. But going back down after a stop halfway isn't simulated with the slow sit.
- **Path and correction** (rose 2026-12-22, exactly as simulated; **signs and zero points are the model's: check them on one leg before any real motor gets them**). Degrees, smooth between the rows. Hip negative = thigh forward, knee positive = bent, ankle negative = toes up:

  | s | hip | knee | ankle |
  |---|---|---|---|
  | 0 | -111.5 | 118 | -32 |
  | 0.25 | -111 | 117.5 | -32 |
  | 0.5 | -107.9 | 114.7 | -32 |
  | 0.75 | -100.5 | 108.4 | -32 |
  | 1 | -87.9 | 98.5 | -32 |
  | 1.25 | -69.8 | 85.8 | -32 |
  | 1.5 | -47.4 | 71.5 | -32 |
  | 1.75 | -32.3 | 57.2 | -28.6 |
  | 2 | -27.4 | 44.5 | -22.3 |
  | 2.25 | -23.6 | 34.6 | -17.3 |
  | 2.5 | -21.2 | 28.3 | -14.2 |
  | 2.75 | -20.1 | 25.5 | -12.7 |
  | 3 | -19.9 | 25 | -12.5 |

  - **Start:** note the angles it really sits at. Target = row + (that angle - first row) x fade, from 1 to 0 over the first second. After that the hip never goes further forward and the knee never further bent than it sat. **The first rows lie past the hip stop on purpose and are never sent. So the stop check looks at the angles that are sent, not at the rows.**
  - **Lean error** = measured lean forward + (hip + knee + ankle of the path). Its value at the start is subtracted and fades out over 0.6 s. **Added to both ankles:** 0.5 x lean error + 0.05 s x lean rate. Limited to 10°. The limit alone doesn't help against a wrong sensor, see "Tilt sensor frozen or wrong".
  - **Drives:** 300 N·m/rad and 5 N·m·s/rad at hip and knee, 268 and 6.7 at the ankle joint, every 5 ms. At most 36 N·m at hip and knee, 19.5 at the ankle joint, 14 A per leg, 28 A in all.
  - **Way back:** brake over 0.3 s, then down to the noted angles, hold 0.4 s, motors off. **Slower for the narrow body: 8.4 s for the whole stroke instead of 2.8** (rose, *not simulated yet*).
  - **Simulated by rose with the head gone after 10 to 90 % of the rise:** 176 of 180 sat without a push, 86 of 100 with a push of 10 N, no falls.
  - **A joint more than 10° behind the path for longer than 50 ms:** fault, brake, go back down. 10° is a guess from the normal 5.4° at most. **It doesn't save a jammed leg joint:** in rose's runs 102 of 108 fell on the way back down, 96 when nothing was done. That stays a case for the overhead support.
- **Requirement (coordinator 2026-12-22): notice within 50 ms that the tilt sensor is frozen or wrong, then stop using it.** rose's 100 runs each: never faster than 77°/s while sitting down, 54°/s when rising with a push; a healthy sensor at most 2.9° off the leg angles for 50 ms, no false alarm. **Only for sitting down and rising. Walking is open.**
- **Tilt sensor frozen or wrong** (rose, 100 rises each with the head stopped and a 10 N push; simulated without sensor noise). nerv then sets the ankle correction to 0 and plays the path on. Any one of these counts:
  - exactly the same reading for 50 ms;
  - a jump faster than 150°/s (the body tilts at 77°/s at most while sitting down, 54 while getting up);
  - **more than 5° away from the leg angles for 50 ms:** minus (hip + knee + ankle) of the leg that agrees better. Only with both feet flat, only forward and back. A good sensor was off by 2.9° at most;
  - the chip's gyro and acceleration disagree, or its self-test failed at the start: then no rise at all.
  - 5° and 150°/s are starting values, to be set again on the robot.

  | Sensor | fell of 100 |
  |---|---|
  | good | 0 |
  | frozen / off by 20°, not noticed | 62 / 77 |
  | frozen, correction off after 50 ms | 11 |
  | off by 20°, noticed by the leg angles | 10 |
  | off by 20°, correction off after 200 ms | 79: too late |
  | never used again after the head stops | 9 |
- **OFF for now (rose 2026-12-22):** simulated only with the old body and 0.1 s. For the narrow one the first row is -18.1° at the hip, the lean 5.6° and the rate 0.05 s. It runs again together with the measured friction.
- **Arms out when the head goes silent** (rose, simulated standing still: 0 falls in 200, also with 0.35 kg in each hand). Arms and body move together, then the normal sit starts at 3 s. All start at once, blended with u²(3 - 2u), each from its measured angle:

  | Joint | to | time |
  |---|---|---|
  | hip, knee, ankle | -19.1 / 25 / -12.5 (first row of the sit) | 2.8 s |
  | arm J1 | 0 | 2.8 s |
  | arm J2 | 45° outward | 1 s |
  | arm J4 | 0 | 1 s |
  | hip roll, hip yaw, ankle roll, waist | 0 | 0.5 s |

  Ankle correction meanwhile: 0.5 x (lean - expected lean) + 0.1 s x rate. The expected lean goes from the measured one to 6.6° forward: only the difference fades out over the 2.8 s. **An arm that meets resistance during a sit goes limp** (lymb 2026-12-22, *proposed*): three readings in a row more than 5° behind the path, then RobStride's stop to all motors of that arm, about 6 ms later. A mark per arm keeps it limp: no command and no enable until a person enables the robot again. **The mark has to survive a restart of nerv.** This is the only exception to never sending the stop to an arm. The hands must be empty. **Path** (rose, lymb, final for arms hanging or up to 30° forward and empty hands): J2 to -45° and J4 to 0° in 0.6 s, J1 to 0° in 1 s, starting with the legs. From other poses the arms go down first, at 1.5 rad/s at J1 and 2.5 at J2. rose's slower path stays off. **"Arm blocked, don't sit" only counts while the head is alive** (coordinator 2026-12-22). Head gone: the blocked arm goes limp and the robot sits.
- **Open:** walking. There the angles have to come from the head. Which message carries the four words: with nogn. The path itself comes from rose and is checked with a checksum before every rise.

**Head goes silent while getting up** (rose, simulated only: 176 of 180 runs end sitting, none falls; `body/sit/SIT.md`):
1. **Before every rise:** store the joint angles the robot sits at. The path up (hip, knee, ankle angles) is stored in nerv, next to the squat.
2. **Head silent for 50 ms:** nerv takes over, brakes over 0.3 s, then goes back down the same path to the stored angles: 2.8 s from the top, less from lower down, at least 1.2 s. It corrects the ankles with its own tilt sensor.
3. **Hold 0.4 s, then motors off.** From the last good head message to motors off: about 3.6 s.
4. **Power for at least 4 s, counted from the last good head message** (coordinator), not from the moment nerv notices. Noticing takes 50 ms, the last leg motor's first command about 58 ms (calculated), rose allows 0.3 s. nerv must not switch off at 4 s: the motors stay powered until the sit is finished. Only the backup timer ends it in hardware, 60 s after the head goes silent at the earliest.
5. **After any fall the robot stays off until a person has checked it** (coordinator, mini), see "Fallen" below.
- Current in the simulation: 9.5 A per leg, 19 A in all. The limits stay at 14 and 28 A.
- **Not tried:** a head that sends wrong commands before it goes silent, a push at the same time, feet not side by side. So this too only under the overhead support.

## Just under the port trip
Until 2026-12-22 a limb port could carry almost 20 A forever, but its XT30 plug is rated 15 A continuous (30 A for 1 minute). **New, *proposed*:** the hardware trips at 16 A (14.9-16.5 A) after about 1.6 s (0.85-2.4 s). rose's longest simulated times above 14 A: 0.16 s walking, 0.3 s in a stumble (guessed), 0.61 s getting up at 1.5 times the load.
- **Warn first:** a port above 14 A for 0.6 s tells the control loop to lower the load, before the hardware cuts a leg.
- By TI's sheet a shorter overload empties the timer through a switch, so walking peaks shouldn't add up. **Bench test 18 must show it.**
- At 15-16 A forever the two FETs make about 3-4.5 W and the plug is just above its rating. The 10 A average over 10 s (task 9a) stays firmware's job.
- Getting up on one leg alone would hold more than 16 A for up to 1.6 s: forbidden (rose; it also needs more torque than the knee has).

## Arm near a head: at most 0.1 m/s
**Requirement** (coordinator 2026-12-22; the value is lymb's, calculated, not tested; `arm/build/MINI-POWER.md`, "Near a head"). *Not written.* No point of the arm, hand or load moves faster than 0.1 m/s near a head.
- **nerv does the sum itself,** it doesn't trust the head for it: for each joint, speed x largest distance to anything it moves, hand and load included, all added up. The distances are a fixed table from lymb for the straight arm, with the largest load.
- **Applied to the commands and to the measured speeds.** A target that would go over 0.1 is slowed down, all joints of the arm by the same factor. Measured over 0.12 (*proposed*) in three answers in a row: hold, report.
- **Where:** within 0.2 m of the robot's own head, and slow before it gets there. For the start *proposed:* a zone in joint angles from lymb instead of a distance calculated live. **As long as somebody may be within reach: everywhere.** How nerv is told that isn't decided. Not told = somebody may be there.
- **A speed missing or old, table missing, limit not confirmed:** the arm doesn't move there.
- **It's a program.** Nothing in hardware limits the arm's speed.
- **Pressing: the touch stop below.**

### Stop at the first touch
**Requirement** (coordinator 2026-12-22, values from lymb, `arm/build/MINI-POWER.md`): more than 2.5 N·m unexplained at a joint, or a position that lags: stop, then only carry the arm's weight, until a person releases it. **Answer to "can nerv do it": partly. Not with J1 and J2 as planned today. Nothing written, nothing tested. Never the only protection: the 1.5 m rule stays.**

- **Comparing: yes, by nerv alone.** The weight for each pose comes from a fixed table (mass and centre of every arm part, from lymb), the measured joint angles and the lean from `U26`. A few microseconds of work. **If the computer hangs, nothing changes:** it only sends targets. Table or `U26` missing: no movement near a head. Only valid while the body is still, because walking adds torques the table doesn't know.
- **Load in the hand: nerv can't see it.** 0.35 kg straight out is 1.6 N·m at J1. Everything between "empty" and "0.35 kg" counts as explained (lymb agrees). Then a push at J1 shows at 2.5 to 4.1 N·m, at most about 16 N at the forearm (0.25 m).
- **Only the weight's torque, without holding the position: yes, but only in operation control mode** (position gain 0, damping 3, torque = weight). **J1 and J2 are planned in position mode CSP because of `limit_spd`, and that mode has no such command.** RobStride's manuals say not to change the mode while the joint runs, so nerv can't switch over at the touch: the arm would be without torque in between. Two ways:
  1. **J1 and J2 in operation control mode from the start.** nerv then limits the speed by its own targets. Whether `limit_spd` works there isn't shown (bench test 5). **Decided by audit 2026-12-22: CSP for the first tests, nobody within reach of the arm.** This mode is a condition for any movement near a head, and only after lymb's bench test (MINI-BUILD.md, "Torque reading and speed limit for the touch stop") has shown that `limit_spd` works in it. **If it doesn't, the arm doesn't move near a head until there's another protection. A limit in nerv's program alone isn't enough.**
  2. Stay in CSP and give way: target = measured angle, moved along as a person pushes. It still holds with up to the full limit in between, so it's weaker.
  - A wrong weight makes the arm sink: 0.3 N·m gives about 0.1 rad/s, a load of 0.35 kg that isn't counted about 0.5 rad/s, too fast. So the load is taken from the torque measured before the touch, within the range above.
- **Time, by estimate: 20 to 30 ms from the moment the torque passes 2.5 N·m,** 40 with a filter. It's set by the 5 ms cycle: three answers in a row, one command, the drive. **Before that the torque has to build up:** at a gain of 60 N·m/rad that takes 2.4° of lag, 10 mm at the forearm, so about 0.1 s at 0.1 m/s. That time is long, but the force is still small.
- **Torque missing, stuck or wrong counts as a touch:**
  - Three answers missing (15 ms), or outside the possible range.
  - More than 1.5 N·m (*proposed*) away from what nerv itself commanded (gain x lag + damping + weight), three times in a row. That finds a stuck reading as soon as anything pushes.
  - The lag comes from the angle sensor, the torque from the motor's current: two separate measurements.
  - **Not found: a reading with a wrong scale.** Only a check against the known weight in two poses at the start shows that.
  - A joint that no longer answers can't be told to carry weight either. The other joints do it, and after 100 ms without commands a motor lets go.
- **The reported torque comes from the current, it isn't measured at the output.** Gear friction hides that much of a push or looks like one. If it's over about 1.5 N·m, 2.5 is too fine (lymb).
- **J2:** both motors added up, each with its own stored sign.
- **After a touch** the arm stays that way until a person releases it. A new target from the computer releases nothing. After a restart of nerv the arm is off until a person starts it anyway.
- **It's a program.** If nerv hangs, the motors keep their last target for 100 ms and then let go. An arm lying on somebody then stays there with its weight.

## List of joints (torc drives, not the mini)
**nerv owns it** (coordinator 2026-12-22), nogn brings the message to a person. Needed before any session with torc drives, *nothing written*. What a drive sends: ecto/torc PR #24, `firmware/torc-a27/REPORTS.md`.

- **One entry per joint:** port and bus, node number, motor serial number, name ("left knee"). Kept in nerv's flash, two copies with checksums. Both bad or empty: no arming. **A new nerv board starts empty,** so swapping nerv includes entering the list, checked joint by joint.
- **Entered by a person only,** motors off, with the head's screen or a service tool. nerv shows an unknown serial number, it never takes it over.
- **At every start, once the ports are on and before any motor is enabled** (the drives have no power earlier): wait up to 3 s for number and condition of every listed joint. Wrong serial number, two serial numbers on one node, a drive that isn't in the list, or silence: **no motor of the whole robot is enabled, the motor ports go off again,** and the joint's name is said. A robot with one leg joint missing can't stand.
- **While running, 3 s is only for the message.** Losing contact is handled at once by the rules for a lost motor, much earlier than 3 s.
- **"Move neither" holds only while the motors are off.** Two serial numbers on one node, or a wrong one, seen while standing: no torque is cut, slow sit, then no new start. Cutting it would drop the robot.
- **"Number used twice" (condition 32) while running:** tell a person at once, finish the step, slow sit, no new start. **nerv stores it the moment the report arrives, so that it survives a power loss, and refuses to start until a person has checked both drives and says so** (coordinator). A clean report after a restart clears nothing: the drive can only store it once its motor is off, so nerv's record may be the only trace. Written to a spot in flash that was erased beforehand, because erasing while running would stop the processor for too long.
- **Test firmware on a robot: no motor of the whole robot is enabled, and the reason is said.** Any one sign is enough: top bit of byte 7 in `0x300` + node, "BENCH ONLY" as serial number, node number 127, any message from `0x500` to `0x6FF`. Robot drives have 1 to 126. **Nothing else may use `0x500` to `0x6FF` on those buses;** none of nerv's own messages does. Seen for the first time while standing: slow sit, no new start.
- **A drive that restarted while running** has to show its serial number again before it gets a command. Until then it counts as lost.

**Swapping a motor or drive:** power off and swap; give the new one its record with this joint's node number; **enter the new serial number for this joint only;** power on, the robot names the joint and the person checks it's the one they worked on; done when no message is left for it. Two motors that changed places are two swaps.

## Limb messages (nerv to torc)
**The mini has no torc drives, all its joints are RobStride** (coordinator 2026-12-22). This table is for later. The current draft is in ecto/torc PR #12, "Supply current limits": two limits and a counter inside each command, at least every 10 ms, fallback after 30 ms, raising only 40 ms after the cuts and once the drive has confirmed them.

**RobStride, the mini:**
- nerv works out the torque each motor may have from its measured speed and the bus voltage, and caps **every** command before it goes out. `limit_torque` is a fixed ceiling on top, written and read back at each start.
- Check against the measured port current (`IMON`). Over the share for 0.1 s: lower that limb's caps in steps.
- **Order when it gets tight:** both arms, waist, the leg with less load, the carrying leg last.
- **29-bit mode only.** Checked at every start, otherwise no arming. In the 11-bit mode the frames would collide with torc's.
- **J2 speed** (coordinator, lymb): both J2 motors in position mode CSP, `limit_spd` (`0x7017`) = 2.5 rad/s, like J1. Write and read back at every start and after any motor restart, before anything is enabled. One silent or different: enable none. A motor that reports "not enabled" while running has lost its limits: treat it as a new start. J2's range is -60 to -4° at the joint (0 = at right angles to J1's axis, minus = outward). Its two motors turn in opposite directions: one stored sign each, set after a jog on the real arm; without it no enable. **The two must agree** (lymb 2026-12-22, *proposed*, both numbers adjustable until the gears' play is measured on the first arm): report from 1° apart, fault from 2°, three readings in a row. At start-up a fault means no enable. While running: hold and report, never switch off, because the arm would fall. Each motor then holds the angle it reads itself, so the two don't push against each other. **During a sit** the whole arm goes limp instead, with the same mark as a blocked arm (coordinator 2026-12-22). **Outside a sit** (lymb, *proposed*): hold for at most 2 s, in mid-step until both feet are down, then nerv lowers the arm itself: J1 to 0° at 1.5 rad/s at most, J4 straight, both J2 motors by the same amount from their own readings at 0.3 rad/s to -10°, within 10 s. Past 3° apart on the way: J2 stops and holds, J1 goes on. Then the arm is off until a person has checked it. nerv ignores the head's targets for that arm meanwhile. **J2 stopped:** hold and wait for a person, report again after 5 minutes; limp only if a J2 motor gets above 90 °C (about 6 W each at 60° outward, calculated). **One of the two clearly wrong** (its reading jumps, the other stays smooth and on the path): that motor gets no torque at once, the other lowers the arm alone (up to 5.6 N·m, 6 allowed). Not clear which one: both hold. Both zeros are set in the same pose with the arm assembled.
- **Arm limits for the first tests** (coordinator, lymb 2026-12-22, `arm/build/MINI-BUILD.md` section 4, `3ddea362`; *not written*). **No powered arm test until these limits are written and tested,** here or in a bench program with the same limits. J1: 0° hanging, plus = forward.

  | Set by a person, per arm, stored | J1 | J4 (elbow) |
  |---|---|---|
  | **nothing (default): elbow strapped straight** | -60 to +60°, 1.5 rad/s | **not enabled** |
  | "elbow free, swing test passed" | the same | -45 to +45°, 2.5 rad/s at most |
  | "spring fitted" | -75 to +90°, 2.5 rad/s | its normal limits |

  - Unreadable setting = default. Limit missing, angle unknown or sign not checked on the real arm: that arm isn't enabled.
  - Every target is cut to the limit before it goes out. Past a limit only targets that lead back are accepted.
  - **Already past it when enabled:** nothing moves by itself. Hold, report, wait for a command that leads back.
  - **More than 3° past it while running:** hold, report, then lower towards 0° at 0.5 rad/s at most. Only while the angle can be believed; if it jumps or goes silent, treat it as a lost motor.
  - **Strapped elbow:** J4 without torque, its angle is still read. **More than 10° from straight, or no reading: J1 isn't enabled** (lymb's proposal). **While J1 runs, keep reading J4:** past 10° or silent = the strap has come loose. Hold, report, then lower J1 slowly as above (lymb). By the RS00 manual the answer to the stop command (type 4, byte 0 = 0) carries the angle, also when not enabled. *Bench,* on an RS00: power off, turn by hand to angles on both sides of zero, power on, compare.
  - **Angle without enabling:** see the bench point above. **`zero_sta` (`0x7029`) = 1 on every arm motor,** saved, read back before every enable (lymb). Otherwise -10° reads 350° after power-on and every limit here is wrong. **J3** goes from -190 to +90°: a reading above +90° plus a margin means minus 360°.
  - **Lean over 20°** (nerv's own `U26`) for 0.1 s: J1 not above +60°, and slowly back below it. +90° only after the lean was under 15° for 1 s and with a new command. Sensor silent or wrong: same as leaning.
  - **0.35 kg in the hand:** nerv has no sensor for it. It stays a rule for people.
  - All of this ends when the program hangs. It doesn't replace the stop.
- **A tripped motor port stays off until a person acts** (coordinator 2026-12-22, *not written*). The port chip latches (`VALUES.md`, "Ports"), but it forgets that when its enable drops, at a stop or a restart. So: on `PORT_FLT` with a port's output gone, take that port's enable away at once, store the port in flash, and never raise it again without a person. Port back only when it reads below 5 V. The hardware side is the shared trip cell in `VALUES.md`.
- **A torc that restarted or dropped off the bus is never enabled again by itself** (coordinator, torc). It's a lost motor: stop or controlled sit, reason stored, only a person's new start enables it.
  - **Record a silent torc** (audit, torc 2026-12-22, *agreed, not written*): nerv keeps it, in flash, until a person has seen it. **One drive misses its messages for 100 ms while at least one other on the same port still answers:** drive's serial number, joint, time, port voltage and current, who still answered. Not while a stop is on, the port is off or the whole bus is silent. If it was alone on its port, nerv stores that nobody could be compared. **Not recorded while a restart nerv ordered itself is under way** (torc), but recorded if the drive isn't back after a set time; that time stays a setting: well over 1 s, because the drive listens first and then runs its start test (torc firmware); the figure comes from their measurement. **A tripped port is stored too, until a person has seen it:** then all its drives go silent together and the record can't say which one it was. **Such a port stays off, also after a restart, until a person confirms that every drive on it was measured** (audit; not written). **Per port nerv also stores overcurrent and low voltage, each with a time,** surviving power off: torc needs that to tell a watchdog restart from a burnt clamp. **Added to the same record later** (torc): whether the drive came back, after how long, and the reset cause it then reports (watchdog flag in its status message); "not back" and "no cause reported" are stored as such. A restart nobody ordered is recorded too, also a watchdog one, and counts as an event until audit has decided otherwise. It locks and stops nothing by itself; the stop rules below stay.
    - **For the watchdog rule** (torc `PROTECTION.md`, `b190f6b`, *not written*): all reset causes the drive reports, not only the watchdog. Watchdog restarts counted per drive since its last service, in flash; **at the second one the drive is out** until the cause is found. Until the drive reports all causes, each watchdog restart counts as a clamp event.
    - **Overcurrent around that moment:** nerv's own, and what the other drives report. It is "seen", "looked fast enough, nothing seen" or **"not known"**, never just "nothing".
    - **What nerv can catch on a limb port, as drawn** (by hand, not tested): the hardware trip at 44 A (39 to 50) in a few us, stored by the chip until read. Below that, current through a filter of 47 us: a peak of about 0.15 ms or longer shows nearly in full, *if* the program samples at least every 50 us (not written). Shorter ones under 39 A: not known. **Voltage per port only over I2C, so dips of a few ms are missed: always "not known" for now.** Catching them needs a comparator or a fast input per port, not drawn. **Not needed: audit agrees that the current is enough** (2026-12-22), so no low voltage in the record.
    - **The record holds** (*not written*): port tripped or not; the highest current on the port from the drive's last normal message to its first one after the restart, **above 20 A counts as an event**; whether sampling ran without a break over that whole time. If not, "not known", which counts as an event too. A port may carry more than 20 A in normal use (17 A for 0.6 s is the planned limit, 35 A for 0.3 s passes the hardware), so a hard movement of the other drives also counts. **Accepted that way** (torc): it errs on the safe side. **Also stored: the drive's own input switch** (audit agrees): open, closed or not known. Only "closed" is fine; "open", "not known" and no answer each count as an event. Format (torc draft PR #24, `firmware/torc-a27/REPORTS.md`, "The input switch", *planned*): message `0x480`, byte 0, only the top two bits (mask 192): 0 not known, 64 open, 128 closed, 192 not known. Reset causes: byte 4 of the same message, 0 = not known. **The first answer after the restart is stored and never overwritten:** "not known" stays an event even if "closed" comes later. No answer = not known.
  - **Silent torc = "drive gone, input switch probably open".** Releasing it takes the 48 V away: a person starts it, the robot sits or hangs and a person confirms that, every drive on the port is disabled and still, port off until it reads **below 5 V and for at least 45 s** (torc, calculated), port on, drives stay disabled. The same drive silent again: port stays off, inspect the board.
- **Low voltage:** RS00 and RS02 are specified from 24 V, RS06 from 15 V, fault at 12 V.

For torc, all *proposed*:

| Item | Value |
|---|---|
| Content | regen limit and current share, in one frame per torc |
| Rate | 100 Hz |
| Counted as lost | after 30 ms |
| No message yet | regen zero, current at the default |
| Message lost | the lower of the last limit and a stored fallback |
| Default current | 10 A divided by the number of motors on the port (3.3 A each with three) |
| Cutting a share | effective at once |
| Raising a share | only after the other motors' cuts have had 30 ms to act, so the sum never goes over |

- **Against the trip:** a limb port opens after at least 0.85 s (1.6 s typical) above about 16 A (14.9 A at the low end). Measuring, sending and acting takes about 40 ms.
- **Messages can't prevent the instant trip** at 39-50 A. Fixed limits in the motors must keep the sum on one port below 38 A. torc proposes 7 A each with three on a port (not confirmed by its firmware).
- **RobStride** has no bus-current message. nerv limits it through the motor's own torque or current limit and counts it at that worst case.

## Every reason to refuse arming (panel blink codes)
Agreed with kore: red, 1 s on, then the code as short blinks, then a 2 s pause. Several reasons: the panel shows the lowest number, the head gets all of them as messages.

| Code | Group | Reasons |
|---|---|---|
| 1 | Stop button | press test missing or older than 4 h; a contact open; contact 2's resistor shorted; foreign voltage on the stop wires; latch self-test failed; backup timer test failed |
| 2 | USB cable plugged in | `USB_SEEN` high |
| 3 | Pack | above 51.8 V; too low or too cold; warning from hart; breaker tripped; precharge failed |
| 4 | Brake | board silent or plugs out; a channel failed; a limb diode shorted or open |
| 5 | Wiring or motor | 5 V too low; frame reading not normal or its test failed; port tripped; port 5's off-check failed; neck opened under power; CAN timeout not read back; a motor or torc missing; current limits too high |
| 6 | Panel or cooling | panel lost; its 3.3 V wrong; fan lost; too hot; a temperature sensor missing |
| 7 | Head | head doesn't start; module has no power (kore, panel plan). The label tells people to let a running write finish first |

## Arming checks (each start, each with its own reported reason)
**After the voltage watch has tripped, or the 3.3 V or 5 V was ever out of range:** store it in flash. No arming, also not after a restart, until a person has checked the board and cleared it (coordinator 2026-12-22). A dead processor doesn't arm anyway; the hardware part of this rule is still to be drawn.

**For all first tests:** a separate switch or pull-out plug in the pack lead, outside the robot and within reach, that can break the full current at 58 V DC.

1. Pack side no higher than 51.8 V nominal (51.18-52.42 V). Hardware keeps the limb ports off above it; firmware reports why. `U38` does it in hardware by making the arm edge a stop. The processor has no pin on `HV_BLOCK` any more: with both latches stopped and `ARM_HOLD` low, `ARM_D_M` high without `BRK_BAD` means "pack above 51.8 V". Read it only while the button is released, because `ARM_HOLD` has to be low for it. `U3` measures the pack as well; check that first.
2. Brake board answers with its square wave, and each channel passes its self-test: current pulse right, and each of its two switches proven to block alone. Leave time between channels to recharge: a 100 us pulse takes about 4.4 V out of 1,000 uF.
3. **Breaker or port stuck on** (audit; *proposed*):
   - **Breaker:** whenever the robot is disarmed, `VBUS48` (measured by `U3` behind the breaker) must be near 0 V. At start before the precharge, and after every stop once the capacitors are empty. Above 5 V after 10 s (*times to be measured*): `Q2`, `Q3` or `Q4` is stuck. Store it, no arming.
   - **Ports 1-4 and 6:** after the precharge with all ports off, every output must read near 0 V. On the boards up to now nerv can't measure these outputs itself, only port 5 (`P5_VS`): **no walking with them** (coordinator 2026-12-22), and on the bench a person measures ports 1-4, 6 and 7 before every arming. **The next board** reads all of them itself, see "Port test".
   - **Requirement for the brake board:** read every port's output, the waist port included, and report any that has voltage while it's switched off. nerv then refuses to arm.
   - The second transistor of a port (blocks backfeed) stuck on isn't found by either.
   - **Port test (next board; drawn, not signed by audit, not simulated).** `U65` (ADS7128, I2C address `0x10`) reads ports 1-4, 6, 7 on AIN0-AIN5, port 5 on `P5_VSM`. `PT_ON` (AIN7) switches a small test current on, at most 27 mA for all motor ports together. The order:
     0. **`PT_ON` is never high for longer than 200 ms (*proposed*), whatever happens** (condition from audit for `R385`/`R406`): a hardware timer in the processor starts before `PT_ON` goes high and switches it off again, also when a reading fails or the I2C bus hangs. **Gap:** `PT_ON` is an output of `U65`. If the processor hangs in that time, it stays high until the watchdog's restart writes `U65` anew. The restart must do that first.
     1. **While stopped, `PT_ON` low:** every motor port must read near 0 V. Otherwise wait for it to empty, then fault.
     2. **Still stopped, `PT_ON` high:** the motor ports must **stay** near 0 V, because the stop line blocks the source. Any voltage: a switch of the source is stuck, no arming.
     3. **Port 5, before it is switched on:** `PT_ON` high, it must rise at a plausible speed. Twice as fast = `R385` or `R406` shorted: no arming (audit). It has its own branch, which a stop doesn't switch off.
     4. **After both latches are armed, every port still off:** `PT_ON` high. Each port must first read low (**only before the first push**), rise above 10 V at the stored speed, and fall again after `PT_ON` goes low. **Up to four pushes of 200 ms, at least 800 ms between them** (audit agreed 2026-12-23), because of the 47 uF at the limb ports. The ports keep their charge meanwhile. Not above 10 V after four: no port comes on. Enough for about 2,000 uF in all; more only makes the test refuse.
        - **Speed of the rise, motor ports** (audit): "twice as fast" says nothing any more, with and without motors differ by far more. Measured **once per robot with its motors on** and stored. At every start: more than 1.5 times as fast or as slow = no arming until a person has looked. Motors changed: a person confirms the new value. Also once per board without motors. Port 5 keeps the old rule.
        - **One shorted port holds the shared line down, so none gets above 10 V.** All stay off. The message says "one of these ports", never a single number.
     5. **Ports on one at a time, motors not enabled:** after each one, every port that should still be off must stay near 0 V (audit). This finds two shorted diodes that join two ports.
     6. **Voltage on a port that should be off, at any time:** message with the port's number, store it, **no arming while it's there** (coordinator 2026-12-22).
     7. High before the test, no rise, or no fall: that port stays off until a new arming, with a message. **Never run it on a port that is on, and never use it to call such a port safe.**
   - **Charge first, then switch on (ports 1 to 4; drawn 2026-12-23, by hand, not simulated, not signed, not written).** The port test above stays and comes first. `VALUES.md` has the numbers.
     1. **Tests at every start,** motors not enabled, every port empty (`U65` near 0 V):
        - **EN of each port high, `PCH_ON` low, 100 ms:** all stay at 0. Voltage = `Q100` stuck on, or the port's comparator or memory says "charged" by itself. This is audit's test of each comparator.
        - **`PCH_ON` high with no EN:** all stay at 0. Voltage = that port's `Q11n` is stuck on.
        - **One EN high, `PCH_ON` taken away again after about 1 ms:** the port stays part-way up and must not jump to the bus. A jump = its mark sits too low.
     2. **Once after the breaker has closed: wait 2 s.** The charging chip first waits 0.45 to 1.5 s for itself (audit), or the first try fails for no reason.
        **Order for a port:** `BRK_BUS` within 9 V of the pack, port reads empty, EN high, wait 60 ms (the chip's gate supply), **the port must still read 0** (otherwise a diode `D140n` of a port that's on is shorted), `PCH_ON` high. It must reach the bus within 50 ms. `PCH_ON` low.
     3. Read port and bus with `U65`/`U3` during the rise: the jump may only come within 4 V of the bus.
     4. Then the current: above twice standby = port off, message (audit). **No motor is enabled before that.**
     5. **One port at a time.** Failed: EN low, 30 s rest, at most three tries, then only after a restart. The rest is also there for `Q100`'s heat. Hardware itself only enforces about 1 s.
     6. **A port must be empty before EN goes high.** The memory needs an edge. A port that is still charged makes none and stays off; that's safe, but the message has to say so.
   - **A trip:** INP stays high, so the port chip stays latched until EN goes low. The comparator can't clear it. **`U7` must not take EN away by itself after a trip,** it stores the trip first; only a person clears it.
   - **For the service notes: a port plug can carry the pack's voltage after a stop** if both switches of the source are stuck. Measure before touching.
   - **The 1 uF behind the clamp diodes of the sense pins** (audit 2026-12-23): **once per board also the capacitance of each one,** without power, because an open one still reads 3.3 V. And measure each `_CCP`, `_CCN` and `_CCI` point once per board and at every service, meter of at least 10 MOhm. 3 V or more is right, near 0 V is a shorted capacitor. Before free walking the board has to notice that by itself.
   - **What it can't see:** a short that lets the port rise above 10 V, and any short that appears later. So, **after closing, one port at a time: current above standby = port off** (coordinator 2026-12-22). The same check at every standstill with the motors commanded to zero. The limit is conservative until rose has measured the standby current of each motor type. This is against heat only; no stop depends on it.
   - **While the other ports are on,** a port that is switched off must read near 0 V. Voltage there: fault, no new arming.
4. Each limb diode: with ports off and the brake bus charged, every limb output must read near 0 V (not shorted). With one port on at a time, a brake pulse must draw current through that port (not open).
5. Every RobStride reads back its CAN timeout (task 9b).
6. `USB_SEEN` low, and the frame reading tested and normal.
7. Every torc reports its fixed bus-current limit and limb position. The sum per port must be 38 A or less. **Gap:** RobStride has no bus-current limit that we know of, so this can't be guaranteed on a mixed port.

**Brake fault while moving:** don't cut the limbs, because moving motors still return energy. Tell nogn, slow sit (["Which reaction in which case"](#which-reaction-in-which-case), row 5), then disarm. **Don't lower a feedback or damping limit before it sits** (2026-12-22): a joint that isn't allowed to brake drops its load. A normal sit returns almost nothing in simulation, a push or a blocked arm does (`VALUES.md`), so this is only for the overhead support until the brake board exists. Do this at the **first** failed channel, RobStrides first. If the second channel fails during that stop, nothing holds the bus under the RobStrides' 60 V rating. *The exact sequence is still to be agreed with torc firmware and nogn.*

## Gaps: still depend on firmware, or not covered
1. **Regen.** Until the brake board exists, nothing absorbs it: the input diode blocks it from the pack.
2. **Precharge into a short: closed in the schematic, not tested.** `U34` limits each precharge to one pulse of about 50 ms every 10 s, whatever the firmware does. `R10` is now 100 ohm: 25 W into a short, against about 33 W on TE's curve for 50 ms every 10 s.
3. **`Q15` shorted: closed in the schematic, not tested.** `Q38` is a second switch in series with port 5. Finding a shorted one is still firmware (item 4).
4. **Hung MCU: the robot may fall.** This stays true until a bench test on a real motor passes.
   - Planned: a hardware latch holds the ports for about 200 ms through a reset, then opens them. A second reset within a minute opens them too. STOP beats the latch. In the schematic (`U35`, `U36`, `U41`), not simulated; the one-minute lockout's capacitor isn't settled.
   - Target: under 50 ms from the hang to the first command (hold the measured angles). *Proposed* budget: watchdog detects 20 ms, reset and clock start 5 ms, CAN controllers up 10 ms, first command to every motor 10 ms, spare 5 ms.
   - If the test fails, a small second controller must send these commands. Board area and a way onto the limb CAN buses are to be reserved for it.
   - After a restart the firmware may only hold and do the slow sit. Driving again needs a deliberate arm command.
5. **Brake.** nerv's side (limb diodes, precharge, plugs) is in `nerv.loon`. The brake board isn't designed.

## Wiring rules
- **No second connection to pack minus** (chassis, charger, USB, debugger). If the pack is connected backwards, nerv's ground sits at pack +, and that path has no fuse.
- The brake board's two plugs (`J17`, `J18`) must be in before arming. nerv must refuse otherwise.
- One nerv per max pack. No two max packs in parallel.
- Never connect or disconnect `J15` with 48 V on.

## Required before every powered test
**Tick every line, with name and date. One line missing: no power** (coordinator 2026-12-22). Until nerv's own start test for `Q1` exists.
- [ ] Pack unplugged for at least 10 minutes, both brake plugs unplugged. `VIN_F`, `VIN` and `VBUS48` each measure below 5 V against GND.
- [ ] Meter on diode test, **plus on `VIN_F` (`F1`, the end toward `Q1`), minus on `VIN` (`F3`, the end toward `Q1`): 0.3 to 0.7 V.** Written down: ____ V
- [ ] **The other way round, plus on `VIN`, minus on `VIN_F`:** climbs and ends at "open" or above 1.5 V. Give it 30 s, capacitors charge first. Written down: ____
- [ ] Near 0 both ways: `Q1` is shorted. **"Open" both ways: `Q1` or a joint is broken.** Either way: no power, board out.
- [ ] **Neck turn motor unplugged,** until its slip clutch and end stops are fitted and tested (audit 2026-12-22). Not enabling it isn't enough.
- [ ] **Once per board, before its first powered test: both traces of each doubled gate line measured one by one** (audit 2026-12-23), because nothing notices a single broken one. How to measure them apart is decided at layout: they meet at both ends. Written down with the board's number.
- [ ] Both brake plugs back in, before the pack.
- [ ] **After the test, before anyone touches the neck:** outside of the neck measured, 48 °C or below (audit 2026-12-22). Written down: ____ °C
- [ ] **The person with the stop button watches the legs the whole time and presses at the first leg that gives way, sticks or shakes** (audit 2026-12-22). nerv doesn't notice a leg motor that still answers but is limp or jammed. Nobody else notices it either. This line belongs in every written procedure for a powered run.

*The voltage ranges are proposed and still have to be checked on a good board.* **nerv's own start test is a requirement** (coordinator), in before free walking (audit). Its limit has to follow from the smallest current at that moment, because the diode's drop depends on it.

## Before the clamps are fitted
**Measure every SMBJ58A at 1 mA and only fit seven together that lie within 1 V of each other** (brake 2026-12-22, from multisim's run, predicted). They are `D3`, `D61` to `D64`, `D66` and `D87`, all on one bus as soon as the ports are on. If one conducts earlier than the rest, it takes most of a pulse: safe only up to 0.14 J from all motors together, 0.24 J with the four 20 uF at the ports, about 0.31 J sorted. **Until the clamps are measured: at most 0.11 J from all motors together after 60 V** (audit 2026-12-22).
- By the sheet they start at 64.4 V or more, so a 60 V supply isn't enough: 80 V behind a resistor, limited to a few mA. **Not safe to touch.**
- **So a fab can't fit these seven from the reel.** On an order they stay off the board and are fitted by hand. Write the seven values down with the board's number.

## Bench tests before relying on any of this
One plan, owned by nerv, with lymb, rose and gryp. In this order:
1. **Worn chuk pin** at 8 A for 0.3 s, and 3.8 A steady (gryp). It decides whether two pins per net are enough: with one open, the other carries everything.
2. **CAN timeout** (`0x7028`): which frames reset it, whether the motor stays stopped when frames return, how exact 100 ms is, and whether the setting survives a power cycle.
3. **What the motor does after a timeout,** loaded: torque, bus voltage, time to stop, `damper` at 0 and 1.
4. **Restart in 50 ms,** first command holds the measured angles: no torque step.
5. **`limit_spd` (`0x7017`)** in operation control mode, and damping past 7.6 rad/s at several Kd values: torque and bus power.
6. **Unpowered motor on a live CAN bus,** and what voltage its CAN pins take.
7. **Input capacitance** of each motor type, and of each complete limb at its plug. **From two AA cells (about 3 V) through 10 kohm, starting at 0 V, no bench supply;** 100 kohm if that is too fast to film (lymb, coordinator; last step of brake's friction test, #236). Cell voltage, resistor, three times and the end voltage are written down: well below 3 V means a diode in the way, and the figure doesn't count. The label's 10 minutes (kore), the port's switch-on and the 300 uF on the bus depend on it.
8. **XT30(2+2)** at 35 A for 0.3 s, repeated. **Reversed battery** at -50 V, current-limited.
9. **E-stop:** press the button and time every port and `VBUS48` down to zero, hot and cold, then again with one part failed at a time (`Q7`, `U5`, `U58`, `Q6`, `Q52`, `U4`, `U48`, `D9`, `D82`, `D83`, each contact shorted, the cable grounded). No release may restart anything.
10. **CAN timeout (100 ms) on a loaded bus:** it must never trip in normal running.
11. **MCU dead for 10 minutes** with ports on.
12. **Reversed battery with the bus still charged.**
13. **Dead short on `VBUS48`** with the full 1.0 uH battery lead: `VIN_F` at most 95 V, above 80 V for at most 10 us and above 60 V for at most 20 us, `Q2`/`Q3` unhurt.
14. **Motor housings,** each type (lymb's list): unplugged, housing to minus, plus and both CAN pins, leads both ways round; output disc to housing at several angles; capacitance to minus; powered at 48 V through a current limit, voltage from housing to minus. No high-voltage test on a complete motor.
15. **5 V cut-off (order gate, before the chips behind `U58` are fitted):** peak on `+5V_BK` at the capacitors with `U5` bridged from input to coil, at 54.8 V, with the coil at no load and at 1 A. Once with the capacitors at about 85 C, once at -10 C or colder. With the fast trip working, and without it if possible. **Above 5.7 V the chips aren't fitted.** An ordinary board should read about 5.2 V, at most 5.43 V (audit, calculated). Above 5.45 V: stop and recalculate, even though it's below 5.7 V. Also with `R23` lifted. Measure `R316` before and after. Measure the peak at `U28`'s pins too: two of the four 100 uF sit 17 and 22 mm away from it.
    - Second step, only if the first passed: fit `U28` and `U56` alone and measure the peak at `J5` with kore's 100 uF. The panel's fan is only rated for 5.5 V.
    - Then, with the chips fitted: `TP1` to `TP2`. 5 V lost with a USB cable in: breaker and ports 1-4, 6 and 7 must open. Every row of "Each supply alone", dying and coming back.
16. **Plugs:** `J4`, `J5`, `J18` and `J20` with real parts, forced and turned round.
17. **Stop readings:** `STOP_R1` and `STOP_R2` in every state of the table, hot and cold, and with 48 V on a wire through kore's lead board. Two cases by name (kore, audit), with nerv's own reading of `STOP_R2` noted each time:
    - **`R188` shorted, 5 V set to 5.1 V:** at most 4.41 V on the wire, and only the warning, no sit. If nerv's reading comes closer than 16 mV to the 1.90 V limit, that limit becomes a warning only.
    - **48 V through 10k on `STOP2_NC`,** not only a solid 48 V: at least 5.09 V on the wire, and the sit must come. Repeat with 36 V: at least 4.53 V, and at least the warning.
18. **Port timer:** walking-like pulses above 16 A (0.15 s on, 0.3 s off) for a minute must not trip a port, nor 17 A for 0.7 s with 1 s pauses, ten times (rose). A steady 17 A must. **Next version** (rose): 32 A for 0.3 s, 8 A for 0.5 s, three times in a row, must not trip either. If the timer doesn't empty in between, it will.
19. **Contact 1 at low 5 V, cold (order gate: before ordering):** contact 2 held closed with a jumper. Lower `+5V` from 4.75 V in small steps until `U52` stops the board by itself (2.87 to 2.99 V on `+3V3`), and open contact 1 at each step. Latch 1 must stop every time. **With the filter fitted, and once more with one of `C219`/`C220` bridged; note the time to latch 1 at every step.** Calculated by audit: `Q7`'s gate gets 2.68 V at `+5V` = 2.87 V and needs 1.66 V at -10 C.
20. **Offset between `U42` and the battery plug's contacts** at 25 A.
21. **5 V start-up:** at -10 C or colder and warm, at the lowest pack voltage, with the largest load: panel connected, all CAN chips awake. `+5V` must rise once, without dips, and neither latch may arm. Then measure the lasting 5 V current; above 0.85 A stop and recalculate. Also switch the pack off and on again within 0.2 to 1 s: `C215` empties slowly, so the panel may start without its delay. Load steps at 295 kHz, cold and warm.
22. **Port timer emptying,** on one TPS4811 board: 20 A for 0.5 s, then 5 A. `TMR` must be under 0.1 V within 0.1 s. TI describes a pulldown switch but gives no resistance. Also on the input breaker's values: 38 A for 0.3 s, twice, 1 s apart, must not trip. And 38 A for 0.3 s, then straight to 28 A for 2 s (hart): `TMR` must fall from the moment of the change. TI gives no value for how far the current has to drop before the timer lets go; if 28 A isn't low enough, the breaker trips after all. **Open until measured.**
23. **Port FETs in a long overload:** 16 to 44 A may last up to 2.35 s. At 44 A each PSMN5R5 takes about 11 W cold and near 20 W hot, the 2 mohm shunt 3.9 W (multisim). Their heating over 2 s isn't checked yet. **Order blocker.**
24. **Port 6 arming delay:** `HEAD_ESTOP` pulses of 20 us to 1 ms. After every pulse that disarms, port 6 must stay off for at least 150 ms.
25. **No pack, no walking** (robot on the overhead support): pull the pack, stop its messages, freeze the sequence, send a wrong checksum and clear each bit, both standing and in mid-step. Every time: no new step, sit with the right reason, no walking until a person enables it. Also switch the head off in the crouch: nerv must hold it until the 60 s timer cuts.
26. **Battery swap:** restart nerv's processor and crash it at every step. Port 5 must stay off. Time `P5_OUT` down to 10 V with the real head.
27. **Pack test:** stop the heartbeat, restart nerv and leave the request on for a minute. Port 5 must come back every time.
28. **Input spike:** dead short on `VBUS48` as in test 13, and watch `U1`'s gate and ground pins and `U3`'s inputs. At most 100 V from gate to ground and 85 V at `U3`.
29. **Contact 1 filter:** open contact 1 for 0.1, 0.3, 1, 5 and 10 ms at 4.75 V, warm and at -10 C or colder. 0.3 ms must not stop, 5 ms must always stop.
30. **Power button while both latches are armed** (coordinator 2026-12-22), hot and cold, at the lowest and highest 3.3 V. Watch `STOP_Q`, `ARM2_Q`, `ARM_D` and `VBUS48`:
    - **Press and stop together:** open contact 1, contact 2 and both, from 50 ms before to 50 ms after the press, in 1 ms steps. Neither latch may come back armed.
    - **Held or bouncing** through a stop, then let go: nothing arms.
    - **One latch stopped, the other armed,** both ways round, then a press with `ARM_HOLD` high: the robot must stay off (latch 2 alone may arm again), and latch 1 sees the press at least 10 ms before latch 2's clock (audit's case).
    - **Contact 2 alone open for 1 to 20 ms, 0 to 0.5 s after a press:** latch 2 may arm again, but the ports must stay off (firmware, `KILL_R`).
    - **After every kind of stop** (contact 1, contact 2, `J7`, watchdog, backup timer, supply dip) with `ARM_HOLD` low by mistake and the button pressed again: all port enables stay low until the complete arming sequence has run (coordinator 2026-12-22, fixed requirement).
    - **Second press of the self-test on a hot board, ports off:** both latches must arm (leakage on `STOP_KILL`).
    - **Power-up, and 5 V falling slowly and fast,** with the button pressed and not: both latches stay stopped.
    - **Pressed during a real brake board fault,** and with the pack side at 52 V: the robot keeps running, and the reaction to the fault is the same as without the press.
    - **Pressed within the 56 V peak** after a sudden drop in current: the power stays on.
    - **Compare:** measure how long the pack side stays above 51.18 V after 40 A is cut off.
31. **Panel plugged in without its 5 V** (kore), hot and cold, button released and pressed: `BTN_PWR` must stay at 2.5 V or more when released (kore, calculated with 3.3 V at 3.0 V), and `U50` must never read a press nobody made.
    - *Proposed* (kore): a sit that started because the panel was lost is finished even if the panel comes back.
    - Also measure `BTN_F` and `BTN_F2`, on a **hot** board (audit, kore).
    - **`U60`'s cut-off, without 5 V on the 3.3 V rail** (audit 2026-12-22; also at every service; *by the drawing, not tried*). Motors unplugged from ports 1-4, 6 and 7, robot in its support.
      1. Measure `TP2` and `TP3` to ground with a 10 Mohm meter. `TP3` has to be 0.106 of `TP2`, +-4 % (about 0.35 V). It finds a wrong or open divider, which step 3 can't.
      2. Arm. Both latches on, `STOP_KILL` high, breaker closed.
      3. Join `TP3` to `TP2` with a lead through 1k. **Latch 2 has to stop within 2 ms and the breaker opens.** Latch 1 stays on, so it was really `U60`.
      4. Take the lead away: everything stays off until a new press.
      5. Write down date, hours, the two voltages and the result. Any other result: the robot isn't powered with motors.
      - **Once per board, before its first run with motors** (audit): step 3 again, but with an adjustable supply at `TP3` instead of the lead, slowly up from 0.35 V, **never over 3.3 V.** Write down where latch 2 stops: **0.42 to 0.48 V at `TP3`,** about 0.45 expected with 3.3 V on the rail. That stands for about 3.7 V on `+3V3`.
      - **"Too low" half:** once, on the first board, with `+3V3` lowered on the bench. Not part of the regular check.
    - **Voltage watch** (next board): `TP3` and `TP4` test only its "too high" half. **The "+3V3 too low" half has no test point:** lower `+3V3` on the bench and check that latch 2 stops and stays stopped.
32. **Port test source** (next board), with a real motor of every type connected, at 36, 50 and 58 V:
    - **After every kind of stop** each motor port must read near 0 V, also with `PT_ON` held high.
    - **Both source switches bridged:** the motor must neither move nor hold, also when it gets a command on CAN (audit). Measure voltage and current at the plug; expected at most the pack's voltage and 27 mA.
    - **A resistor of 100, 250, 500 and 1000 ohm on each port:** note which ones the test refuses at 36 and at 58 V.
33. **Nod near its ends** (gryp): force on a finger dummy, first touch and held, robot upright and leaning, ring new and worn. Below 50 N.
34. **Battery plug `J1`:** measure a real mated plug with its cable and bend from the board edge (coordinator). Planned: 50 mm. Same for the waist plug `J20` (height behind the board; distributor figure 7.0 mm, rose has room for 7), `J4`, `J18` and `J23` (4.3 mm, distributor), and how far plug and bend of `J5`, `J22` and `J23` stick out (planned 15 mm).
35. **Current ripple of the motors** (coordinator): current probe on the battery lead and at a limb port, every motor type, **a real RS06 first** (it decides the breaker's trip level), standing, walking on the support and stalled at its limit. Note frequency and height above the average. Compare with multisim's table before the breaker's trip level is fixed.
36. **Returned energy of one motor** (coordinator 2026-12-22; one of the first tests, much rests on it). A real RS06, because knee and hip carry the most.
    1. **Set-up:** motor fixed, output on a drum of 50 mm radius, rope, weight, 0.7 m of travel over foam, nobody under it. 48 V lab supply through a diode, so nothing flows back into it. **Behind the diode 100 ohm, 50 W or more, across the supply:** it takes 23 W all the time, more than one motor can return at these speeds. The robot's brake isn't needed.
    2. **Limits before power goes on:** speed limit 4 rad/s, torque limit 6 N·m, CAN timeout on, stop button in reach, and a mechanical stop at the end of the travel. If the bus goes above 55 V: stop.
    3. **Record** bus voltage and motor current between resistor and motor, in both directions, at least 1,000 samples a second, to 5 mA. Also speed, torque and winding temperature.
    4. **Zero run:** motor enabled, no weight, at 1, 2 and 3 rad/s. Its own consumption is subtracted.
    5. **Runs:** 2.3, 4.6 and 6.9 kg (1.1, 2.3 and 3.4 N·m), each lowered at 1, 2 and 3 rad/s, five times. All once with a cold motor (room temperature) and once above 60 °C. The cold one counts: it loses less.
    6. **Pass mark, set beforehand,** from rose's assumed losses (0.377 W per (N·m)², gear 85 %). Returned power, average over the steady part, at most:
37. **Freewheel diodes at the breaker's current** (coordinator; **before the breaker is drawn**): one string of two FSV20100V. A charged capacitor (some mF, 30 to 60 V) through a 2 mohm shunt and a transistor, one pulse of about 20 us, scope on the string's own pads. 50, 75, 90, 112, 150 and 225 A, at -10, 25 and 125 °C, five strings, single pulses with a pause. **Pass at 90 A** (was 75; multisim, strings share unevenly)**: at most 4.5 V at every temperature.** 225 A gives the number for one string alone (assumed 11.5 V). **The mark is withdrawn (audit 2026-12-22), it comes from runs with 5 nH. New one after multisim's fix. Then also measure the inductance:** the extra voltage while the current rises, divided by its slope.

       | Load | 1 rad/s | 2 rad/s | 3 rad/s |
       |---|---|---|---|
       | 1.1 N·m | 0.5 W | 1.4 W | 2.4 W |
       | 2.3 N·m | 0 W | 1.9 W | 3.8 W |
       | 3.4 N·m | 0 W | 1.4 W | 4.3 W |

       Plus 0.3 W for measuring errors (*proposed*).
    7. **Above that:** rose recalculates the sits with the measured losses. **Above 0.9 / 3.5 / 7.8 W** at 1 / 2 / 3 rad/s, nerv's ceiling is wrong as well: stop, and check every figure that rests on it.
    8. Then the same with an RS02 and an RS00, with their own losses and pass marks.

**"Cold" in this list means -10 C or colder, measured at `Q7`.** This is the coordinator's working number (2026-12-22) until Cam says where the robots will be used. An ordinary freezer at about -18 C is enough. Seal the board in a bag with a drying agent, and let it dry before anyone powers it in warm air. It's only the test temperature for the stop electronics and doesn't allow walking in the cold: the pack's 10 C limit stays.
