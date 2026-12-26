**This version has the pre-charge path at each port, `Q4`/`R10` swapped and the missing 1 nF (2026-12-24). The board is finished: rules, connections and part spacing at 0 errors, `fab/` belongs to it. Checked by the coordinator on 2026-12-24. Nothing measured.** By the coordinator's decision no version without the swap gets ordered. Order only with Cam's yes. Everything before `2252e0c2` stays withdrawn: `8a2b02c5` and older let 48 V parts go over 100 V when a dead short at a plug is cut (simulated), see [Voltage peaks](#voltage-peaks-when-a-short-is-cut). What an order needs and costs: [ORDER.md](ORDER.md).

**WITHDRAWN: never order commit 284e3508, nor any version before it (coordinator, 2026-12-24).** All five current shunts sat on the wrong footprint: our 1 and 2 mOhm parts have terminals 2.21 mm long, the pads were those for 1.19 mm (Vishay 30108, page 2). About 1 mm of bare terminal at battery voltage lay over other nets, `STOP_KILL` among them, with only solder mask between. Other parts reached past their pads too.
**This version fixes that and `fab/` belongs to it.** What changed: [Changes from 284e3508](#changes-from-284e3508).

**2026-12-23: circuit for the first robot (90 x 75 mm). Reviewed by the coordinator. Routed again after the check for single broken parts.**
- `nerv.loon` and `nerv.kicad_sch` are new. **`place/`, `renders/`, `SPEC.md` and `VALUES.md` still describe the old 85 x 56 board.** `fab/` has the order files of this board. The log is in `HISTORY.md`.
- Pack: 12 cells, own BMS, XT60 (still to be confirmed on the pack, see the parts around the board). Charging goes straight to the pack, never through this board. Gone: Ethernet, neck and hart CAN, panel and HAT plugs, the INA228, port 5.
- New: computer's fused 48 V plug, small brake on `VBUS48`, charging contact on `J4` (bridged on the first robot), clamps, port transistors made for inrush.
- Fixed: `J1` polarity, CAN pins of `J11` to `J14`, `D1`'s clamp voltage, endless retry after a trip.
- Open: the motors' input capacitance (330 uF each assumed), power copper, the port transistors (type and supply), **the brake's hidden faults** (dead comparator or `Q8`, before walking on a battery), the program for the port lock, the whole robot dropping on a cable short (before walking without a rope).
- `Q21` to `Q24` are ISC022N10NM6 since 2026-12-24, `Q4` is still PSMN5R5-100YSF (PSMN7R2-100YSF once its sheet was read). Both checked against their data sheets. `Q4` is fine: 0.09 A and about 4 W for 75 ms at most (corrected, see "`R10` sat on the wrong side"). `Q21` to `Q24` are fine except in a dead short within about 10 cm of a plug. The coordinator accepted that for the first boards on 2026-12-24, with the port lock and the meter check below. **Order only with Cam's yes.**
- `U11` to `U14`, pins 2 and 11: on the TPS48111 pin 2 is `INP_G`, the input of the separate pre-charge output `G` (pin 11). Used since 2026-12-24 for each port's pre-charge path, see "Pre-charge path at each port".
- `R10` (TE CRGP2512F120R, 120 ohm since 2026-12-24, 100 ohm has no stock) holds: into a dead short it takes 21 W for 75 ms at most, 1.6 J. TE's curve allows about 50 W for one such pulse and about 25 to 30 W for 1000 of them, 10 s apart (read off the graph). So the program waits at least 10 s before it tries the pre-charge again.
- Also compared with their data sheets: BAV21WS (200 V working; two of them hot at 60 C lower the breaker's 33 V cut-off by about 1 V at most, estimated from the 100 C limit), 24AA02E48 (pins and 3.3 V). **`D44` signed by the coordinator on 2026-12-24** from Littelfuse's SMBJ sheet (revised 07/04/25): 5.0 V standoff, 6.4 to 7.0 V breakdown, 9.2 V at 65.3 A, 0.8 mA leakage. It fits `D_SMB`: lead at most 2.18 mm wide, pad 2.3, they ask for 2.26.
- **Checks:** `./build.sh` makes the schematic and the board from `nerv.loon` and compares every pin with its pad, every pad with its footprint, polarity, voltages, single broken parts (`nerv.bridges.json`) and ERC. It also stops if this file names a part that isn't on the board.
- **Three checks KiCad doesn't have, all in `drc.sh`, so no order files without them:** [`metal-check`](../../shared/metal-check/README.md) compares each part's own metal, from its maker's drawing (`nerv.metal.json`), with the copper around it. [`via-check`](../../shared/via-check/README.md) counts the vias side by side on every high-current path (`nerv.current.json`). [`thin-check`](../../shared/thin-check/README.md) finds pads of power nets that only a thin track connects (`nerv.thin.json`).
- Silk: Cam's art is back (it got lost when the circuit was rewritten), see `LAYOUT_NOTES.md`. `silk.ts` checks it in `build.sh` and `order.sh`. The rulers have more gaps since the pre-charge resistors sit on them.
- Size: 90 x 67 mm was tried on a scratch copy on 2026-12-24. All parts found a place, but the same heat on 11 % less area runs about 10 % warmer (calculated), so 90 x 75 stays.
- Placement and all copper are in `nerv.loon` (385 parts on the board, 1074 vias, 217 copper areas). Plugs: battery, brake resistor, converter and legs (`J11`, `J12`) at the bottom, arms (`J13`, `J14`), USB and `J4` at the top.
- **KiCad 10.0.9, areas refilled: 0 errors, 0 unconnected, 0 shorts** (`./drc.sh BOARD OUT`). 0.3 mm for every net that can reach 30 V in a fault, 0.5 mm between bare pads, 0.2 mm on inner layers. The exceptions are in `nerv.kicad_dru` (pads of one part, tracks leaving 0.5 mm pitch chips, one ground spoke at the port chips' unused input and at ten more ground pads that also have their own track to a via or go through all layers). Signed in `nerv.signed.json`, also for 91 V on the input for microseconds, the worst case below. **The 0.3 mm only count under solder mask: never open the mask over tracks of these nets.** The script first sets the class to 5 mm and expects errors, so a clean result means the rules counted.
- The board is `nerv.kicad_pcb`, exported from `nerv.loon`. Its areas are filled by KiCad, so refill them after opening (`B`). Pictures and the DRC report are in `board/`.
- `node project.ts` writes the classes and limits from `nerv.loon` into `nerv.kicad_pro`.
- The computer's 48 V runs from `F2` to `J2` through a cut-out in the 3.3 V plane.
- `Y4`, the crystal of the fourth CAN chip (`U18`), sits about 10 mm away from it, on the other side. Longer than the maker likes, but there's no free place for it near `U18`. Look at its start-up on the bench.
- **Heat (calculated, still air, not measured).** Rise over the air around the board, first figure with both faces free, second with the back mostly closed in:

| Battery current | Heat | Board, average | Hottest spot |
|---|---|---|---|
| 10 A | 2.8 W | +16 / +24 C | +22 / +30 C |
| 15 A | 4.6 W | +26 / +37 C | +33 / +44 C |
| 20 A | 7.4 W | +38 / +54 C | +47 / +63 C |
| 30 A | 15.5 W | +69 / +96 C | +86 / +114 C |

  So 30 A lasting is too much without a way for the heat into metal. The copper itself is fine: 0.4 to 0.7 W per net, no via above 3.2 A (the right arm's shunt at 19.2 A, six vias, shared equally).
- Found while placing: `Q8`'s footprint had its drain on ground, and the USB plug's shield wasn't connected. Both fixed, every pad now has a matching pin.

**Known hidden fault, accepted for the first robot:** a dead brake comparator (`U22`) can't be seen at start. It shows at the first real braking: bus above 54.5 V and `BRK_D` doesn't move. Then the program stops the robot and refuses to arm again.

**Added after the review, and why**
- `C58` to `C60`, `C1` moved to `VIN`, beside `RS1`; the bead there (`FB1`) removed: they carry the current when a short is cut.
- 100 ohm and 100 nF at the supply pin of all five TPS48111 (`R106`/`C64`, one pair per port): with real track inductance the jump at the pin would pass the chip's 60 V/us limit. With the filter it's about 2 V/us.
- `R107`, `C36`, `C37`, `C39` at `U2`'s sense pins, 100 ns: the same jump there. **Corrected on 2026-12-24: that isn't enough.** The comment in `nerv.loon` says 24 V/us. With the motors' capacitors it's up to 138, the limit is 60. And `R107` shifts the breaker's limits, see "the bus can rise faster" below.
- `C7` removed, `C61` to `C63` added (9 x 2.2 uF on `VBUS48`): `C7` is rated for 148 mA of ripple and would see 0.3 to 0.6 A in braking.
- `D79` and `D3` are 8.0SMDJ54CA, `D1` 8.0SMDJ51CA: 8 kW on the same pads. `D45` (6.2 V Zener, 2 %) between `Q1`'s gate and source. Both keep `U1`'s gate pin under its 100 V, see the simulation below.
- `D4` is now an ES5D (5 A lasting): it carries up to about 4 A in a stumble.
- 10k in the current-reading lines and the port fault line to `U7`: a dead port chip can't put the battery's voltage on `U7`.
- `R114`, `R115`, `C65`: `U7` reads the brake's 12 V supply on `PB0`, so a failed supply shows before arming.
- `D43` from `HS_EN` to the button's transistor `Q7`: the stop button opens the main breaker by itself, also with `U4`, `Q6`, `U6` or the program dead. `D43` and `D9` are BAV21WS: a hot Schottky would leak enough to move the breaker's 33 V cut-off by volts.
- `D42` at `J4`: static on the button's cable could short `Q7`'s gate, then the button would do nothing.
- `F3` 7 A and a 2.2 to 2.4 ohm resistor (were 2 A and 6.8 ohm): the old fuse would open in the middle of a stumble, and no fuse could tell a stumble from a stuck `Q8`.

**One broken part must never stop the button from working (added 2026-12-23)**

The list of all parts between pack voltage and logic, 40 today (`nerv.bridges.json`), showed gaps. Earlier protection had been removed with the old 5 V circuit, but the notes still named it.

| Broken part | Without the fix | Fix |
|---|---|---|
| A port chip, `U11` to `U14` | 48 V on `+3V3` and on the other ports' stop line | `INP` hangs on the chip's own `EN` line, 4.7k to `U7` and 47k to ground; `D11` to `D14` are BAV21WS (250 V) |
| The breaker chip `U2` | 48 V on `U7`, `U4` and all port chips, perhaps with the breaker stuck on | `R171` 150k, `R172` 22k, `C57` 470 nF 50 V with `R76` 100k (same pulse length), `U2`'s fault pin off the shared line |
| The 5 V converter `U5` | 48 V on all logic | `F4` 0.5 A and `D44` (SMBJ5.0A) |
| `U4` or `U7` holding the button's line up | Works against `Q7` | `R170` 1k between them |
| `R11`, `R14` or `R91` shorted | 48 V on the button's line or on `U7` | `R11` split into `R11` and `R175`; `R173`, `R174` 10k in front of `U7` |

- **Stop line with `D11` to `D14`:** pulls `EN` to 0.9 V at most (diode 0.77 V typical at -40 C and 1 mA, 0.1 V for spread, 5 mV in `Q6` with all four ports and the breaker on it). The chips switch off below 1.1 V at the lowest. It counts on `EN`, not on `INP` (0.8 V).
- **`F4`** (Bel 0680L0500): 125 V DC at 100 A, 75 V DC at 500 A. It carries 0.16 A at most (5 V converter at its full 1 A, battery at 36 V). Plugging in the pack loads `C12` through it: 0.005 A2s, it melts at 0.27. A shorted `U5` lets about 60 A flow (fuse 0.58 ohm, `L1` 0.2 ohm); it opens in about 0.1 ms, `D44` takes about 0.13 J (made for about 0.9 J). With 5 A it takes 14 ms and about 0.6 J.
- **`D44` doesn't save the logic.** It holds 9.2 V at most, `U28` and `U6` take 6 V. It saves the button's way to the breaker: `Q7` takes 30 V, `U2`'s inputs 20 V. After that everything is off.
- **Ports are off** with `U7` unpowered, in reset or with an open pin: 47k to ground, none of the four pins has a pull-up in reset. Leakage of 1.5 uA gives 0.07 V, on needs 1.16 V.
- **Button's levels:** pressed, `U4` and `U7` see 0.31 V (low is below 0.9 V). `C11` sits on the button's side, so it's emptied as fast as before.
- **Time from the button's contact to the gates going low (by hand):** about 30 us, nearly all of it `R90` with the cable and `D42`; TI's chip takes 6 us of it at most. `R171` adds about 3 us at the breaker. The bus stays charged until the motors have used it up.
- **Measurements:** 10k in front of `U7`'s converter adds 3 mV at most (0.1 %). Set its sampling time to 1 us or more.

**Rules for the program (not written yet)**
- Before pre-charge: `VBUS48` must be below 5 V. If not, a breaker transistor is stuck: don't arm.
- **No test of `Q1` at start, the program can't do one.** nerv measures only behind `Q1` (`VIN_ADC`), not in front of it, and can't switch `Q1` off (`U1`'s off pin is tied to its ground). So a shorted `Q1` reads the same as a good one, and one that no longer opens fully only reads about 0.7 V low, which looks like a less full pack. Only a `Q1` that is open altogether shows: the board stays dead. **The hand check before every session replaces it for the first robot in its support** (coordinator, 2026-12-23).
- **Hand check of `Q1`, two readings, board stays mounted, one trip.** Before every session.
  - Needed: a lab supply set to **15 V, limit 0.5 A**, a meter, and a test cable: XT60 to two banana plugs, red on plus (`J1` pin 2), black on minus (pin 1), polarity checked once with the meter before its first use. It's on rose's parts list.
  - **Point A:** plus of the test cable. **Point B:** upper metal end of `F2`, the big fuse to the right of the battery plug (seen from the front, plug at the bottom). Both are at the front, no side cover has to come off.
  - Stop button pressed, pack unplugged for 10 minutes. Test cable into `J1`, the supply not connected to it yet. A and B to minus: both below 5 V. Otherwise wait.
  - **Reading 1, supply not connected, meter on diode test.** Plus on A, minus on B: 0.3 to 0.7 V. The other way round, after up to 30 s: "open" or above 1.5 V. Near 0 both ways: `Q1` or a part next to it is shorted. Open both ways: `Q1` or `F1` is open.
  - **Reading 2, supply connected and on, meter on DC volts.** Plus on A, minus on B, hold for 5 s. First B to minus: about 15 V, otherwise the reading doesn't count.

    | A to B | Meaning |
    |---|---|
    | below 0.05 V | good |
    | 0.05 to 0.3 V | unclear: clean the contacts, repeat once. If it stays: no session, board out |
    | above 0.3 V | bad: `Q1` runs on its body diode, `U1` is dead or off. No session, board out |

  - Then supply off, test cable out, and only then the pack.
  - **Why the limits hold at any load:** `U1` holds a good `Q1` at 4 to 37 mV (TI, page 6). The body diode has about 0.55 V at 30 mA and still about 0.4 V at 0.5 mA, and `U1` alone draws nearly that much. The board's own 5 V supply runs from about 6 V and adds some 10 mA.
  - **Reading 1 is still needed:** a shorted `Q1` also shows a few millivolts in reading 2.
  - **Why 15 V from a supply and not the pack:** the breaker only closes above 35.4 V, in hardware, so no motor gets power. `J2` stays unplugged for this: from what voltage the head's new module starts isn't known. A slip to ground gives 0.5 A and a small spark. With the pack in, the plug covers point A. A slip there would be a short straight across the pack, up to about 1700 A (50 V, 30 mOhm) ahead of every fuse on this board. A fuse in the meter's lead doesn't help, because that current flows through the clip and not through the meter.
  - **What it doesn't find:** a gate that is only partly on, roughly 3 to 5 V. At a small current it reads like a good one, and at 15 A `Q1` gets hot. For that the 60 C rule and the current limit below stay. Finding it would take a load of 15 A or more.
  - Limits from data sheets, nothing measured. Take both readings on a known good board at the first power-up.
- **Bus gone without an order.** Three causes, told apart in this order: `STOP_CLR` low = button. `VIN_ADC` below 36 V = empty pack or pack's own cut-off. Otherwise = breaker tripped. A trip shows only on `VBUS_ADC`, `U2`'s fault pin isn't wired to `U7`. In all three: `BUS_CUT` high, `HS_INP` and all `P*_ENM` low, and stay there (after a port trip the healthy ports up to 10 ms later, see "Half-shorted `Q11`"). **Never arm again by itself**, only after a person has pressed and turned the button and given the start command. This matters most for the empty pack: without load its voltage rises, and above 35.4 V the breaker chip would switch on again by itself.
- Arming: only after the stop button was seen open and closed once since power-on, `STOP_CLR` high.
- Start: pre-charge through `R10` with all ports off, then the breaker, then the ports one after the other. Pre-charge is done in time (calculated, 120 ohm + 1 %, 25 uF: nine capacitors at +20 % and the small ones, 6 ms until `Q4` is on, 1.6 mA drawn): at 25 ms the bus is 0.3 V below the battery at 36 V and at 50.4 V. **That counts once `Q4` and `R10` are swapped; as drawn now it can be 1.6 V.** Closing the breaker onto what is left (simulated 2026-12-24, 2 to 8 nH in the loop): 0.2 V gives up to 8 A at the breaker's filter, 1 V 51 A, 1.6 V 82 A for 0.1 us, 3 V 157 A for 0.5 us. Its fast step is 78 A with about 1.2 us of delay, so from about 1.6 V on it might trip, below 1 V it can't. A trip here is the safe side. The pulse lasts 30 ms at least. Checked again on the bench.
- Messages from the computer end: stop. Watchdog on the program itself.
- **Only while the robot is held by the hoist** (a standing robot would collapse; the table of all stops is [`mini/STOPS.md`](../../mini/STOPS.md)): every stop that isn't the button or a fault on an arm's port (switching off, low battery, messages end): lower the arms gently first, up to 180 degrees at 60 degrees/s, about 4 s, then cut the ports. The button cuts at once, in hardware.
- `BRK_OK` low for 1 s: open the main breaker. **Test this on the bench before any motor is connected.**
- **Brake self-test: after the breaker has closed, before the first port goes on.** `BRK_OK` high and `BRK_VS` in its range, otherwise the motors stay off. It finds an open `F3`, resistor or wire, not a dead `U22` or `Q8` ([PEAKS.md](PEAKS.md)).
- **Bus above 51.5 V** (provisional): 0.1 s: the motors feed less power back, a standing leg keeps its torque. 1 s: normal Stop. 20 s in total within 5 minutes: breaker opens. Details in [PEAKS.md](PEAKS.md).
- **Leg cable gets too warm** (rose's rule, coordinator's yes 2026-12-24, provisional until the strip has passed its bench step at 15 A in the closed cover). For each leg port, RMS current over 60 s: **warning at 12 A, stop at 15 A.** What the robot does then is in the table of all stops, [`mini/STOPS.md`](../../mini/STOPS.md) (branch `claude/mini-notes-2`, PR #293).
  - The port never switches itself off for this. Its hardware limit and the 15 A rule for all motors together stay as they are.
  - **A restart of the board must not wipe the history.** It keeps the value, or starts as if the strip were at the warning level, 12 A.
  - Computer missing or not answering: light and log only. On the first robot the hoist holds it and a person presses the button.
  - Strip in a 40 C room (rose, calculated): 72 C from lasting 12 A. After 60 s more at 15 A about 79 C, or 87 with two wires of one pole broken. If 15 A lasts: 93, or 104. The wire is rated for 200.
- Bus above 54 V for 10 ms: the brake isn't holding. Less power fed back, normal Stop, don't arm again before the brake has passed its bench test.
- Brake supply (`BRK_VS`, x 6) below 10 V or above 16 V: don't arm.
- **Head or hand on or off only with the pack or bench supply unplugged** (coordinator, 2026-12-24). A port switched off isn't enough. The robot hangs on the hoist or is held first. Stop button pressed, pack or supply unplugged, wait until the board's lights and the motors are dead, then 10 s more (a start value, gets measured), change, lock, plug in, start as always, recognise the tool, only then move. nerv can't read a port's voltage behind its switch and doesn't discharge it.
- **No stored sit-down path in nerv's program** (coordinator, 2026-12-24, through rose). There is none today, and the old one, for when the computer is gone, isn't valid for the new legs: its knee ended at about 123 degrees, the new stop starts at 110.5, the program's limit is 107. If one is added later, nerv refuses the whole path as soon as one knee angle in it is past the limit, and never cuts it short. Until then, computer silent: legs hold, arms come down, only on the hoist (`STOPS.md`).
- **Count the shoulders' hits on their hard stops** (coordinator, 2026-12-24, through lymb; not programmed yet). This is about arm joint J1, not the battery plug `J1`. The eight screws of a shoulder plate get changed after 300 hits, after every hard fall with such a hit, or when a paint mark has moved.
  - **Every contact counts,** both ends (-80 and +185 degrees), each arm on its own. lymb has no speed yet from which a hit is hard. One contact is one hit: the next one counts once the arm has moved away from the stop again. How far from the stop a contact begins gets set on the real arm.
  - **Logged per hit:** arm, end, time, speed just before contact, highest torque the motor reports. **The speed counts more:** most of the force in a hard hit comes from the moving arm, and the motor's torque doesn't show that. Per session: number of hits and highest torque, for each arm.
  - **Where:** the total for each arm sits in `U27` on the board, so it survives a restart. It's written twice with a check sum, right after each hit. The hits themselves go into the computer's log, because `U27` has only 128 bytes to write to.
  - **Warning at 250, "change the screws" at 300.** Both are messages, nothing gets switched off. If both copies are damaged, the total isn't known: "change the screws", never start from zero.
  - **Reset:** a command of its own for one arm, with its motors off and only after the screws were changed. Old total and date go into the log. A restart or new program never resets it. If the board gets replaced, the totals are carried over by hand, or the screws are changed.
  - **What it can't see:** hits while the motors have no power or don't answer, for example after a trip in a fall, or when somebody moves the arm by hand. The program notes that the arm was unwatched. **So the total is a lower limit, and a hard fall with the arm unwatched counts as one with a hit: change the screws.**
- **Ending a session: nothing here may count on sitting down** (coordinator, 2026-12-24). There's no valid way to sit down for the new legs until rose has one. Until then, and only on the hoist, every orderly end goes like this:
  1. A clear warning, light and log, and the computer if it answers. No new movement.
  2. The arms come down, the legs hold their last angles, as for a silent computer.
  3. A person takes the robot up on the hoist until it hangs. **nerv can't see whether it hangs, so the person confirms it.** Only then do the motors go off.
  - Faults that cut at once stay as they are: stop button, port trip, breaker, watchdog, brake stuck on. Nothing gets lowered first, the hoist catches the robot.
- **Low battery: warning at 44 V, motors off at 42 V.** Both read as an average without the sag under load.
  - **44 V** (3.67 V per cell, 12 cells): the session ends now, in the order above. If nobody has reacted by **43 V**, nerv brings the arms down by itself and warns again.
  - **42 V is the hard end:** motors off, hanging or not. So the robot has to hang before that.
  - Time from 44 to 42 V: about 5 minutes at 15 A, about 9 at 8.6 A. That's a rule of thumb, about a quarter of 5.2 Ah, for a new, warm pack. An old or cold one may give half of that or less. **44 and 43 V are provisional** until the real pack has been discharged once with a meter on it. If that gives less than 3 minutes at 15 A, the warning goes up.
- At 42 V, accepted: if the brake's transistor sticks on there, a resistor pair at the end of its tolerance goes up to 19 % over TE's pulse table.
- Stop button seen (`STOP_CLR` low): also take `HS_INP` low. If `U4` is dead and `HS_INP` stays high, the breaker closes again as soon as the button is let go. **So the button has to be one that stays pressed until it's turned.**
- Clearing a trip: always with `BUS_CUT` for the breaker and `P*_ENM` low for a port. After a short circuit TI's chip only resets with its enable pin below 0.3 V; the stop button's diode doesn't pull that low, and `HS_INP` alone isn't enough.
- **After a port trip (coordinator, 2026-12-24): the port is locked, also over a power cycle.** The board can store it, the program for it isn't written. **The hardware alone doesn't keep it:** the port's chip forgets the trip as soon as it loses power, and in most hard shorts the breaker takes that power away at once.
  - Any trip of a port counts as a short. The chips report overload and short on the same line, `Px_OFF`, one per port.
  - **Marker before, not only after:** before the first port goes on, the program writes "ports on" into `U27`. It's cleared only after an orderly switch-off without a trip. If the pack cuts off or gets pulled during a short, there may be no time to write (up to 5 ms), but the marker is still there. A marker found at power-on locks all four ports. So does a pulled plug, which needs the check anyway.
  - If the breaker went too and it isn't clear which port it was: all four are locked. `U27` doesn't answer or its content is damaged: also locked.
  - **With any port locked, nothing is armed.** Neither the stop button, the start command nor a new power-on clears it.
  - Clearing: only over USB, motors off, one port at a time, by typing its number and its two meter readings.
  - **What the limb is told:** nothing, its motors have lost their power and nerv can't reach them. nerv tells the computer "port n locked, short" and keeps saying it. After clearing, its motors count as unknown: position read again, torque limits written and read back, no movement before that.
  - **`Q11` to `Q14` stuck on:** with the breaker on and all ports off, no motor may answer on any port. If one does, open the breaker and lock that port. The other signals and thresholds: "Half-shorted `Q11`".
- **Meter check of the port transistors.** Before the first power-on, after any fall or pulled plug, and after replacing them. Calculated, not tried yet: take the values on a new board first.
  - Pack, brake plugs, computer plug and all motor plugs out for 10 minutes. `VBUS48` to ground below 0.5 V. Meter on diode test.
  - **Point C:** the port's big shunt, either end: `RS11` for `J11`, `RS12` for `J12`, `RS13` for `J13`, `RS14` for `J14`. **Point D:** the plus contact in that port's plug. Both on the front.
  - Wait up to 30 s each time, capacitors charge first. Write both down for all four ports.

    | Plus on | Minus on | Good | Below 1.5 V, mostly 0.3 to 0.7 V |
    |---|---|---|---|
    | C | D | "open" or above 1.5 V | the first one (`Q11` to `Q14`) is shorted |
    | D | C | "open" or above 1.5 V | the second one (`Q21` to `Q24`) is shorted. **Nothing else shows this** |

  - Near 0 both ways: both are shorted. Any bad reading: no session, port stays locked, board out.
  - **After any dead short at a port, at any distance: replace all four port chips and the breaker chip (`U11` to `U14`, `U2`) and the shorted port's two transistors, even if they measure good** (coordinator, 2026-12-24, first boards). The earlier exception for shorts farther than 30 cm is gone. A trip whose cause isn't known counts as a dead short.
    - Why the other ports' chips and the breaker's too: "the bus can rise faster than TI allows", below.
    - **A planned test is exempt only if all of this holds** (coordinator, 2026-12-24):
      - port off before, supply current-limited, no motors connected, main breaker open or the battery not connected at all
      - the simulation of exactly this setup, with the supply's own output capacitor, stays below 0.5 of the 125 C curve and below 60 V/us at the sense pins of all five chips
      - it's in the written procedure before the test, with the supply's voltage and current limit
      - if it goes differently than planned (supply not limited, wrong port, a bang, a trip nobody expected), it counts as a real dead short
    - So far the short test meets it. So does the charge rule test with resistors, see "Bench supply" below. With a real short it doesn't. Every other planned test, trip tests through a resistor too, needs its own simulation first.
  - After replacing, also measure each transistor alone, before anything is plugged in. **Point E:** the source legs of `Q21` to `Q24`, the side with four legs, the three next to each other. Plus on E: 0.3 to 0.7 V to C and to D. Minus on E: "open" or above 1.5 V from C and from D.
  - It doesn't show a damaged gate. So the first switch-on afterwards is on a current-limited supply, without motors.
- **Damaged but not failed: how to recognise a chip like that** (coordinator, 2026-12-24). After every such repair, on the current-limited bench supply, no motors, **before the battery goes back on. All four ports and the breaker, not only the repaired port.** Take the same values on the new board first and keep them: a chip that has moved away from its own first value is suspect even inside the limits.

    | Check, each chip | Good |
    |---|---|
    | Own supply current: voltage across its 100 ohm (`R311`, `R411`, `R511`, `R611`, breaker `R106`), enabled | 61 mV typical, 70 at most |
    | The same, disabled | under 0.6 mV |
    | Gate supply, `BST` to `SRC`, after 0.2 s | 11 to 13 V |
    | Port off | plug under 0.5 V with 10k to ground |
    | Current reading at 0, 3 and 8 A against a meter | 3 A +-0.4, 8 A +-0.8. Breaker 1.8 A higher |
    | Slow trip | leg 16.7 to 19.7 A, arm 11.46 to 14.0 A, breaker 31.4 to 37.8 A |
    | Its time | ports 0.19 s or more, breaker 0.48 to 1.1 s |
    | Instant trip, from capacitors | leg 43.8 to 60.9 A, arm 25.5 to 35.4 A, breaker 65 to 92 A |
    | After the trip | stays off for 60 s, comes back only on command |

  - Anything outside, or clearly different from the other ports: replace that chip, start again.
  - The slow trips need 20 to 38 A through the shunt. Simplest with a second, floating supply of 1 to 5 V clipped across the shunt's two ends, so the current never passes the port. **Not tried. A written procedure first, then Cam's and the coordinator's yes.**
  - **It can't find a chip that works today and only fails later.** That's why the chips are replaced and not just checked.
- Tool coupling (chuk), contacts at 150 and 330 degrees: ground on the head, tool motor on an arm. **Whatever drives them stays off until it has read which tool is attached.** nerv has no driver for them and no wires to them.
- `U7`: spare pins to analog mode, also `PB3` and `PB4`. `U18`: `GPIO0` and `GPIO1` to outputs.
- **First robot, until `Q1`'s temperature was measured at the first power-up: at most 15 A on average over any 1 s, never above 28 A in what the program commands.** Above it the program lowers all motors' torque. If it stays above, the session ends ("Ending a session"). The 20 A for 60 s and 30 A for 20 s are out until then.
  - Raised from 10 A on 2026-12-23 on the coordinator's condition that rose's runs need it. They do (simulated, 36 V, highest 1 s average, with 1 A for the computer): walking at 0.3 m/s 8.6 A, **getting up in 3 s 12.3 A, in 5 s 10.9 A**, bumps 11.8 A, walking backward 14.3 A. Only getting up includes the arms.
  - **A hard shove from the front (8 N s) needs 15.2 A, without the arms.** The limit then cuts torque for a moment and the robot can fall. In its support the strap catches it, without a rope this is open.
  - **What it costs:** a `Q1` on its body diode stays under its limit with a typical part (140 C), not with the highest diode voltage Infineon allows (191 C). The hand check before every session finds that fault, except for a gate that is only partly on. So it would take this fault during a session, a part at the edge and 15 A for a long time.
  - Single milliseconds go up to 36 A, 41 A at worst (rose). That doesn't matter for the heat, and the breaker opens at 36 A only after 0.65 s.
  - `HS_IMON` doesn't see the computer, its 48 V branches off before `RS1`. Add 1 A for it until its real draw is measured.
  - Calculated, not measured, with the board's real copper (6.8 of 8 layers filled on average, 6.5 around `Q1`). Sensor at 60 C, `Q1`'s limit 175 C. "Highest" is Infineon's highest diode voltage (diagram 12), about 1.07 V at 28 A; typical is about 0.66 V.

    | Rule | Typical diode | Highest diode | Highest, vias carry no heat |
    |---|---|---|---|
    | 15 A over 2 s | 148 C | **204 C** | **254 C** |
    | **15 A over 1 s, the rule** | **140 C** | **191 C** | **235 C** |
    | 15 A over 0.25 s | 130 C | 175 C, no reserve | **218 C** |
    | 10 A over 2 s | 131 C | **177 C** | **210 C** |
    | 10 A over 1 s | 121 C | 159 C | 189 C |

  - The last column is on the pessimistic side. It's the reason to measure before the limit is raised any further.
  - With only a quarter of the copper even 15 A without peaks would be far too much (well over 200 C). This board has over three times that.
- Pack, once that measurement allows it: 15 A average for good. After that limit the robot slows down, then the session ends ("Ending a session").
- **No motor is enabled before its torque limit was written and read back** (all five types, 0x700B), the waist's and neck's too. Without the limits one arm could draw 29 to 44 A at 44 V, up to 55 at 35 V (lymb, calculated). Neck (skul): two RS05, limit 0.5 N m, holding the head takes 0.27 at most; under 0.5 A together. With failed limits about 15 A for both at 36 V, 11.4 at 48 V (skul, calculated from the manual's 11 A peak and the sister motor's winding resistance). The computer drives them, so its program checks them. **Planned: port off when a neck motor reports more than 1.0 N m for 0.2 s, or stops reporting** (skul). Only a program, and it needs a motor that tells the truth. For now the neck gets no power from a port. Waist: 8.5 N m, enough for getting up and walking (rose, simulated).
- **Arm port above 14.3 A on average for 2 s** (the limits per stretch under "Arm cable" are stricter and come first) (`P*_IMA` reads to about +-5 % at 15 A at worst). In this order, from lymb: stop moving and hold; 1 s later, if it's still too high, lower the torque limits; then lower the arm gently; switch the port off last, at the latest 20 s after the start. Not the limits first: nobody has measured whether a loaded motor lets go for a moment when its limit changes. A jammed arm holds and reports, the 20 s still count. Leg ports: same limit, their order of steps isn't agreed yet.
- **Brake heat:** add up the energy that goes into the brake resistors: `VBUS_ADC` squared over the lowest resistance the pair can have, while `BRK_OK` reads low. Both go to `U7`'s converter; read them together, at least 5000 times a second. The sum falls by 1/3000 of what is left every second. **Above 20 kJ: don't enable the motors again** (rose, by hand, for a chest already at 45 C; the first run with a sensor on the rear plate replaces both numbers). The hardware also brakes while the program restarts, and nobody counts that, so after every reset start at 10 kJ or at the value saved in `U27`, whichever is higher. No cooling counted for the time without power, because nerv has no clock that runs on. The 50 C rule stays as the second check.
- Watchdog in `U7` with its own oscillator, 2 ms, started before the breaker closes (why: "Half-shorted `Q11`"). A restart releases `P*_ENM`, and the ports' pull-downs switch them off.
- Board at 50 C: the session ends ("Ending a session"), so that the robot hangs before 60 C. The program reads the motion chip `U26` and `U7`'s own sensor and takes the higher one. **Corrected on 2026-12-23:** the transistor sensors (`Q5`, `Q31` to `Q34`) can't be read. They only make their own chip switch off at about 150 C (140 to 160). The board is warmer than the air, the offset isn't known, so the board's reading counts as the air's.
- **Board at 60 C (the same two sensors, the higher one, for 5 s): switch off,** hanging or not. Lower the arms, all ports off, then `BUS_CUT` high. Not to be armed again until the board is out and `Q1` with `U1` has been checked. This is for a `Q1` that runs on its body diode, 10 W at 15 A.
  - Both sensors are near enough: `U7` 23 mm and `U26` 33 mm from `Q1`. Calculated with a simple plate model, not measured: 10 W lasting lifts them by about 35 to 75 C (more in a closed chest), the 50 C rule comes first, after roughly 2 to 3 minutes from 25 C.
  - **Corrected on 2026-12-23** with the board's real copper: per watt `Q1` sits 6 to 9 C above the sensors. At 10 W and a reading of 60 C that's about 120 to 150 C (limit 175 C). The earlier 95 to 130 C came from a model that was too simple. Measure `Q1`'s temperature against both sensors at the first power-up and correct the 60 C with it.
  - **Too slow for short peaks:** `Q1` heats up within seconds, the sensors take minutes. That's why the current limit above exists.
  - The sensors notice heat, not its cause: a long hard run on a good board can also reach 60 C. At a few ampere the fault may stay unnoticed, `Q1` then stays cooler too.
  - `U26` can be off by 15 C (ST, table 4). Before the first session compare it once with a thermometer at room temperature and store the difference. `U7`: use ST's stored calibration values.

**Port trips** (coordinator, legs 2026-12-23, arms 2026-12-24). Legs 17.9 A, arms 12.5 A, both after a delay, and a higher limit at once.

| | Legs `J11`, `J12` | Arms `J13`, `J14` |
|---|---|---|
| Opens at once | 52 A (44 to 61) | 30 A (25 to 35) |
| Opens after a delay | 17.9 A (16.7 to 19.7) | **12.5 A (11.5 to 14.0)** |
| The delay | 0.35 s (0.19 to 0.52) | 0.35 s (0.19 to 0.52) |
| Most the motors draw | 32 A with the 28 A limit written every 5 ms, 49 A without it (rose, simulated) | 23 A with a control fault and the waist (17.3 for the arm at 35 V with 30 % more, lymb; 5.4 for the waist). If the shoulder motors' speed limits fail too: 26.5 A. Was 25 with the older arm |
| Longest above 17 A | 157 ms, walking backward, with that limit | not simulated |
| Motors on it (types and sources below) | 6 | `J13` 8 (arm 5, hand 1, neck 2), `J14` 7 (arm 5, hand 1, waist 1) |
| Transistor's 125 C curve, charging 2.4 mF (leg), 4.1 mF (arm), worst parts, PSMN2R3 | **1.02** | **1.01** |
| The same, switched on into a dead short | **1.52** | **1.23** |

- **Which motors hang on which port** (2026-12-24; the RS00 was missing here before, and the arm was counted with 6 joints):

  | Port | Motors | Source |
  |---|---|---|
  | `J11`, `J12`, a leg each | 4 RS06 (hip roll, pitch, yaw, knee), 2 RS00 (ankle) | rose, `mini/PARTS.md` |
  | `J13`, right arm and neck | 2 RS02 (J1, J2), 2 RS00 (J3, J4), EL05 (J7), EL05 in the hand, 2 RS05 (neck; gets no power from a port for now) | lymb, `mini/arm/build/MINI-PARTS.md`; hand: `mini/hand/BOM.md`, `full/hand/BOM.md`; neck: skul |
  | `J14`, left arm and waist | the same arm and hand, RS02 (waist) | lymb, rose |

  Together 8 RS06, 5 RS02, 8 RS00, 4 EL05, 2 RS05.
- **What each type can do, from its own manual** (PDF pages). Nothing of it is tested on a motor:

  | | RS06 | RS02 | RS00 | RS05 | EL05 |
  |---|---|---|---|---|---|
  | Its own bus voltage, `VBUS`, 0x701C | p. 51 | p. 50 | p. 46 | p. 54 | p. 48 |
  | Time limit for missing commands, `canTimeout`, 0x7028, 20000 = 1 s, off by default, then "reset mode" | p. 31, 51 | p. 31, 50 | p. 28, 46 | p. 33, 54 | p. 31, 49 |
  | Torque limit, `limit_torque`, 0x700B, can be written and read | 0 to 36 N.m, p. 50 | 0 to 14, p. 49 | 0 to 14, p. 45 | 0 to 5.5, p. 53 | 0 to 6, p. 48 |
  | Reports overvoltage at 60 V. What the motor does then and how fast isn't stated | p. 31 | p. 31 | p. 28 | p. 34 | p. 31 |
- **Trip points calculated again (2026-12-24)** for the right shunt pads, from TI's limits (SLUSEE5E), 1 % each for shunt and resistor, and their drift 80 C warmer: 2 % for the shunt (Vishay 30108: 250 ppm per degree), 0.6 % for the resistor assumed.

  | | Set to | Without drift | With drift |
  |---|---|---|---|
  | Leg ports, after the delay | 17.9 A | 17.1 to 19.2 | 16.7 to 19.7 |
  | **Arm ports, after the delay** (`R502`, `R602` 47.5k) | 12.5 A | 11.8 to 13.6 | **11.46 to 14.0** |
  | Main breaker, after its delay (with `R107`, corrected 2026-12-24) | 34.0 A | 32.2 to 36.8 | 31.4 to 37.8 |
  | Leg ports, at once | 52 A | 44.7 to 59.7 | 43.8 to 60.9 |
  | Arm ports, at once | 30 A | 26.0 to 34.6 | 25.5 to 35.4 |
  | Main breaker, at once (with `R107`) | 78 A | 67 to 90 | 65 to 92 |
  - The sense tracks leave from the shunt's own sense pads between the big ones, and those now lie where Vishay's drawing has them. Then the shunt is as exact as it's sold, 1 %.
  - The old pads could have added up to 0.4 % on the 2 mOhm shunts and 0.7 % on `RS1` (estimated): 17.84 instead of 17.92 A, 35.6 instead of 35.8 A. The 12 and 15 A rules would have come 0.05 A early.
- **Legs stay at 17.9 A with eight wires per pole** (2026-12-24). 12.5 A for a thinner cable was tried on paper: one leg lowering and lifting the robot by 150 mm stays above 11.6 A for up to 1.9 s, and even above 14.3 A for 1.2 s (rose, simulated). A trip would drop the robot.
- `R304` and `R404` are 56k, `R504` and `R604` 150k (coordinator, 2026-12-23): the ports switch on faster, which is easier in a short.
- **With PSMN2R3-100SSE a dead short at switch-on is still over the line. It stays for the first boards all the same (coordinator, 2026-12-24), indoors and with the replacement rule after a dead short.** AOS AOLV66935 fits the same pads and stays under it (leg 0.63, worst 0.84; arm 0.53, worst 0.71), but no shop that sells it was found. PSMN2R2-100SSE, also on the same pads, is better than PSMN2R3 once that one's curve is read correctly: worst parts 1.36 and 1.01 in a dead short, 0.87 and 0.88 charging. Infineon IPM018N10NM5LF2 fits the pads too and is about as good as PSMN2R3: 1.56 and 1.29, 1.00 and 1.00. Not accepted so far. The order of choice is under "Decided" below. AOLV66935 wasn't found at DigiKey, PSMN2R3-100SSEJ is listed there as in stock (Cam's search, 2026-12-24, no quantity). The last two for the first boards only, never for a series, and only if the coordinator accepts the next table. Every port is checked for a short with a meter before each first switch-on.
- **PSMN2R0-100SSF: no, at all four places** (`Q11` to `Q14`; `Q1` to `Q3` are another package). Its own data sheet of 16 December 2022, same simulation, worst parts, 2026-12-24. Nexperia lists it for rectifiers, motor bridges and battery protection, not for hot-swap.

  | | PSMN2R3-100SSE | PSMN2R0-100SSF |
  |---|---|---|
  | Pins, outline, pads | SOT1235 | the same |
  | Gate limit; threshold | +-20 V; 2 to 3.6 V | +-20 V; 2 to 4 V. Fine with our chip's 12 V |
  | On-resistance at 100 C, at most | 3.6 mOhm | 3.3 mOhm |
  | Gate charge, typical / at most | 161 / 242 nC | the same |
  | Allowed current at 58 V, 125 C: 0.1 / 1 / 10 ms | 85.8 / 23.2 / 9.3 A | **35.9 / 1.5 / 0.8 A** |
  | Dead short at switch-on, leg 56k / arm 150k | 1.52 / 1.23 | **7.5 / 9.4** |
  | Charging, leg 2.4 mF / arm 4.1 mF | 1.02 / 1.01 | **14.8 / 13.2** |
  | Opening on a short while on | up to 2.2 near the plug, 125 C | not simulated (the 0.78 and "about 2" here before were wrong) |
  - The sheet has a curve for 25 C only. For 125 C a third of it was taken, as its power curve asks. **Even with the 25 C curve it fails:** dead short 2.5 and 3.1, charging 4.9 and 4.4.
  - Other resistors: a dead short needs less than 10k on a leg (1.01) and about 22k on an arm (0.75), charging needs far more than 470k (still 3.4 and 5.7). They pull in opposite directions.
- **Search for a port transistor that can be bought (2026-12-24). Nothing chosen, RY7P250BM out for now, board unchanged.** PSMN2R9-100SSE is out too, see below. IPB017N10N5LF follows once its sheet is here. Worst parts, 1.0 is the limit of the 125 C curve:

  | | Dead short, leg / arm | Charging, leg / arm | Pads |
  |---|---|---|---|
  | PSMN2R3-100SSE, 56k / 150k | 1.52 / 1.23 | 1.02 / 1.01 | ours |
  | **ROHM RY7P250BM**, 56k / 150k | 1.19 / 0.97 | 0.97 / 1.06 | ours |
  | the same, 75k / 200k | 1.40 / 1.12 | 0.87 / 0.94 | ours |
  | AOS AOTL66935, 56k / 150k | 0.62 / 0.91 | 1.14 / 1.25 | TOLL; no stock found |
  | the same, 75k / 200k | 1.00 / 1.27 | 1.02 / 1.10 | TOLL |
  - **RY7P250BM, the catch:** its sheet (ROHM, 2025-03-07, rev. 002) has a curve for 25 C only, "based on 10 % derating from typical failure point". Taken: 0.7 of it. Three hot-swap parts with a measured 125 C curve keep 0.67 to 0.79 (PSMN2R3, AOTL66935, IPM018N10NM5LF2). By the plain power rule only a third would be left at 125 C, then all its figures are 2.1 times higher and it fails. At 60 C, our limit for the board, the same rule gives 0.77.
  - Its land drawing has the same measures as ours (8.6, 6.8, 1.76, 3.74, 8.8, 1.2 x 1.4, pitch 2.0 mm), pin 1 gate, 2 to 4 source, drain opposite. +-20 V gate, threshold 2 to 4 V, 1.86 mOhm.
  - **PSMN2R9-100SSE:** hot-swap type on our pads, discontinued, about 2,000 left at Rochester according to a search result. Simulated since: no, see below.
  - **Infineon IPB017N10N5LF:** linear type, a lot in stock according to search results, sheet missing. D2PAK is about 16 mm long, between shunt and second transistor there are 10.2 mm. All four port columns would have to be laid out again. A TOLL needs about 2 mm more than there is.
  - **Second search without our pads as a condition (2026-12-24, search results only, nothing simulated, no sheet read).** Free length in a port column: 10.2 mm. TOLL about 12, IPB017's D2PAK about 16.
    - Infineon gives one figure for all of these, allowed current at 56 V for 10 ms: **IPM018 12 A** (its sheet, fits our reading of its curve at 25 C), **IPB017N10N5LF 10.2 A**, **IPT017N10NM5LF2 6.7 A**, **IPT023N10NM5LF2 5.5 A** (the last three from search snippets, conditions not seen). IPM018 reaches 1.00 when charging with 56k / 150k and 0.87 / 0.88 with 75k / 200k. **Scaled by that figure alone IPB017 comes to about 1.2 and 1.0. So it isn't sure that a new layout for it pays off.**
    - **IPT017N10NM5LF2 (TOLL):** DigiKey 0, Mouser 38 by a parts aggregator, no date. 6.7 A doesn't fit its 1.7 mOhm chip next to IPM018's 12, maybe another temperature. Only the sheet can tell.
    - **IPT023N10NM5LF2 (TOLL):** Infineon's shop 131 (2026-12-22), Newark 691, Rochester about 34,000, no dates for the last two. Smaller chip, weaker than IPT017 either way.
    - Out: IPTC017N10NM5LF2 (TOLT, 2,574 at DigiKey) isn't clearly shorter and gives its heat off at the top. Nexperia PSMN1R0-100ASE and AOS AOTL66935: no stock found.
  - Two side by side: no. In a dead short on a leg none of the simulated parts in stock stays under 1.0 alone.
- **PSMN2R3's 125 C curve was read wrongly, corrected on 2026-12-24.** The old values were 2 to 16 % too high (2 % at 10 us, 16 % at 100 ms). Read again two ways, from the drawing's lines and from its pixels. At 58 V: 380 / 85.8 / 23.2 / 9.3 / 5.2 A for 0.01 / 0.1 / 1 / 10 / 100 ms (before: 388 / 91.6 / 25.8 / 10.6 / 6.0). PSMN2R2, PSMN2R0, AOLV66935 and IPM018 were checked the same way and are right. Runs shorter than 10 us aren't affected.
- **PSMN2R9-100SSE: no, with any resistor (2026-12-24).** Its own data sheet of 3 July 2024, same simulation, worst parts, 125 C. 1.0 is the limit:

  | | Dead short, leg / arm | Charging 2.4 mF leg / 4.1 mF arm |
  |---|---|---|
  | **PSMN2R9, 56k / 150k** | **2.95 / 2.59** | **1.96 / 1.86** |
  | PSMN2R9, 75k / 200k | 3.73 / 2.85 | 1.69 / 1.58 |
  | **PSMN2R3, 56k / 150k (on the board)** | 1.52 / 1.23 | **1.02 / 1.01** |
  | PSMN2R3, 62k / 160k | 1.61 / 1.25 | 0.97 / 0.98 |
  | PSMN2R3, 68k / 180k | 1.72 / 1.31 | 0.93 / 0.92 |
  | PSMN2R3, 75k / 200k | 1.79 / 1.37 | 0.89 / 0.87 |
  | PSMN2R2, 56k / 150k | 1.36 / 1.01 | 0.87 / 0.88 |
  | PSMN2R2, 75k / 200k | 1.57 / 1.13 | 0.76 / 0.77 |
  | IPM018N10NM5LF2, 56k / 150k | 1.56 / 1.29 | 1.00 / 1.00 |
  | IPM018N10NM5LF2, 75k / 200k | 1.84 / 1.44 | 0.87 / 0.88 |
  - **Why:** at 58 V and 125 C it takes 386 / 69 / 11.1 / 5.1 / 2.5 A for 0.01 / 0.1 / 1 / 10 / 100 ms, at 1 ms less than half of PSMN2R3. Even on its 25 C curve charging a leg comes to about 1.2 and a dead short to about 2.0 (by hand).
  - **What the curve means:** drawn like PSMN2R3's, 25 and 125 C in one figure, under "Limiting values". Neither sheet says whether every part reaches it or how much was taken off. "Protected by 100 % test" stands only at the avalanche figures. So the two compare directly.
  - It would fit: SOT1235, same pads and pins as PSMN2R3, gate +-20 V, threshold 2 to 3.6 V. On-resistance at 100 C at most 4.6 mOhm (PSMN2R3 3.6): 1.0 instead of 0.8 W at 15 A on a leg, 0.4 instead of 0.3 W at 9.5 A on an arm.
  - Opening on a short while on, 125 C, worse of the models:

    | Cable up to the short | 0 cm | 2 | 5 | 10 | 20 | 30 |
    |---|---|---|---|---|---|---|
    | PSMN2R9 (638 A highest pulse) | 2.1 | 1.8 | 2.0 | 1.3 | 0.6 | 0.5 |
    | PSMN2R3 (710 A) | 2.0 | 2.2 | 1.7 | 1.3 | 0.6 | 0.5 |
  - It keeps only 0.59 to 0.70 of its cold curve at 125 C from 1 ms on. So the 0.7 assumed for RY7P250BM isn't on the safe side.
- **Decided (coordinator, 2026-12-24): 125 C is the basis for choosing the port transistor, for every type.** On top, in the program and never counted in the choice: a port goes on only at 45 C or less on the higher of `U7` and `U26`, after 2 minutes off, one try and then a person looks.
- **RY7P250BM checked at the real temperature (2026-12-24). Out for now (coordinator).** Simulated and calculated, nothing measured. Worst parts, share of the curve, 1.0 is the limit:

  | Switched on at 60 C at the transistor | Dead short, leg / arm | Charging, leg / arm |
  |---|---|---|
  | PSMN2R3, 56k / 150k (0.93 of its 25 C curve, between its two measured curves) | 1.34 / 1.06 | 0.85 / 0.86 |
  | PSMN2R3, 75k / 200k | 1.58 / 1.19 | 0.74 / 0.73 |
  | RY7P250BM, 56k / 150k (0.77 of its 25 C curve, power rule) | 1.12 / 0.91 | 0.87 / 0.95 |
  | **the same, made comparable** (x 1.3 to 1.5) | 1.4 to 1.7 / 1.2 to 1.4 | **1.1 to 1.3 / 1.2 to 1.4** |
  | RY7P250BM, 75k / 200k | 1.33 / 1.05 | 0.78 / 0.85 |
  | **the same, made comparable** | 1.7 to 2.0 / 1.4 to 1.6 | **1.0 to 1.2 / 1.1 to 1.3** |
  - **"Made comparable" is an assumption.** ROHM draws its curve 10 % below the typical failure point. How far single parts scatter isn't in the sheet. TI takes 30 to 40 % off its measured failure line, depending on the scatter it sees ([TI, SSZTCR5](https://www.ti.com/document-viewer/lit/html/SSZTCR5/GUID-4DE26E22-4868-47CF-B116-A56C9220A742)). A ROHM curve drawn that way would be 1.3 to 1.5 times lower. Nexperia's sheet doesn't say how much it takes off, so for PSMN2R3 it's only assumed that its curve is a limit for every part.
  - **What has to be true for 60 C.** Only the program can hold it:

    | Condition | Hardware or program |
    |---|---|
    | Port goes on only if the higher of `U7` and `U26` reads 45 C or less. That leaves 15 C for sensor error and distance | program |
    | Ports off for at least 2 minutes before | program |
    | One try, then a person looks. After a trip the port is locked anyway | program. The chip stays off by itself after a trip, but forgets it without power, and the program can switch it on again |
    | Transistor at 140 to 160 C: port off (`Q31` to `Q34`) | hardware, far too late for this |
  - Distance to `U7` / `U26`: `Q11` 49 / 53 mm, `Q12` 12 / 18, `Q13` 47 / 56, `Q14` 32 / 42. Hotter than the sensors after running at 15 A (leg) or 9.5 A (arm), plate model without the package's own rise: `Q11` 10 to 17 C, the others 3 to 6. After 2 minutes off under 1 C. `U26` can be 15 C off until it's compared once, `U7`'s own error in place isn't measured.
  - **If the program fails, the figures for 125 C count again.** So 60 C is a condition held by firmware alone.
- **Resistors 75k / 200k** (`R304`, `R404`; `R504`, `R604`) would be a change of the parts list only, same pads. Both values are open until the transistor is chosen.
- **Gate resistors for the two fallbacks** (worst parts; 1.0 is the limit; the board has 56k and 150k):

  | | Dead short | Charging 2.4 mF (leg), 4.1 mF (arm) |
  |---|---|---|
  | PSMN2R2, leg 56k / 47k / 39k | 1.36 / 1.26 / 1.17 | 0.88 / 0.94 / 1.00 |
  | PSMN2R2, arm 150k / 120k / 100k | 1.02 / 0.92 / 0.85 | 0.89 / 0.98 / 1.05 |

  **56k and 150k are on the board; open again until the transistor is chosen** (coordinator, 2026-12-24). The reason for them: charging happens at every switch-on, a dead short almost never, so charging was to stay at 0.90 or below with worst parts. **With PSMN2R3 it doesn't, see the correction above.** PSMN2R2 is at 0.88 and 0.89 with them, one step lower (47k, 120k) at 0.94 and 0.98. No value gets a leg under 1.0 in a dead short.
- **If `Q11` (or `Q12` to `Q14`) has failed shorted and that port is shorted, the main breaker switches off:** `U2` with `Q2` and `Q3`. It has its own shunt, needs neither the port's chip nor the program, and stays off until it's cleared.

  | Fault through a stuck `Q11` | What switches off | How fast | What gets hot |
  |---|---|---|---|
  | Hard short, 2 cm to 2 m of cable (simulated again on 2026-12-24, with the motors' capacitors) | breaker, 80 A step | trips after 2 to 13 us, battery current gone after 12 to 28 us. **The other ports' capacitors then empty through the short:** under 36 A after 0.3 to 1 ms | up to 2,130 A at the plug, `Q21` takes 920 for 10 us and may die too. 260 A2s with 4 mF, about 800 with all motors: wire a few C, shunt 2 J at most, plug far below its rating. `Q2`, `Q3`: 0.6 mJ |
  | Short with 0.4 to 0.5 ohm in it (simulated) | breaker, 80 A step | trips after 0.08 to 0.25 ms | nothing |
  | About 36 to 80 A, `Q11` fully shorted | breaker, slow step | 0.65 s | 80 A for that long (by hand, evenly heated): leg strip +20 C, arm wire 16 AWG +12, 20 AWG +77. Shunt 8 J, plug below its 1-minute rating |
  | **Below 36 A, or `Q11` only half shorted, like a resistor** | **only the program**, with `BUS_CUT`. If the program hangs: its watchdog, then the pull-down at `HS_INP` | within 1 ms wanted, watchdog 2.5 ms at most | **`Q11` itself, see "Half-shorted `Q11`"** |

  `F1` and the pack's own protection aren't counted: `F1` breaks 600 A and a pack may give up to 1700 A, the pack's figures aren't known. They would only be needed if the breaker had failed too, and that is tested before every pre-charge. The last row holds for every type of transistor, AOLV66935 too.
- **Switched on into a dead short, `Q11` may fail closed, that has to be expected at 1.4 to 1.8 times its limit. Closed completely, the breaker opens in hardware (table above). Closed only partly, nothing in hardware is fast enough:** 0.65 s from 36 A on, never below that. Up to 1,800 W then sit in `Q11`, and with 20 to 25 ms a flame at the part can't be ruled out ("Half-shorted `Q11`"). How often it ends partly closed isn't known.
  - **At switch-on the program is blind too:** the motors don't answer yet, and the port's current and the breaker's agree. Only the port's chip reports, if it still works, below 52 A (arm 30) after 0.35 s, below 17.9 A (12.5) never.
  - **Rule for the program (decided by the coordinator, 2026-12-24, needs no board change):** add up current times time from the moment a port goes on (`EN` high). The 100 and 200 ms below count from the first port reading above 0.5 A, because the gate only starts 60 to 111 ms after `EN` (coordinator agrees). **More than 0.15 C on a leg or 0.25 C on an arm: `BUS_CUT`.** Charging needs at most 0.12 and 0.21. The same if more than 0.5 A still flows after 100 ms (leg) or 200 ms (arm), motors not enabled. That keeps `Q11` at 7.5 J (leg) or 12.5 J (arm) at any current, its base at about 145 and 185 C by the table under "Half-shorted `Q11`".
  - **No battery on the ports until this rule has been tested on the real board with a simulated fault. Until then ports go on only from the current-limited bench supply** (coordinator, 2026-12-24). It's still only the program and its watchdog. The test needs a written procedure plus Cam's and the coordinator's yes.
  - **The clock's safeguards (coordinator, 2026-12-24, figures checked by nerv in simulation, nothing measured):**
    - **Nothing above 0.5 A within 150 ms of the command: port off, motors not enabled, a person looks.** Plug not in, port doesn't switch, or the reading is dead.
    - **Fixed end, counted from the command: by 240 ms (leg) and 360 ms (arm) the current has to be below 0.5 A, whatever the first clock says. If not, `BUS_CUT`.** The coordinator's 220 and 320 were too tight: 111 ms, up to 10 or 26 ms until a slow rise reads 0.5 A (47 ohm, reading 0.2 A low), then 100 or 200 ms makes 221 and 337. If the 1 uF capacitor gains 15 % with temperature, 238 and 354. Normal charging is over after 145 and 171 ms.
    - The first clock doesn't restart if the reading drops below 0.5 A and rises again.
    - **Motors are enabled when both hold:** 200 ms after the first reading above 0.5 A, and current below 0.5 A.
  - **Is the smallest charging pulse clearly above 0.5 A? For a whole port yes, for a single motor on an arm port no.** Slowest case, PSMN2R3 with 75k / 200k:

    | On the port | Leg | Arm |
    |---|---|---|
    | All motors, only 100 uF each (6 / 7) | 2.5 A | about 1.2 A |
    | All motors, 330 uF each (assumed) | about 7.4 A | about 3.4 A |
    | One motor, 330 uF | about 1.3 A | **about 0.5 A** |

    - So 0.5 A stays; the reading can be 0.2 A off, a lower figure wouldn't be safe. Needs at least 250 uF in all on a leg port and 700 uF on an arm port, measured. Under 100 uF in any motor is already "stop and report".
    - **A single motor is therefore first tried on a leg port,** any type, if it has 250 uF or more. On an arm port the rule would switch it off as "nothing there".
    - **Port off and on again quickly:** motors still nearly full give a late pulse or none, then the port goes off and a person looks. That's the safe side.
- **`R10` sat on the wrong side of `Q4` (nerv's mistake, found 2026-12-24, calculated, nothing measured). SWAPPED in this version.** What follows describes the old drawing. `U2` drives `Q4`'s gate at most 12 V above its `SRC` pin, and that is the bus. `R10` is between `Q4`'s source and the bus, so it never sees more than about 8 to 9 V: **60 to 90 mA, not the 420 mA assumed everywhere here.** TI draws the resistor on the drain side (SLUSEE5E figure 8-8).
  - **The normal start still works:** after 25 ms the bus is at most 1.6 V below the battery (worst parts, 50.4 V, 25 uF), 3 V are allowed. The pulse lasts 30 ms at least.
  - **Into a dead short it's milder than written:** `R10` 0.07 J, `Q4` up to 0.27 J in 75 ms.
  - **The short test below doesn't work as written.** Three pulses bring an empty leg to 1.8 to 2.8 V and an empty arm to 1.1 to 1.7 V, the limit is 2 V. A good port would fail. That's the safe side, but the robot wouldn't start. The table and the bench supply figures below count with 420 mA. More pulses might do it (5 to 7 leg, 8 to 12 arm for 4 V), not simulated: the port chips lose their supply below about 3 V.
  - **Decided (coordinator, 2026-12-24): `Q4` and `R10` get swapped before the first order, whatever becomes of the port transistor.** No version is ordered without it. **Drawn.**
  - **After the swap, recalculated with `Q4`'s slow gate drive (72 to 140 uA):**
    - `R10`: 21 W for 75 ms, TE's curve allows 50 W once and 27 W for 1000 pulses 10 s apart. `Q4`: 1.5 mW on, at most 5 W for about 1 ms while switching. `C57` only sees `INP_G`, the current changes nothing for it.
    - The 420 mA are right again. 25 ms into the pulse the bus is 0.2 V below the battery, 36 and 50.4 V, slowest and fastest parts. `Q4` is fully on and stays cool, `R10` takes the 21 W and 1.6 J checked before.
    - The short test works with three pulses. Lowest bus voltage with empty motors, `Q4` on after 1.5 ms: leg 8.9 V, arm 3.7 V at 50.4 V; leg 6.1 V, arm 2.5 V at 36 V. Dead short 0.0. Limit 2 V. If `Q4` took 6 ms, an arm at 36 V would land right at the limit; the provisional battery limit is 42 V.
  - **What was wrong on the old drawing:** only the short test failed. Start and `R10`'s load hold in both arrangements. The breaker's closing holds too, but with the slowest parts it could trip for nothing (1.6 V left), after the swap not. The bench supply figures for the short test counted with the larger current, so they are on the safe side.
- **Pin check of all power chips against the makers' drawings and sheets (2026-12-24, wiring and values, not the layout; nothing measured).** The five TPS48111 pin by pin, `U1`, both converters, the supply switch, the brake, the stop latch, all current and voltage readings. Found:
  - **`Q4`/`R10`, above. The only wrong connection. Fixed.**
  - **1 nF at `DIODE` (pin 10) was missing on all five TPS48111. Added: `C74`, `C307`, `C407`, `C507`, `C607`, 100 V C0G, beside their sensors.** TI: "a small 1000pF bypass capacitor must be placed in parallel with the MMBT3904 to reduce the effects of noise" (SLUSEE5E 9.6.1). Without it noise could look like 150 C, the port would switch off and stay locked. Not shown that it does.
  - `U21` pin 3 was open. **Now connected to ground.** The LM4050-N sheet, table of pins: "This pin must be left floating or connected to pin 2", and pin 2 is ground here.
  - No 1 nF between `ISCP` and `CS-`, which TI recommends against false trips. **Stays out (coordinator, 2026-12-24):** with 6.19k it would be a 6 us filter and slow the short-circuit cut-off, and speed counts more there. False trips are on the bench list.
  - **`U1` and a short on the pack side while running (simulated):** about 108 V between its `OUT` pin and its own ground, limit 100. TI's own circuit gives the same, `Q1`'s breakdown sets the level. A reversed battery is harmless.
    - **Rule (coordinator, 2026-12-24): after any short on the pack side replace `U1` and check `Q1` by hand, blocking and gate, before the battery goes back on.** Pack side means everything from the pack's cells through its wires and plug, `J1` and `F1` up to `Q1`'s source. A short at a motor plug or behind `Q1` is not meant, that's the replacement rule for ports (all five TPS48111 and the port's two transistors).
  - In the earlier simulations `U1`'s ground pin was tied to the board's ground by a naming mistake. Its gate voltages, measured at the chip, are about 0.6 V lower than stated. No conclusion changes.
- **The way forward with the port transistor (coordinator, 2026-12-24):** Cam looked, Mouser has neither PSMN2R2 nor PSMN2R3. **So: pre-charge path at each port with PSMN2R0-100SSFJ, with the block, the end of the pulse and the latch in hardware.** No new layout for IPB017 or a TOLL type, no more searching. Order: paper, simulation, the coordinator's yes, then one drawing with `Q4`/`R10`, the five 1 nF, `U21` and the path.
- **Pre-charge path at each port with PSMN2R0-100SSFJ. Drawn on 2026-12-24 after the coordinator's yes. Simulated, nothing measured.**
  - **Path, per port:** from behind the shunt (`Px_SH`) through 120 ohm resistors in parallel (CRGP2512F120R, `R320` to `R322` and `R420` to `R422` on the legs, `R520` to `R523` and `R620` to `R623` on the arms) to the drain of a DMN10H220L-7 (`Q41` to `Q44`), source at `Px_SRC`, gate at the chip's `G` (pin 11). On through `Q2x`'s own diode to the plug. `Q2x` still blocks current coming back.
  - **Pulse, one for all four, its end in hardware:** `U7` pin 4, 470 ohm (`R180`), 10 uF (`C76`), node `PP_PLS`. At the node 33k to ground (`R181`) and a 5.1 V Zener (`D46`). From there 22k to each chip's `INP_G` (pin 2). A pin that stays high gives 0.21 to 0.52 s, then it's over.
  - **Block and latch in hardware, one part per port:** an SN74AUP1G74 (`U31` to `U34`, `U4`'s type) between `U7` and `INP` (pin 3, now separate from `EN`). **It's used upside down, so that every failure on the way ends in "off":**
    - `U30` (TLV1704, one for all four, on +5 V) pulls `Px_NCH` **low when the plug is charged.** 10k holds it high otherwise. Dead comparator, no +5 V or a broken track: reads "not charged", the port stays off.
    - It compares the plug, two times 71.5k over 11k, with the existing `VBUS_ADC` (through `R184`, 10k). Charged from about 78 % of the bus voltage, so at most 9.3 to 13.1 V left at 50.4 V. Two resistors in a row because one shorted resistor may not put pack voltage on the logic.
    - `D` is `Px_NCH`, the port is driven by the **inverted** output: 10k to `INP`, 100k from there to ground.
    - Clock: `PP_CLK`, `U7` pin 36, one line for all four, 100k to ground (`R183`). Only a new edge closes, and only a charged port.
    - Off: `Px_OFF` at the part's `PRE` input. 10k to the port chip's own two fault pins, 100k to the port's `EN`. A trip, `EN` low (stop button too) or `U7` itself switches off. The port can't close again by itself.
  - **State of every new control line when `U7` is in reset, being programmed or dead:**

    | Line | State | Held by |
    |---|---|---|
    | Pulse `PP_GO`, `PP_PLS` | off | `R182` 100k, `R181` 33k to ground. If the pin dies high: 0.52 s, then over |
    | Clock `PP_CLK` | still, low | `R183` 100k to ground |
    | `Px_ENM`, `EN` | off | 100k to ground, as before |
    | Flip-flop | "off" at power-up and as long as `EN` is low | `Px_OFF` follows `EN` through 100k |
    | `INP` | off | 100k to ground, also with the flip-flop missing or without power |
    | `Px_NCH` | "not charged" | 10k to +3V3 |

  - **Pins of `U7`, all digital, all were free:** 4 pulse, 36 clock; `Px_NCH` 3, 39, 40, 47; `Px_OFF` 37, 43, 41, 51 (P1 to P4). `U7`'s built-in loader doesn't use 4 and 36, the two that could start something. **Pin 98 is free now:** the shared `PORT_FLT` line is gone, each port reports on its own `Px_OFF`.
  - Gate resistor `R_PU` 150k on the legs too (`R304`, `R404`, 56k before). With 56k all four together trip the arms.
  - **Parts, per board:** the path itself is 71 new and 6 fewer (`R306`, `R406`, `R506`, `R606`, `R16` and `R109`, all removed): **65 more,** and the five 1 nF: 70. On paper it was 51. The other 14: 100k at `INP` and `PP_GO`, the 10k that hold "not charged", the second divider resistor, `R184`.

    | Part | Per board | JLC, stock on 2026-12-24 |
    |---|---|---|
    | CRGP2512F120R | 14 | C2076052, 857 |
    | DMN10H220L-7 | 4 | C102615, 11,744 |
    | SN74AUP1G74DCUR, each with 100 nF | 4 + 4 | C140267, 22,798 |
    | TLV1704AIPWR with 100 nF | 1 + 1 | C181596, 2,034 |
    | 71.5k 1% and 11k 1% | 8 + 4 | C185312; C138063, 49,820 |
    | 10k, 22k, 100k | see `ORDER.md` | on the list already |
    | 10 uF, 470 ohm, 33k | 1 + 1 + 1 | C77075, C114877, C138003 |
    | BZT52C5V1-7-F | 1 | C151588, 25,138 |
    | PSMN2R0-100SSFJ | 4, instead of PSMN2R3 | not at JLC, sent in |

  - **The 14 resistors.** At least 3 mm from every plug, 5 mm from the big capacitors `C71` to `C73`, 2 mm from the port transistors and shunts. Nothing else on the board burns. Heat calculated with one sheet of copper and no cooling by air, that's too warm rather than too cold:

    | | Resistor's body | Warmest neighbours |
    |---|---|---|
    | One start, 2.2 J each | +50 K | below +5 K |
    | Five starts, 3 s apart | +62 to 79 K | `U31` +20, `RS11` +16, port transistors +13 |
    | Hangs in the pulse into a dead short, 10.6 J | about +200 K | `U31` +20 |
    | **Program forgets the check and keeps pulsing into a dead short, 46 J** | **+430 to 590 K, solder melts** | **`U31` +88, `RS11` +70, `Q11` +48** |

    - In the last case count the port's resistors, its flip-flop and its port chip as lost, and look at the board before anything is switched on again. It needs a short and a program error at once.
    - **How they fail:** TE's sheet doesn't say. Chip resistors of this kind normally go open or higher in value when overloaded (general knowledge, not from the sheet). Open or higher: the port charges slower or never and stays off. A shorted one would put the short's current through the small `Q4x` until the port chip or the breaker opens; the plug's comparator still blocks the closing.
  - **Start:** 0. **Battery or bench supply at 44 V or more, else no start. All four `Px_NCH` have to read "not charged" before the first pulse.** One that reads "charged": wait, the motors may still be full after a quick restart. Still "charged" after the time limit: no start, a person looks (a comparator that fails to "charged" would take the block away). The limit comes from the bench, how long the motors take to empty isn't known; 60 s to begin with. 1. Main pre-charge, bus within 3 V of the battery. 2. Breaker closes. 3. All four `EN`, wait 130 ms. 4. Pulses of 150 ms with 20 ms between. After 100 ms of the first one: a port still taking 75 % of the short-circuit current gets switched off. 5. All "charged": one clock edge, all four ports are on. Not there after 2.5 s: everything off. No retry.
  - **Start only from 44 V up (coordinator, 2026-12-24), on the bench supply too: set it to at least 44 V, otherwise the ports stay off.** At 42 V, with the fast parts and motors drawing constant power, no port gets there with these pulses, whatever the capacitance. It ends safely: nothing closes. 43 V still passes, up to 1.3 s.
  - **Simulated, normal start, all four together, slow and fast parts, motors at 0.6 and 1.2 times their capacitance:** at 43, 44 and 50.4 V all ports on 0.27 to 1.3 s after `EN`. At most 11 A per leg, 19 A per arm, 60 A in all. Transistor at 0.25 of a third of its 25 C curve. Resistors 2.2 J. Motors already full (45 V): closes at once, 0.17. One leg full and the rest empty: fine too.
  - **Simulated, faults. What stops it:**

    | Case | What happens | Stopped by |
    |---|---|---|
    | Dead short or 0.5 to 20 ohm at the start, one leg and one arm | off after 0.10 s, 2.2 J per resistor. The transistor never closes | program. If it forgets: hardware blocks the closing |
    | Same, program never checks and keeps pulsing | transistor never closes, but the resistors take 21 W for 2.25 s, 46 J: **about 1.6 times TE's curve** | program's 2.5 s limit only |
    | up to 80 ohm | never charged, never closes | hardware |
    | 100 to 200 ohm | corrected on 2026-12-24: at the edge of the comparator's tolerance (100 ohm on an arm gives 76 % of the bus, it changes over between 75 and 81 %). May close, then 0.5 A flows at most, no harm | not needed |
    | Clock without a pulse, too early, high from the start, or at 50 Hz into the short | shorted or empty ports don't close | hardware |
    | Pulse before `EN` | closes only what's charged | hardware |
    | Hangs before the pulse, between pulses | nothing closes | hardware |
    | Hangs in the pulse, dead short | pulse ends after 0.52 s at the latest, 10.6 J, 0.9 of TE's curve | hardware |
    | Hangs after closing | ports stay on, as today | trips stay active, watchdog after 2 to 2.5 ms |
    | Short while on, then gone, motors push 48 V | trips, stays off | hardware |
    | Same, program clocks once more by mistake | still shorted: blocked. Short gone and plug charged: **it closes** | hardware, only while the short is there |
    | Battery side stuck at 36 V | stays at 12 V, never closes | hardware |

    The model caps the current of a short while on. For that case the table below counts.
  - **Not covered:** a comparator output that fails to "charged" takes the block away. The program looks for that before the first pulse, see "Start". TI doesn't say whether `G` goes off when the stop button pulls `EN` only down to about 0.6 V. The breaker, opened by the same button, ends it.
  - **Goes away when the test below is passed on the real board (coordinator's yes, 2026-12-24). Until then it all stays in force:** the short test at every start with its 10 s waits, the proof that every port is off, the charge rule with its clocks, and `CHARGE-RULE-TEST.md` with its two resistors.
  - **Stays for good:** meter check before the first switch-on, replacement rule, no battery on the ports until tested on the real board with a simulated fault.
  - **The test that replaces them: [PORT-START-TEST.md](PORT-START-TEST.md).** Dead short, 10 ohm and 100 ohm at a port, clock in the wrong order, program stopped in the pulse. Not released, needs Cam's and the coordinator's written yes.
  - **Opening on a short while on, simulated, same setup as the table under "Opening on a short":**

    | Cable | 0 cm | 2 | 5 | 10 | 20 | 30 |
    |---|---|---|---|---|---|---|
    | PSMN2R0, 125 C taken as a third of 25 C | 2.5 | 2.6 | 3.2 | 2.9 | 2.1 | 1.5 |
    | PSMN2R0, 125 C taken like PSMN2R3's pulse current | 1.7 | 1.7 | 2.2 | 2.0 | 1.4 | 1.0 |
    | PSMN2R3, for comparison | 2.0 | 2.2 | 1.7 | 1.3 | 0.6 | 0.5 |

    Worse than today from about 5 cm on. Its sheet has no 125 C curve. The replacement rule covers it.
- **Short test before the breaker closes, and charging through `R10`? Looked at on 2026-12-24 (coordinator's idea). Calculated and simulated, nothing measured. GOES AWAY when [PORT-START-TEST.md](PORT-START-TEST.md) is passed on the real board, stays in force until then.**
  - **Decided (coordinator, 2026-12-24): the short test is part of every start.** One port at a time, breaker open, three pulses, limit 2 V on the lowest bus voltage, 10 s between ports. If a port fails: breaker stays open, a person looks.
    - **After the test every port has to be proven off before the breaker closes. A port that doesn't go off counts as failed.** The proof: port off, 10 s later a pulse, and after 25 ms the bus must be within 3 V of the battery. A port still on holds it down. That pulse is also the one that fills the bus for the next port. After the last port it's the normal pre-charge.
    - It replaces nothing: meter check before the first switch-on, charge rule, replacement rule and no battery on the ports until tested all stay.
    - It's tested with a real short at the plug, on the bench supply, together with the charge rule. Same written procedure, same yes from Cam and the coordinator.
    - **Bench supply, simulated 2026-12-24, nothing measured.** Supply limited to 2 A, 30 mohm and 1 uH of leads, its output capacitor with 20 to 40 mohm. No battery, no motors.
      - **Short test: exempt.** 50.4 V, 1000 uF in the supply, leg and arm, all three transistors: 7 A at most, 0.02 of the 125 C curve, no trip. **At most 0.4 V/us at the four port chips, below 0.1 at the breaker's.** With the breaker open the supply only feeds in through `R10`, 1 A at most.
      - **Charge rule with a real short, breaker closed: not exempt, counts as a dead short.** It depends on the supply's capacitor, not on its limit. PSMN2R3 and PSMN2R2, the worse of the two (AOLV66935 not run):

        | Capacitor in the supply | Leg, 36 V | Leg, 50.4 V | Arm, 36 V | Arm, 50.4 V |
        |---|---|---|---|---|
        | none | 0.07 | 0.11 | 0.07 | 0.10 |
        | 470 uF | 0.32 | **0.59** | 0.26 | 0.47 |
        | 2200 uF | **0.81**, trips | **1.26**, trips | **0.64**, can trip | **0.97**, trips |

        At most 27 V/us at the shorted port's chip, 4 at the others, 18 at the breaker's.
      - **A real short doesn't test the rule well either:** with little capacitance the bus is empty after 0.01 to 0.05 C, far below the limit. With a lot the port's chip trips first.
      - **Decided (coordinator, 2026-12-24): the charge rule is tested with two known resistors at the plug, 47 ohm first, then 10 ohm.** The short test keeps its real short. Draft of the steps: [CHARGE-RULE-TEST.md](CHARGE-RULE-TEST.md).
      - **Simulated from switch-on until the breaker opens at 5 A: inside the limits, so exempt.** 50.4 V, supply limit 10 A, 2200 uF in the supply, all three transistors. At most 0.15 of the 125 C curve (arm, 10 ohm) and 0.03 (47 ohm), no port trip. **At most 3.5 V/us, at the breaker's chip when it opens, below 1 at the four port chips.** With 0, 470 or 4700 uF in the supply or a resistor with 50 uH the opening is the same (PSMN2R3 only).
      - The 0.11 and 0.02 written here first were too low: the slowest runs ended before the transistor was fully on.
  - **Result: the short test works once `Q4` and `R10` are swapped, in the program only. Charging the motors through `R10` doesn't.**
  - **The port chips do run in that state.** They get their supply from the bus and work from 3.2 V. After `EN` they need 60 to 111 ms before they can switch the port on (TI: 1 uF at about 100 uA up to 7.6 V). Meanwhile the bus drops by about 12 V at most.
  - **How the test goes, one port at a time, breaker open:** fill the bus with a pulse, `EN` of the port high, wait until the bus drops (the port is on), then three pulses of 25 ms through `R10`. Look at the bus's **lowest** value in the last 8 ms. Then port off.

    | Lowest bus voltage | 50.4 V | 36 V |
    |---|---|---|
    | Dead short | 0.0 | 0.0 |
    | Leg, 2.4 mF empty | 9.3 | 6.4 |
    | Arm, 4.1 mF empty | 4.1 | 2.7 |

    Limit 2 V, for PSMN2R3 with 75k / 200k and PSMN2R2 with 56k / 150k. It also catches shorts below about 5 ohm. **Never use the average or a single reading:** with a dead short the chip loses its supply, drops the port, the bus rises to as much as 36 V and the port comes back, over and over.
  - **Port transistor in the test:** the bus capacitors hold 34 mJ (26 uF). In a dead short that gives 6 to 23 A for 0.1 to 0.4 ms, at most 0.08 of the 125 C curve, PSMN2R0 0.22. That was the rough estimate. The simulation with the bench supply gives 0.02, and at most 0.4 V/us at the five chips. The curve for 58 V was used, the real voltage is lower.
  - **`R10`:** 1.1 J per port at most in the simulation, 1.6 J if the bus stayed at zero for all 75 ms. That's the pulse already checked against TE's curve. **It counts only for 75 ms and 10 s apart, so four ports take about 40 s.** Shorter needs the sheet again, it couldn't be fetched this time.
  - **Pulses one after the other only work because the program starts each one.** `C57` still ends every pulse by itself, so a hung program can't leave `R10` on. The pulses must never come from a timer that runs on by itself.
  - **Why charging doesn't work:** RobStride gives 18 mA standby per motor at most, in all five manuals, without saying at which voltage. Undervoltage fault below 12 V. When the motors' converters start isn't stated.
    - All 27: 0.49 A, times 121 ohm that's 59 V, more than the battery has. As power it's 23 W, `R10` can pass 5.2 W at 50.4 V and 2.7 W at 36 V.
    - One leg alone: the bus ends at 37 V if they draw 18 mA at any voltage, or stays where the motors wake up if they draw 0.86 W each.
    - Then 13 V or more are left when the breaker closes, into 2.4 mF: some hundred amps, above its 80 A step. It would trip.
    - Charging one port and leaving it isn't possible either: 6 motors pull 2.4 mF down by about 45 V per second.
    - It would take a resistor of about 4 ohm that stands over 600 W in a short. That's another circuit, not proposed.
  - **So charging still happens at full voltage through the port transistor, and it decides the type:**

    | Charging, share of the 125 C curve | Leg | Arm |
    |---|---|---|
    | PSMN2R9, 75k / 200k | 1.69 | 1.58 |
    | PSMN2R9, 300k / 680k | 0.75 | 0.72 |
    | PSMN2R0, 75k / 200k | 12.5 | 11.1 |
    | PSMN2R0, 1.5M / 1.5M | 1.29 | 2.17 |

    **Both are out for good (coordinator, 2026-12-24).** PSMN2R0 fits with no resistor tried. PSMN2R9 only fits with 300k / 680k, and then everything hangs on the program:** switched on into a dead short it reaches 6.4 (leg) and 4.4 (arm), with 75k / 200k it's 3.7 and 2.9. Charging would take about 0.2 and 0.4 s, so the times in the charge rule and the 200 ms wouldn't fit any more.
  - **If the program gets the order wrong:**
    - Test left out, breaker closed, port on into a short: the same as today, 1.4 to 1.8 times the limit with PSMN2R3 or PSMN2R2 on a leg. The charge rule, the breaker and the replacement rule still count.
    - Breaker closed while a port is still on: with empty motors or a short behind it the current passes 52 A (leg), 30 A (arm) or 80 A, and port chip and breaker cut in hardware. Counts as a dead short, so the replacement rule applies. It takes two mistakes, because the 3 V check before every closing would already stop it.

      Simulated on 2026-12-24, 116 runs: battery leads 0.2 and 1 uH, slow and fast chips, two transistor models, motors at 0 and 10 V. Worst values:

      | Behind the port | Port current | Cut after | Port transistor, share of 125 C curve | Highest voltage |
      |---|---|---|---|---|
      | Dead short, 2 cm | 450 A | 3 us | 0.28 | 70 V at `Q1`'s gate |
      | Dead short, 2 m | 193 A | 10 us | 0.07 | 73 V at the breaker's gate |
      | Empty motors, 2.4 and 4.1 mF | 185 A | 5 us | 0.10 | 71 V at the breaker's gate |
      | The same with a dead port chip | up to 566 A | the breaker alone, 11 us at most | 0.25 | 72 V |

      `Q2` and `Q3` take 2 mJ in 0.3 us. With all ports off and an empty bus the breaker closes without tripping.
    - Reading wrong or stuck: the bus must first read full, then drop. If it doesn't, the test counts as failed.
  - **A port that has to go on later, breaker closed:** never. Open the breaker, start over with the test.
  - It doesn't see a short that appears after the test, one that only appears under load, or anything above about 5 ohm.
  - To measure first: at which voltage each motor type wakes up and what it draws there. If one wakes below 2 V or draws much more, the limit doesn't hold.
- **Decided (coordinator, 2026-12-24): order of choice for `Q11` to `Q14`, first boards only.** 1. AOLV66935 with the pair that keeps charging at 0.90 or below. 2. PSMN2R2-100SSEJ, 56k / 150k. 3. PSMN2R3-100SSEJ, 75k / 200k. **IPM018N10NM5LF2 is out for now** (it doesn't fit `Q12`). If it's the only one that can be bought, moving two ground vias and `FL_MOSI` at `Q12` is acceptable. Not drawn. The first one an authorized dealer really has. **PSMN2R3 with 56k / 150k is no longer approved.**
- **What 75k / 200k change (simulated, worst parts):**
  - Charging takes up to 46 ms on a leg and 119 on an arm (35 and 89 before). It peaks at 16 and 11 A, under the lowest point where the chip's delay starts (16.7 and 11.46 A), so that timer doesn't even start. Before, it peaked at 21 and 14 A.
  - Switching off doesn't go through these resistors but through 10 ohm. With a short while on, the figures stay the same (2, 10 and 30 cm, 75k against 10k). (The 30 cm exception is gone since then, for the chips' sake.)
  - Program: motors enabled 200 ms after their port went on, not earlier. The next port after that.
- **IPM018N10NM5LF2 doesn't fit `Q12` without a board change (found 2026-12-24).** Data sheet rev. 1.0, 2025-03-07, figures 1 and 2, against our pads:
  - Good: pin 1 gate, 2 to 4 source, tab drain, same side. Leads 1.2 x 1.4 mm, pitch 2.0, row 3.825 mm from the middle (ours 3.82). Copper from -1.1 to 4.3 mm (ours -1.22 to 4.28). Paste on the drain 29 mm2, ours about 28.
  - **Different: its metal face is 7.86 mm wide at the end towards the leads, our pad 6.8.** It reaches 0.53 mm past the pad on each side, over solder mask. Under `Q12` two ground vias are 0.18 mm from it, 0.03 with 0.15 mm of placement error. The drain has the battery's voltage, only solder mask would be between them. A track and a via of `FL_MOSI` are at 0.35. Our own rule is 0.3 mm from the largest part.
  - `Q11` (0.46 mm), `Q13` and `Q14` (0.53) are fine. For `Q12` both ground vias and `FL_MOSI` would have to move.
  - AOLV66935 and both PSMN have a face 6.8 to 7.35 mm wide, 0.46 mm away or more. They fit everywhere.
- **Opening on a short while the port is on: over the curve near the plug. Corrected on 2026-12-24:** the 0.78 (PSMN2R3) and 0.40 (AOLV66935) that stood here came from an old run without the motors' capacitors. Now with them, one capacitor open, slow chips, the worse of two transistor models. Numbers scatter by about 0.3, older run in [PEAKS.md](PEAKS.md).

  | Cable up to the short | 0 cm | 2 | 5 | 10 | 20 | 30 |
  |---|---|---|---|---|---|---|
  | PSMN2R3 at 125 C, measured curve | 2.0 | 2.2 | 1.7 | 1.3 | 0.6 | 0.5 |
  | PSMN2R3 at 90 C | 1.8 | 1.9 | 1.5 | 1.1 | 0.5 | 0.4 |
  | RY7P250BM at 90 C, if it loses as little as the measured types (0.87) | 2.0 | 2.1 | 2.0 | 1.7 | 0.9 | 0.4 |
  | RY7P250BM at 90 C, by the power rule (0.57) | 3.1 | 3.1 | 3.0 | 2.6 | 1.4 | 0.7 |
  - 90 C: board at 60, `Q11` up to 17 C above it, the package a few more, so about 80 to 100 C. Estimated.
  - Under a microsecond the limit is the sheet's highest pulse current: 1020 A for PSMN2R3 (710 at 125 C), 900 A for RY7P250BM. Its model above the sheet's curves is assumed.
  - The replacement rule covers both types. AOLV66935 wasn't run again.
  - **With most cables the breaker opens too**, because the current rises faster than either chip reacts. Then the robot loses power at once and falls.
- **A dead short right at a plug (2 cm of wire):** about 990 A for a microsecond, mostly out of the nine bus capacitors. PSMN2R3 takes 1020 A cold, about 710 A at 125 C. AOLV66935 takes 1336 A. **`Q21` to `Q24` (ISC022N10NM6) carry the same current and take 920 A cold. They're over that by 8 % for 0.3 us** (PSMN5R5 before: 544 A, over it for 1.7 us). One of them may die shorted, and nobody would notice: the port still switches off, but no longer blocks current coming back. Rule (coordinator, 2026-12-24, first boards only): the port gets locked, its two transistors and all five chips are replaced and measured before it's used again, see "Meter check of the port transistors". The port chip's `SRC` pin goes to about -26 V, it takes -30. From about 15 cm of cable on it's under 500 A and -8 V.
- **A dead short at switch-on is over the curve too** (`Q11` to `Q14`, worst parts: 1.52 on a leg, 1.23 on an arm with ISC022 as second transistor). So the same rule covers it: the port gets locked, its two transistors and all five chips are replaced, **no automatic retry, ever** (coordinator, 2026-12-24). The length of the cable doesn't help here.
- **`Q21` to `Q24`: the metal face is wider than the pads.** At the end towards the source pins it reaches 0.4 mm past the pad on each side, over solder mask, and up to 0.6 mm with the largest part 0.15 mm out of place (0.1 mm placement, 0.05 mm of the sheet's position tolerance).
  - The drain's own copper now reaches under it, so ground areas stay at least 0.3 mm away, also from that largest part.
  - Solder: the paste ends 0.5 mm inside the pad's side there, and mask covers everything outside the pads. Nothing opens under the edge.
  - The two vias that were closer than 0.3 mm (`STOP_Q` at `Q22`, ground at `Q21`) have moved. Nothing foreign is within 0.3 mm of the largest face any more.
  - Cost: 6 mm2 of ground on the front (0.2 % of that layer), nothing on the other three ground layers. The drains gained 1.2 to 4.6 mm2 each. No track or part moved. The new transistor makes less than half the heat: 0.7 instead of 1.8 W at 17.9 A.
- The shares come from ngspice. Each transistor model was compared with its data sheet at two independent points, transfer curve and gate charge. The 125 C curves are read at 58 V. `Q21` to `Q24` were first scaled from PSMN2R3. With a model from their own sheet the shares move by 0.01 at most.
- Legs: without the limit on all motors together a leg can reach 49 A, more than the 45 A the port may open at. In a real fall the port may open.
- **Arm wire, corrected on 2026-12-24: 17.9 A lasting isn't surely below the wire's 150 C.** 16 AWG in 50 C air, by how well the wire is cooled (calculated, nothing measured): 91 to 210 C with silicone, 114 to 362 C with thin ETFE. The earlier "below 150 C even in 80 C air" was for a wire in free air. That's why the arm ports open at 12.5 A. At the top of the tolerance, 14 A lasting, silicone comes to about 130 C (143 in 60 C air) up to joint 4. The thinner wire after it isn't protected, see "Arm cable". With torque limits set an arm draws 10 A at most. Only a control fault on an empty battery gets to 17.3 A for 0.3 s (lymb, calculated, the 30 % included; 19.6 with the older arm).
- Plug, XT30PW(2+2) (Amass data sheet): 15 A rated, below 60 C rise after 4 h; 30 A for 1 min; up to 120 C. With 16 AWG it gives 20 A for a 60 C rise. So 17.9 A means about +48 C (fine up to 72 C air), 19.2 A about +55 C (up to 65 C air).
- **A hard short in any motor cable usually drops the whole robot at once**, neck and arms too, because the breaker opens with the port. The arms aren't lowered first. Accepted by the coordinator for the first robot, **only in its support or on a rope**. So every motor cable has to be guided and held well (rose, skul).
- **Next version:** a port transistor that takes a dead short at switch-on. **Open, before walking without a rope:** that whole-robot drop, the 28 A limit for all motors together (see the first power-up), nothing on the robot stops anybody from charging with the cut-off closed (see the parts around the board), a `Q1` that shorts during a session and stays hidden until the next hand check, and a `Q1` whose gate is only partly on (roughly 3 to 5 V), which the hand check can't find.
- **Open, before a robot leaves the hoist:** the 60 V test at a free fall's speeds, 17 rad/s and 28 for the RS00 at the ankle; how to drive an RS00 to 28 (by its curve an RS02 could: 14 N.m there, 12 if it's 10 % slow; that pair isn't drawn). The power the motors return is settled on paper, see the next point.
- **Power fed back in a fall: at most about 1400 W, under the 1700 W used here** (rose, 2026-12-24, 1,440 simulated runs with warm windings and 288 with cold ones, nothing measured). 21 motors simulated, cold windings:

  | | Free fall | Hoist, 100 mm slack |
  |---|---|---|
  | Highest that came back, for 1 / 10 / 50 ms | 708 / 570 / 189 W | 164 / 140 / 79 W |
  | Energy per fall | 27 J | 14 J |
  | Ceiling for any way of braking, 1 ms (worked out from the warm runs) | about 930 W | about 320 W |

  - Not simulated: wrists, hands and neck, six motors. By hand at most about 80 W each, 480 W together. All at their highest in the same ms: 930 + 480, about 1400 W.
  - Motors braking at their torque limits, or off, feed nothing back. Most comes back when they brake gently. The winding resistance decides, so correct this once a motor has been measured.
- **At the next board change:** the comments in `nerv.loon` at the ports still have the old motor count (nine and eight on the arm ports) and 25 A for the arm. Today it's 8 on the neck's side, 7 on the waist's, and about 23 A. The board itself isn't affected. (same for `Q12` to `Q14`, any type). Accepted by the coordinator on 2026-12-24 for the first boards, in steps:
  - Bench, current-limited supply: once the port lock and `BUS_CUT` are written. Somebody present, supply switch within reach.
  - **Battery: only after `BUS_CUT` and the watchdog were tested on the real board with a simulated fault** (a resistor or an injected signal) and the measured times stand here. Never unattended. Measured so far: nothing.
  - **Corrected on 2026-12-24: 900 W isn't the worst case.** It's half the voltage at 36 A. With a dead short behind it `Q11` gets the whole 50 V: 1800 W at 36 A, about 3800 W just below the breaker's 80 A step. Between 36 and 80 A the breaker alone needs 0.65 s, up to 2.5 kJ.
  - Calculated with the board's copper, start at 60 C, heat spread evenly over the part. In reality it sits in one spot, which gets hotter:

    | Power | Time | Energy | Base of the part | Board under it | Plug's pads |
    |---|---|---|---|---|---|
    | 900 W | 2.5 ms | 2 J | 84 C | 83 C | 61 C |
    | 900 W | 20 ms | 18 J | 234 C | 237 C | 65 C |
    | 900 W | 25 ms | 22 J | 276 C | 281 C | 66 C |
    | 1800 W | 2.5 ms | 4.5 J | 108 C | 105 C | 61 C |
    | 1800 W | 25 ms | 45 J | 491 C | 501 C | 73 C |
    | 3800 W | 2.5 ms | 9.5 J | 160 C | 155 C | 63 C |
    | 3800 W | 25 ms | 95 J | over 900 C | over 900 C | about 90 C |

    The silicon is 270 C (900 W) to over 1000 C (3800 W) hotter than its base, so the part is lost either way. The nearest plastic is its own case, then the port's plug about 1 cm away. The robot's covers aren't in this.
  - **With 20 to 25 ms a flame at the part can't be ruled out, with 2.5 ms nothing outside the part gets above about 160 C.** So the watchdog is part of the protection:
    - Set to 2 ms (2.5 ms at most with its tolerance), running before the breaker closes. It has its own oscillator and can't be stopped by the program once started. Debugger halt must not freeze it.
    - Only the routine that checks the signals below may reset it, every 0.5 ms, after the check. No writing to `U7`'s flash while a port is on; `U27` is written without waiting for it.
    - A restart releases all pins: `HS_INP` falls through `R77`, the ports through their own pull-downs. The marker in `U27` then keeps everything locked.
    - **Without a working program and without the watchdog this can start a fire** (0.65 s, or no end at all below 36 A).
  - **How the program sees it,** any one is enough for `BUS_CUT`:

    | When | Signal | Threshold | Smallest fault it can miss |
    |---|---|---|---|
    | Before every closing of the breaker, all ports off | `VBUS_ADC` against `VIN_ADC`, 25 ms into the pre-charge | more than 3 V apart. `R10` turns 25 mA into 3 V, good is about 0.2 to 0.3 V | 42 mA, 2.1 W in `Q11` (about 1.2 kOhm), with both dividers at the end of their tolerance. Only if something behind the port takes current |
    | A port trips | its `Px_OFF` low, as an interrupt | legs 52 A at once, 17.9 A after 0.35 s; arms 30 A at once, 12.5 A after 0.35 s | none above that. A dead port chip may not report |
    | That chip is dead or silent | sum of the four `P*_IMA` against `HS_IMON` | more than 5 A apart for 1 ms | 5 A, up to about 190 W with the motors still awake. The next row catches that |
    | The same, motors still fed through `Q11` | each motor's own bus voltage against `VBUS_ADC`, see below | more than 3 V apart in 4 readings in a row, 20 ms | 3 V times the port's current, 54 W at 17.9 A. For that the last rule below |
    | A port is off, breaker on | motors on that port | one still answers | less than its motors need to run, a few watts at most (estimated) |

    With its channel on, a half-shorted `Q11` carries nothing extra and stays cool. So it's found at the next switch-off or pre-charge. Whether TI's chip still measures current after its own trip isn't stated clearly, check on the bench.
  - **Motor voltage.** All five types report it: `VBUS`, 0x701C, float in volts, read only (pages in the table under "Port trips").
    - It isn't in the normal reply or the automatic report. It has to be asked for (type 17), one motor at a time, and only in RobStride's own protocol. The manuals give no accuracy and no highest rate.
    - Question and answer take about 0.3 ms at 1 Mbit/s. All motors on a port hang on the same wire, so **one motor per port every 5 ms, in turn,** gives the port's voltage every 5 ms.
    - The motors stay awake down to 12 to 24 V. So up to about 38 V can sit across `Q11` without any of them going silent. Within 20 ms that's 4 J at 5 A.
    - No answer from any motor on a port that is on, for 20 ms: also `BUS_CUT`.
    - Each motor's offset is stored at rest. **Slow rule for the rest:** voltage difference minus the cable's share, times the port's current, above 20 W for 1 s: `BUS_CUT`. Below that the board warms up slowly and the 50 and 60 C rules catch it.
  - **Decided (coordinator, 2026-12-24): any port trip opens the main breaker at once, legs and arms,** without lowering the arms first. Only for the first robot and only while a tested support or hoist holds it. **There's no valid support today, so this allows no session.**
  - **After a trip, is the brake still there?**
    - The brake hangs on `VBUS48`, on the motors' side of the breaker. It takes its supply from there too and needs neither the battery nor the program. With the breaker open and the ports on, the bus reaches **56.7 V at a motor at 600 W** (simulated, pack gone, `R96` 21.0k at the top of its range; 57.7 V with the old 20.8k). Our limit is 57. The lowest-rated parts there are the motors: 60 V. The parts on this board take more; `D3` starts to conduct at about 60 V.
    - **But a port that is off cuts its motors off from the brake:** `Q21` to `Q24` block the way back. That's the case for the tripped port, and for all ports after the stop button, a watchdog reset or `P*_ENM` low.
    - Then only the motors' own capacitors are left. A leg with 6 x 330 uF (assumed) goes from 50.4 to 60 V with 1.05 J: 7 ms at 141 W, 2 ms at 500 W. **Above that only the motors' own switch-off at 60 V helps, and it isn't proven. There's no upper figure for that wire.** On this board 100 V parts hang on it, without a clamp.
    - A motor that is off returns nothing below its no-load speed (at 48 V, +-10 %: RS00 33.0, RS02 42.9, EL05 45.0, RS05 and RS06 50.3 rad/s, less in step with the bus voltage). So what counts is how fast the motors are off, not the brake.
    - **How fast a fall turns them: more than the 13 rad/s used before** (rose, 2026-12-24, 40 simulated runs, motors off, highest single values): free fall 17.2 (hip roll), one ankle motor (RS00) 28; on the hoist with 100 mm of slack 15.7 (knee), ankle motor 18. **Switched off they still push nothing back above 41 V on the bus**, about 45 V for an RS00 at the slow end of its 10 %. On a low pack in a free fall the ankles could, for a few ms; that stays far below 60 V. Motors that are on and braking aren't in these runs.
    - **After a trip only the tripped port goes off at once. The others stay on until their motors report off, 10 ms at most** (coordinator, 2026-12-24, who allowed 30 ms at most and less if anything besides `Q11` gets damaged). So the brake keeps working for them.
      - The program sends "stop" to every motor at once, on the tripped port too, three times within 5 ms.
      - **`VBUS48` more than 5 V below its value at the trip, at any time in the window: all ports off at once.** So is any port whose motors haven't reported off after 10 ms.
      - **Why 10 ms and not 30:** motors turned by the fall can hold the bus up while they feed a half-shorted `Q11`, then the 5 V rule doesn't see it. Calculated as above, start at 60 C, with 2.5 J more from the motors' capacitors (13 mF on four ports, less the tripped leg):

        | Fed back | Window | Energy | Base of `Q11` | Board under it | Board 2 mm beside it |
        |---|---|---|---|---|---|
        | 600 W | 30 ms | 20.5 J | 255 C | 260 C | about 115 C |
        | 1000 W (the brake's design figure) | 30 ms | 32.5 J | about 370 C | about 380 C | about 150 C |
        | 600 W | **10 ms** | 8.5 J | 143 C | 145 C | about 83 C |
        | 1000 W | **10 ms** | 12.5 J | 184 C | 184 C | about 95 C |
        | 1050 W (highest over 10 ms in a simulated free fall, 570 W, plus 480 W for the six small motors, see above) | **10 ms** | 13 J | about 189 C | about 189 C | about 96 C |
        | 1700 W (all joints at 13 rad/s at once; more than a free fall gives, see above) | **10 ms** | 19.5 J | 254 C | 254 C | about 115 C |

        With 30 ms the solder under `Q11` melts (217 C) and the board there gets as hot as in soldering or hotter. With 10 ms that only happens in the last row. The small parts on the back under `Q11` stay below 70 C in all rows. `Q11`'s silicon is another 250 to 600 C hotter, the part is lost.
    - Every motor gets its own time limit for missing commands (`canTimeout`, 0x7028, off by default): 20 ms, 400 in RobStride's units. It then goes to its reset state by itself, also after a watchdog reset or the button.
      - **Written and read back at every start, before any motor is enabled. If one motor doesn't confirm it: all ports off, breaker open, no start.** It can't be checked before the breaker closes, because the motors only answer once they have power. Until then all of them are off.
      - A type that can't do it doesn't get the 10 ms window, and with this rule it doesn't run at all.
    - The stop button and a watchdog reset still switch all ports off at once, so the gap stays there. **Until a motor type has passed the 60 V test with its port switched off while it's being turned (first on the bench list), no motor of that type is driven or turned fast on this board** (coordinator, 2026-12-24).
  - **The whole chain, worst case:**

    | Step | Longest |
    |---|---|
    | Watchdog: 16 steps of 4 clocks, clock 29.4 to 33.6 kHz (ST, DS13313, table 38) | 2.18 ms (shortest 1.90, normally 2.00) |
    | Its restart taking effect across the two clocks (**assumed until measured**, not from ST) | 0.20 ms |
    | Reset, all pins open (**assumed until measured**) | 0.02 ms |
    | `HS_INP` falls from 2.7 to 0.8 V through `R77`, 20 pF assumed | 0.003 ms |
    | `U2` pulls the gates low (TI, 6.6: 1 us), `Q2` and `Q3` off | 0.01 ms |
    | **Together** | **2.42 ms, limit 2.5** |

    The 100k at `HS_INP` does this, not `BUS_CUT`: that pin goes low in a reset (`R75`) and releases `U2`'s enable. With the program alive it's shorter: interrupt, `Q10`, `U2` (TI: 6 us) and `R171` (3 us), under 0.1 ms.
  - **The breaker stays open through reset and boot:** `HS_INP` has `R77` and a pull-down inside `U2`, `HS_PCH` reaches `U2` only through `C57`, `BOOT0` is tied low. It closes only when the program drives `HS_INP` high. Three rules for that: write the outputs low before switching them to output; never use `PC13` (`HS_INPM`) as a clock or tamper output, because that setting survives a reset; load a new program only with the pack out. The stop latch `U4` stays armed through such a reset, so it doesn't help here. The program asks for a new press and turn of the button after every reset.
  - **What can hold up the 0.5 ms routine, and the rule for each:**

    | What | How long | Rule |
    |---|---|---|
    | Erasing `U7`'s flash | up to 3.6 s for 128 KB (ST) | never with the breaker closed. The routine, its interrupt table and data are in the fast RAM (ITCM, DTCM) |
    | CAN, USB, `U27`, logging | bursts of up to some ms | the routine and the four `Px_OFF` have the highest priority, everything else can be interrupted. It never waits for a bus, it uses the last values and their age |
    | Code that switches all interrupts off | unknown | forbidden. Only the lower priorities may be masked |
    | Main program late | 5 to 20 ms | no reset. The routine checks a counter: 20 ms without a step means an orderly stop |
    | Debugger | any | not connected with a motor powered. It must not freeze the watchdog |
    | Crash, clock failure | any | `BUS_CUT` as the first instruction, then wait for the watchdog |

    So up to two rounds in a row may be missed without a false reset (1.5 ms against 1.90 ms). The routine itself takes 50 us at most and records its longest gap.
- **Open, before free walking: opening the breaker at every port trip has to be decided again.** Without a support an arm's fault would make the robot fall (coordinator, 2026-12-24). Until then a port switched off by the program opens the breaker too, as long as the robot hangs on its support.
- **Open, for the next board version:**
  - A way to the brake for the motors on a port that is off.
  - **A series board needs a hardware cut for a port that doesn't switch off, independent of the program** (coordinator, 2026-12-24). No circuit for it now.
  - A test of `Q1` at every start. It needs the voltage in front of `Q1` (`VIN_F`) at `U7` and a way for the program to switch `Q1` off.
  - nerv notices the charger by itself. `U7` has to be able to read that contact while the robot is armed; today `J4` pin 4 goes only to `Q40`. Then the program's rule is: charger in means the session ends ("Ending a session"), not an instant stop (coordinator, 2026-12-23, the sitting down taken out on 2026-12-24).

**Arm cable** (coordinator, 2026-12-24). "Joint" means the arm's joint, not a plug on this board.
- **In force until it's closed in hardware: joint 4 and everything after it gets no power through the arm cable from a nerv port or the battery.** The only exception is a current-limited bench supply at 4 A or less, with the usual written procedure.
- The reason: after joint 4 only 22 AWG fits so far, and nothing on this board opens at the current that wire can take.
- Which arm carries what: **waist (power and CAN) on the left arm's port `J14`, neck power on the right arm's port `J13`** (rose, 2026-12-24).
- Wires (lymb): 16 AWG silicone from the chest to joint 4, branches up to joint 4 also 16 AWG, 22 AWG after it.
- **Every crimp is measured** with four contacts at 5 A or more, over 30 mm with the crimp in the middle, at room temperature: 16 AWG at most 0.6 mOhm, at joint 4's plug at most 0.9 mOhm (lymb's own figures, no standard behind them).
- **Second layer, in the program.** Limits per stretch (lymb, calculated, nothing measured). They replace the 14.3 A for 2 s with up to 20 s of steps above, for the arms:

  | Stretch | Lasting | For a while |
  |---|---|---|
  | Chest to joint 2 | 10 A | 14.3 A for 35 s, 17.9 A for 20 s |
  | Joint 2 to joint 4 | 8 A | 10.9 A for 25 s, 14.3 A for 15 s |
  | Joint 4 to hand | 4 A | 5 A for 20 s, 9.4 A for 6 s |

  - Counted as heat: warming up with 52, 32 and 20 s, cooling down with 300 s (16 AWG) and 120 s (22 AWG). **After a restart the wires count as hot.**
  - First tests with an empty hand, joint 2 at 6 N.m: with 0.35 kg level it needs 6.4 (coordinator, 2026-12-24).
  - Start at 2 A for the whole port: arm hanging, one joint at a time, no waist or neck motors. 4 A only once a wire's temperature was measured.
  - Joint 3 only from -130 to +130 degrees. If it reads more than that at power-on, it isn't enabled.
- **`J14`: the planner keeps arm plus waist under 9.5 A beforehand, with 30 % for the uncertainty** (coordinator, 2026-12-24). Second layer: when a port's averaged current rises above 9 A, the program takes load off that port. Nothing tested yet:
  - Calculated at 36 V, averaged over 0.35 s (lymb, rose): hardest normal movement with the waist at 5 N.m 7.7 A, 10.0 with the 30 %. On `J13` with the neck 7.3 A, 9.5 with them. Holding still about 1.7 A.
  - **The waist never goes below 5 N.m, walking or standing** (rose, 2026-12-24, replaces the earlier 2 and 4 N.m). Simulated while walking, with a shove and a hard arm movement (an upper bound by hand): at 4 N.m and below the body turned 60 to 79 degrees, the waist's end stop is planned at 45. At 5 N.m 31 degrees, no fall in 16 runs. Standing with a hard arm movement wasn't simulated.
  - **The arm gives way by slowing down, its torque limits stay as they are** (lymb, 2026-12-24, calculated). Most of the current is torque times speed: the hardest normal movement draws 6.8 A at 36 V, holding the same arm still about 1.7 A.
    - Joints driven against their load: target speed to zero in a straight 100 ms ramp, all together, then hold. From 2.5 rad/s gravity does nearly all the braking. In 50 ms the motor would have to brake against the lift.
    - Joints being lowered hardly draw any current, but 100 ms would take 12.2 N.m, more than the 8.5 limit. They get 300 ms: 8.3 N.m and about 21 degrees from 2.5 rad/s (agreed with lymb). They don't run on to their target, or the arm leaves its planned path. **So the planner never lowers a joint faster than it can stop before its limit or the body.** First tests, empty hand: 1.5 rad/s, 240 ms, 10 degrees.
    - Waist and arm at the same time, not one after the other. Average over 50 ms, then the ramp: 150 ms and the bus, the port trips after 190 ms at the earliest. Its timer only runs above the trip point. If it's too tight, the averaging gets shorter, not the ramp.
  - This only prevents false trips. What protects the wire is the hardware.
- **Without that fuse? Looked at on 2026-12-24, calculated, nothing decided and nothing changed.** Cam doubts the fuse below. Result: no resistor value on this board protects the thin wires and contacts.
  - **What they take for good:** 20 AWG in the arm 5 A (lymb, cautious). The neck's plus pin 5.2 A by its data sheet, our own rule is 2 A until one has been measured. The hand's one contact 2 A by the same rule.
  - **What the port has to let through:** the planner allows up to 9.5 A, the hardest normal movement is 10.0 A with 30 % on top.

    | `R502`, `R602` | Trips after the delay at | Lowest to highest |
    |---|---|---|
    | 47.5k, today | 12.5 A | 11.5 to 14.0 A |
    | **52.3k, the lowest that leaves 3 % above 10.0 A** | 11.4 A | 10.3 to 12.8 A |
    | 68.1k | 8.7 A | 7.6 to 10.1 A, can drop an arm in normal use |

    So 52.3k gains about 1 A, and a 20 AWG wire stays uncovered from 5 to 12.8 A. It gets from 50 to 150 C in about 50 s at 12.5 A and 150 s at 8 A (lymb).
  - **Thicker or doubled wire doesn't fit:** not in the arm (16 and 18 AWG at joint 4, two 20 AWG at joint 7; lymb), not in the neck (skul). The contacts couldn't take 14 A either.
  - **Slow limit, software only:** port average over 10 s above 5 A: stop moving, lower the arm, port off 10 s later at the latest. The port chip can't do that: one delayed limit, no averaging. A hanging program is caught by the watchdog, a wrong reading isn't. It covers the arm's wire, not the hand's contact.
  - Reading of `P*_IMA`, everything at its worst: 3 A +-0.4, 5 A +-0.6, 8 A +-0.8. After one calibration per board about +-0.2 A at 5 A. The converter's reference is the 3.3 V supply, so the program has to correct it with `U7`'s own reference.
  - **Comparing the port's current with what its motors should draw (skul's idea), software only, calculated, not written, not decided.** Runs on `U7`, not on the Jetson.
    - Expected current: torque times speed, plus winding loss and idle current, over the bus voltage. Torque, speed and temperature come with every motor's normal reply, every 5 ms, for the motors on this board's four CAN lines. The two neck motors aren't among them, see `J13` below. The manuals give no accuracy for the torque. Assumed: up to 30 % off.
    - TI gives the reading's limits only from 3 A up. At 1 A about +-0.2 A calculated the same way, to be measured. I found nothing in the data sheet about current flowing back, so assume it reads as zero.
    - **Limit: 1 A plus 40 % of the expected current, both averaged over the same 0.5 s.** A fixed 2 A would raise false alarms above about 5 A.

      | Expected | Error, everything at its worst | Port off at | Fault that stays unseen, at 50 V |
      |---|---|---|---|
      | 1 A | 0.5 A | 1.4 A more | 70 W |
      | 2.5 A | 1.1 A | 2.0 A more | 100 W |
      | 5 A | 2.1 A | 3.0 A more | 150 W |
      | 10 A | 4.1 A | 5.0 A more | 250 W |
    - **`J13` also feeds the neck, and `U7` doesn't hear the neck motors.** The board has four CAN lines, one per port. The neck gets only its power here, its CAN goes to the computer in the head.
      - So `J13` gets a fixed allowance of 0.5 A for the neck: limit 1.5 A plus 40 % of the arm's expected current. Nothing in it depends on that computer. In normal use the neck draws 0.4 A at most at 36 V with both limits working (skul, calculated).
      - The price: on `J13` up to 0.5 A more stays unseen, 25 W at 50 V. The last two columns become 1.9, 2.5, 3.5 and 5.5 A, or 95, 125, 175 and 275 W.
      - Both neck limits lost, about 15 A at 36 V or 11.4 A at 48 V: far above the limit, so the comparison sees it. It can't tell whether the neck or the arm's wire is the cause. A neck that draws only 1 or 2 A too much can stay unseen. That is left to the head computer's own check, which is planned.
    - An arm, leg or waist motor's data older than 20 ms: stop moving. Still missing after 100 ms: port off. Never no check. Missing neck reports are for the head computer to notice, `U7` can't.
    - **It only sees current that leaks from plus to minus. A poor contact in the line doesn't raise the current, so this check, the slow limit and a fuse are all blind to it.** Only the motors' own bus voltage shows that one (`VBUS`, see "Motor voltage"): 1 V lost at 2 A is 2 W in the contact. How exactly the motors read it isn't in the manuals.
    - **Smallest loss the voltage check can see: about 0.5 V if the bench confirms it, 1 V until then (both estimated).** The value comes as a 32-bit number in volts, so the protocol isn't the coarse part. The motor's own converter is, and nothing is published about it. If it's 12 bit over 60 to 75 V, one step is 15 to 20 mV. Offset is taken out at rest, the cable's own drop is subtracted, averaged over 1 s or more.

      | | 1 A through the contact | 3 A |
      |---|---|---|
      | 0.5 V | 0.5 Ohm, 0.5 W | 0.17 Ohm, 1.5 W |
      | 1 V | 1 Ohm, 1 W | 0.33 Ohm, 3 W |

      A good contact has a few to 20 mOhm (assumed), so it only sees one that is already bad. 3 W is probably too much for a small spring pin, so 1 V isn't enough at the neck and the hand.
    - **Decided (coordinator, 2026-12-24): the comparison, the slow limit and the voltage check may be written to count only, on J1 to J3, without switching anything.** Before the first powered run: a written procedure and a yes from Cam and the coordinator. No fuse for now, resistors stay, J4 onward and the neck only on the current-limited bench supply. Whether software is enough or a fuse comes in is Cam's decision, with the counted numbers.
  - More than 10 A for 3 s: port off without lowering first (lymb).
  - **The limit that opens at once stays at 30 A.** By resistor it could go to about 18.5 A (15.7 to 21.8), but that changes nothing for a fault of 2 to 14 A, and short current peaks of the motors aren't measured.
- **Proposed, not decided, waits for Cam:** one 4 A fuse per arm in line before the thin wire (Littelfuse 0251004), beside joint 4's plug, sleeved, held on both sides, within reach. It fits (lymb: room for 22 mm of length, 5.2 mm thick). Behind it are only joint 7 and the hand: about 0.4 A lasting, 1 A in slow work, 3.5 to 5 A for 1 s with the hand stalled (lymb, calculated). The wire after it becomes 20 AWG, that fits too. Before any order its sheet has to be read from an official copy.

**Voltages still over the rating (115 rows, `nerv.volts.over`), all only after a part has already failed, except the last six.** 8 of them only show since 2026-12-26, when the shared list got the ratings of `U7`, `U25` and the clamps. The board is the same. 45 were accepted by the coordinator. New since then: the rows of pins that now count as hit by a dead chip, and the 9.2 V rows. **With the capacitors' real values and motors on the other ports, input and bus stay at 91 V or less and the breaker's gate nets reach 105 V, see [Voltage peaks](#voltage-peaks-when-a-short-is-cut). `nerv.volts.json` has these figures since 2026-12-24. Since the pre-charge path there are 107 instead of 76 rows, the new ones are of the same two kinds: a dead chip, and `U6` shorted.**

| Rows | What | What it means |
|---|---|---|
| 62 | A dead TPS48111 (five of them) puts its supply on its own small pins and the parts there. A dead port chip no longer reaches the other ports' fault pins. Five of the rows are the new 1 nF at `DIODE`, 100 V parts used to 91 | The chip is lost anyway. The button opens the breaker. `U7` sits behind 4.7k to 22k |
| 12 | `U5` shorted: 9.2 V on `+5V` and `+5V_BK` for about 0.1 ms, up to 15 ms at 5 A | The 5 V parts may die. The robot is without power afterwards |
| 4 | `Q9` shorted: the brake's 12 V supply goes to 57 V (`Q8`, `U22`, `C54`, `C56`) | The brake is lost. The program sees it in `BRK_VS` |
| 29 | `U6` shorted: `+3V3` goes to 5.1 V, `U4` and `U31` to `U34` take 4.6 V (23 rows, every pin counted), `U25` 4.6 V, `U26` 4.8 V (two rows), `U7` 4 V (three rows) | `U4` is the stop latch and may die. The button still opens the breaker through `D43` |
| 1 | `U5`'s `PGOOD` if `U5` is dead | Behind 100k |
| 2 | `D5` and `D44` | Zeners. `D5` conducts on purpose, `D44` leaks 0.8 mA at most at 5.0 V, the converter makes 5.0 to 5.1 V |
| 1 | `U24` on USB: 5.5 V, made for 5.25 V | Highest USB voltage allowed |
| 3 | `D1`, `D3`, `D79`, the 48 V clamps: in normal use up to 57 V, their leakage is given at 51 and 54 V | They only conduct from 57 (`D1`) and 60 V on, below that under 1 mA. Behind `Q1`, `D1` only sees the pack's 50.4 V |
| 1 | `D45` | A Zener that conducts on purpose, to hold `Q1`'s gate at 6.2 V |

**Simulation with the makers' models (ngspice, 2026-12-23)**

| Part | Model | Result |
|---|---|---|
| `U1` LM5050-1 | TI's own (SNVM010), rewritten line by line for ngspice | **Over the limit with one input clamp: gate 106 V** (limit 100). The 99.2 V stated before was wrong, see [Voltage peaks](#voltage-peaks-when-a-short-is-cut) |
| `Q8` CSD19532Q5B | TI's own (SLPM094A) doesn't work in ngspice: 105 nC gate charge, the data sheet says 48 | My model kept: 62 nC and 9.4 nC gate to drain (sheet 48 and 8.7). About 5 W in `Q8` at 600 W braking, 1 W at 60 W |
| TPS48111 | TI's is encrypted, only runs in PSpice | **The breaker `U2` and the ports are not simulated with the maker's model.** My own model uses the data sheet's numbers. See the bench list |
| Infineon and Nexperia transistors, Littelfuse clamps | Their sites refuse automatic downloads | Models from the data sheets' numbers |

#### Voltage peaks when a short is cut

**2026-12-24. Simulated, nothing measured.** Without extra capacitors a dead short at a plug goes over 100 V when it's cut with motors on the other ports: input 122 V, bus 112 V, `Q11` to `Q14` break down at 108 V. **So three Panasonic 100SXV27M (27 uF, 100 V) now sit from the battery input to ground, `C71` to `C73`, and `R96` is 21.0k instead of 20.8k.** Circuit, every value with its source, all cases, a calculation by hand, the brake and the pack are on one page: [PEAKS.md](PEAKS.md).

- **Highest on the 100 V parts (simulated): 96 V with all three working. With one open 95.4 V, except one rare mix:** port chip slow **and** breaker fast, 100.1 to 102.4 V at `Q11` to `Q14`. **Over the limit, not passed.** Accepted for the first boards, indoors only (coordinator, 2026-12-24). In the same rare mix the breaker's gate nets (`BST`, `PU`, `PD` of `U2`) reach 105 V, the chip allows 112. For the board's distances that's a signed exception, see `nerv.signed.json`.
- **Pack with its leads: 0.2 to 1 uH, measured. A pack that hasn't been measured isn't connected.** The bench supply too. How to: PEAKS.md.
- After every instant trip of a port: it stays locked, no automatic retry. Clear the short, measure. **After any dead short at a port, at any distance: replace all four port chips and the breaker chip (`U11` to `U14`, `U2`) and the shorted port's two transistors, even if they measure good** (coordinator, 2026-12-24, first boards). The earlier exception for shorts farther than 30 cm is gone. Details: "Meter check of the port transistors".
- Brake at 600 W with the pack gone: up to 56.7 V at the motor, limit 57.
- Pre-charge: was calculated with 25 uF, the real capacitors on the bus are 21.8 uF at most. 95 % after 5.5 ms, holds. The new capacitors sit before it and don't change it.
- Converter's input `C12`: 0.75 uF left, about 0.4 V of ripple at 1 A.
- Noise on the stop line: simulated with 48 V in 10 ns, the peaks here are far slower. Holds.
- **`U1` can hold the lower Zener.** Its gate output is a current source, 20 to 41 uA at 12 to 75 V in (TI SNVS629F, page 5; how it works: page 12). TI's own table has the gate at only 4 to 9 V above the input when the input is 5 V (page 5), and the sheet has no fault or undervoltage detection on the gate.
- **`Q1` with the gate at its lowest.** At 20 uA the Zener sits below its 5 mA voltage: at least 5.25 V, reckoned from its highest knee resistance (150 ohm at 1 mA). Calculated from Infineon's curves (Rev. 2.4, diagrams 6 and 9). Below 6 V Infineon states no highest resistance, so the worst column is reckoned with the highest threshold (3.8 V), not guaranteed:

| `Q1` | Resistance, 100 to 125 C | Loss at 15 A, lasting | Loss at 28 A |
|---|---|---|---|
| Typical part | 2.3 to 2.5 mOhm | 0.5 to 0.6 W | 1.8 to 1.9 W |
| Highest threshold and resistance | 3.2 to 3.4 mOhm | **0.75 W** | **2.6 W** |
| The same with the 8.2 V type | 2.3 to 2.6 mOhm | 0.6 W | 2.0 W |

- **Don't replace `D45` with a 5 % type.** It could sit at 4.97 V, and a cold `Q1` with the highest threshold might not open fully.

- **Corrected on 2026-12-23:** the breaker's transistors `Q2`, `Q3` and `Q1` had the same mistake as the ports', a gate far too steep. Redone with the data sheet's values. `Q2` and `Q3` are fine: at most 0.10 of their 25 C curve when cutting a dead short, also with unequal thresholds, and 0.01 when closing into one. The trip times (0.65 s, 0.91 of the limit) don't depend on it. The brake's `Q8` already matched its sheet.

**Conditions for the first power-up** (coordinator, 2026-12-23; everything else of `d2728f4b` is signed)
- **The bench supply's leads are measured first, like a pack's: 0.2 to 1 uH with the supply, less and plus the measuring error** ([PEAKS.md](PEAKS.md)). Paired leads of 0.6 to 1.5 m by calculation. This counts for every supply that can switch a port on, which means above 35 V. The 15 V supply for the `Q1` check doesn't need it: at 15 V neither the breaker nor a port can switch on, so no short gets cut.
- **All motors together under 28 A, arms, neck and waist included. A condition for walking on the battery**, because the breaker reaches 0.91 of its time limit and nobody states how long the pack holds its 58 A. The program adds up what the commands will draw and scales torque, stiffness and damping of every command by the same factor **before** sending it, every 5 ms. Simulated by rose at 36 V, 80 hard cases and 10 of walking: one leg 32 A at most, legs and waist with 120 W for the computer 41 A for single ms. Every 10 ms: 33 A and 48 A, only just enough. Without it: 49 A and 81 A. **Not in these runs: the arms.** The sum relies on the motors' efficiency in rose's model, so measure that on the bench first. The fixed limits (hip and knee 26 Nm, waist 8.5 Nm) stay in the motors on top. No walking on the battery before all this is written, read back and tested.
- **The ports after the bus was gone.** If `U7` restarts or loses its supply, all four go off in hardware: none of its four pins has a pull-up in reset, 47k pull them down. **If `U7` keeps running, only the program switches them off.** Until it does, the bus coming back above 35.4 V also brings the ports back. Test both with a slowly rising supply, no motor connected.
- **`Q1`'s temperature on its body diode, on the bench, no pack, no motors.** A good `Q1` stays too cool to measure, so `U1` has to be off, and it needs 5 V to work.
  1. Supply to 4 V, limit 3 A, into `J1`. Bridge the two contacts of a cable in `J2`, so the 3 A flow through `Q1` and `F2` (5 A).
  2. Meter from the test cable's plus to `F2`'s upper end: 0.5 V or more. Less means `U1` is partly on and the reading doesn't count.
  3. After 20 minutes: temperature of `Q1`, of `U26` and of `U7` with a thermocouple. Their own sensors are off at 4 V.
  4. (`Q1` minus the warmer of the two) divided by (3 A x the measured voltage) = degrees per watt. Calculated: 6 to 9. The voltage shows whether this part has a typical diode (about 0.7 V cold) or one near the limit (about 1 V). Both together replace the calculated table above.
- **No battery on the ports, only the current-limited bench supply, until the charge rule (0.15 C leg, 0.25 C arm, or more than 0.5 A after 100 / 200 ms: main breaker opens) has been tested on the real board with a simulated fault** (coordinator, 2026-12-24). That test needs a written procedure plus Cam's and the coordinator's yes.
- **Motors are enabled 200 ms after their port went on, at the earliest** (coordinator, 2026-12-24).
- **No port is ever switched on with a bare or half-assembled cable in it.**
- **Every finished cable:** check it for shorts first, every pin against every other. Then pin by pin against the motor's own marking, before a motor is plugged in. Pin 1 48 V, 2 GND, 3 CAN_L, 4 CAN_H.
- **Open, found on 2026-12-24, simulated: the bus can rise faster than TI allows at the port chips.** Limit 60 V/us at `VS`, `CS+`, `CS-` and `ISCP` (SLUSEE5E 6.1, absolute maximum, no time given). `VS` has a filter on all five chips. The sense pins have one only at `U2`, on the ports they sit almost straight on the bus.
  - Bus after a dead short was cut: 81 to 97 V/us with 2 cm of cable, 64 to 100 with 10 cm, 39 to 90 with 30 cm, for up to 0.5 us. Breaker closing onto an empty bus: 87 to 129 V/us for 0.3 us.
  - So it also reaches the three ports that had no short. Whether they get damaged isn't known.
  - **Decided (coordinator, 2026-12-24): no filter on the first boards.** Instead all four port chips and the breaker chip are replaced after any dead short, at any distance.
  - **The filter was checked on paper the same day: `U2`'s filter doesn't do it, and a stronger one brings a new fault. Nothing drawn.** Simulated with the filter inside the trip circuit, slow and fast breaker, PSMN2R3 and PSMN2R2, 2, 10 and 30 cm of cable:

    | Filter | Pins of the other three ports | Pins of the shorted port |
    |---|---|---|
    | none | 39 to 153 V/us | 95 V/us up to thousands for a few ns |
    | 100 ns, like `U2` | 36 to 139 | 34 to 440 |
    | 500 ns | 23 to 79 | 23 to 92 |
    | 1 us | 16 to 47 | 16 to 48 |

    A jump of 50 V under 45 V/us simply takes about 1.1 us.
  - The later trip isn't the problem. Heat in the port transistor with 1 us, worked out over the whole pulse: PSMN2R3 at most 0.62 (0.69 without), PSMN2R2 0.68 (0.69). With a fast breaker chip PSMN2R3 goes from 0.42 to 0.49. **These shares are counted differently from the table by cable length,** which takes the highest moment. Don't mix them. The replacement rule stays.
  - **The problem: all sense lines must lag by the same time.** With 1.1 us and only 5 % between them, a short next door looks like 0.1 to 0.6 V at the shunt. An arm trips at 60 mV, a leg at 104. That would only be a false trip in a fault. But `CS-` allows no more than about 10 ohm, so its capacitor would be about 100 nF. In a small size that's only made of X7R, which loses a good part of its value at 50 V (assumed 30 to 40 %). Then a bus change of about 0.15 V/us is enough to drop an arm, and normal motor current can do that (estimated).
  - **`CS-` draws 160 to 200 uA itself.** 10 ohm in that line lowers a port's limits by 0.92 A: leg 17.9 to 17.0, arm 12.5 to 11.6, and the current reads 0.92 A too high. It could be corrected by resistor values.
  - **`U2` has that 10 ohm (`R107`) today and nobody counted it in, my mistake.** The breaker's slow limit is 34.0 A, not 35.8, the instant one 77.8, not 79.6. `HS_IMON` reads 1.8 A too high. It opens earlier, so wires and plugs are safer. The program has to subtract the 1.8 A.
  - **`R4` = 31.6k was looked at and left alone** (2026-12-24). Slow limit of the breaker, worst parts, 80 C warmer:

    | `R4` | Set to | Lowest to highest | Lowest above the 28 A for all motors |
    |---|---|---|---|
    | 33.2k as first calculated, without the 10 ohm | 35.8 A | 33.4 to 39.5 | 19 % |
    | **33.2k, what the board really does** | 34.0 A | 31.4 to 37.8 | 12 % |
    | 32.4k | 34.9 A | 32.2 to 38.8 | 15 % |
    | 31.6k | 35.8 A | 33.1 to 39.8 | 18 % |

    With 31.6k the highest breaker opens 0.3 A later than what plugs and wires were checked for. The board as it is stays inside that on both sides. An earlier note here said 31.8 A for the lowest, that was without the drift.
  - **For later, only if TI says the limit counts:** 100 nF in C0G for 100 V doesn't lose capacitance with voltage. Then the uneven lag may be solvable, at the price of space (coordinator, 2026-12-24).
  - **Checked once for all pins of the chip** (SLUSEE5E, whole sheet): only `VS`, `CS+`, `CS-` and `ISCP` have a limit on how fast they may rise. TI added it in a revision of the sheet, without saying for how long, from which voltage, or whether it counts for falling too.
- **The motors' input capacitance, one motor of each type: RS06, RS02, RS00, RS05, EL05.** Cam has 2 RS00 and 1 EL05, so those two types can be measured before an order (optional). Not through a port: the breaker only closes above 35.4 V. Needs an adjustable supply, a multimeter, a stopwatch, a 47k and a 1k resistor. At most 0.1 mA flows.
  1. Measure the 47k with the meter, call it R. Motor lying free, nothing on its plug.
  2. Hold the 1k across the motor's plus and minus for 10 s. The meter has to show under 0.05 V, otherwise again.
  3. Supply to 5.0 V, limit at its lowest. Minus to the motor's minus, plus through the 47k to the motor's plus. Meter on the motor's plus and minus. **Check plus and minus before connecting.**
  4. Wait until the voltage stops rising, 2 minutes or more. Write it down as Vend. It is a bit under 5 V, because the motor draws a little itself.
  5. Empty it again as in step 2. Connect the 47k and start the stopwatch at the same moment. Stop at 0.63 x Vend.
  6. C = time x 5.0 V / (R x Vend). The Vend in it takes out the motor's own draw. 330 uF takes about 15 s. Do it three times, take the highest.
  - **Stop and report** if Vend is under 4 V (the motor draws too much for this way), if the three differ by more than 10 %, or if C is under 100 uF (a switch inside the motor may hide the rest).
  7. Add up all motors of a port and take that times 1.2, because other motors of the type can have more.

| Port | Yes, go on | Stop, don't switch the port on |
|---|---|---|
| Leg (6 motors) | total x 1.2 is 2.4 mF or less | above 2.4 mF |
| Arm (`J13` 8, `J14` 7) | total x 1.2 is 4.1 mF or less | above 4.1 mF |

- These limits are for full voltage and worst tolerances (0.91 of PSMN2R3's curve, simulated). They change if the transistor or the switch-on resistors change.
- Only then a port at full voltage, first with one motor (on a leg port, see "The clock's safeguards"), then with all of them.
- `U2`'s trip, on a current-limited supply first.
- The real peak at `U1`'s gate: low cut-off current first, then in steps, with the real pack wires. Keep the wires between pack and board short. **0.5 uH is about 0.5 m of wire there and 0.5 m back, lying side by side** (rule of thumb, 0.5 to 1 uH per metre of pair), the pack's own part included. Write down the longest length that passed.

**Parts around the board** (chosen 2026-12-23 with the coordinator, nothing ordered, prices from search results)

| Part | Model | From the maker's sheet |
|---|---|---|
| Module behind `J2` for the head | **not chosen yet, skul picks it** | 48 V to 16.8 V, current limit adjustable, set to about 2 A. Its input has to take the pack's 36 to 50.4 V and the peaks on `VIN`, see [Voltage peaks](#voltage-peaks-when-a-short-is-cut) |
| Charging socket | Weipu SP1312/S2, about $3.60, plug SP1310/P2, flush cap | 13 A, 250 V AC. Hole 13 mm with a flat at 12.3 mm, 23 mm long |
| Fuse in the charging plus | Schurter SHF 6.3 x 32 mm, about $1 | 5 A type (8020.5075): 400 V DC, breaks 1500 A at 400 V DC and 20 kA at 63 V DC (pages 3 and 4). **Value open** |
| Its holder, closed, for a panel or bracket | Schurter FEC 0031.1622 with cap, about 8 pounds | 600 V AC/DC, 20 A (UL/CSA), 500 V AC (VDE), IP40 (page 1). 56.5 mm long, hole 16 mm with a flat at 15, panel up to 9 mm (page 2). Tabs 6.3 x 0.8 mm |

- **The head runs on its own battery** (4 lithium cells, 16.8 V full). The module behind `J2` charges it and there's no charger in the head: it does the same as the desk's USB-C part (coordinator, 2026-12-24). This replaces the 12 V converter for the computer. The board stays as it is.
- **Charge only with the separate cut-off open. No interlock on the first robot** (coordinator, 2026-12-23): no switch, no run plug. With the cut-off open nerv has no power and nothing can move.
  - The charging wires go from the socket through the fuse to the pack's own charging plug, so they join on the pack's side of the cut-off. **The cut-off has to interrupt plus.** If the pack turns out to have only one plug, the charging wires branch off between the pack and the cut-off.
  - **If somebody forgets and charges with the cut-off closed:** by hand nothing on nerv breaks or burns. It sees the pack's voltage as always, at most the charger's 50.4 V, and braking current can't get past `Q1`. The charger may not notice that the pack is full, because the computer keeps drawing. An armed robot can pull on the cable; arming still takes the stop button and a start command. How the pack's BMS behaves when it charges and delivers at once isn't known.
  - **The charger:** made for 12 cells, 50.4 V at most, output isolated from the mains earth. Otherwise a USB cable to an earthed computer could join charging minus to this board's ground and bypass the BMS, even with the cut-off open.
  - **`J4` pins 2 and 4 are bridged for good,** in the cable a few cm behind the plug, not two wires in one contact. All it does is hold `Q40` off, at 0.03 mA. If the bridge breaks, the robot can't be armed. **Never bridge pin 1,** that would switch the stop button off; its press test shows it.
- **Charging fuse:** the value stays open until the pack's label is seen. 5 A would suit a 2 A charger. It sits close to the pack. The 58 V blade fuse from before is out: its holder is rated 32 V in Littelfuse's own sheet (0FHM0003ZXJB, Rev. 021319, page 1). The new holder isn't watertight, so it sits inside the chest. Push insulated receptacles onto its tabs, they carry the pack's voltage. If no place is found: Littelfuse LEB-AA, watertight, but 114 to 236 mm long.
- **Lead from the pack to `J1`:** the cut-off sits in it. **Corrected:** the shop's figures in `nerv.loon` give the pack an XT60 for its output and an XT30 for charging. rose's parts list names only an XT30. If it's as in `nerv.loon`, the lead is XT60 at both ends. If the output is an XT30 after all: about 15 A lasting, 30 A for a minute (Amass, XT30PW(2+2) sheet), no room above the 15 A rule. The photo of the pack's page settles it, nothing gets made before.
- Charging minus goes only to the pack's charging plug, never to the frame or this board's ground.

**Bench list for this board** (all without motors first)
- **Before any motor type is driven or turned fast: its own 60 V switch-off, with the port off** (coordinator, 2026-12-24). For each type: RS06, RS02, RS00, RS05, EL05. Two RS00 and one EL05 are here.
  - Setup, people, cover and cut-off as in [`brake/BENCH.md`](../brake/BENCH.md): a second motor turns the tested one, nothing can fall. **The load box hangs directly on the tested motor's connector,** set to 64 V, because the brake doesn't reach that wire once the port is off.
  - The tested motor brakes against the turning. Then the port goes off, by the stop button. Record voltage at its connector, current and CAN.
  - Speeds: 1, 3, 5, 7.6, 10, 13 rad/s, five times each. **Then 16, the RS00 18, for the hoist** (coordinator, 2026-12-24; rose's simulated falls), plus a little for the speed reading's error. Load box, drive motors, cover, holding parts and coupling are fine on paper (nerv, lymb), with less torque for the RS02. Still to come: a written procedure, and the coordinator's and Cam's yes: `../brake/BENCH.md`, "Above 13 rad/s". First with commands going on, then with `canTimeout`. From 5 rad/s on each step needs the coordinator's yes.
  - **Stop at 62 V: no higher speed, type not passed.** Pass: never above 62 V, the motor goes off by itself every time, and it doesn't come back by itself.
- `U2`, the breaker, isn't simulated with TI's model. Test its trip first on a current-limited supply: slow trip (36 A, 0.65 s) with a scaled `RS1` signal or a load, stays off afterwards, comes back only through `BUS_CUT`. Then the instant trip (80 A) from capacitors.
- The same for one port of each kind: 17.9 A (leg) and 12.5 A (arm) after 0.35 s, then 52 A and 30 A at once. Do overloads 20 ms apart start from zero? TI says the timer is emptied, but not how fast.
- `U1`'s gate and `VIN` with the real pack's wires, short at a plug cut by the port. **That's a dead short: afterwards the replacement rule applies.**
- **First leg strip** (rose's, eight 26 AWG wires per pole in two layers): 10 A, 15 A, then 19.2 A, in its closed cover, sensor between the layers. Everything that touches the strip has to take 170 C for some minutes. **A powered test: written steps first, then Cam's and the coordinator's yes.**
- **Scope on the bus at the planned short test** (coordinator, 2026-12-24). For the 60 V/us question.
  - Scope 200 MHz or more, 1 GS/s or more, single shot. Passive 10:1 probes, 200 MHz, 300 V, with a ground spring of 1 cm at most, never the long clip lead. Compensate them first. **A scope's ground is mains earth:** bench supply floating, no computer on USB.
  - Channel 1: `VBUS48` at `U11` pin 17 (`CS-`), or the pin 17 of whichever port is tested. Channel 2: pin 17 of a port that is **not** shorted. Channel 3: `U2` pin 17. Channel 4: gate of the tested port's `Q11` to `Q14`, as the trigger. Not on pin 19: the probe's capacitance slows it down.
  - Check first with all probes on the same point that they show the same.
  - Read: steepest rise over 20 ns and over 100 ns, how long it stays above 60 V/us, height of the jump. Once at 0.2 us per division, once at 10 us. Save the raw data.
  - **The planned test won't show the worst case.** With the breaker open, or a port going on slowly on a limited supply, the bus moves by only a few V/us (estimated: at most 60 A into 10 to 18 uF). The fast jump comes when a short hits a port that is already on, with charged motors on the others. That would be an extra test which costs five chips and two transistors. Not planned.
- **False trips with the motors running hard** (coordinator, 2026-12-24): each port up to its commanded limit, hard starts and stops. No port and no breaker may trip. If one does, record current and `CS+`/`CS-` before changing anything (no filter at `ISCP`, see the pin check).
- Button to bus off, with the real cable.
- **Before an arm moves at full force** (lymb, 2026-12-24), weight on a lever, nobody underneath, current-limited supply: does a loaded motor drop its torque for a moment when its limit is changed? Does it follow a 100 ms ramp to zero under 6 N.m without a dip? What does the port really draw meanwhile? **A powered test: written steps first, then the coordinator's yes.**
- `BRK_OK` low for 1 s opens the breaker. `Y4` starts up.
- **Wake-up voltage of the motors:** raise the supply slowly from 0 V, motor at rest, and write down at which voltage it starts to draw current and how much, up to 48 V. RS00 and EL05 first, because Cam has those. Only when the bench supply is out anyway, no separate session (coordinator, 2026-12-24).
- **Added on 2026-12-24 (coordinator), on a current-limited supply:**
  1. **Motor voltage.** Port's chip simulated as silent, port off, a resistor across `Q11` and `Q21` (100 to 300 ohm, 50 W, chosen so that more than 3 V drop), one motor behind it at rest. **Pass: breaker's gates low within 25 ms, 10 of 10,** and no false trip in 1 h of normal running. Also: each type's accuracy against a meter at 24, 36 and 50 V, and how many questions a second it answers.
  2. **Brake without battery and program.** Breaker open, `U7` held in reset, second supply on `VBUS48`, raised slowly to 54 V at 0.5 A. **The switching point is measured on every board, cold and at 60 C. Pass: brake on between 52.1 and 53.5 V. A new board outside 52.4 to 53.2 V goes to the coordinator first,** the rest is for ageing (coordinator, 2026-12-24). **Repeated on every board, motors unplugged:** after any bus above 54 V, after a hard fall, and every 10 sessions or once a month, whichever comes first (interval proposed by nerv). It's the only thing that finds a dead `U22` or `Q8`. Then a port off: show that its plug no longer sees the brake, and that a motor at rest goes off by itself 20 ms after the last command. Then a trip with motors at rest: healthy ports off within 10 ms, and within 1 ms once `VBUS48` is 5 V lower.
  3. **Whole chain.** The program hangs on command: once at a random moment, once with interrupts off, once in a crash. Scope from the last watchdog restart to the gates of `Q2` and `Q3`. **Pass: 2.5 ms at most, 20 of 20, cold and at 60 C.** One `Px_OFF` pulled low by hand: **0.1 ms at most.** Then `HS_INP` through reset, boot and an empty `U27`: never above 0.8 V, breaker stays open for 60 s.
  4. **False resets.** 1 h with all CAN buses full, USB and `U27` writing. **Longest gap of the routine below 1.0 ms, no reset.**

**Order files (nothing is ordered)**
- `./drc.sh $PWD/nerv.kicad_pcb OUT`, then `./order.sh OUT fab`. It only takes a board whose DRC was clean for exactly these files, and exports everything with KiCad 10.0.9.
- `nerv.parts.json` holds the part numbers, found by value and footprint. A part without an entry, or an entry without a part, stops it.
- Order as 8 layers, 1.6 mm, **stack `JLC081611-3313`** (JLCPCB's name; 1 oz inside as well, the shop's default is 0.5 oz), vias filled and capped. Another shop has to match its distances, see `nerv.stack.json`.
- Not in stock at JLC, to be bought elsewhere: `Q11` to `Q14`, `Q4`, `D1`, `F2` (2026-12-23), `C71` to `C73` (2026-12-24). (`R10`, `R96` and `Q21` to `Q24` were changed to types in stock on 2026-12-24.) `D3` and `D79`: 10 left, exactly five boards' worth.
- **`Q11` to `Q14` (PSMN2R3-100SSEJ) come first: without them there's no board.** 4 per board. DigiKey's page, as a search engine saw it (no date): 0 in stock, 2,000 expected on 2027-07-26, 26 weeks from the factory. Live stock anywhere: not checked. **It stays for the first boards** (coordinator, 2026-12-24). Latest look, 2026-12-24: [ORDER.md](ORDER.md).
- **`C71` to `C73` (100SXV27M), 3 per board. No swap to 22 uF.** A search engine's view on 2026-12-24: LCSC out of stock, $2.34 for one ([page](https://www.lcsc.com/product-detail/C3274999.html)); Farnell UK 112 in stock, 2.69 pounds for one without tax ([page](https://uk.farnell.com/panasonic/100sxv27m/cap-27uf-100v-alu-elec-polymer/dp/3267565)). **Default: in the same parcel to JLC as `Q11` to `Q14`** (coordinator, 2026-12-24). The two ways:
  - **Supplied to JLC:** they stay in the parts list. JLC then answers for the soldering, not for the part ([FAQ](https://jlcpcb.com/help/article/common-pcba-after-sales-issues-and-faq)). Parts from outside mainland China need a customs declaration, duty and import tax ([page](https://jlcpcb.com/news/jlcpcb-launches-compliant-overseas-component-consignment-service)), and the order waits for them. Makes sense if `Q11` to `Q14` go there anyway, then it's one parcel.
  - **Soldered by us afterwards:** the three lines come out of the parts list and the position file before the order, the pads stay empty. No shipping, no customs. But: the pads sit on wide copper, so the board needs heating from below, the plus side has to be checked by us, and Panasonic's limits for hand soldering haven't been read yet.
- Prices, missing parts and what the first power-up needs, on one page: [ORDER.md](ORDER.md).
- Before the order: compare every part's turn and pin 1 in the assembler's preview. Shops count turns differently from KiCad, and that isn't checked here.

**Assembly notes, by hand after the board is assembled**
- **Glue `C71`, `C72` and `C73` on two opposite sides, between the can's plastic base and the board.** Neutral-cure silicone made for electronics or a two-part epoxy, **never one that smells of vinegar** (it eats copper). By name: DOWSIL 744, white, 90 ml (neutral cure; its data sheet still has to be read before use). None on the top of the can: its vent has to stay free.
- `C73` stands straight before gluing, 2 degrees at most: rose has 1.3 mm of room there.
- Clean flux off first, let it cure fully before the board goes in. Check: a light push with a finger, nothing moves.

## Changes from 2252e0c2

- **Circuit:** pre-charge path at each port, `Q4` and `R10` swapped, five 1 nF, `U21` pin 3 to ground, port transistor PSMN2R0-100SSFJ, `Y4` from Epson. 76 parts new, 6 removed (`R16`, `R109`, `R306`, `R406`, `R506`, `R606`).
- **Same:** 90 x 75 mm, 8 layers, every plug, hole and port column.
- **Routed again.** `C19` (100 nF on `+3V3`) moved to 64.0/69.3 on the back, some small parts by less than 0.3 mm. 1074 vias, 907 before.
- **Copper areas** stay 0.29 mm from pads on the outer layers (0.26 before), 0.41 mm at high-voltage nets (0.37), more at parts whose metal reaches past the pad, see `nerv.kicad_dru`.
- **Simulated with the values as drawn (2026-12-24):** normal start, all four ports close after 0.27 to 1.29 s from 43 to 50.4 V, at most 19 A. Dead short (5 mOhm) at a leg and at an arm port: the port never closes, with slow and with fast parts.

## Changes from 284e3508

**Order numbers and values:**

| Part | In 284e3508 | Now |
|---|---|---|
| `Q21` to `Q24` | PSMN5R5-100YSFX | ISC022N10NM6ATMA1 |
| `R10` | 100 ohm, CRGP2512F100R | 120 ohm, CRGP2512F120R |
| `R96` | 20.8k, RN73R1JTTD2082B10 (10 ppm) | **21.0k**, Viking AR03BTCX2102 (25 ppm) |
| All 2.2 uF 100 V in 1210 | Murata GRM32ER72A225KA35L (X7S) | YAGEO CC1210KKX7R0BB225 (X7R) |
| `C71` to `C73` | not there | Panasonic 100SXV27M, 27 uF 100 V |
| `R502`, `R602` (arm ports' limit) | 33.2k, RC0402FR-0733K2L | 47.5k, RC0402FR-0747K5L |
| `C500`, `C600` (arm ports' delay) | 15 uF, C2012X5R1V156MT000E | 22 uF, GRM21BR61A226ME51L |

The three capacitors sit between `VIN` and ground, no other net changed. Besides that, one footprint, one part's place and the copper are different:

- **Shunts:** new footprint `R_Shunt_Vishay_WSK2512_T2.21mm_S1.70`, drawn from Vishay 30108, page 2 (a 3.30, b 3.30, c 0.76, d 0.51, e 1.70, l 1.65 mm). Compared with Vishay's sheet by the coordinator on 2026-12-24.
- **`C39`** 0.20 mm to the right. Its filter still has 100 ns, its ground pad sits 0.4 mm from a ground via, the next part is 0.5 mm away.
- **Metal against foreign copper:** every pair keeps its distance with the largest part out of place, by the three classes in [`metal-check`](../../shared/metal-check/README.md). One named exception: the `HS_ENP` via at `C58`, 0.275 instead of 0.3 mm, with the largest metal YAGEO's drawing allows (accepted by the coordinator, 2026-12-24).
- **`HS_IMON` and `HS_IWRN` swapped places** beside `C3`, so `C3` could stay.
- **More vias where all of a current changes layers** (both weak spots were on the old board too): the right arm's shunt `RS13` had 3, now 6. The brake transistor `Q8` reached ground through one or two vias and thin tracks, now through a solid area with 6 more vias. For that two 48 V vias beside it went, `F3` still has 13.
- **Counts:** 907 vias instead of 819, most of the new ones ground.
- **Copper areas** stay further from pads on the outer layers: 0.26 mm, at high-voltage nets 0.37 mm, and 0.5 to 0.68 mm at parts whose metal reaches past the pad. Copper around every port transistor is within 3 % of before. Every ground area is still connected.
- **Tracks that got at least 3 mm longer:** `CAN2_RX` +20.8 (now 24.1), `HS_IMON` +9.0, `P3_CANH` +8.9 (now 55.5, its partner `P3_CANL` 42.1), `P1_IMON` and `P3_EN` +6.4, `P3_FLTT` +6.3, `STOP_CLR` +6.2, `HS_VS` and `BRK_12` +6.1, `U18_TXCAN` +5.6, `STOP_Q` +5.3 (now 62.4), `P4_PD` +5.1, `HS_INP_G` +4.7, `P2_PD` and `+5V_BK` +3.8, `STOP_PRE` +3.4, `BRK_REF` +3.2.
- **Shorter:** `STOP_KILL` -3.9 (79.3), `STOP_QN` -2.1 (2.4), `HS_IWRN` -9.7, `P4_PU` -10.6, `Q3_G` -7.1, `HS_SNSP` -6.4, `HS_ISCP` -5.7, and the crystal's `Y4_OSC2` -0.8.
- **Stop line with noise from the 48 V nets beside it (simulated with ngspice, coupling calculated from the tracks, also with twice of it):** stopped, `STOP_QN` stays at 3.25 V or more (1.4 V is enough) and `STOP_KILL` at 0. Armed, `STOP_KILL` stays above 2.47 V, `STOP_Q` above 2.43 V and the breaker chip's enable above 1.68 V. The stop works as before.
