# Three LFP cells in the head: what changes on this board

Cam's decision, 2026-12-22: option B, three LFP cells in series, no capacitor buffer. The head keeps running when the neck's supply fails. **On paper, agreed with hart except for two points: 0 °C, and switching off with a hung pack program. Nothing is drawn or measured.** hart proposes the Lithium Werks APR18650M1B, 1.1 to 1.2 Ah, 30 A continuous.

**[D]** maker's sheet, **[C]** calculated, **[E]** estimate.

## Short version

- **The converters fit. The start and the software limits don't.** As drawn, the head would hardly ever start from an LFP pack.
- **Must change on the board: two resistors at `U23`.** The rest are numbers in the latch chip's and the head's programs.
- **Full Orin load works only with a pack that holds 8.1 V or more at 8.6 A.** That's 2.7 V per cell under load, and nearly 8 times the capacity of a 1.1 Ah cell per hour. hart: yes at 23 °C, probably at 10 °C with an aged pack, **not promised at 0 °C.** So the Orin slows down before the pack has to help, see "Load".
- **The neck charges, USB-C doesn't** (agreed, coordinator and hart). USB-C stays for data and service.
- **nerv still switches the head's 48 V off after a short break in the neck,** until a person comes. The head then has minutes instead of nothing.

## Voltages

| | Per cell | Pack |
|---|---|---|
| Highest while charging (hart) | 3.55 V | 10.65 V |
| Full, at rest | about 3.35 V [E] | 10.0 V |
| Most of the discharge, light load | 3.2 to 3.3 V [E] | 9.6 to 9.9 V |
| Lowest under load that I ask for | 2.7 V | 8.1 V |

Our 12 V rail always stands above that. **So the neck really feeds the head and the pack rests.** Today a full pack at 12.6 V carries the head down to 12 V first. That's gone.

## Every supply from full to empty

| Part | Needs | 10.65 to 8.1 V |
|---|---|---|
| `U24`, module supply | trips from 13.5 V up; no lower limit of its own | fits |
| Module (Orin NX) | 4.75 to 20 V, preliminary sheet, read by kore **[D]**. Our own target is 8.0 V | fits, about 0.1 V to spare over our target at the lowest point |
| `U6`, 5 V, and `U7`, 3.3 V | a little over their output | fit, also at 7 V |
| `U8`, amplifiers, microphones, fan, CAN | run from 5 V | don't notice |
| `U26`, `U27`, supplies of the latch chip | 3.3 V plus a little | fit |
| `Q15`, `U15` | U15 from 3.2 V | fit. `Q15` sees up to 4.5 V backwards now, takes 40 V |
| `D17`, 15 V clamp at the pack | stays quiet | fits, as loose as today |
| **`U23`, holds everything off at start** | **starts at 10.3 V (9.9 to 10.7)** | **doesn't fit.** A full LFP pack rests at about 10.0 V |
| Cameras `U814` | hang on `V12`, not on the pack | off without the neck, as today |

**New values for `U23` [C]:** `R853` 8.25 kΩ instead of 7.32, `R938` 243 kΩ instead of 147, `R852` stays 78.7 kΩ.

| | today | new |
|---|---|---|
| starts at | 10.3 V | **9.1 V** (about 8.8 to 9.5) |
| stops at, once 5 V is up | 7.15 V | **7.1 V** (about 6.8 to 7.4) |
| stops at before that | 9.8 V | 8.7 V |

9.5 V is 3.17 V per cell at rest, so a pack that's a bit used still starts. An empty LFP pack can recover past that. So hart's rule stays: after an empty cut the pack stays off until the button or a charger.

**The dip when the neck fails:** the rail falls from about 12 V to the pack's voltage, 2 to 4 V instead of almost nothing. `Q15`'s own diode carries it until `U15` has switched on, so for an instant about 0.7 V less than the pack: **about 7.8 V at 8.5 V under load,** over `U23`'s 7.4 V **[C, by hand]**. multisim should run that with the real capacitors.

## Load on the pack

| Head | At the pack | At 9.0 V | At 8.1 V |
|---|---|---|---|
| 40 W mode with a Wi-Fi peak | 70 W | 7.8 A | **8.6 A** |
| 40 W mode, everything on | 66.5 W | 7.4 A | 8.2 A |
| 40 W mode, speakers and microphones off | 58 W | 6.4 A | 7.2 A |
| 20 W mode with a Wi-Fi peak, the most while walking | 47 W | 5.2 A | 5.8 A |
| 20 W mode, speakers and microphones off | 36 W | 4.0 A | 4.4 A |

Loads **[E]**, currents **[C]**. **Switching the speakers off no longer gets under 7 A by itself,** the 20 W mode has to follow within the 3 s. hart's 8 A for 10 s and 10 A for 1 s still leave room for that.

**Run time:** about 11 Wh. 12 min at 47 W (hart). Finishing the step, standing and sitting takes about 10 s (rose, guess), 13 s in our older plan; with a clean shutdown I count 50 s, about 1 Wh at 70 W **[C]**.

**When the Orin has to slow down first** (coordinator). What decides is the resistance of everything between the cells and our plug: `(voltage at rest − 8.1 V) × 8.1 V / power` **[C]**.

| What the whole head takes from the pack | Current at 8.1 V | Highest resistance, full (9.9 V at rest) | half (9.6 V) | nearly empty (9.3 V) |
|---|---|---|---|---|
| 40 W mode with a Wi-Fi peak, 70 W | 8.6 A | 208 mΩ | 174 mΩ | 139 mΩ |
| 40 W mode, speakers and microphones off, 58 W | 7.2 A | 251 mΩ | 209 mΩ | 168 mΩ |
| 20 W mode with a Wi-Fi peak, 47 W | 5.8 A | 310 mΩ | 259 mΩ | 207 mΩ |
| 20 W mode, all but the computer quiet, or our own reduced mode with a Wi-Fi peak, 36 W | 4.4 A | 405 mΩ | 338 mΩ | 270 mΩ |
| Lowest step that keeps the cameras, 18 W (skul) | 2.2 A | 810 mΩ | 675 mΩ | 540 mΩ |

hart's estimates, lead and board included: **about 105 mΩ new and 180 mΩ aged, both at 23 °C.** Cold isn't known.

- **New and warm:** every mode, down to nearly empty.
- **Aged and warm:** 70 W only with a full pack. Half full it misses by a few percent. 58 W to half, 47 W to nearly empty.
- **0 °C:** if the cold makes an aged pack three times worse, about 480 mΩ, even 36 W is too much with a full pack. **Guess, has to be measured.** Until then under 10 °C: the lowest step, no walking.
- **The rule applies on the neck too:** the head only uses a mode the pack could take over at once. The neck fails without warning, and slowing down takes up to 3 s. Resistance and charge come from the pack's message, without them the 20 W mode when warm and the lowest step when cold.
- **The two reduced steps are plans.** Their power has to be measured on a real module.

## Charging

**From the neck.**

- The 12 V rail is over 10.65 V, and hart's charger can step up and down. Charging at 1 A takes about 11 W, so the 12 V converter has room for it outside the 40 W mode.
- At 11 Wh there's little to gain from USB-C, and with the head running it hardly charged before either.
- **What goes with USB-C charging:** 20 V on the board, `U12` with its memory, `D2`, `U17`, `D12`, the 15 V rule, and the "could USB-C reach the pack" cases. USB-C then needs its two resistors that say "device", and its data lines. An empty head is charged on the neck, as decided before.
- **What stays:** two switches in series, `U19` and `U48`. They still need another type, see `OPEN_SIGNATURES.md`.
- hart and the coordinator agree. The parts go in one step with the redraw of the charger side.

| For hart | Was | Proposed |
|---|---|---|
| Charge voltage | 12.45 V | **agreed: 10.65 V** |
| Charge current | up to 2 A, 1.8 A at the input | **agreed: 1.0 A,** 0.3 A from 0 to 10 °C, none under 0 or over 45 °C |
| Backup against overcharging | 4.30 V per cell, fixed in the chip | **agreed: BQ771824, 3.85 V,** 4 s |
| Cut when empty | 2.985 V per cell | **agreed: 2.63 V for 1 s.** Lower, and our `U23` lets go first |
| Charge left | voltage is enough | **agreed: hart counts it,** plus "enough for a sit and a shutdown" with 2 Wh |

### The charger on our board (proposal, 2026-12-22)

Decided by the coordinator: hart's charger moves here, because hart's board doesn't fit in the head otherwise. **Nothing is drawn. The audit and the coordinator agree to drawing it, on the conditions below.**

**A plain step-down charger, not hart's BQ25713.** That one can also step up, so a fault could drive the pack above our rail. A step-down one can't pass on more than it gets.

| Fault | Most at the pack's contact |
|---|---|
| Charger regulates wrong, or its upper switch is shorted | the 12 V rail, 12.3 V, 13.6 V at the trip point |
| The rail itself is too high as well | about 15.3 V: `U48` opens at 14.2 to 15.3 V |
| `U48` shorted as well | the rail's worst, 21.5 V for microseconds. Three faults |

**Condition (coordinator): hart's protection has to block those 15.3 V by itself, without our board.** And "too cold" or "too hot" comes from the pack's sensors at the cells, never from one of ours. hart's output takes 21 V. With one fault hart's own chip opens its charge switch first, at 3.69 V per cell. The fuse only goes if that switch fails too.

- **Path:** `V12` → `U48` (TPS26600, as for the cameras: current limit, over-voltage cut, blocks backwards) → charger → `VBAT`. `U19`, `F1` and the charge contact's own line go.
- **Candidate: TI BQ24172** (SLUSAD2C) **[D]:** switches inside, 5.5 × 3.5 mm, input 4.5 to 17 V, 20 V at most, voltage by two resistors (2.1 V at the pin, 0.5 %), 97 % duty, enough for 10.65 from about 12 V. Current by one voltage: under 40 mV off, over 120 mV on. **To check:** its battery pins take 20 V, the contact's worst case today is 21 V. TI's sheet doesn't name LFP. Its own "full" and restart don't suit LFP (restart at 10.4 V, a full pack rests at 10.0), so the pack says when to stop. Stock and price not looked up.
- **Room: yes, on paper.** About 105 mm² of parts **[E]**, against hart's 470. `U19` with its small parts and the USB-C charging supply go, together over 400 mm² by their outlines **[C]**. **That doesn't solve the board's own shortage:** it already needed the 48 V part on a second board.
- **Heat while charging, 1 A:** about 0.7 W in the charger, 0.3 W in `U48`, 0.6 W more in the 12 V converter, 1.6 W in all **[E]**. Only sitting or standing, not in the 40 W mode, not under 36 V at the plug.
- **Who controls it: two separate ways to stop, neither needs the Orin.**
  1. `U36` switches `U48`. It reads the pack's message itself: no fresh message, wrong temperature, "full" or `VBAT` over 10.9 V means off.
  2. **The freed charge contact becomes the pack's own "you may charge" line** and sets the charger's current: none, 0.3 or 1 A. Dead pack or cut wire: off. hart switches its 3.3 V onto the line by a switch that a running program has to keep closed. **Levels at our contact, with 40 mΩ and 21.5 kΩ over 10 kΩ to ground, which is also the pull-down [C]:** under 0.12 V off, 0.65 to 0.75 V for 0.3 A, 2.5 V for 1 A. Stuck at 3.3 V: 1.3 A.
- **Conditions of the audit (2026-12-22), before it's signed:**
  - **A stop that needs neither `U36` nor the pack's program:** a comparator on `VBAT` that switches `U48` off a little over 10.65 V. With the charger's upper switch or its lower voltage resistor shorted the pack would get nearly the full 12 V, about 4 V per cell.
  - **Its battery pins take 20 V, so the 21 V at the contact have to be worked out again.** Over 16 V for longer, or over 20 V for a moment: protection in front of it, or another part.
  - Every resistor at the voltage pin, the current setting and the over-voltage pin gone through once open and once shorted.
  - The tests of `Q15` and `Q3` need proof that the charger is off, not just the command.
- **A diode between the charger and `VBAT` (new, 2026-12-22, for the audit to read before it's drawn).** The contact sees up to 21.5 V for about 2 µs if `Q1` shorts, the charger's battery pins take 20 V. A 40 V Schottky behind the current sensing keeps that away. The voltage is measured behind the diode, at `VBAT`, so its drop doesn't matter. Costs about 0.4 W at 1 A **[E]**. It also keeps the pack from feeding the charger. From 12.3 V at 97 % duty about 11.9 V are left, 11.1 V are needed.
- **One fault at a time [C]:**

  | Fault | What happens | Who stops it |
  |---|---|---|
  | Upper voltage resistor open, or lower one shorted | charger gives all it can, about 11.5 V at the pack | **the separate comparator on `VBAT`,** 10.8 to 11.05 V, below hart's own 11.07 V |
  | Charger's upper switch shorted | the same | the same comparator |
  | Upper resistor shorted, or lower one open | reads too high, no charging | |
  | Current setting: upper resistor shorted, or lower one open | 0.9 A instead of 0.3, over 3 A asked for instead of 1 | `U48` limits its input to 1.14 to 1.26 A (10 kΩ), so about 1.3 A into the pack |
  | Current setting: upper one open, or lower one shorted | off | |
  | 40 mΩ shorted | charger sees no current | `U48`, the same 1.3 A |
  | Over-voltage pin: upper one open, or lower one shorted | reads as too low, off | |
  | Over-voltage pin: upper one shorted, or lower one open | up to 12.3 V on a pin that takes 7 V | **two resistors in a row above, two side by side below** |
  | The diode shorted | charges as before. The 20 V limit is open until `Q1` shorts as well | nobody notices, two faults |
  | The comparator dead | charges as before | tested at every start: `U36` has to see it trip |

  1.3 A into a 1.1 Ah cell at 0 to 10 °C, where only 0.3 A is allowed: hart has to say whether its board stops that.
- **New trap: the charger holds `VBAT` up even without a pack.** So "pack there" may only come from its message, and the tests of `Q15` and `Q3` need the charger off. `tools/latch_rules.rs` has to change for that.
- **Waking an empty pack on the neck:** one short pulse of a few mA from `U36` onto `VBAT` when 48 V arrives, once. It replaces the pulse on the charge contact.

## A hung head: restart without the body

With cells, nerv can't restart the head by cutting its 48 V any more. **`U36`, the latch chip, does it** (coordinator, 2026-12-22). It runs without the Orin, has its own supply and its own watchdog. On paper, times are proposals.

| Step | When | What | Which part |
|---|---|---|---|
| Sign of life | all the time | the head's supervisor changes `TRIP_OK_1V8` (pin 97) every 0.5 s. The same line at 10 Hz still means "test allowed", so no new wire | module to `U36` |
| **1. Reset** | 30 s without it | module pin 239, `SYS_RESET*`, pulled low for 0.1 s | `U36` says so on its serial line, `U37` pulls it with **one new small FET** |
| **2. Supply off** | no sign of life within 3 min after that, or `U37` is dead too | RUN dropped for 10 s: `U24`, `U6` and `U7` off, `POWER_EN` held low by `Q64`. **The cells can't keep the module alive past that** | `U36` alone |
| 3. Give up | after three rounds within an hour | head stays off and stores the reason, a person has to start it | `U36` |

- **It never makes a moving robot worse.** If the loop hangs, `U37` says stop after 40 ms, long before. If only the supervisor hangs, the loop ends walking after 0.2 s and sits, about 10 to 13 s. The reset comes at 30 s.
- **The sign of life comes from the supervisor, not the loop.** A stopped loop with a healthy supervisor is restarted by the supervisor, without a reset.
- **`U36` hangs itself:** its square wave stops, RUN goes, the head is off (as drawn today).
- **Never started since power-on** (new system being written, recovery button, boot stuck): `U36` does nothing until it has seen a first sign of life. **`U37` measures the recovery line at start.** If that isn't held, it resets the module after 5 min without a counter, twice at most. If that doesn't help, it reports "head doesn't start" over CAN and a person has to act.
- **New parts:** the FET, its gate resistor and pull-down, one resistor to the recovery line. `U37` has free pins for both. Not drawn.
- **To clear up first:** NVIDIA allows no more than 0.5 V on the module's pins while `SYS_RESET*` is low, and our 3.3 and 1.8 V stay on in step 1. Step 2 doesn't have that problem. **The audit doesn't accept step 1 until that limit is shown to be met.** Step 2 alone does the job too. Also whether a reset pulls `SHUTDOWN_REQ*` low: `U36` must not take that for a wanted shutdown.
- **30 s, 3 and 5 min must be longer than a normal start and an update** (coordinator). Neither is measured, so they're set only after bench row 113: at least twice the longest start of 20.
- **An update is never cut off.** The supervisor announces it first, `U36` then stays quiet for up to 60 min, once. **Only while the robot sits or hangs in the support, motors off, on the neck with 48 V good, the pack at 50 % or more** (50 % is my proposal), and started by a person. The same for the announcement to `U37`. If the head isn't back after that, the steps above start. `U36` must know the announcement for certain: a pattern of its own on pin 97, sent only while the loop is stopped.
- **One line with three meanings is a risk** (audit). `U36` must never take the slow signal, noise at a restart or a stuck line for "test allowed". Tests needed in `tools/latch_model.rs`: one edge every 0.5 s, noise at the start, stuck high and low, any mix. **If a single one fails, the sign of life gets its own wire** and `U36` a chip with more pins.
- **`HEAD_EN` isn't needed for it.** nerv's 12 s pulse no longer restarts anything, it only puts the head on its cells.

## If a cell vents (coordinator and skul, 2026-12-22; plan, nothing drawn)

A cell that vents could have its gas drawn in by the fan. hart leads (rose#221, section 7: gas in the tunnel over 90 °C, a cell over 75 °C, or two weak signs). Our part, **the line's levels not agreed yet:**

- **One line from hart with four levels, on contact 7 of `J14`** (says "plugged in" today, gets free because "pack there" comes from its message now): under 0.45 V wire broken or pack dead, about 0.9 V all is well, about 2.0 V "maybe", 3.3 V gas. A pull-down here makes a broken wire read as broken.
- **Why not "low stops the fan", as hart proposes:** an empty pack on the neck would then stand with the line low for good. Our fan timer cuts the power 40 to 51 s after the fan stops, so that head could never charge or run on the neck again.
- **"Maybe": only the fan stops, for 30 s at most,** straight from the line, by a comparator on the fan's supply. Hart wants 60 s, but the same fan timer cuts before that. The Orin goes to its lowest mode without a restart meanwhile, by software. If it doesn't: both temperature cuts here and the module's own limits. How warm it gets in 30 s at 47 W isn't known, bench.
- **Gas, straight from one comparator, no Orin, no `U36`, no program:**
  1. **At once: fan off, and `SEAT1` pulled to ground** by a transistor for 100 V or more. nerv's circuit then switches ports 5 and 6 off, today after about 0.2 ms, with the slower filter 3.3 ms at most (nerv, from its netlist).
  2. **About 0.3 s later `RUN_OK` to ground:** everything else off, the Orin too, so it can't overheat without its fan. The delay is there so that `U37` can send "gas" on CAN, which nerv and hart want as a second way. The cells carry the head that long, so hart must open after that, at 0.5 s as planned.
- **`SEAT1` has to stay down for at least 2 s, longer is better** (nerv). A capacitor on the transistor's gate holds it, since hart opens before that. Leakage under 5 µA hot, else nerv's level shifts. A shorted transistor only means "no head".
- **nerv tells it apart:** `SEAT1` 0 V and `SEAT2` 1.65 V is gas, both at 3.3 V a lost head. A seat wire chafed to ground looks like gas, that's the safe side. nerv stores it, and only a person clears it.
- **The fan's supply has to be switched by this line and by `SYS_EN`,** the planned 12 V one too. The fan still turns for a moment, bench.
- **The pack has to open its own output (hart).** We can't switch the line between pack and board, our side only drops the loads behind it.
- **A broken wire doesn't cut a running head,** else a loose plug makes a walking robot fall. At the start: the head doesn't switch on and says why. While running: no new step, sit, report. A second comparator reads that level, on `U36`'s pin 10, which gets free with USB-C charging.
- **What it costs: the robot loses its head at once, also in mid-step.** ESTOP is then silent, so nerv does what it does for a dead head. A false alarm in a step can mean a fall, so hart's signal must not come from one noisy sample.
- **What still holds charge afterwards [C]:** the 16 µF behind `U32`, 23 mJ at 54 V, some 100 µF on 12 and 5 V, about 20 mJ, amplifiers included. **That's enough to light gas if something shorts or a plug is pulled.** Nothing on the board opens a contact, but how fast they empty isn't worked out yet. The pack's leads stay live until hart opens at 0.5 s.
- **No restart:** nerv holds port 5 off and hart's pack stays off, both until a person comes. `U36` has no supply then.
- **Tested at every start:** hart sets each of the levels once, before 48 V is released to the motors.

## Switching the head fully off

**The pack's button, held for 3 s. Not our board:** as long as the pack is on, `U27` and hart's board draw current. Held for 3 s the pack goes into its shipping state, about 3 to 8 µA (hart, on paper). Switched on it uses about 22 mA, so 1.1 Ah would last about 2 days **[C]**.

**It works with the Orin and `U36` hung:** neither has a part in it. The pack cuts off, and without the neck nothing else feeds the board.

1. **Body off first,** or lift the head. **With the neck feeding 48 V the button only switches the pack off, the head stays on.** That belongs on the label under the cover.
2. Hold the button for 3 s, until the pack's light goes out. Let go.
   - **How people see that it's off:** the light beside the slot is out, the screen is dark, the fan stands still, for 10 s. A dark screen alone proves nothing. **The light sits at the button** (hart): it's lit only while the button is held and goes out when "off" has worked. If it never lights, the pack was off already or is empty. Text: "Hold until the light goes out." If the light is still on or comes back, the body still feeds the head.
3. Tap it to start again, or put the head on a running robot.

- **Today the button is inside the head** (`SWAP.md`, step 10). **It gets three wires to a small button with a light under the service cover:** button, ground, and hart's 3.3 V through a resistor. skul: a short slot, not a round hole like the recovery button, on the other side of USB-C, at least 12 mm away. Under the cover, only with a tool and held for 3 s, so not by accident. 5 to 8 mm behind the skin is fine. Protection against static at the opening.
- **If the pack's program hangs,** its watchdog opens the output after 5 s (hart). The two switches open 0.6 s after the program stops at the latest (hart, drawn, not simulated). The button still works: held for 2 s plus 1 s it reaches the pack chip's own shutdown pin.
- **A clean shutdown first is better,** but not needed: the head has to survive a hard switch-off anyway.
- **For transport:** robot off, button 3 s, lights checked. The pack's lead is soldered to our board, so there's no plug to pull. A real break in the line would be a plug or a link in hart's pack, open at hart.

## nerv gone and back

**The head never carries on by itself.** Rules in `HEAD_SUPERVISOR.md`.

## What our cells put on the neck

nerv's question: head on, nerv dark. From the circuit, not measured.

| Contact | Voltage from us |
|---|---|
| **48 V pins** | **none,** `Q3` blocks it, `R994` takes up its leakage. **With `Q3` shorted or held on: about 7 to 10 V,** through `L1` and the diodes of `Q1` and `Q44`. Then nerv's start test should refuse. Our latch chip looks for the same fault |
| `ESTOP` | none. We only pull it to ground, reading goes through 470 kΩ |
| `HEAD_EN` (`CHUK_EN`) and both seat wires | none, only resistors to ground |
| **CAN pair** | **yes.** Our two chips hold it at about 2 to 3 V, weakly, and `U37` keeps sending every 10 ms with nobody to answer. nerv's chip has to stand that without supply |
| Ethernet pair | no steady voltage, 100 nF in each wire. Link pulses of about 1 V while `U851` looks for a partner |

## Sized for the old cells, has to be done again

**In the head's programs, nothing written there yet:**
- **"When the pack runs low"** (`MODULE_FIT.md`): 3.085 V per cell plus current times resistance.
- **The cold rule** (`HEAD_POWER.md`): it wants 3.27 V at rest even for the 15 W mode. A full LFP cell rests at 3.35 V, so almost nothing would be allowed. New one from the count of charge, the temperature and the new cell's resistance.
- **"No pack, no walking"** stays. "Pack good" has to mean enough charge for a sit and a shutdown.
- `tools/low_battery_model.rs` uses the old cell's curve.

**In the latch chip, `tools/latch_rules.rs`, a model, not on hardware:**

| Value | Today | Why it fails | Proposed |
|---|---|---|---|
| `VSYS_MV`, the rail counts as there | 9.0 V | a loaded LFP pack is below that | 7.6 V, tight: `U23` stops at up to 7.4 V, the dip goes to 7.8 V. Waits for multisim |
| `FED`, `Q3` shorted feeds the pack into `V12` | `V12` still over 9.0 V | a pack at 8.5 V would hide a shorted `Q3` | a comparison of its own, about 6 V, `V12_MV` stays at 9.0 V. **And a longer time than today's 0.3 s:** at least twice what `V12` needs to fall to 6 V with the lightest load, to be measured (audit: about 0.24 s by the same curve, more with the loads off) |
| "`VSYS_OR` above 10.3 V" before a new start after an empty pack | 10.3 V | never reached | 9.5 V |

**In our own charge rules, `tools/charge_rules.rs`:** `CELL_MAX` 4.2 V would never stop an LFP cell in time, about 3.7 V. That's 0.15 V over hart's 3.55 V, enough for the reading error. `CELL_LOW` 3.0 V and `RECOVERED` 3.1 V need the new cell's figures.

**On the board:** only `U23`'s two resistors for certain. `F1`, 4 A, is large for 1 to 2 A of charging and stays unless hart needs a smaller one.

**The 19 and 21 V limits at the pack contact stay.** They came from hart's board and our own parts, not from the cells.

## Sized for the capacitors

Nothing was drawn. The buffer in `HEAD_WITHOUT_PACK.md`, its charging limiter, the balancing and the shorter restart rules are dropped. "124 parts could go" is dropped too. The neck test stays, with other limits: `NECK_CONTACT_TEST.md`.

## Still open with hart

0. Settled on paper (hart, 2026-12-22): the charger here, both ways to stop it, the line's use. hart's switch takes 40 V and its chip opens it at 3.69 V per cell without a program, so 15.3 V are blocked without our board. 0 and 45 °C come from sensors at the cells, its chip cuts at 0 and 50 °C as a second barrier. Our pulse for waking an empty pack works from 2.25 V and must not stay on.
1. The cell's voltage under load at 10 and 0 °C, new and aged. Measured, not from the sheet.
2. A way to the shipping state when the pack's program hangs. **hart agrees with this:** the button, held for 3 s, drives hart's BQ76952 on its `RST_SHUT` pin by a small delay circuit. After 1 s high the chip shuts down by itself, opens its switches and takes the processor's supply away (TI, section 12.6) **[D]**. No program on either side is needed. Two conditions from the same sheet: `TS2` low wakes it, so the button may only give `TS2` a short pulse through a capacitor. And it waits while voltage is on its output, so our charger has to stop, which it does without the pack's line. **While the neck feeds, the head stays on.**
3. The 10 A fuse with the new cell's short-circuit current.
