**Do not use (mini, coordinator 2026-12-22).** Each line stays until the test named in it has passed.

- **No sits, no lowering of loads and no walking without the overhead support until the brake board is built and tested.** A normal sit returns almost nothing in simulation, but falls, pushes and a blocked arm do (`VALUES.md`).
- **Nothing falls, walks freely or moves fast** before the brake board is built and tested. Nothing arms without it.
- **Pack switching off in the middle of a sit drops the robot,** and no circuit helps: only in the support until hart's warning time is tested on hardware.
- **No walking without Ethernet** until rose has shown that a step can be finished on CAN targets every 10 ms.
- **Below 35 V at nerv's plug: not allowed** until bench row 82 has passed, and never with empty or missing cells in the head.
- **No handovers.** Empty hands during a sit, nobody within 1.5 m of the feet while the motors are enabled (lymb). **With anything in a hand: nobody within 2.5 m of that shoulder, at any arm height** (coordinator 2026-12-22). The stop button's cable becomes 10 m for that. **Stop stays pressed while anyone is near the robot. Only the start button on the stop box arms,** see `FIRMWARE.md`.
- **After a head has come off under power: no arming,** also not after a restart, until a person has replaced the 48 V and ground contacts on both halves and confirmed it.
- **No torc on this brake** before its higher voltage levels are merged (ecto/torc PR #6).

**Before free walking** (without the overhead support). Open on purpose, on top of the list above and of "Walking without the support" in `FIRMWARE.md`:

- **Brake board's cut-off: one failed part in it can drop the robot while running.** Allowed in the support. Decided with Cam, with test results (coordinator 2026-12-22):
  - **Keep it as it is.** Costs: a stuck light, `U21`, `Q1` or an open `C18` during a run makes the robot fall. The self-test only finds it before the next start.
  - **Two sensors that both have to agree.** Costs: more parts, and one dead sensor would switch the protection off unnoticed until the next self-test. That protection stops about 1.1 kW without end if switch X is stuck on and a resistor touches ground: the rail beside the pack passes 60 °C about a second after that.
- **Input breaker, new circuit (not drawn): one copy of the fast trip or of the hold stuck on switches the whole robot off while running.** Harmless in the support. Fitting both twice (coordinator 2026-12-22) doubles the parts that can do it.
- **A way to start without the stop cable.** In the next version only the start button on the stop box arms the latches (coordinator 2026-12-22).
- **Two separate brake plugs at nerv** (coordinator 2026-12-22). One plug is accepted only in the support, and only if secured: latch visibly closed, cable fixed beside it, pull test at every assembly. The next layout plans room for both from the start, with the waist plug `J20` moved.
- **hart's hardware switch-off can cut the whole robot's power by mistake while walking, without warning** (hart `7c4f9408`, drawn, not simulated or audited). Causes: pack sense contacts open for over 0.28 ms, latch switch open for over 30 ms, a broken wire, or one of about ten small parts. It then stays off for about 25 s. **Condition:** shaking test of plug and latch with both signals recorded, no opening longer than a tenth of those times.
- **Brake board's plus wire opens while running:** nothing brakes until the robot sits. A stumble in those seconds has nowhere to put its energy; how high the bus goes isn't known.
- **Too much current:** above about 39 A in all, or with several limbs below 15 A each, the pack or nerv's breaker may open before the limb's port (hart, rose). Only torque limits help.
- **Limb port's timer** must empty between two stumble peaks, and rose's 0.3 s for a stumble must be shown.
- **Several falls without a stop in between** (kore, calculated): with both brake channels good, switch X stays at 111 °C or less. **With one channel dead it gets to 172 °C at the third fall, 150 are allowed.** nerv sits when a dead channel is reported, but falls can come faster.

**Next board, circuit only (2026-12-22): NOT PLACED, NOT ROUTED, NOT SIGNED. Do not order.** `nerv.loon` holds the new circuit, but the placement, copper and outline (85 x 72 mm) in it are still the old ones, and the new parts have no place. The outline will be 88.5 mm high and 80 mm wide (coordinator).

- **Stop chain:** fixes from audit's last reading, voltage watch `U60`/`U61`, slower button filter. Clamps at the 6.5 V inputs are `D115`, `D117`, `D120`: two separate 5.6 V Zeners in one package each (MMBZ5232BS, Diodes DS31039), both on the same net, as audit allows. 5.88 V at most, about 6.0 V at 85 °C. **Before the order:** the sheet is from 2008, so check that the part is still made.
- **Port readings:** each port has its own divider for `U65`. Nothing of nerv's logic touches the brake board's lines `BRK_S1` to `BRK_S6` (audit): a dead `U65` there could have started the brake too late or kept it on.
- **`Q59` and `R383` are not fitted** (DNP). Only their room is planned, until multisim has decided.
- **`J1`:** isolated CAN, `U31` ISO1042 with `U62` UCC33420; audit has read it and agrees. **`J1` stays "not safe"** until multisim has run it again.
- **Panel:** its own 5 V converter `U63` with cut-off `U64`. Still in this circuit, but **it moves to its own board**, and the USB-C socket goes on a cable, see `SECOND_BOARD.md`.
- **Ports:** 70 V CAN chips, a fuse per CAN line, `U65` reads every motor port, and a test current before switching on (`Q60`-`Q63`). A stop switches the test current off in hardware for the motor ports.
- **Hidden fault, not found by any self-test:** one of the two diodes in series of a port's test path shorted. The other one still blocks, and it sits in another package (`D131`-`D133` on the bus side, `D134`-`D137`, `D144`, `D145` single on the port side, `D146` and `D147` for port 5). One event in one package can't join two ports any more. If two parts fail, nerv sees voltage on a port that should be off: message, no arming, log.
- **Checks:** 863 parts, no pin on two nets, 11 single-pin nets, all intended. Voltage check **not passed:** 289 within, 94 over, 101 not judged, 30 short. The 94 have three causes: 83 are a dead chip's own pins, 8 a shorted `U6`, 3 `U1` and `C2` in the 10 us spike. Shorted-part list: audit has signed all but `R385`; `J1` is marked not safe.
- **Footprints:** 63 straight from KiCad 10.0.9, 8 own ones compared by kore, records are beside them. **Missing:** `AMASS_XT30PW22_M` (no drawing shows which contact is which: needs a RobStride page or a measured motor plug). That blocks the order.
- **`J1` spacing:** 2 mm is enough for 58 V and 100 V (audit; TI SDAA268 page 14 from IEC 62477-1, TI SLUP421 slide 17 from IEC 60664-1). **Only without condensation or conductive dirt** (pollution degree 2). With them it would need 2.1 mm and more: the housing has to keep the board dry.
- **Open:** all three multisim faults, audit's signature for the whole circuit. **Audit allows placing parts, not routing.**
- **Input breaker drawn (2026-12-22), circuit only: NOT PLACED, NOT ROUTED, NOT SIGNED. Do not order.** 995 parts now. In `nerv.loon`: second shunt `RS20`, two complete fast trips, two holds, a gate cell with clamp and holding PNP per transistor, choke `L10`, four freewheel strings, 14 input clamps, `C1` twice. `D72`, `D73` and the unfitted `Q59` are gone.
  - **Open before any routing:** multisim's runs with a shorted gate-clamp TVS and with a line broken earlier; the gate supply's load when hot (`VALUES.md`). All three are written beside the parts.
  - **Drawn by hand, never simulated with these parts:** the fast trip cell, the hold, the test path.
  - **Ends without a partner:** `FT1_T`, `FT2_T` (test lines) and the three readback taps. **Not drawn:** the 1 to 3 ms stop for a start onto a short, the heat sensors, the second `Q1`, the stronger gate supply.
  - **Checks:** polarity 0 wrong. No pin on two nets. Voltage check still **not passed:** 318 within, 96 over, 144 not judged, 31 short. Two of the over are new, `U73` and `U76`: the check counts to ground, but they float on their own 5 V. Shorted-part list: 45 new rows, drafts, unsigned.
- **Not drawn yet: the two inputs that block arming while a charger is plugged in** (with hart; required on this board version, coordinator). They need a plug and about 195 mm², see `LAYOUT_NOTES.md`.

---

**2026-12-22, last placed board: contact 1 filter, power button, Ethernet clamp. Placed, NOT routed, DO NOT ORDER.** All on paper. `nerv.loon` at commit 98b9923d and `nerv.bridges.json` belong to it; schematic, board and fab files are older.

- **Contact 1 filter:** `C219` and `C220`, 680 nF in series at `Q7`'s gate, 8 mm apart and turned 90 degrees; `R321` 1k in the self-test line. **This voids audit's signature for contact 1 (low side) until audit has signed this commit.**
- **Power button:** a press while both latches are armed does nothing (`Q57`, `D113`, `R322` to `R325`, `C222`). **Not signed, not tested;** the panel's warning stays, the robot runs only under the overhead support. It can be taken out alone.
  - `HV_BLOCK` lost its processor pin to `ARM_D_M`; it still works in hardware.
  - Single gates `U40`, `U41`, `U50`, `U51`, `U53` and `U55` are now SC-70, same chips, to make room.
- **Ethernet:** `D112` ESDS312DBVR at the PHY's side of the pair, `C221` 22 uF more on +3V3 (48.7 uF in all, the end of TI's range: add nothing more).
- **`U3`:** 100 ohm and 1 uF per input instead of 1k and 100 nF (1k would read 2 % low).
- **5 V cut-off:** the two far 100 uF are closer: `C202` and `C206` are within about 5 mm of `U28` (were 17 and 22). `C211` is 17 mm from `U58`, wanted 12.
- **Checks:** KiCad 10.0.9 with refilled zones: 0 shorts, 0 crossings, 0 clearance errors, 25 starved thermals, 5 isolated copper warnings. 80 of 80 hand-laid vias kept, no pours of different nets overlapping at equal priority. 18 distances over their limit (21 before). Longest: `U54` to `U48` 42 mm, wanted 15; `U48` has its own capacitor. Voltage check 248 within, 93 over, 81 open, 22 short. Polarity 0 backwards, 56 undecided. Shorted-part check 57 safe, 11 open. Nothing is routed.
- **Next round:** larger outline, 86 x 78 mm at most (rose, on paper). Nothing is placed before that is settled, and no package gets smaller just to save area. **A second small 5 V converter only for the panel and its blowers** (coordinator 2026-12-22): a short in the panel then can't pull down the processor's 5 V, and the signed main 5 V stays as it is. For about 1.07 A if that costs at most 30 mm2 more, else 0.6 A. It gets its own proven protection against 48 V on its output and its own row in the shorted-part check. Stop contacts, stop chain and power button must not depend on it.
- **ORDER BLOCKERS: this board isn't ordered until every one of these is closed** (coordinator 2026-12-22). So no robot ever runs with them.
  - **Pack voltage on +3V3** (a dead CAN chip on ports 1-4 or the waist): the stop button may not stop latch 2, because the readback of contact 2 can hold it closed (audit). Requirement (coordinator): the button cuts the legs whatever +3V3 does: 58 V, 0 V or drifting. **Decided, once audit agrees: protect the stop chain itself.** Clamps in pairs wherever one alone decides, separate diodes for `U59`, larger resistors, 60 V types for `Q6` and `Q52`, and a watch for too much voltage on 3.3 V and 5 V that can never block the button. Ports also get 70 V CAN chips and a fuse per line, against heat and fire.
  - **`U1`:** a reversed pack with the bus still charged puts up to 127 V on a 100 V pin (multisim, predicted). Fix with a resistor and a Zener each on two pins is chosen, not drawn. A dead `U1` overheats `Q1` unnoticed; audit withdrew its signature for both rows.
  - **Limb ports:** the 22 nF at the gate keeps the transistors half on when a port opens into a dead short, 6 to 26 times over their safe area (multisim, predicted for the planned part, likely for the drawn one). Switching on into a dead short fails too, at every speed tried. Planned: a resistor at the 22 nF, and a small test current; no port closes fully before that test has passed. The cases left over will be named.
  - **Seat check:** switches the neck ports off too slowly, a short break may not latch, a processor pin can override it, and a hot board with a hung processor may keep port 5 on. Fix on paper, see `VALUES.md`. **Before ordering:** Nexperia's BAT46WJ sheet, leakage at the board's highest temperature.
  - **Neck power pins** (gryp): each has its own pad now, so a dead one can be found at the start. One that dies while running isn't seen until the next start.
  - **Input breaker, new circuit:** options A and B both failed in simulation (multisim 2026-12-22). **The later version isn't passed either:** audit withdrew all passes, see `VALUES.md`, "What rests on the 5 nH runs". Audit accepted a clamp at each gate pad (2026-12-22): may be drawn, **no routing** until multisim has run a shorted TVS and a line broken earlier, and the gate supply's load is shown to stay under 40 uA. **No order without a breaker that passes.**
  - **Input breaker:** opening into a dead short exceeds the safe area of `Q2`/`Q3` with a short battery lead (multisim, predicted: up to 1.6 against 0.7 allowed). `D72` holds them half on. Options are with multisim.
  - **`J1` CAN lines:** not safe against pack voltage. An isolated CAN chip is decided for the next round.

---

**2026-12-22, late: more 5 V reserve, spike protection for `U1` and `U3`. Placed, NOT routed, DO NOT ORDER.** Only `nerv.loon`, `nerv.volts.json` and `nerv.bridges.json` are current; schematic, board, BOM and fab files are still the old board. Everything below is calculated, nothing measured.
- **5 V:** converter at 295 kHz (`R22` 42.2k, `R84` 150k, audit's values), at least 1.04 A. With the processor at 400 MHz at most the load is 0.82 A: 27 % reserve. Nothing else on the 5 V changed.
- **5 V high side signed** for commit 9673b8b6, 2026-12-22, by: loon-sot. Circuit and parts, **not the layout.** Calculated from typical curves, so bench tests 15 and 21 decide. Void if anything changes on `+5V_RAW`, `+5V_BK`, `U5`, `L1`, or `U58` and its divider. **Not covered:** `D111`, `R320`, `D81`, `R3`, `C166`, `U3`'s filters, `R165` and the shorted-part list.
- **5 V low side (contact 1 at low 5 V) signed** for commit 51fb01c0, also valid for 9673b8b6, 2026-12-22, by: loon-sot. Conditions: no filter on contact 1 (a filter needs a new calculation), and the cold bench test 19 before any order. Void if `R90`, `Q7`, `U52`, `R17`, `R186`, anything on `STOP_NC` or `STOP_G`, or kore's clamps change.
- **Planned, not drawn:** another 22 uF on the 3.3 V. audit: doesn't affect the 5 V signature, but it's the end of TI's range for `U6` (10 to 47 uF), so nothing more there.
- **For the next placement:** move the two far 100 uF closer to `U28`; audit's peak calculation treats all four as one point.
- **Breaker spike of 95 V, *proposed*, multisim still has to simulate it:** `D111` (62 V) and `R320` lift `U1`'s ground during the spike, so its gate stays inside 100 V to its own ground. `R318`/`R319` with `C217`/`C218` keep `U3`'s inputs at about 60 V.
- **Input breaker's instant trip, *proposed*:** `R3` 6.81k = 114 A (100-128 A), `C166` 680 pF. The breaker FETs aren't chosen yet.
- **Port 6 arming delay:** `R165` 150k, because leakage could shorten it to about 153 ms.
- **Not in here:** a clamp on the Ethernet pair (TI ESDS312DBVR on the chip side of `C86`/`C87`, same as nogn; 48 V touching the pair can destroy `U21`), the filter on stop contact 1 (circuit not decided), new port FETs, the higher instant trip for the limbs (rose must never trip at 40 A for 0.3 s; today's low end is 38.6 A with shunt tolerance; planned `RISCP` 5.49k = 40.3-53.0 A, only together with the new port FETs: at 53 A for 0.69 s they reach about 141 C from a 60 C board, today's about 214 C, rough model) and a longer input delay for getting up.
- **Checks on this placement:** KiCad 10.0.9 with zones refilled: 0 shorts, 0 crossings, 0 clearance errors, 0 equal-priority overlaps, all parts placed, 80 of 80 hand-laid vias on the right net. 21 starved thermals and 499+ unconnected, because nothing is routed. New: 5 warnings for cut-off islands in the +3V3 plane on `In4`, to be cleared when routing. Polarity check: 0 backwards, 54 undecided.
- **Voltage check: NOT passed.** 93 over, 80 not judged, 22 only in the short clamp spike. 82 of the 93 are pins of a breaker or port chip that is already dead, and their neighbours. 8 are `U4`, `U21` (4 pins), `U42`, `U43`, `U44` at 5.1 V if `U6` shorts, accepted by audit by name. One is `U5`'s power-good pin. Two are `U1`'s gate and OFF pin: the check measures them against board ground, but both sit on `U1`'s own lifted ground.
- **Shorted-part list:** 69 parts with a proposed reason, `by` empty until audit has read them.
- **Distances over the limit:** `D111`-`U1` 11.7 mm (must get closer, or the spike protection is slow), `C205`-`U58` 5.9, `C202`-`U58` 6.6, `D87`-`J20` 8.2, `D65`-`J15` 7.8, `R318`-`U3` 7.6, `C218`-`U3` 7.3, `RS17`-`U49` 5.7, and nine signal capacitors at 5.1-10.6. Two of the four 100 uF sit 17 and 22 mm from `U28`.
- **Order blockers:** as in the entry below (without the 5 V signature, which is given), plus multisim's result for the spike and the port FETs (a type with half the resistance is being chosen).

---

**2026-12-22, night: 5 V cut-off sized with real parts. Placed, NOT routed, DO NOT ORDER.** Only `nerv.loon`, `nerv.volts.json` and `nerv.bridges.json` are current; schematic, board, BOM and fab files are still the old board.
- **5 V if `U5` shorts:** 5 x 22 uF ahead of `U58`, 4 x 100 uF behind it, `R316` 50 mohm: 5.61 V at worst, calculated (audit). Start-up calculated, the panel waits for the 5 V. Bench test 15 gates the chips behind `U58`.
- **Latch 2** can't arm without its supply (`U59`) or without +3V3 (`R311`, `R312`). **USB power** blocks arming (`USB_SEEN`), and contact 2 is fed ahead of the changeover.
- **Port trip** for the limbs at 16 A, 0.85 s at the least. **Port 6** arming delay: `C179` 10 uF, because a short `HEAD_ESTOP` pulse gave only about 90 ms (multisim).
- **`F3`:** Bel 0685F1250-01. **`U24`:** a 5.5 V type.
- **Checks on this placement:** KiCad 10.0.9 with zones refilled: 0 shorts, 0 crossings, 0 clearance errors, 0 equal-priority overlaps, all parts placed. 21 starved thermals and 499+ unconnected, because nothing is routed. Polarity check: 0 backwards, 54 undecided.
- **Fixed: a 48 V via inside `L2`'s 3.3 V pad** at (24.1, 28.95). It was also in commit 51fb01c0 and would have shorted 48 V to 3.3 V. The DRC reported 0 shorts, because KiCad gives a via the net of the pad it touches. Every hand-laid via is now also compared with the Loon: 80 of 80 have the right net and place.
- **Voltage check: NOT passed.** 94 parts over, 80 not judged, 22 only in the short clamp spike. 82 of the 94 are pins of a breaker or port chip that is already dead, and the capacitor and sensor next to it; resistors, diodes and FETs are there to keep that away from the latches (audit still has to read it). The others: `U4`, `U21`, `U42`, `U43`, `U44` at 5.1 V if `U6` shorts, `U5`'s power-good pin, and the two below.
- **New and open: the breaker's opening spike.** At 95 V `U3` (INA228, 85 V) and the gate of `U1` (100 V, would see up to about 110 V) are over their limits. The earlier 84 V hid this. To be solved with the breaker FETs, `C166` and `R_ISCP`; those aren't in this commit.
- **Shorted-part list (`nerv.bridges.json`):** 68 parts, each with a proposed reason. `by` is empty until audit has read them.
- **When routing:** `+5V_BK` needs a pour at least 10 mm wide next to a ground layer from `R316` to `U28`: two of the four 100 uF sit near `U28`, up to 28 mm from the other two. `U59` sits 60 mm from the latch it watches, so its supply trace must be checked too.
- **Distances over the limit:** `C205`-`U58` 9.4 mm, `D87`-`J20` 8.2, `D65`-`J15` 7.8, `C202`-`U58` 7.6, `RS1`-`U3` 7.2, `RS17`-`U49` 5.7, `R190`-`U2` 5.3, `C183`-`U2` 5.3, and nine signal capacitors at 5.1-6.9.
- **Order blockers:** audit's signature on the 5 V table, bench tests 15 and 19, heating of the port FETs in a 2 s overload (test 23), timer emptying (test 22), the 95 V spike, breaker FETs and TI's answer, routing, brake board, motor housings measured, voltage check passed.

---

**2026-12-22, evening: 85 x 72 mm, placed, NOT routed, DO NOT ORDER.** Only `nerv.loon` and `nerv.volts.json` are current; schematic, board, BOM and fab files are still the old board.
- **New:** own port for the waist; stop button on its own plug at 5 V; panel plug with current limit and bus buffer; latch 2 with its own supply; 5 V cut-off (`U58`); frame insulated from ground with one high-resistance tie; plug voltages to the brake board divided by 21; two more input clamps.
- **KiCad 10.0.9, zones refilled, placed board:** 0 shorts, 0 crossings, 0 clearance errors, 0 equal-priority overlaps. 23 starved thermals and 499+ unconnected, because nothing is routed.
- **Voltage check with nerv's signed voltages: NOT passed.** 30 parts over, 73 not judged, mostly because the check has no rating for them. 22 of the 30 are 100 V capacitors on rails whose clamps let 84-93.6 V through in a fault (the check allows 80 V), 7 are gate capacitors that could see 107 V, 1 is `U24` on USB (5.5 V against 5.25 V).
- **Distances over the limit:** `RS1`-`U3` 7.2 mm, `RS17`-`U49` 5.7, `D87`-`J20` 8.2, `D65`-`J15` 7.8, `C14`-`L1` 6.0, `R190`-`U2` 5.3, `C183`-`U2` 5.3, and seven signal capacitors at 5.1-7.1.
- **Order blockers:** audit's reread of the stop path and 5 V faults, routing, breaker FETs and TI's answer, `F3` type, brake board, motor housings measured, voltage check passed.

---

**2026-12-22: nerv for the mini, 85 x 66 mm. Placed, NOT routed, NOT orderable.** Picture: `renders/nerv_mini_placement.png`.
- `nerv.loon` holds the new circuit and placement. **The schematic, board, BOM and fab files in this folder are still the old 85 x 56 mm ones** and are do-not-order.
- New: a plug, diodes and precharge for a separate brake board; head supply on its own fuse, diode and second switch; neck motor port; arming blocked above about 51.8 V or without a healthy brake board; ports held about 200 ms through an MCU reset.
- KiCad 10.0.9 on the placed board: 0 shorts, 0 overlaps, 436 parts all present. 6 starved thermals and 499+ unconnected remain, because nothing is routed. That the signals can be routed is **not shown yet**.
- `J1`, `J15` and `J4` moved 10 mm with the battery edge. `H1`-`H4` and `J7` haven't moved, so klik still fits.
- **2026-12-22, later:** two independent E-stop paths, edge arming, watchdog, backup timer, latch-off on every port, larger input clamps. 429 parts placed, 0 shorts, 0 overlaps, 32 starved thermals (KiCad 10.0.9, zones refilled). **Stop path awaits the audit's second read; do not order.**
- Check before ordering: `F2` (no time constant in the sheet, about 4 A at 70 °C), PSMN5R5 and NX3008NBK sheets, F1's sheet, `D1`/`D79`/`D72` in simulation, bulk capacitor ESR.
- Open: brake board not designed; F1's data sheet; second controller for a hung MCU has reserved space only.

---

**2026-12-22: rev A3 (JLC-stock build). Layout and fab files regenerated; NOT orderable.**
- **Blocker, also in A2:** high-current nets are joined by ~0.11 mm tracks, including the 30 A input `F1` → `Q1`. Measured table in `fab/FAB_README.md`. Needs a power-copper pass.
- ERC 0 errors, DRC 0 errors / 0 unconnected on a KiCad refill, parity and BOM/CPL clean. *(2026-12-22: KiCad 9.0.3, before the shared rules check. It doesn't count for the order gate.)*
- Open: flagged BOM lines (`Q4/Q11–Q15/Q21–Q25`, `RS15`, `U3`, `J5`, `J7`), and the `RS1` 50 A / 0.5 s pulse rating.

---

**2026-12-20: PR #9 review fixes + `klik` v0.1 HAT update complete (local verification passed, awaiting Cam's go before push/fab).**

- **Schematic & ERC (`nerv.loon` → `nerv.kicad_sch` → `erc.rpt`):** 309 parts, 233 nets. KiCad 9.0.3 ERC = **0 errors**, 4 benign warnings (strapped `U25`/`U26`/`U21` I/O pins tied to `GND`/`+3V3`).
- **PCB & DRC (`place/nerv_card_fin.kicad_pcb`, `place/nerv_card_fin.kicad_pro`, `place/fp-lib-table`):** 85 × 56 mm, 8-layer JLCPCB controlled-impedance stackup (`JLC08161H-3313`, matte black ENIG). KiCad 9.0.3 DRC = **0 errors**, **0 unconnected** (*doesn't count for the order gate, and 0.2 mm for 48 V is no longer enough*), 10 benign warnings (9 zone-entry `track_dangling` where tracks terminate inside copper pours, 1 `copper_sliver`; 0 silkscreen, 0 via_dangling, 0 starved_thermal, 0 lib_footprint_issues, 0 hole_to_hole @ 0.254 mm JLCPCB 8L spec).
- **Review fixes addressed:**
  1. High-current copper pours & stitching: filled all 25 zones including `P1_SRC`–`P5_SRC` and `P1_SH`–`P5_SH` (`P2_SH` 22.9 mm², `P5_SH` 18.7 mm²) with multi-via stitching on `P2_SH`.
  2. Full 8-layer `JLC08161H-3313` stackup populated in `nerv_card_fin.kicad_pcb` (`F.Cu`/PP-3313/`In1.Cu`/Core/`In2.Cu`/PP-2116/`In3.Cu`/Core/`In4.Cu`/PP-2116/`In5.Cu`/Core/`In6.Cu`/PP-3313/`B.Cu`).
  3. Tightened `.kicad_pro` DRC rules to JLCPCB 8L spec (`min_hole_to_hole = 0.254 mm`, `min_hole_clearance = 0.19 mm`, `min_via_diameter = 0.35 mm`, `min_via_annular_width = 0.10 mm`).
  4. Regenerated `nerv.kicad_sch`, `vcad.kicad_sym`, `erc.rpt`, `SPEC.md`, and `STATUS.md` from `nerv.loon`; documented `LM74700` (65 V abs max) vs `SMBJ58A` (93.6 V clamp) recommending `LM5050-1-Q1` (100 V) + `BAV21` for rev B, and "verified" the XT90PW(2+2) and XT30PW(2+2) pinouts. **That check was wrong (found 2026-12-22):** J1 had + and - reversed, and J11-J14 had CAN_H and CAN_L swapped against RobStride. Both are in A2 and the first A3; fixed in `nerv.loon`.
  5. Mechanical/placement fixes: moved `F1` to `(42.93, 24.00)` mm (> 1.0 mm gap to `J1`), labeled `J6` `"TC2030 SWD (front)"` on `F.Cu`, confirmed `J4` outward orientation & low-profile back-side height (~2.9 mm).
  6. Added `klik` v0.1 HAT parallel stacking header `J7` (`Samtec ESW-104-12-x-D`, 2×4 2.54 mm THT vertical female, Pin 1 = `(73.50, 9.00)` mm, 1.00 mm drill / 1.45 mm pad) wired 1:1 with `J5` (`GND`, `STOP_NC`, `BTN_PWR`, `+5V`, `I2C_SDA`, `I2C_SCL`, `PANEL_INT`, `ARM_STAT`), NC fail-safe inverter (`Q7` `2N7002` + `R90` `100k` → `STOP_PRE`), hardware-direct `ARM_STAT` bypass (`U4` Pin 3 `STOP_QN` via `R68` `330 Ω`), and silkscreen bench-shunt legend (`SHUNT 1-2 / RUN w/o klik`).

---

**2026-12-17: schematic v1 written.** `nerv.loon` → `nerv.kicad_sch` via `./build.sh`: 351 parts, ERC 0 errors, 4 benign warnings (strapped flash and IMU pins, unused STOP_QN). Values from VALUES.md, locked with Cam. No layout yet.

## Changes from SCHEMATIC_PLAN.md
- **Input hot-swap:** TPS48111 (same part as the ports, already in the lib), not LM5069.
- **Always-on rail:** dropped TPS7A16. The LM5164 → TLV62569 chain stays up whenever 48 V or USB is present (~50 µA quiescent).
- **5 V OR:** two Schottkys (buck vs USB VBUS), not LM66100.
- **CAN:** MCP2562FD transceivers (v0.3's verified symbol), not TCAN1044V.
- **Black box:** W25Q128JV, 16 MB. A 64 MB part needs a new symbol.
- **Status LEDs:** 4 single LEDs on MCU pins. All new MCU roles reuse v0.3 GPIO/ADC pins; FDCAN, RMII, USB, I2C and SPI1 pins are unchanged from v0.3 (DS13313-checked).

## Verified 2026-12-17: port topology against the TPS48111 datasheet (SLUSEE5E)
- **Bug fixed.** v1 put the MCU's second-path cut on FET A, driven from the G pin, and the eFuse on FET B. But in a back-to-back pair only FET A (drain toward the bus) can block forward current, because B's body diode conducts. So an eFuse trip would not have cut the port.
- **Now:** both FETs are on PU/PD, which is TI's back-to-back drive (§9.1). FET A cuts forward current, FET B blocks backfeed from a live chain. G is unused (INP_G = GND); the datasheet calls it a pre-charge driver with only 100 µA source.
- **The second path is now the whole bus, not per port.** The MCU's BUS_CUT (via Q10) and the STOP latch (via D9) both pull the input hot-swap EN low. A port whose FETs fail short is still cut, but every port goes down with it. **Cam OK'd the whole-bus cut (2026-12-17).** This differs from SPEC's "per-port" second path.
- **STOP fix.** STOP now also cuts the bus, so a shorted port FET can't defeat it.
- **EN/UVLO threshold is 1.18 V rising, 1.11 V falling** (SLUSEE5E electrical characteristics). The earlier 1.0 V reading was wrong: 470k / 16.2k gave 35.4 V on, not 30 V. The input divider is now 470k / 20.0k: 28.9 V on, 27.2 V off (2026-12-22, agreed with hart, whose UV cutoff is 30.4 V). R21 = 5.36k starts the logic buck at 29.5 V and stops it at 27.5 V typical. Port ENs (3.0 V from the MCU, ~0.35 V when STOP pulls them through a BAT54) clear the threshold both ways.
- Frees 4 MCU pins (the old per-port CUT pins).

## Boost calculated 2026-12-17 (LM5122, SNVS954H §8.2.2)
Design point: VIN(min) 30 V, 54 V out, 95 W. The full working is in the nerv.loon comment block.

| Part | Value |
|---|---|
| fSW | 250 kHz (RT 36k) |
| L | 47 µH, Isat ≥ 6 A |
| RS | 12 mΩ (5.9 A peak limit) |
| RSLOPE | 100k (K = 1) |
| RCOMP / CCOMP / CHF | 13.3k / 10 nF / 220 pF (5 kHz crossover, RHP zero at 32 kHz; revised for the all-ceramic output) |
| Output caps | 9 × 2.2 µF 100 V ceramic, ~0.35 V ripple (revised; was 6 × 2.2 µF + a 47 µF hybrid) |
| Soft start | 4 ms |

- **Added:** an external bootstrap diode (BAS316), the RS sense filter (100 Ω / 100 pF) and the VIN RC filter (3.3 Ω / 470 nF). The datasheet lists all three.
- **Open:**
  - The inductor MPN and its Isat.
  - BAS316 leakage when hot.
  - Bench step-load test of the loop. The calculation uses the datasheet's simplified single-pole model.

## Open: verify before layout
- **TPS48111 thresholds.** EN/UVLO and VOS_SET reference (SLUSEE5E).
- **LM74700 65 V abs max** vs the SMBJ58A clamp (93.6 V).
- **Parts picked 2026-12-17:**
  - **Fuse:** Littelfuse 0456040.DR, 40 A, 72 V DC, 600 A at 60 V DC, with its datasheet land. It's *very fast-acting*, not slow-blow; fine, because the hot-swap limits inrush and 50 A peaks are only 125% of rating.
  - **Buttons:** Panasonic EVQ-P7A01P side-push (KiCad land).
  - **LEDs:** Kingbright APA1606 right-angle (KiCad land; colour suffixes OPEN).
  - **RJ45:** Bel 0826-1X1T-HS-F (4PPoE 100 W). The symbol and land come from Bel drawing 08261X1THS-F rev A (schematic p.2, footprint p.4).
    - PHY TX goes on TRD1 (RJ 1/2) and RX on TRD2 (RJ 3/6). The PoE positive is on VC1/VC3; the switched negative is on VC2 (ch1) and VC4 (ch2).
    - **Re-check before fab:** the VC-to-pair order, and the pin x positions, which I inferred from the 0.080 pitch and the stagger.
- **Still placeholders:**
  - **ELRS RP1 land:** no vendor drawing exists; measure a module.
- **Footprints:** XT30 signal offsets (meter-check, shared with torc); XT90 signal-hole offsets.
- **Power button:** no 10 s hard cut any more; holding it 3 s sits the robot down and switches the motors off (`FIRMWARE.md`, *proposed*).
- **Before the robot walks without the overhead support** (coordinator 2026-12-22):
  - A press of the power button while running must do nothing: circuit drawn (`Q57`), **not signed by audit, not tested.**
  - The brake board must read every port's output, the waist included, and nerv must refuse to arm if one has voltage while off.
  - A dead `U1` lets the pack current run through `Q1`'s body diode (about 20 W at 30 A) and nobody notices: needs a detector or a part that limits it.
  - `J1`'s CAN lines need a fuse or limit against pack voltage: open with hart.
- **No OV cut-off on the input.** TVS + INA228 alert only.
- **Coverage gap:** `netcheck.py` reads literal `part`/`r`/`c` forms only. The function-generated port, CAN and LED blocks were spot-checked against the KiCad netlist by hand.

## 3D models (2026-12-17)
- **Source:** XT30PW(2+2)-M (LCSC C19268030), XT90PW(2+2)-M (C3040694) and Bel 0826-1X1T-HT-F (C3179450, sibling of our HS-F) come from LCSC/EasyEDA, downloaded with Cam's OK. The original OBJ + STEP files are in `nerv.3dshapes/easyeda/`, so the STEPs can go into the shell CAD.
- **Alignment:** `lib/obj2wrl.py` pin-aligns each model to our footprint.
  - XT30: exact (0.00 mm).
  - Bel: all pads matched to within about 1 mm.
- **XT90 land FIXED (2026-12-17), from the Amass spec sheet p.2 (安装孔尺寸示意图).** The EasyEDA model was right and our land was wrong:
  - Signal holes: D1.8 at 0.65 and 4.55 mm from the power row, on the mating-face side (was 4.65/9.40, on the rear side).
  - Hold-downs: two 1.50 × 0.60 slots, 18.90 apart, at 9.40 mm (was round D1.7 holes at 15.2).
  - Body: 20.8 × 27.6 × 10.2 mm, with the rear wall 3.0 mm behind the power row.
  - The model now pin-aligns to 0.03 mm.
  - Signal map: CAN_L on the 0.65 hole (rear), CAN_H on 4.55, the same rule as the XT30. Agreed with hart 2026-12-22.
  - Still check: which power hole is "+" against a real part. The land keeps the earlier +/- assignment.
- **Back side is low-profile (Cam 2026-12-17):**
  - C7, the 100 µF input bulk can, moved to the top beside F1.
  - C59, the 47 µF hybrid on the boost output, is now 4 more 2.2 µF 100 V ceramics, 9 in all.
  - The boost was re-compensated for the all-ceramic output: RCOMP 13.3k, CCOMP 10 nF, CHF 220 pF. Crossover stays at 5 kHz, ripple about 0.35 V.
  - OPEN: check the MLCC DC-bias curve at 54 V. The calculation assumes 45% of the 2.2 µF remains.
  - J4 (aux I/O, JST GH) and M1 (ELRS RX) now sit on the left edge of the back, between H1 and the L ARM port.
- **Still stand-ins:** the 40 A fuse, the ELRS module (placeholder land) and L3 (no SRP1245A model) are simple boxes or outlines.

## Routing (2026-12-18, first full pass)
- `place/route.sh` runs vcad; `place/finish_route.sh` runs the cleanup (v0.3's tools in `place/tools`, plus `add_pours.py` for the zones vcad drops). The result is `place/nerv_fin.kicad_pcb`.
- **Through vias only:** all 1,291 vias are through vias. This needs a local vcad patch: `stitch_spans` in `router/auto.rs` returns full-stack spans when through-only is set. Without it the router emits blind and micro plane drops. OPEN: send this upstream as a vcad PR.
- **Gotcha:** clear the `*.ckpt` folders before re-routing, or vcad reuses the old result.
- **Router:** 89.5% routed, 7 copper areas synthesized.
- **After cleanup:** 94 unconnected pads (50 on +3V3, then CAN_STBY, SPI, +5V, HART_CAN, P4_ENM) and 34 clearance errors.
- **Mask and silkscreen:** 22 solder-mask bridges and 59 silkscreen errors.
- NOT fab-ready.

## Head port reworked for the chuk (2026-12-18, Cam: "rework it"; nogn's message, gryp owns the chuk)
- Removed: Bel RJ45 (J2), PoE PSE (TPS23881B1, LM5122 54 V boost, VPSE54 net and its In3 island). In3 is one VBUS48 plane.
- Ethernet is now DP83TC812S-Q1 (U21), RMII Leader (it clocks the H723), T1 leader. MDI per TI Table 9-1. PHY_INT on pin 64 (was PSE_INT).
- Neck J15 = 12-way Molex Nano-Fit, 3 A, off unless the head is seated (2026-12-22). Pin order shared with nogn and gryp; see SPEC.md and VALUES.md.
- New MCU I/O: HEAD_EN on PE7 (pin 37), HEAD_ESTOP on PE9 (pin 39). Not on v0.3's GPIO list; check pin conflicts in firmware.
- OPEN:
  - CLOSED (nogn 2026-12-18): NECK_EN 3.3 V through 1 kΩ gives ~2.97 V at nogn's TPS26631 SHDN (10k/100k there). nogn fitted its split CAN terminator and strapped its PHY as T1 follower; the GH-10 order matches.
  - Whether HEAD_ESTOP should also set the hardware STOP latch. It is MCU-only now, because with no head fitted it would stop the whole body.
  - DLW43MH201XK2L pinout vs the Coilcraft 1812CAN land.
  - GH-10 is 1 A per pin, 2 pins for 48 V.
