# Protection review: hart-bms-hv and hart-bms-lv (2026-12-22)

Every pin of the BQ76952, BQ77216 (HV), BQ7718 (LV) and SFH-1212A fuse (LV), checked in the loon against the maker's datasheet. Paper review only: nothing here has been built, simulated or measured. Not reviewed: the LV charger (BQ25713) beyond its pin numbers.

Sources: TI SLUSE13B and SLUUBY2B (BQ76952), SLUSE36L (BQ77216), SLUSAX1L (BQ7718), TI SLLSF09F (ISO1042), SNVSB38D (UCC12050), SNVSAU4D (LM5164), SLUSC16B (BQ76200), Sony/Dexerials SFH-1212A/1412A (03/08/22), Diodes DS33596 rev 6 (ZXMP10A13F).

**The main FETs are high-side** on both boards: N-channel, drains joined at `FET_MID`, driven above pack voltage by the BQ76952's charge pump. `battery/BMS.md` said low-side; corrected.

## Faults found

| # | board | fault | effect | state |
|---|---|---|---|---|
| 1 | HV | `Q9` (precharge) was N-channel; `PDSG` drives a P-channel FET | output live through `R40` after a trip | fixed in the loon |
| 2 | HV | `U2` (BQ77216) symbol had invented pin numbers, including `VC0`, `CD` and `CT` pins the part doesn't have | no backup overvoltage protection | fixed in the loon |
| 3 | HV | `U2` shared the AFE's 20 Ω cell filters | balance current shifts its readings; TI calibrates it with 1 kΩ | fixed: own 1 kΩ + 100 nF per cell |
| 4 | HV | `U2`'s 6 V output went straight to a pin limited to 5.5 V (AFE) and to the RP2350 | over-voltage on both | fixed: halved by `R74`/`R75` |
| 5 | HV | `U2` can only ask the AFE to open the charge FETs. No fuse or second switch | not independent: a dead or unconfigured AFE, or a shorted charge FET, defeats it | independent latch added in the loon, not simulated. A shorted charge FET: second charge switch designed, not in the loon yet |
| 6 | HV | `U5` (ISO1042) had `TXD` and `RXD` swapped | no CAN | fixed in the loon |
| 7 | HV | `C24` on `REG18` was 220 nF; minimum 1.8 µF | AFE's internal supply out of spec | fixed: 2.2 µF |
| 8 | HV | no diode at `BAT`, and the regulator's current ran through the `BAT` filter | AFE can brown out in a short; weaker gate drive | fixed: `D7`, `D10` |
| 9 | HV | no gate clamps on the main FETs (20 V limit); TI's reference design has them | gate damage if the output collapses in a short | fixed: `D8`, `D9`, 16 V |
| 10 | HV | logic supply: `Q10` drops about 45 V linearly in a SOT-23, and the isolated CAN supply draws from `REG2` (45 mA) | about 2 W at 45 mA; overheats, then CAN and MCU drop out | fixed in the loon, not simulated: LM5164 buck (`U7`) feeds `REGIN` and the CAN part |
| 11 | LV | `F5` (SFH-1212A) fed the pack current through its heater and tied both fuse ends to the heater driver, in the circuit and on the footprint. Found again by kore | the fuse can't carry the current and can't protect | circuit fixed in the loon; pads provisional until the current Dexerials sheet is here. See "The chemical fuse `F5`" |
| 12 | LV | `TAP_B3` reaches the board only through `J2` pin 4, not weld tab `TP_B3` | with weld tabs and no `J2` harness, the backup overvoltage chip has no supply | open, LV rework |
| 13 | LV | firmware writes only the cell count and `FET_ENABLE` | overcurrent, undervoltage, temperature, watchdog, `CFETOFF`/`DFETOFF` and AFE fuse output all off; short-circuit trip at its factory 10 mV (5 A) | partly fixed in the library: cell overvoltage, charge temperature, watchdog, and now overcurrent, undervoltage and short circuit (below). Those three stay on the do-not-order list until they pass on hardware. Overtemperature while discharging is in #89. Still open: `CFETOFF`/`DFETOFF`, AFE fuse output |
| 14 | LV | firmware sends `FET_ENABLE`, which toggles | an MCU restart without an AFE restart switches normal FET control off | fixed in the library, tested against a simulated chip |
| 15 | LV | `DESIGN.md` gives `OCD1` a 1 s delay; its maximum is about 0.43 s | 1 s tier must use `OCD3` | fixed in the doc and the library |
| 16 | LV | no gate clamps; FET limit 20 V, worst case about 24 V if the output collapses | gate stress in a short | open, LV rework |
| 17 | HV | `S3` (unplug sense) must be pulled to P− by the robot plug. nerv's connector doesn't do this | hart stays off, which is the safe side, but the pair won't work | decided: `S3` and `S4` are joined to P− inside the robot-side AS150U plug, no wire to nerv |
| 18 | HV | `S3` went straight to the AFE and RP2350. If the P− contact opens before `S3`, that pin rises to pack voltage | both chips damaged | fixed in the loon: `R98` and `D24`, later `Q23` |
| 19 | LV | firmware leaves the AFE's cell overvoltage at its factory 4.35 V, above the backup's 4.30 V | a high cell blows the fuse for good before the AFE stops charging | fixed in the library: 4.20 V, read back |
| 20 | LV | firmware starts the charger in `init`, before reading any cell or temperature, and has no check for a deeply discharged cell | can charge a cold, hot or damaged cell | fixed in the library |
| 21 | LV | no fuse in the pack on `PACK_CHG`. If `Q6` alone fails shorted, the pack feeds back through `Q7`'s and `Q3`'s body diodes to the connector | up to about 150 A (by hand, resistances partly assumed) into a short on that line, with only the 10 A `F1` in the way | approved, LV rework: fuse at the pack end (below). Not in the loon yet |
| 22 | LV | `D2` was SMBJ24A, clamping at 38.9 V; the charger's input limit is 30 V | charger damage in a surge | improved in the loon: SMBJ20A, 32.4 V at full surge, still above 30 V. Board and BOM not updated |
| 23 | LV | below 9.2 V the BQ25713 charges by itself at 128 mA for 30 min after power-up (`AUTO_WAKEUP_EN`, on from the factory), without any cell or temperature check | normally blocked, because the pack's FETs stay off until firmware turns them on. If the MCU dies with them on, it reaches the cells | fixed in the library: the watchdog opens both FETs 5 s after the firmware dies, and the bit is cleared |
| 24 | LV | charger's sense resistor `R50` sat on the system side of `Q7`, so the chip took its own output for the battery voltage | could leave precharge early on an empty pack and lose its 384 mA limit | fixed in the loon, TI's order (SLUSD83C figure 10-1): `Q7`, then `R50`, then `VBAT_OUT`. Found by the Loon audit |
| 25 | both | the button's sense line tied `TS2` to the RP2350A. Asleep, the AFE holds `TS2` up through only 4.6 MΩ | 1 µA into the unpowered processor wakes the pack or stops it shutting down; up to 6 V on a pin allowed 3.63 V | fixed in the loon: a diode (`D34` HV, `D16` LV). See "Processor inputs" |
| 26 | LV | `U2`'s land was 2 × 2 mm; the part is 4 × 3 mm | backup overvoltage chip can't be soldered on | fixed in the loon: TI's land, thermal pad on B− |
| 27 | both | RP2350A core supply: no filter on `VREG_AVDD`, 22 µF instead of 4.7 µF at the output, 1 µF instead of 4.7 µF at the input, unmarked coil | processor may be unstable | fixed in the loon from the RP2350 datasheet, 6.3.8. Layout has to follow its figure 26 |
| 28 | both | pull-downs too weak for the RP2350 A2 (erratum E9) | "latched", "tripped" or "unplugged" could stay on after the cause has gone | fixed in the loon. See "Processor inputs" |
| 29 | LV | `Q7` (SOT-23) drops the difference between 9.2 V and the pack while an empty pack charges | 0.82 W at 6.0 V and 256 mA, 1.04 W with tolerances: too hot | fixed: a bigger FET in the loon, and firmware that sets the charger just above a low pack (#124). See "`Q7`'s heat" |
| 30 | LV | with fault 24 fixed, the charger's `SRN` and `SRP` pins (−0.3 V allowed) sit on `VBAT_OUT` with only 10 Ω | a short pulls them to −2.2 to −3.7 V (multisim) | fixed in the loon, passes in simulation from the drawn board (0.0 V lowest). Not measured. Part of fault 31 |
| 31 | LV | a short on the output: about 40 µs before the AFE acts, and `Q1`/`Q2` rated 132 A | 217 to 234 A at 60 mΩ in total (multisim), about 360 A at 35 mΩ (by hand); `Q2` far outside its safe area; `DSG` pin at −0.7 to −0.8 V | fixed in the loon, passes in simulation from the drawn board. **Still blocks an order** until the firmware has the precharge and the faster trip. See "LV: short on the output" |
| 32 | LV | the data line's ESD diode `D9` sits right on the contact | a battery wire touching it burns `D9` | open, to be fixed with the final plug |
| 33 | HV | joining the cells to the board, with a discharge FET of low threshold: the BAS21s' capacitance half opens it for 1 to 3 ms | 1.25 of its limit at 2 pF, 2.36 at 5 pF; the part allows 5 pF (multisim) | fixed in the loon: `R107`, 470 kΩ from `DSG_DRV` to P+. multisim: 0.34 at 5 pF and 60 °C, 0.39 at 7 pF and 60 °C, 0.59 with a weak `Q12`. Simulated, not tested |
| 34 | both | the crystal was not named (HV) or one for 18 pF and up to 120 Ω (LV), with parts chosen for 10 pF and 50 Ω | may start badly | fixed in the loon: ABM8-272-T3, Raspberry Pi's own part |
| 35 | HV | four 100 nF capacitors on the processor's 3.3 V pins, none at the flash; Raspberry Pi uses seven and one | processor may be unstable | fixed in the loon |
| 36 | LV | the charger's minimum system voltage went to the wrong register and was never read back | stayed at the chip's own 9.2 V, unnoticed | fixed in the library (#124) |
| 37 | LV | after cutting off an empty pack, the AFE reconnects by itself at 3.49 V per cell | a cold, aged pack could start and stop the head again and again | fixed in the library (#124): without a charger the pack switches itself off after 1 s |
| 38 | both | the RP2350 wants 3.135 V or more on `VREG_AVDD` and `USB_OTP_VDD`; TI only promises 3.0 V from the AFE's 3.3 V output | outside Raspberry Pi's range in the worst case | fixed in the loon: its own regulator, 3.20 V or more. See "Processor supply" |
| 39 | HV | `vcad route` deleted 102 of 112 `FET_MID` heat vias; KiCad's DRC doesn't show it | most of the main FETs' path to the heat spreader is gone | **open, blocks an order.** `./build.sh fill` now fails on it. Re-route once vcad's fix is merged |
| 40 | HV | a lasting 94 V on the output, from braking with the brake board dead and nerv's `Q1` shorted: about 0.4 W in `R78`, a part for 0.1 W | it burns, most likely open. **Then the discharge side stays off and the robot goes limp** | open: `NEXT_LAYOUT.md`, row 11. By hand (brake's question, audit) |

**Fab hold, both boards.** Every open fault from 24 on blocks an order. HV also has `DO_NOT_ORDER.txt`. The `PACK`/`LD` clamp passed multisim's simulation on both boards (−0.12 V at worst, limit −0.3 V). Max is parked: it still fails plug-in, and motor ripple against its faster filter is open. That doesn't hold up pro.

**The head pack still may not charge (2026-12-22).** The rules below are in the firmware library and pass their tests, but there is no program for the board, and nothing has run on a real chip.

| rule | value |
|---|---|
| stop-charge in the AFE | 4.20 V ±15 mV after 0.25 s, 61 mV under the backup's lowest trip (4.276 V) |
| cell temperature | starts from 5 to 43 °C, stops outside 0 to 45 °C, in the firmware and in the AFE. After a temperature stop at least 5 minutes' pause (rose#156) |
| cell under 2.0 V | no charging until the firmware restarts |
| cell from 2.0 to 3.0 V | 256 mA |
| highest cell at 4.17 V | stops; starts again under 4.10 V |
| charger | 12.45 V (12.448 V in its steps), set and read back before any current |
| before starting | every condition has held for 1 s |
| settings | all 36 read back at start and every 10 s; a wrong one keeps both FETs off |
| firmware dead for 5 s | the AFE opens both FETs. **The head loses power** |
| AFE can't be read | charging stops at once; the FETs stay as they are |

The cell limits are our own choices. Tests: `electronics/hart-bms-lv/firmware/tests/charge_safety.rs`. All 15 rule tests fail on the firmware before this change.

**Fuse at the pack end of `PACK_CHG`: not settled, do not order.** It goes between the lead and everything else on that line, `D2` included. The first choice was Littelfuse 0453004.MR (4 A). It carries enough: 2.88 A continuous at 70 °C (96 % by the curve, less the usual 25 %), against 1.8 A at any pack voltage, because the charger limits its input current. Its breaking rating is the problem: 300 A at 32 V DC, and a 75 V line that says 1,000 A in the 2013 sheet and 10,000 A in the 2021 one.

**Short-circuit currents, new cells at 12.6 V.** The earlier 290 A was too low as a worst case. In the first milliseconds the P50B's AC impedance counts, 6.5 mΩ typical, not the 12.8 mΩ DC figure (both from its public data sheet). By hand, no connector or wiring resistance counted:

| short | resistances, mΩ | total | current |
|---|---|---|---|
| back through the charger, `Q6` shorted | cells 19.5, `F1` 5.6, `F5` 3, `Q1`+`Q2` 1.4, `R50` 10, `Q6` 3.6, `L1` 15 (assumed), `R37` 10, new fuse 16, shunt 2; two diode drops | 86 | 128 A |
| **a cell wire touching `PACK_CHG` inside the pack, and the lead shorted** (two faults) | cells 19.5, new fuse 16 | 35.5 | **355 A** |
| the pack's main output shorted | cells 19.5, `F1` 5.6, `F5` 3, `Q1`+`Q2` 1.4 (corrected: it said 7.2, the old FETs), shunt 2 | 31.5 | **400 A** |

- **The new fuse needs at least 530 A at 12.6 V DC or more** (1.5 times 355 A). No 4 A surface-mount part found reaches that.
- **Working choice: Littelfuse 0885004.DR, 4 A, surface mount.** Its sheet (02/05/18) gives **1,500 A at 125 V DC, 4.2 times 355 A.** 10.86 × 4.78 × 4.78 mm, 15 mΩ, V-0 body, −40 to 85 °C. The curve reads about 96 % at 70 °C, so 2.9 A continuous after the 25 % rule, against 1.8 A. It's slow: 2 minutes at most at 8 A, and at 5 A it has to hold for at least an hour (see the slow fault below). nogn's eFuse is the fast one. A newer sheet (2023) exists and is unread.
- **Slow fault, with nogn's eFuse failed: not survived today.** The 4 A fuse may pass 5 A for an hour or more and 8 A for up to 2 minutes, so everything has to carry 8 A.

  | part | at 8 A | result |
  |---|---|---|
  | board copper | `PACK_CHG` runs in 0.09 mm tracks, good for about 1 A (IPC-2221, 2 oz outer, 20 K) | **fails.** The rework needs at least 1.4 mm on 2 oz outer copper or 2.7 mm on 1 oz (30 K); 3 mm planned |
  | connector signal pin | Amass's XT30(2+2) sheet rates only the power pins (15 A). The bigger XT90(2+2)'s signal pins are rated 3 A | **not shown, probably fails** |
  | lead | 26 AWG: about 8.5 W/m, too hot. 22 AWG: about 3.4 W/m, roughly 40 K | needs 22 AWG or thicker |

  **Agreed: the 3.15 A version of the same fuse.** Its own row in the sheet (02/05/18): **1,500 A at 125 V DC**, 4.2 times 355 A; 19.6 mΩ. It carries 3.15 × 0.96 (curve at 70 °C, read by eye) × 0.75 (usual margin) = 2.27 A, against 1.8 A. It may pass 3.9 A for an hour or more and 6.3 A for up to 2 minutes. Part number 08853.15DR, put together from the sheet's numbering rule (0885, amp code 3.15, D, R).

  nogn (2026-12-22): from its 12 V rail a second fault can draw about 7 A, 8 to 9 A with tolerance; from USB-C, 5 A or more. So the fuse is what limits it.

  **The signal pin isn't relied on.** The XT30(2+2) goes at both ends: nogn has no room for it, and it takes a wrong plug (next section).

- **`F1` and `F5` are both too weak for this.** The 0453010 breaks 300 A at 32 V DC, the SFH-1212A 50 A. What each needs, the choice of parts and three ways out: [`FUSES.md`](../hart-bms-lv/FUSES.md). `F5`'s heater voltage fits, and with one cell at 4.30 V the pack is at 10.3 V or more. HV has no such fuse.
- **Parked 2S pack:** about 273 A by the same sum, so at least 410 A before un-parking.
- **The FETs opening first never counts,** and neither do leads or connectors. All short-circuit figures here use the AC resistance. HV's already did: 610 and 1,200 A.


### The head pack's plug, and what happens with the wrong one

nogn's proposal (2026-12-22): a 10-way Pico-Lock on its board that stays connected, and a short lead to a plug at the pack that people open at every swap. That plug isn't chosen. What a wrong pairing would do, by hand from the parts' data sheets:

| wrong pairing | with today's XT30 family | damage? |
|---|---|---|
| **48 V limb lead into the pack** | **fits: the limb ports, `J12` and the RS motors use the same XT30(2+2), and a plain XT30 shares its two power contacts (not tried)** | **yes.** The clamp there (`D1`, SMBJ15A) burns, the 25 V capacitors are overloaded, and with the charge FET on the current goes into the cells |
| 48 V limb lead into a separate XT30 charge port | fits | **yes.** The charger chip's input is rated 30 V; the clamp there (SMBJ20A) can't hold 48 V and burns |
| head lead into a charger that has an XT30 | fits | **yes above 15 V,** the most nogn's supply input takes for long. A 20 V charger destroys it; a 12.6 V one doesn't |
| charger into the pack's output | fits | **yes from 17 V up,** where `D1` starts to conduct. Below that it goes around the charger chip, and only the AFE's overvoltage cut-off guards the cells |

**So no XT30 of any kind for the head pack, charging included.** The plug has to be keyed, fit none of the robot's 48 V plugs, and carry all of this:

| line | normal | worst that a fuse or trip lets through |
|---|---|---|
| VBAT, GND | 5 A | 10 A for 1 s |
| charge | 1.8 A | 6.3 A for up to 2 min |
| data | – | – |

| candidate | for | against |
|---|---|---|
| **Molex Ultra-Fit, 6 contacts in two rows, gold** (2 VBAT, 2 GND, 1 charge, 1 data). Cable plug 216945-3006 | latched and keyed; made cable to cable; 12 to 14 A at most per contact; 200 matings for gold terminals (25 for tin). 3.50 mm pitch: PC plugs are 4.20 mm, nogn's 48 V plug 3.00 mm | **too big for skul's space as it stands, see the size table below.** Still to read: its figure for 6 loaded contacts, and gold pins for the cable plug |
| Molex Mini-Fit, 6 contacts (same split) | latched; 8 A brass or 7 A bronze per contact with 4 to 6 loaded on 18 AWG (PS-5556-001); 100 matings with gold high-current terminals | **a PC graphics-card plug is the same family with 6 contacts** |
| Amass MR30, 3 contacts | 15 A each, 100 matings, V-0 (Amass sheet) | no contact for the data line; no latch |
| Molex Micro-Fit | small | 30 matings, tin or gold (PS-43650); nogn's 48 V plug is the same family |

**Size of Ultra-Fit, plugged together, cable to cable** (Molex drawings 2169451000-SD and 1722580003):

| | 6 contacts | 8 contacts | skul's space on the mini |
|---|---|---|---|
| width, with the 0.8 mm catches on both sides | 13.1 mm | 16.6 mm | 19.9 mm |
| thickness, with the latch | about 14.4 mm | about 14.4 mm | **11 mm** |
| length of the housings, with the contact locks | 41.7 mm | 41.7 mm | 55 mm, wire bend included |
| straight wire needed behind each half | 12.7 mm | 19.1 mm | |
| **length with both wires** | **67.1 mm** | **79.9 mm** | **55 mm** |

- The width with catches is our sum. The thickness is Molex's figure for the socket in a board header (14.31 and 14.45 mm); measured off the cable drawing, which isn't to scale, it comes out the same. The wire lengths are from a search extract of Molex's application specification.
- **Neither fits, whichever way it's turned.** The thinnest way to lay the 6-way is on its side: 13.1 mm thick, 14.4 mm wide. The 8-way needs at least 14.4 mm.
- **skul's answer (2026-12-22, calculated): neither fits.** The largest space beside the yaw motor is 58 × 18.8 × 12.2 mm, wires' straight parts and first bend included, clearances already taken off. The latch has to be on an 18.8 mm face or at the lower end, reached from below with the base off.
- **Shorter or bent wires don't save the 6-way:** it's 0.9 mm too thick without any wire, and on its side its latch points to where no finger reaches.

**What's left for that space. Order (Coordinator, 2026-12-22):** first another place in the head for the 6-way Ultra-Fit, with longer leads if they're held and can't chafe. Then Nano-Fit. The LCB30 last, and only after asking the Coordinator, because one bad contact takes the head's power away.

| | fits 58 × 18.8 × 12.2 mm? | contacts | against |
|---|---|---|---|
| Molex Nano-Fit, one row of 6, cable to cable (105307 with plug 200277) | width 17.7 mm by RS's listing; thickness and mated length not read | 2 × plus, 2 × minus, charge, data | 7.0 A per contact against 5 A, 50 matings. **Out unless Molex's drawings show that neither half goes into nerv's 48 V plugs `J15` and `J19`** (same family, two rows), also turned round or forced. "Hard to do" isn't enough (Coordinator) |
| Amass LCB30 for plus and minus, plus a small plug for charge and data | 17.1 × 38.4 mm; the plug half alone is 12.2 mm thick with its latch, so nothing to spare; mated thickness, wires and the second plug not checked | one each, 20 A on 14 AWG at 30 K rise (Amass) | no spare. The second plug needs its own place |
| XT30(2+2), skul's suggestion | probably | – | **ruled out:** the 48 V limb leads fit it, and it has no latch |

- **Place found and accepted (Coordinator, 2026-12-22): the 6-way Ultra-Fit lies on top of the pack box, under the dome.** Nano-Fit and LCB30 are off the table unless this fails. It can only be opened with the inside lifted out. Pack lead about 60 mm, head lead about 80 mm, both held by clips that move with the spine (skul, calculated).
- **12.7 mm of straight wire** is Molex's general recommendation, not a hard limit: it may be adjusted for the wire (search extract of 1723230003, document not read). skul has 6 mm on the front half. Until the document is read and a crimped sample holds with that bend, it's open.
- **The rule for any plug:** nothing from the 48 V side fits into the head pack, and nothing from the head pack into the 48 V side.

**A lost spare (any plug with two contacts per pole).** With one minus contact open, charging and the head keep working: the other one carries at most 5 A, less while charging. **Nobody notices.** The total rises by about 5 mΩ out of 65, less than cold cells or ageing add, so the wear measurement can't be relied on for it.
- **nogn's solution (on paper):** the two plus and the two minus wires reach its board on separate pads, each with its own 5 mΩ shunt. One amplifier per pair measures between the two wires. A good pair gives about 0; with one contact gone it's 25 mV at 5 A and 10 mV at 2 A, and the sign shows which one. Checked at each start under at least 1 A, with charging off, because charge current cancels part of the minus current. The head reports it and keeps running until the next service.

**Asked for by nogn: 8 contacts** (2 × plus, 2 × minus, charge, charge ground, data, "plugged in"). **Our proposal, preferred by the Coordinator too: stay at 6,** with 2 × plus, 2 × minus, charge, data. The spare plus and minus stay (Coordinator, 2026-12-22). By hand. nogn agrees (2026-12-22) except where marked open:

- **Charging needs no ground of its own.** Its 1.8 A comes back through the two minus contacts, against the direction of the head's own current, so they carry less, not more.
  - Worst case on one minus contact alone: 6.3 A for up to 2 min or 10 A for 1 s, against 12 to 14 A at most.
  - The ground shifts by about 30 mV at 2 A (some 10 mΩ contact, 4 mΩ lead; both guesses). The data line doesn't notice.
  - With both minus contacts open, only the data line is left as a return: at most 10 mA at 20 V through its 2 × 1 kΩ. A charge ground would only be a third minus.
- **"Plugged in" can come from the data line,** with these rules on nogn's side:
  - No valid data: only pulses of about 20 mA on the charge contact, which also wake an empty pack. Between pulses the line falls below 0.5 V, because the pack wakes on the rising edge only.
  - Full charge only after valid data has arrived without a gap for a while (proposed: 2 s), and back to pulses when it stops (proposed: 1 s).
  - Data proves only the data and minus contacts. So the head also compares the pack's reported charge current with its own, and stops if they differ.
  - **What must not happen:** full charge on an open or half-inserted plug. The latch is what makes it fully inserted; the rules above limit the damage if it isn't.
- **The pause between pulses has to be at least 1.5 s.** Our charge input holds 21.6 µF, all of it straight on the contact. With nogn's 1 µF and 10 kΩ to ground it takes 0.83 s from 20 V to 0.5 V, 1.0 s with 20 % more capacitance. Then 0.5 s below 0.5 V. nogn has taken it over.
- **Who checks the data:** nogn proposes its heartbeat chip (own watchdog, off when blank), with the module's own signal needed as well. Fine with us. It may only listen on the line, so it doesn't upset the plug test.
- **Exception, accepted by the Coordinator (2026-12-22): nogn's charge contact stays live for a moment after an unplug.** The rule is otherwise no live contacts on that half. Why it's accepted: unplugging while charging can't be prevented, and the time and current are limited. Only with all of this:
  - **Fast stop:** when the charge current drops to nearly zero, full charge ends within 10 ms, in hardware or in the heartbeat chip. The 1 s data timeout stays as a second, independent stop. Afterwards only the 20 mA pulses.
    - **Start (Coordinator):** until current is seen, nogn offers at most 0.5 A. Full charge only after that. No current within 1 s: stop.
    - Our charger needs no more than that to start: 21.6 µF fill in about 1 ms at 0.5 A, and the converter starts 150 ms after the voltage arrives (TI). The firmware asks for its first current about 0.3 s after `CHG_OK`, at most 384 mA for the first 3 s (rose#156, simulation only).
    - **An empty pack draws too little to be seen:** 256 mA below the low-cell limit, about 0.1 A at 20 V (by hand), and nogn can't tell anything below 0.1 to 0.2 A from zero. **So nogn may stay at 0.5 A without seeing current** (Coordinator, 2026-12-22), as long as our data is valid, at most 1 s old, and says "low cell, charging". No step to full charge before current is seen. A pack that reports a dead cell gets no charge at all.
    - **Time limits for that (proposed, from estimates, to be set on the bench):** the low cell has to rise 50 mV in the first 15 minutes, or pass the limit, and pass the limit within 60 minutes. Otherwise the pack stops and reports it. 256 mA puts in 64 mAh in 15 minutes and 256 mAh in an hour, about 2 and 9 % of a P28A, 1.3 and 5 % of a P50B, and a cell this empty rises steeply. nogn stops by itself after 65 minutes.
    - It can only act once charge current has flowed. While our charger is still starting there is none, so an unplug in that moment is left to the 1 s timeout. No current within a set time also stops the charge; that time follows from our charger's start, not measured yet.
    - A full pack looks the same as an unplugged one. That's no fault: back to low power, no pulses while valid data arrives, and a new start only when the pack asks for charge again.
  - **Out of reach:** no finger and no flat metal edge gets to the contact. The pack's half is live all the time, so it gets the sockets and nogn's half gets the pins. In the Ultra-Fit each pin sits in its own small opening in the housing; how deep still has to be read.
  - **A short to the neighbours does no damage and can't start a charge,** with up to about 2.9 A (`U19`'s limit, nogn) for up to 1 s, then with the pulses for as long as they run. See the places below.
  - **Bench:** unplug under full charge with a scope on the contact. Then the same with the fast stop disabled, to see the 1 s timeout work alone. Then short the contact to each neighbour.
- **Places, so that charge never sits beside plus** (20 V on nogn's supply input would destroy it):
  - Two rows of 3: top plus, minus, charge; bottom plus, minus, data. Charge touches only minus and data.
  - One row of 6: plus, plus, minus, charge, minus, data. Charge touches only minus.
- **nogn's current limit gets two steps in hardware** (agreed, not drawn): 0.425 to 0.575 A until current was seen, then 2.3 to 2.9 A.
- **From the neck our charge contact gets 11.2 to 12.0 V** once nogn's new diode is in. The firmware sets the charger's input limit to 10.5 V (rose#156). The 11.0 V we once told nogn would act at up to 11.3 V, and the charger would back off for nothing.
- **nogn's side is right:** its 1 kΩ (0.25 W) already sits in front of its clamp.
- **Our `D9` would burn if charge touches data.** It's a small 5 V clamp straight on the contact, in front of `R35`. **To change with the final plug:** `R35` first, then `D9`, so at most about 15 mA flows. `R35` then takes 0.23 W and needs a bigger size than now.
- **Switching a pack off for a swap: today only with the button on the pack's own board,** 3 s, which nobody can reach with the head closed. The LEDs are on that board too and dark in normal use, so dark doesn't mean off. A tap on the button of a pack that's off wakes it.
  - **Agreed with the Coordinator (2026-12-22), not built:** the head tells the pack over the data line to switch off, as a deliberate "battery swap" action, never at a normal shutdown. That needs two-way data on both sides.
  - **The neck's supply has to be cut before the head sends "battery swap"** (from the code and the drawing; agreed with nogn and nerv 2026-12-22, nothing built). With the neck still on:
    - The head runs from the neck, so the pack sees under 100 mA at once and switches off after 1 s, long before the computer is down. "Under 100 mA" only means "computer down" when the head runs on the pack.
    - A pack that's off sends nothing, and without data nogn sends its wake pulses. The first one wakes the pack again. **Second safeguard, nogn's:** after "accepted" no wake pulse and no charging until the neck's voltage has been away.
    - A steady voltage on the charge contact doesn't wake it: the wake circuit only passes a rise.
    - **nerv can cut only the head's port 5** and keeps it off until a person starts it again or the robot is switched off and on (nerv, calculated and from its netlist, not programmed). It measures the voltage behind the port and can report "neck below 10 V": about 0.1 s for its own side, plus about 50 ms per µF on nogn's input.
    - **The head sends "battery swap" only after that report.** Our pack doesn't hear nerv. No report: no command, and the head says so.
    - **Motors off first.** Once the head no longer holds its stop line on "run", nerv cuts the neck motors at once and stops the robot after 60 s. nerv sends "motors off, sit finished" and "a person confirmed the support" as two separate bits.
  - **30 s for the computer to shut down is unmeasured.** The head should close its programs first and send "battery swap" last. nogn measures it on the bench; from 20 s on we talk about a longer time.
  - **Back on:** charge voltage wakes the pack, so connecting the neck is enough, also with the head closed. The button does it while the head is open. **Exception:** after a heat stop, a short or an overcurrent the pack stays off until someone presses the button, and for that the head has to be opened.
  - **After such a stop nogn doesn't charge the pack either** (Coordinator, 2026-12-22). The pack enforces it itself: rose#142, tested only in simulation. nogn sees `stop` with `0x80` set and offers no charge and no wake pulses. When it has forgotten that, after losing power, one try is harmless: the pack answers with the stop and takes nothing.
  - **A stopped pack switches itself off after an hour,** so it doesn't drain (Coordinator, rose#142). The hour starts once the reason is in flash and reads back right. With a low cell it's one minute. A charger changes neither.
  - **The press that wakes it never ends the stop.** The LEDs show the reason for 5 s, and only a press after that counts. Plugging in may wake it but ends nothing. A record that can't be read is a stop with code 6, unknown reason.
  - **A total count of shorts that never resets** goes to the head, which says "check the wiring" from the third on (Coordinator). It only warns. Comes with the new message format.
  - **Three shorts in a row and the pack is done** (Coordinator): stop code 10, five blinks, no button clears it. An hour with the output on starts the count again. Overcurrent and heat don't count.
  - **A misread trip bit** while the FETs are on only pauses charging. It's back about 1 s after the bit reads right again, without anybody touching the pack. If the chip goes on reporting it, the button or a restart of the chip clears it.
  - **Found on the way:** the firmware switched off with `0x000F`, which is DEEPSLEEP. SHUTDOWN is `0x0010` (TI SLUUBY2B). The reset pin, held high at the same time, probably did it anyway. Not tried on a board.
  - **"Off" shown on the pack:** the firmware notes the swap in flash. A tap then wakes only the processor, the FETs stay off, and once the output measures below 1 V all four LEDs blink slowly together for 5 s: off, safe to unplug. Then it goes back to sleep. A 3 s press or charge voltage starts it normally and clears the note.
  - **The plug still counts as live every time** (Coordinator's rule): dark is not proof. At most 12.6 V, recessed sockets on the pack's half, a latch, and `F1` behind it make that acceptable for a trained person.
  - **Button and LEDs (skul, 2026-12-22):** on the top face of the pack box, front half, +y side (x −15 to 0, y 8 to 33, z 127), button sunk so nothing presses it by accident. The final layout has to put them there. Leads about 75 mm on the pack and 95 mm on nogn, not fixed yet.
  - **Firmware dead:** the AFE's own watchdog opens the FETs after 5 s, if the firmware had set it up; not bench-tested. If the head stays on, or the AFE or a FET is broken, unplug it live and take the pack out of use. **On the bench:** unplug under the head's full load, several times, and look at the contacts.
- **If nogn's supply puts up to 26 V on the pack's plus contact (nogn's 12 V converter shorted; by hand, not simulated):**
  - **For a few µs:** no damage expected. `D1` starts to conduct at 16.7 to 18.5 V and takes about 25 A at 24.4 V, the cells take the rest. The charger's pins allow 30 V, `Q14` 30 V, `C17` 25 V.
  - **If it stays:** the pack opens its charge FET after about 0.1 s above 5 A, or 0.25 s with a cell too full. The cells are then protected, but until then hundreds of amps could flow into them and `F1` probably opens. **The plus contact itself stays connected to `D1` and the charger chip.** `D1` overheats, and usually fails short.
  - **So nogn's board has to be back below 15 V within 1 ms by itself: an order condition for nogn** (Coordinator), also with our pack unplugged, asleep or its FETs off.
  - **Exception, accepted by the Coordinator (2026-12-22) but not valid yet:** up to 5 ms and at most 19 V, only if the 48 V source is already cut off and stays off without automatic retry. Otherwise 1 ms stays. It becomes valid once nogn has shown the first two, and holds only with the third:
    1. The source stays off, also when the 48 V goes away and comes back, and also after nogn's ten-returns-an-hour rule.
    2. 18.5 V is the worst case over tolerances, cold and hot included. Above 19 V it goes back to the Coordinator.
    3. `Q15` is tested at every start before 48 V is let in.
  - **48 V away for more than 10 s and back (Coordinator, 2026-12-22):** `Q44` may close onto the fault once more. That isn't an automatic retry if all of this holds in every corner, cold and hot, with the pack's voltage already there:
    - The contact stays under 15 V, with the pack's FETs on and off.
    - The source cuts itself off again each time.
    - At most 5 A flows into the pack, or more for less than 0.1 s. A full pack is at 12.45 V, so under 15 V isn't harmless by itself. The pack's own charge stops stay the backup.
    - At most ten closings an hour, then only the pack's button.
    - Ten in an hour don't heat any part past its limit. nogn or multisim shows that.
  - **`Q15`'s test when 48 V comes back while the head runs on the pack:** the exception needs one of these.
    - Preferred: test it on every return before the switch closes, or while running.
    - Otherwise the 48 V switch stays open until the next head start once the last test is older than 24 hours (a working number, not calculated). The head says why it stays on its pack, and walking stays blocked.
  - **multisim's runs (rose `8d05258`, 2026-12-22), `Q1` and `Q15` both shorted while running, worst corners:**
    - At nogn's contact 18.98 V, over 15 V for 3.8 ms: inside the limits. That needs 0.5 µH left in nogn's `L1` at 100 A; with 0.3 µH it's 19.23 V.
    - **At our own output with our FETs off: 20.9 V,** from the lead's inductance. Our parts there allow it: `C17` 25 V, the charger's pins and `Q13`/`Q14` 30 V, `Q2` and `Q11` 40 V, and `D1` starts to clamp at 16.7 to 18.5 V. The Coordinator has set two limits for this, below.
    - **With our FETs on: up to 99 A into the pack for about 16 µs.** No damage expected. That's 1.6 mC. The AFE's sense pins see 0.20 V on the 2 mΩ shunt, 0.3 V allowed. Nothing trips: the short trip only looks at discharge, and the charge trip (5 A) waits 0.1 s. About 0.16 A²s, against 26 A²s to melt a 10 A fuse of Littelfuse's 451/453 series. The loon names the 456 series; its sheet hasn't been read.
    - 48 V back onto the same fault: 13.99 V, 0.9 A, off again within 11 ms, in all 99 runs.
  - **Two separate limits (Coordinator, 2026-12-22): 19 V at nogn's contact, 21 V at our own output.** Not valid yet. Until all of this is met, 1 ms and 15 V stay:
    1. Our output is above 19 V for at most 50 µs, shown by multisim. Longer goes back to the Coordinator.
    2. Every part on our output allows 25 V or more in that direction, FETs off and switching. List below.
    3. multisim's worst case includes the coldest coil and wire, the lowest inductance, the highest pack voltage, and the longest and shortest cable.
    4. nogn proves 0.5 µH at 100 A with the coil maker's saturation curve. "Typical" isn't enough. **It can't be proven: the maker's figures end far below 100 A (nogn).** nogn proposes a third clamp on its 12 V rail instead, and multisim checks it with the coil down to 0.05 µH.
    5. The conditions above stay, `Q15`'s test included.
  - **nogn's third clamp, one of the three open, `Q1` shorted and `Q15` good (multisim, predicted; nogn, 2026-12-22):** our output reaches 20.67 V with our FETs off and 19.97 V with them on, over 19 V for at most 3.7 µs. Inside our 21 V and 50 µs. At most 24 A into the cells for microseconds.
    - **nogn's contact reaches 21.4 V,** over its 19 V limit for 2.2 µs. No objection from this side; the limit is the Coordinator's.
    - **With our FETs off our own `C17` can keep the contact over 15 V past 0.4 ms.** Harmless for our parts, but "below 15 V within 1 ms" isn't shown for that case. **New run (multisim, by way of nogn, 2026-12-22):** with nogn's board nearly off the contact stays at 15.5 to 17.4 V for more than 1.5 ms, about 3 mJ, nothing feeds it. No objection from this side for any length of time. Whether it's under 15 V within the exception's 5 ms isn't shown yet; longer goes to the Coordinator.
  - **What our output allows, FETs off** (loon, with J3 as drawn; from the sheets, by hand):

    | Part | Allowed upwards | Remark |
    |---|---|---|
    | `C17` | **25 V** | the lowest. A rating for continuous voltage |
    | `C52`, `C53` | **25 V** | on `CHG_VSYS`, reached through `Q7`'s body diode |
    | `C55`, `C56`; `C54` between them | **25 V** | behind `Q13`/`Q14` and 10 Ω |
    | charger `U5`: SRN, SRP, VSYS | 30 V | absolute maximum; working range 19.2 V |
    | `Q7`, `Q13`, `Q14` | 30 V | gates: `Q7` 25 V; `Q13`/`Q14` 20 V, held to about 13 V by `D24`/`D25` |
    | `Q6`, `D22`, `D23` | 30 V | `Q6` through `CHG_VSYS` |
    | `Q2`, `Q11`; `Q1` behind `Q2`'s body diode | 40 V | from the part's name; its sheet isn't here |
    | `U1`: PACK, LD, DSG | 85 V | PACK and LD through 10 kΩ |
    | `Q12` | 100 V | from the part's name |
    | `D14`, `D15`, `D21` | 250 V | |
    | `J3` XT30PW, later Molex Ultra-Fit | 500 V test voltage; 600 V rated | |
    | `D1` SMBJ15A | is the clamp | starts at 16.7 to 18.5 V, 24.4 V at about 25 A |

    So with the FETs off the lowest is 25 V, exactly the limit asked for.
  - **While the FETs switch: open.** If our FETs happen to open while nogn's fault is pushing 99 A in, the lead's energy ends up in `C17` and `D1`. By hand, with 0.5 µH and about 4 µF left in `C17` under voltage, that could reach about 35 V. That ignores `D1` and how slowly `Q1` opens, so it's too high, but it doesn't show 25 V is kept. multisim has to run it.
  - **If a run breaks one condition, the exception falls:** 1 ms stays, and nogn brings the Coordinator the smallest part that does it.
  - **Why the exception is harmless here:** the 1 ms limit is there because a supply that keeps feeding overheats `D1`. nogn's case (`Q1` and `Q15` both shorted) peaks at 18.5 V and stays above 15 V for 1.4 ms at a 0.3 W load (multisim). That is well under 1 mJ per 10 µF; `D1` takes about 0.6 J in 1 ms. `C17` (25 V), the charger's pins and `Q14` (30 V) allow the voltage. With our FETs off, `Q1` keeps it from the cells; with them on, the contact is above 15 V for 9 µs.
- The pack doesn't send data yet, so none of this is tested.

**Message format, agreed with nogn (2026-12-22). The pack's side is in the firmware library, tested in simulation only.**
- **Pack to head,** every 100 ms: 30 bytes, first byte **`0xAA`** (rose#179, merged; before that `0xA9`, rose#165). New: bits 4 to 7 of `state` are a count that goes up only after a fresh full scan by the pack chip, about every second message. nogn stops charging after ten equal counts.
  - **The chip's ALERT pin does nothing.** The scan flag comes from its alarm register, read over I²C. The pin itself is off: we leave its setting (0x92FC) at TI's factory value 0x00, and the alarm output needs 0b10 there. On the board it goes only to `R28` (10 kΩ to +3.3 V) and GPIO4, which the firmware doesn't use for waking or anything else. Sleep is switched off. In shutdown the chip's regulator is off, so the 3.3 V, the processor and `R28` are dead too. By TI's manual (SLUUBY2B) and the netlist, not measured.
  - Byte 26 is `state`, 27 the total count of shorts, 28 the coldest cell in °C (−128: a sensor is broken), 29 the checksum.

  | bit of `state` | meaning |
  |---|---|
  | 0 | asks for charge |
  | 1 | low cell, charging |
  | 2 | battery swap accepted, switching off |
  | 3 | can take over the head now: both FETs closed, no stop, not switching off (rose#165) |
  | 4 to 7 | the count: one up after each fresh full scan (rose#179) |

  Bits 0 and 1 are never set while `stop` has `0x80` or a dead cell is reported.
- **Head to pack,** 4 bytes: `0x5C`, command, counter, the same CRC-8. Command 1 is "battery swap", command 0 cancels it. The head sends only from 5 to 40 ms after a valid frame from the pack has ended, so the two never talk at once. Its 4 bytes take 4.2 ms at 9600 baud, so it starts by 30 ms. Without frames it sends nothing.
- **Each side sees its own bytes on the line and ignores them.**
- **The pack's lost-contact check** (short pulls through 47 kΩ) stays out of that 5 to 40 ms window.
- **The pack acts only on two valid frames with the same command and different counters within 1 s.** Then it sets bit 2, waits until the current has been under 0.1 A for 1 s, or 30 s at most, and switches off. Losing the head's frames after that changes nothing.
- **nogn cuts the charge supply twice at each start, 50 and 100 ms (run on our firmware library with a simulated chip, 2026-12-22):** the current is back 0.3 s after our charger reports its input again, and that report itself comes 50 ms late (TI). `WANTS_CHARGE` stays set, except when a cell is above 4.10 V or outside 5 to 43 °C: a new charge doesn't start there, and the bit goes away until it may.
- **A hung pack can't be told by equal frames for certain:** at a steady current, all bytes may stay the same for 5 s. Proposed: bits 4 to 7 of `state` count up with every frame. Not agreed or written yet.
- **nogn offers charge only with a valid frame no older than 1 s,** `stop` without `0x80`, no dead cell and bit 0 set. Waking a silent pack is the exception.
- **If it does become 8 contacts** and charge touches "plugged in": nogn's charge switch cuts off after about 2 ms, with its 3.15 A fuse behind it (nogn's calculation). Our contact and its ground wire have to carry 3.15 A for longer than that.
- **A second small plug for signals** only if one of these two fails. It makes the space problem worse.

**Fallback if skul can't find the space: Molex Nano-Fit, one row of 6, gold** (105307-1206). 17.7 mm wide by RS's listing, 2.50 mm pitch, latched.
- 7.0 A per contact on 20 AWG with all 6 loaded, 30 °C rise; 50 matings in gold (Molex PS-105300).
- **Molex doesn't allow two contacts to share one load** (its application guide). So one contact each for VBAT and GND at up to 5 A, the unplug contact to GND in the pack's half, and one empty.
- Thickness not found. The two-row version is 10.0 mm by Avnet's listing, and its board half is bigger.

**Ultra-Fit isn't made for sharing either** (Molex's application specification for it, seen in a search result, not read yet). So the current must not depend on it, for any plug here:
- **Each contact has to carry the whole current alone.** Ultra-Fit's can: 12 to 14 A at most, against 5 A. A second VBAT and GND contact is then only a spare, for when the first goes bad. Nano-Fit has no such margin (7.0 A).
- **Decided (coordinator, 2026-12-22): Ultra-Fit.** One contact is counted for the full current, the second is only a spare. With one contact each, a single bad one would lose the pack.
- **Final once Molex's drawing is here.** The current per contact has to hold at the temperature inside the head, not at 25 °C.
- **Our data pin has the same gap.** With GND open, `D9` and a resistor are all that stand between the RP2350 and the head's supply current. Agreed with nogn: 1 kΩ on each side of the plug (`R35`, in the loon).
- Other plugs on our boards: none pairs contacts for a load.

It goes in the loon only once nogn and skul agree.

**One of nogn's two plugs missing (checked from the pack's side, 2026-12-22).** nogn proposes a 10-way (VBAT, GND, data) and a 4-way (charge, GND) at its board, both on the lead to the pack.
- **The charge contact, with charging off:** nothing flows out of the pack. The charger's two upper FETs block it, and its reverse mode is off in hardware (`U5` pin 5 is tied to GND). After a charger is removed, about 20 µF stays charged for a while. **One shorted FET (`Q6`) would put pack voltage on the contact,** limited by the new pack-end fuse.
- **The pack doesn't notice a missing 10-way.** It charges as soon as the charge line has voltage and the cells are fine, so nogn has to block it.
- **nogn's interlock must not look at VBAT.** An empty pack switches its output off, so VBAT is missing exactly when it has to be charged, and it could never be charged again. Use the 10-way's spare contact instead: tied to GND on the lead, pulled up on nogn's board, low means plugged in.
- **Waking an empty or sleeping pack (order agreed with nogn, on paper).** Plug detected: about 20 mA onto the charge contact, before any reply. Data arrives: full charge. Data stops: back to 20 mA.
  - **The pack wakes on the rising edge only.** 20 mA through 1 kΩ is fast enough at 12 to 20 V: the wake FET stays on for 170 ms or more. At 5 V it takes about 250 Ω. For a retry the line has to fall below 0.5 V first.
  - **Lowest cell voltage: 2.0 V.** Below that the pack keeps its FETs off by itself, so the 20 mA can't reach the cells. Firmware in review; the chip's own shutdown is the backup. A pack that is switched off has its charge FET off anyway.
  - **On the bench:** the charger chip starts by itself on the 20 mA and may switch on and off repeatedly. That can't reset the pack, whose chips run from the cells.

| wire | protected by |
|---|---|
| lead, fed from nogn | nogn's eFuse, then nogn's fuse |
| lead, fed back from the pack | the new pack-end fuse |
| inside the pack, after the new fuse | the new fuse for current from nogn; `F1` (10 A) for current from the cells |

**Power coming back (decided by the Coordinator, 2026-12-22; not built).** Whenever the head gets power, for any reason, the neck motors stay off (no torque, no homing) until a fresh command arrives. An old or repeated command doesn't count. The head reads the pack's fault bits first and stays in low power while a heat or sensor bit is set.
- **nerv** cuts the neck motors' 48 V when the head loses power, and keeps it off until its firmware enables it again. In its source, not built or tested.
- **nogn** agrees; its part is software and not written.
- **Still open: the motors must stop when the head goes quiet.** nogn can't guarantee that. It takes a command timeout in the motors and nerv acting on ESTOP.

**After a heat or sensor cut-off the head pack stays off until a person presses its button (Coordinator, 2026-12-22).** Firmware in rose#98, tested against a simulated chip only.
- **Button only, no charger.** In the robot the 48 V feed is always there and nerv can switch it, and the pack can't tell that from a person plugging in a charger.
- The press works with the cells below 50 °C, FETs below 65 °C, chip below 80 °C and both sensors reading sensibly. While hot it only shows the blink code.
- The stop is kept in flash, so a restart of the firmware or the chip doesn't clear it. The head gets the reason for 10 minutes after the restart.

**What the head can count on from the pack (3S1P P50B).** By hand, nothing measured.

| | new, 25 °C | aged, warm | cold and aged |
|---|---|---|---|
| cells | 38 mΩ (12.8 each, DC, half charge) | 60 mΩ (20 each, our allowance) | 180 mΩ (60 each, a guess) |
| fuse, chemical fuse, FETs, shunt, links, lead, connector | 27 mΩ | 27 mΩ | 30 mΩ |
| **total at the connector** | **65 mΩ** | **87 mΩ** | **210 mΩ** |

- **Lowest voltage:** it cuts off when a cell is under 2.985 V for 1 s, so 8.96 V at the cells, about 8.8 V at the connector at 6 A. A dip shorter than 1 s can go lower.
- **Lowest temperature:** the firmware has no cold limit for discharge; the −30 °C cut is only for a missing sensor. Proposed: no high-power mode below 10 °C at the cells until their cold resistance is measured.
- **When the robot may walk, seen from the mini's head pack (P28A; levels by cell voltage, 10 °C and 47 W accepted by the Coordinator 2026-12-22).** While walking, the pack has to be able to take over the whole head at any moment, long enough to sit down and shut down cleanly. nogn proposed 30 % to start and no new step under 20 %. **That's too low:**

  | aged pack, 47 W | 30 % shown (3.35 V at rest, really about 14 %) | 20 % shown (3.23 V, really about 10 %) |
  |---|---|---|
  | 23 °C | about 1 minute until the pack cuts off | about 3 seconds |
  | 10 °C | cuts off at once | cuts off at once |

  - At 23 °C nogn's own clean shutdown starts at 3.32 V, so already above the 20 %.
  - **Percent is the wrong measure:** the display counts evenly by voltage, falls under load and knows nothing of cold or age.
  - **The rule (Coordinator, 2026-12-22).** Per lowest cell, current positive when the pack delivers:
    - **No new step, sit down:** below 3.10 V + (8.3 A − current) × resistance.
    - **Start walking:** above that plus 0.15 V.
    - **Resistance by the coldest cell:** 71 mΩ at 10 °C, 2 mΩ less per °C, 45 mΩ from 23 °C up. If the pack measured more, the measured value counts.
    - **No walking** without a measured value, with one more than 30 % above these, or under 10 °C. The limit at 44 °C is gone since rose#162.

    | coldest cell | no new step, at rest | start walking, at rest |
    |---|---|---|
    | 10 °C | 3.69 V | 3.84 V |
    | 15 °C | 3.61 V | 3.76 V |
    | 20 °C | 3.52 V | 3.67 V |
    | 23 °C and up | 3.47 V | 3.62 V |

  - **Sitting down takes at most 30 s (nerv; 6 to 10 s expected). Planned with 70 s (Coordinator).** The head drops the loads it doesn't need as soon as a sit starts. Seconds from "no new step" until the pack cuts off, aged to 80 % capacity, first 5 s at the old load:

    | load (nogn's worst-case estimates) | resistance | 10 °C | 23 °C |
    |---|---|---|---|
    | 36 W, normal | as in the rule | 848 | 313 |
    | 58 W, the computer's power limit failed | as in the rule | 381 | 141 |
    | 58 W, same | 15 % more, cells 30 mV lower | 217 | 76 |
    | 71 W, nothing dropped | as in the rule | 187 | 88 |
    | 71 W, same | 15 % more, cells 30 mV lower | **15** | **23** |

    - **71 W isn't safe for a whole sit.** With 30 % more resistance than in the rule, 58 W fails too at 10 and 15 °C: the first seconds at 71 W cut the pack off.
  - **Pack test before the first walk (agreed with nogn, nerv and the Coordinator; nothing programmed).** Only on the support with the motors off. nerv cuts the head's neck supply for this test only. The head runs from the pack and moves its load up and down by 2 A four times, 2.5 s each: 8 measurements in about 20 s.
    - nerv switches back on after 40 s at most, or once the head has been silent for 2 s. The latch chip on nogn needs 1 s without supply.
    - The head stays dark, or fewer than 8 measurements: no walking, reason shown, second try only when a person asks.
    - Cells got more than 10 °C warmer: the old value holds until the next stop, then test again. More than 10 °C colder, or the pack's processor restarted: no new step.
    - Not known: whether the computer can hold its load within ±150 mA for a second (nogn's bench row 74).
  - **The neck drops out from one moment to the next (by hand, not simulated): the jump alone doesn't trip the pack.**
    - Undervoltage counts only after 1 s in a row, so a short dip doesn't matter, only the level that stays.
    - Overcurrent needs 10 A for 1 s, 20 A for 0.1 s or 40 A for 30 µs. The jump is 5 A at 47 W, 8 A at 71 W. nogn's capacitors are still at the neck's 12 V, above the pack, so they take no surge.
    - **Only with the pack's output already on.** One that's off or precharging can't take over.
    - **If the charge FET is open** (cells over 45 °C or too full), the current first runs through its body diode, about 0.7 to 1 V less at the plug and up to 8 W in the FET, until the chip closes it. TI has that on from the factory, above 50 mA (about 25 mA real); the manual gives no time, the chip decides every 250 ms. The firmware sets it, reads it back and keeps the FETs off without it (rose#162). A merely full pack doesn't open the FET, only one above 4.20 V a cell.
    - **Bench:** cut the neck under 47 and 71 W, warm and at 10 °C, also with charging blocked, with a scope on the plug.
  - **Not below 10 °C cell temperature,** as for the robot's own pack. The head pack at 0 °C would need about 4.0 V, almost full.
  - **At most 47 W, already while walking.** 71 W, nogn's worst case in 40 W mode, is about 8 A. The pack is made for 5 A.
  - Calculated from Molicel's public curve (0.56 A) and guessed resistances for aged cells (45 mΩ at 23 °C, 71 at 10 °C) with 80 % capacity left. Nothing measured. Assumes the three cells are alike.
  - **Bench:** cell resistance at 10 and 23 °C, on new cells and the oldest we can get, and whether warmer cells really have less of it.
- **Current:** 5 A continuous. The trips are 10 A for 1 s, 20 A for 0.1 s and 40 A for 30 µs. Today's board copper can't carry even the 5 A.

**The yaw motor sits between the two legs of the mini's pack (skul, 2026-12-22, middle guesses, not measured).** Its housing reaches 50 °C in a 25 °C room and 60 °C in a 35 °C room, and warms the cells beside it by 3 to 7 °C.
- **Three sensors:** one on the cell beside the motor in each leg, one on the middle cell. In the loon: `J2` pins 5 to 7, AFE pins 21, 31 and 32. The AFE cuts off on the hottest by itself.
- **In the firmware library (#124):** the head gets the hottest, the coldest counts for the cold limits. A missing or shorted one means no charging and a fault to the head, and the AFE opens the pack after its delay. **No pack goes into a head without all three.**
- **Which room temperatures are allowed:** only skul's table counts, `head/desk/cooling/LAYOUT.md`. **Withdrawn:** the 31 °C and the 24 to 28 °C that stood here.
- **Charging stops at 45 °C,** by the firmware. The chip's own stop is the backup and is at 52 °C since rose#162, which also holds the maker's limit and the sum. With the air there near 40 °C (35 °C room), that leaves almost nothing while the motor works.

**Heat, agreed with skul (2026-12-22).** The power steps by hottest cell are in the same file, from "charging off" at 45 °C to a clean shutdown at 54 °C. At 57 °C we cut off after 20 s. From 54 °C a cell needs about 100 s to 57 °C even with no cooling at all (47 W, 45 mΩ), so the 20 s shutdown fits. That is for normal heat; a failing cell can be faster, and then our cut comes first.

## Pin review

"Off at power-up" and "MCU dead" describe the output. HV has no firmware yet, so "configured" there means what the firmware must set.

| pin(s) | driver type | HV wiring | LV wiring | at power-up | MCU dead |
|---|---|---|---|---|---|
| `CHG` 45 | charge pump, N-channel high-side | `Q1..Q4`, source on `B_FUSED`. Correct | `Q1`, source on `B_PROT`. Correct | off (`FET_EN` = 0 from the factory) | holds its state; AFE protections still act, if enabled |
| `DSG` 43 | charge pump, N-channel high-side; off level is `LD` | `Q5..Q8`, source on `PACK_POS`. Correct | `Q2`, source on `VBAT_OUT`. Correct | off | same |
| `PDSG` 39 | P-channel gate, 7.5–9.7 V below the higher of `LD` and `BAT` | was N-channel; now `Q9` P-channel | unused, floating. Correct | off, `R59` holds it off | off once `DSG` is on, or after a trip |
| `PCHG` 40 | P-channel gate | unused, floating. Correct | same | off | off |
| `CFETOFF` 29 | input, active-high, ignored until configured | from `U2` through a divider | from MCU, no pull resistor | ignored | HV: `U2` still works if configured. LV: pin floats |
| `DFETOFF` 30 | input, active-high, ignored until configured | `S3`, pulled up: unplugged = off. Also turns `PDSG` off | from MCU, no pull resistor | ignored (FETs are off anyway) | HV: unplug still turns the output off if configured |
| `FUSE` 38 | active-high output and sense | unused, floating. Allowed, but see fault 5 | through `R15` and `D6` to `Q8`. Correct, needs `PF_FUSE` set | low | low unless configured |
| `PACK` 42, `LD` 41 | sense, 85 V max | 10 kΩ each to `PACK_POS`. Correct | 10 kΩ each to `VBAT_OUT`. Correct | – | – |
| `BAT` 47, `CP1` 46 | supply, charge pump | diode added | diode already there. Correct | – | – |
| `VC0..VC16` | cell sense | 12S, spares tied to `VC11`, top cell on `VC16`. Correct | 3S, spares tied to `VC2`, top cell on `VC16`. Correct | – | – |
| `SRP` 18, `SRN` 20 | current sense | `SRP` cell side, `SRN` pack side: discharge reads negative. Correct | same. Correct | – | – |
| `RST_SHUT` 33 | input, high for 1 s = shutdown | 4.7 kΩ pull-down. Correct | 4.7 kΩ pull-down. Correct | low | low, stays running |
| `REG18` 24, `REG1` 35, `REG2` 34, `REGIN` 36, `BREG` 37 | supplies | `C24` corrected; `REGIN` and `BREG` tied to the 5 V buck, `REG2` unused | Correct | `REG1` on (`-02` part) | on |
| `TS1..TS3` 21–23 | thermistors, wake | `TH1` moved to `DCHG` (31); `TS3` is the second pack bead only | Correct | – | – |
| BQ77216 (HV) | `COUT` active-high 6 V, not latched | all 24 pins redone | – | low | works without the MCU |
| BQ7718 (LV) | `OUT` active-high 6 V, not latched | – | pins correct; `V3..V5` tied to the top cell. Correct | low | works without the MCU or AFE |
| SFH-1212A (LV) | heater to ground through `Q8` (N-channel, low-side) | not fitted | driver correct, footprint wrong (fault 11) | intact | still fires from the BQ7718 |

## Processor inputs

The first production RP2350 (A2) has a fault, erratum E9: an input that is somewhere between low (0.8 V) and high (2.0 V) pushes out about 120 µA and can hold itself near 2.2 V. Raspberry Pi's cure is 8.2 kΩ or less to ground. A pull-up is not affected. **All boards are designed for A2.** Pins not listed are open, outputs, or flash pins, which don't have the fault.

| board, pin | signal | what drives it | pull | level when low, fault current included |
|---|---|---|---|---|
| both, GPIO0/1 | I²C | AFE, charger: pull low | 4.7 kΩ up | driven |
| both, GPIO4 | `AFE_ALERT` | AFE: pulls low | 10 kΩ up | driven |
| both, GPIO5 | `AFE_RST_SHUT` | our output; matters while the processor starts or is dead | **4.7 kΩ down** (was 10) | 0.56 V |
| both, GPIO25 | `BTN_SENSE` | button through a diode | **100 kΩ up** | 0.71 V at most at −20 °C, 0.76 V while the fault current flows; it stops below 0.8 V |
| HV, GPIO6 | `S3_DFETOFF` | robot plug, to P− through `R98` and `Q23` | 100 kΩ up; **`R98` 3.3 kΩ and `R217` 1 kΩ** (4.7 alone before `D24` became a BAV199) | 0.62 V |
| HV, GPIO7 | `SEC_TRIP_N` | `Q25`, low = backup tripped | **10 kΩ up** | driven |
| HV, GPIO8 | `LAT_SENSE_N` | `Q24`, low = latched | **10 kΩ up** | driven |
| HV, GPIO10 | `TRIP_SENSE_N` | `Q29`, low = own short trip latched | **10 kΩ up** | driven |
| HV, GPIO11 | `DSG_SENSE_N` | `Q35`, low = discharge gates up | **10 kΩ up** | driven |
| HV, GPIO15 | `TRIP_LOW` | `Q36` pulls up, high = `TRIP_N` low | **4.7 kΩ down** | driven; 0.56 V when off |
| HV, GPIO18 | `HB_SEEN` | `U15` through 3.3 kΩ, 5 V side: 2.6 to 3.2 V when high | **4.7 kΩ down** | 0.23 V |
| HV, GPIO17 | `HEARTBEAT` | our output, into two capacitors | none needed | – |
| HV, GPIO27 | `V33_TEST` | our output | **4.7 kΩ down** | 0.56 V |
| HV, GPIO28 | `UNP_TEST` | our output | **4.7 kΩ down** | 0.56 V |
| HV, GPIO29 | `UNP_SENSE` | `Q56`, `Q57` through 22 and 10 kΩ, analogue: digital input off | **10 kΩ up** | 1.35 V at the lowest |
| HV, GPIO12 | `TRIP_RST` | our output, into a capacitor | none needed | – |
| HV, GPIO13/14 | `TRIP_T1_N`, `TRIP_T2_N` | our outputs, self-test, low = on | **4.7 kΩ up each** | driven |
| HV, GPIO9 | `CAN_PWR_EN` | our output | **4.7 kΩ down** (was 100) | 0.56 V |
| HV, GPIO3 | `CAN_RX` | `U5`; undriven while its supply is off | internal pull-up, by firmware | driven when it matters |
| LV, GPIO2/3 | `EXT_SDA_HDQ`, `EXT_SCL` | we only pull low; nogn has 33 kΩ up on each side of its level shifter; open when unplugged | internal pulls off | driven when plugged in; about 0.55 V when nogn pulls low |
| LV, GPIO6/7 | AFE's `CFETOFF`, `DFETOFF` | our outputs; the AFE ignores them today | none. **4.7 kΩ down each before the AFE is set to use them** | – |
| LV, GPIO19/20 | `CHG_OK`, `CHG_PROCHOT` | charger: pulls low | 10 kΩ up | driven |
| LV, GPIO26 | charger's current reading | analogue: firmware keeps the digital input off | none | – |

**Why two of them got a transistor.** The latch and the backup chip can't drive 8.2 kΩ. TI gives `COUT`'s 6 V at 100 µA only; the latch holds itself with about 100 µA. `Q24` and `Q25` are switched by voltage and take nothing. As a bonus the processor can no longer pull the AFE's `CFETOFF` low against the backup chip.

**`TS2` must never be set to measure anything.** While the pack is awake the button's pull-up lifts it to about 2.9 V; as a measuring input it allows about 2.1 V (audit). LV's library sets it to "off" and checks it. HV's firmware has to do the same.

**If "tripped" (`SEC_TRIP_N`) reads wrong:** an open joint at `Q25` or `R104` reads "not tripped". The backup still opens the FETs. The firmware has to compare the pin with what the AFE reports.

**The button (fault 25), from KiCad's netlist.** From `TS2` the only way to the processor is `R45`, then `D34` (HV), or `R22`, then `D16` (LV), and the diode blocks in that direction. So a dead, unpowered or wrongly programmed processor can't pull `TS2` low: it can't wake the pack or stop its shutdown.

| in shutdown | leakage of the diode, at most | `TS2` (wakes at 1.1 V or less) |
|---|---|---|
| 25 °C | 0.01 µA | 4.5 V |
| 60 °C | 0.06 µA | 4.2 V |
| 85 °C | 0.33 µA | 3.0 V |

Scaled from onsemi's 30 µA at 150 °C and 25 V, halving every 10 °C. The 4.6 MΩ is TI's typical figure, with no limits given. `Q9`'s leakage on the LV board adds to this and isn't counted. Not measured.

**If "latched" reads wrong** (HV has no firmware yet; these are rules for it).
- **The reading never switches anything on.** The latch holds both FET banks off by itself, whatever the processor reads or does.
- **Reads "latched" when it isn't** (`Q24` shorted, wire to ground): the firmware keeps the FETs off and shows the latch fault: LED code, and CAN if the robot has power. Safe, and visible.
- **Reads "clear" when it is latched** (`Q24` or its pull-down open): the firmware may command the FETs on, and the latch keeps them off. The AFE then reports "on" while `PACK` stays far below the stack. The firmware must see that within a second, switch off, and show the same fault.
- **At every start** the firmware leaves the FETs off until both readings are clear and stable for 100 ms. It never retries by itself after either fault.

## State after each trip

HV, as redesigned and with the settings below. "Off" on discharge means `DSG` and `PDSG` both off.

| trip | charge FETs | discharge FETs | path from cells to output |
|---|---|---|---|
| short circuit | off | off | none |
| overcurrent, any tier | on | off | none |
| cell undervoltage | on, so it can be recharged | off | none |
| cell overvoltage | off | on, by design | discharge allowed; the AFE turns the charge FETs on if current flows out |
| discharge temperature | on | off | none |
| charge temperature | off | on, by design | discharge allowed |
| FET or chip over-temperature | off | off | none |
| host watchdog (must be enabled) | off | off | none |
| unplugged (`S3`) | on | off | none |
| shutdown or deep sleep | off | off | none |
| backup overvoltage (`U2` and the latch) | off | off, latched | none; **the robot loses power and may fall** |

**HV, an AFE gate pin or its zener shorted to B− (audit, 2026-12-22):** the pull-down current then runs from the pack through `Q11` or `Q12` (collector to base) and `R77` or `R78`. About 50.9 V stand across the resistor: 0.55 W in `R77` (4.7 kΩ), 2.6 W in `R78` (1 kΩ), in an 0603 for 0.1 W. **They burn. By reading the circuit:**
- **Until then** `CHG_DRV` or `DSG_DRV` is held low, so those FETs are off. On the discharge side only while the pack is on its output; without it no current flows there.
- **Burnt open, the likely way:** nothing can switch that bank on any more, and `R38` or `R39` keeps its gates at the source. Off for good, the safe side.
- **Burnt to a short:** the full pack voltage drives a current through `Q11` or `Q12` into the short. That transistor goes next, and what its gates do then isn't clear. Not worked out; the other bank still switches off.
- **The heat itself:** a glowing 0603 at 2.6 W. In the re-route no cell wire, plug or foam on `R78` and `R77`, and 1 mm to other parts. How long they take to burn isn't known.

## Off-state leakage

**Limit (our choice): 0.5 mA** from the cells into a shorted output with the discharge side off, at 25 °C.

| path | worst case | note |
|---|---|---|
| `Q9` + `R40` | 1 µA | datasheet maximum at 100 V, 25 °C |
| `Q9` gate bias | none | gate sits at most about 0.7 V below source (`D7`'s drop); it starts to conduct at 2.0 V |
| `Q5..Q8` | a few µA expected | value to confirm from the Infineon sheet, and hot |
| `R39` 10 MΩ | 5 µA | |
| AFE load-detect current, from `LD` | 172 µA | only while a latched trip waits for the load to be removed |
| **total** | **under 0.2 mA** | under the limit |

`S3` is separate: its 10 kΩ pull-up can put 0.33 mA at 3.3 V on that signal pin when unplugged.

Still to do: run this in the circuit simulator, and measure it on the first board for every trip in the table above.

## Precharge

**Gate limit.** `Q9` allows ±20 V; `PDSG` drives 9.7 V at most. At pack plug-in `FET_MID` can step 50 V before the AFE is up, so `D6` clamps at 15 V with `R60` (100 kΩ) in series. The 1 MΩ `R59` draws 10 µA of the driver's 30 µA. In a load dump the TVS clamps the bus at up to 93.6 V; gate to source stays clamped, but that is above the AFE's 85 V pin limit, so the bus must be held lower. nerv has no brake today, so nothing does that yet.

**Reverse current.** `Q9`'s body diode points from `R40` to `FET_MID`, so a charger can feed `FET_MID`. It can't reach the cells: the charge FETs' body diodes point the other way. So with the charge FETs off there is no charging path, and no series diode is needed. The main discharge FETs' body diodes already do the same thing. This fails only if a charge FET shorts (fault 5).

**`R40`, 1.5 kΩ, 3 W, 2512.** A permanent short with `Q9` stuck on is 50.4² / 1500 = 1.7 W, 56 % of rating. The TE 3522 series is 3 W at 70 °C with a 155 °C limit. Assuming the usual straight-line derating, it is good for 2.5 W at 85 °C, so 1.7 W is 69 %. The maker's own curve still has to be checked. 1.7 W in a 2512 also runs hot, so keep plastic and cells clear of it. Its neighbours in the pack are not checked yet.

**Time.** τ = 1.5 kΩ × C. Exit is within 2.5 V of the pack, which takes 3 τ.

| bus | C | 3 τ |
|---|---|---|
| nerv before its own hot-swap (2.2 + 0.1 + 2.2 µF) | about 5 µF | 22 ms |
| nerv with its hot-swap failed short | about 55 µF | 250 ms |
| one torc direct, no nerv | 107 µF | 480 ms |
| nerv's design ceiling | 1 mF | 4.5 s, longer than the AFE's 2.55 s maximum |

**Rule: close on voltage only.** The AFE's timer is 0 (none) and it closes within 2.5 V of the pack, checked every 250 ms. After 2 s without that, the firmware opens everything, reports it, and stays off until a deliberate start, at least 1 s later. The earlier 500 ms timer would have closed the main FETs into a low bus.

The rule and its tests are in `hart-bms-lv/firmware/src/precharge.rs`: a bus that never rises (0, 6 and 40 V), one that rises slowly (up to 300 µF), one that is too slow, and a planted timer and a precharge that was never switched on (`PDSG_EN`), both of which the test must catch. Simulated only; no HV firmware exists to use it yet.

**It will probably give up with nerv attached.** nerv's 5 V converter starts at about 6 V on the bus. 1.5 kΩ can deliver at most 0.42 W, so if nerv's logic draws more than that the bus stalls low. Raising that converter's start voltage to about 30 V (nerv's `R21`) would fix it.

**What the old timer would have done,** closing into a discharged bus:

| bus | surge (calculated) | short-circuit trip (120 A pro / 200 A max, 30 µs)? |
|---|---|---|
| about 5 µF | up to about 110 A for a few µs | no |
| about 55 µF | up to about 320 A pro, 630 A max; above the trip for about 10 µs | no |
| 1 mF | same peak, above the trip for over 100 µs | yes: turns off at about 30 µs, tries again after 5 s |

The peaks assume 157 / 79 mΩ and 1 µH, and ignore the FETs' turn-on time, which lowers them. Energy into 55 µF is 70 mJ. This looks safe but needs a scope check on the first board.

## Proposed AFE settings (HV), to be agreed with nerv

Both variants now use 0.5 mΩ, so one table covers both. Overcurrent: every pack on a 30 A lead, see "Packs on a 30 A lead" below. The old rows, 60 A for 1 s (pro) and 66 A for 10 s with 100 A for 0.4 s (max), are withdrawn (2026-12-22); max gets its own values with a bigger connector.

| protection | pro | max | register |
|---|---|---|---|
| overcurrent, sustained | 28 A for 5 s | same | `OCD3` (AFE hardware, average of 250 ms) |
| overcurrent, about 0.4 s | 68 A (34 mV) | 104 A (52 mV) | `OCD2`, threshold code 17 / 26, delay code 127 |
| overcurrent, about 100 ms | 80 A (40 mV) | 120 A (60 mV) | `OCD1`, threshold code 20 / 30, delay code 28 |
| short circuit | **160 A (80 mV)**, was 120 A | 200 A (100 mV) | `SCD`, fastest setting; the 15 µs shunt filter is the delay. In simulation, see the short-circuit section |
| undervoltage, 251 ms | 2.53 V/cell (30.4 V) | same | `CUV` code 50, delay code 74 |
| undervoltage recovery | 3.24 V/cell (38.9 V) | same | hysteresis code 14 |
| host watchdog, `CFETOFF` | on | on | all off from the factory |
| `DFETOFF` | **off** from the next layout on, on today's drawing on | same | "Off stays off" below |

**Sustained current against the connector (70 A), for a later max with the AS150U and the withdrawn 66 A for 10 s.** The pack side of the connector, Amass AS150U-F, is rated 70 A on 8 AWG (under 60 °C rise after 4 h) and 140 A for 1 min. Its own wiring table says 80 A, and the board-mount half is rated 80 A; we use the lowest.

| error | size | at 66 A |
|---|---|---|
| shunts, 1 % each, both low | 1.0 % | 0.66 A |
| shunt drift, 100 ppm/K over 60 K (assumed, no part chosen) | 0.6 % | 0.40 A |
| AFE gain, −0.46 / +0.67 % | 0.46 % | 0.30 A |
| AFE non-linearity, ±22.3 LSB of 7.6 µV | 0.17 mV | 0.34 A |
| AFE offset and its drift | 0.02 mV | 0.04 A |
| **highest real trip** | | **67.8 A** |

- **Max:** trips between 64.1 and 67.8 A, under the connector's 70 A and the hot MEGA's 90 A (125 A part, 85 °C).
- **Pro:** set to 60 A, trips at 61.6 A at most. Its 100 A MEGA carries 75 A at 85 °C.
- **Not covered:** a load that keeps dipping below 66 A restarts the 10 s timer, so a pulsing load can average more than 70 A. Firmware has to add a running heat estimate for that.
- **When max's trip opens, the robot loses power and may fall.** The pack sends a CAN warning when the timer starts, at most about 1.5 s after the current crosses 66 A, so nerv has about 8 s to cut the load. nerv has no firmware for this yet.
- **Coming back:** the AFE closes discharge again only when it sees charging current, and nerv's input diode blocks that. It needs a charger, or a reset from our firmware that a person asked for. No automatic retry.

**Where the settings live.** Production: programmed into the AFE's one-time memory at end-of-line test, then read back. It can be written only once, so it waits until the values have been tested. Until then the firmware writes every setting, reads it back, and leaves the FETs off if anything differs.


**Near empty:** `discharge_limit_A` falls, then a warning, then our firmware opens the FETs at 3.0 V at rest in the weakest cell (36 V in an even pack), then the AFE by itself at 2.53 V in any cell for 251 ms, just above the P50B's 2.5 V limit. Times and currents: `battery/BMS.md`, "Limits and warnings for the robot".

## Packs on a 30 A lead: mini only (approved basis, not final)

Approved by the Coordinator on 2026-12-22 for packs whose lead ends in nerv's XT90(2+2). Not final until nerv confirms it can stay inside it. If nerv can't, or a robot needs more than 25 A on average, the connector gets bigger; the trip doesn't go up. **For the mini only.** The full robot draws too much and gets its own power layout and a bigger connector later (Coordinator, 2026-12-22). The mini takes one cell in parallel, so the pro column is the one in use; max is kept for reference.

**Rating.** Amass gives both halves, nerv's XT90PW(2+2)-M and the cable's XT90(2+2)-F, the same figures: 30 A (under 60 °C rise after 4 h; the cable half on 12 AWG), 60 A for 1 min (under 80 °C), 0.40 mΩ, −20 to 120 °C. Another Amass sheet gives 45 A on 10 AWG; we use the lower.

| tier | pro | max | real trip, with tolerance |
|---|---|---|---|
| sustained, `OCD3` | 28 A for 5 s | same | 27.0–29.0 A, 4.9–6.1 s |
| about 0.4 s, `OCD2` | 68 A (34 mV) | 104 A (52 mV) | pro 59–77 A, max 94–114 A |
| about 0.1 s, `OCD1` | 80 A | 120 A | pro 71–89 A |

**Why not the first basis (28 A for 50 s, 60 A for 0.4 s):**
- A 60 A `OCD2` really trips anywhere from 51 to 69 A. Its delay can't exceed 0.425 s, and nerv's breaker takes about 0.48 s, so the pack would drop the robot first.
- 69 A for 52 s is about 15 % more heat (I²t) than 60 A for 1 min.

**Against the rating, by hand (I²t scaling, not measured):**

| case | connector |
|---|---|
| 29.0 A for ever | under 30 A. About 56 °C rise, so good to about 64 °C around it |
| max, nerv's limits all failed: 114 A for 6.1 s | 37 % of the 1 min heat |
| pro, same: 77 A for 6.1 s | 17 % |
| max, same, starting hot from 29 A | about 86 °C rise in total: reaches 120 °C if the air around it is above about 34 °C |

**The last row is open, not accepted.** It needs nerv's firmware limit and its breaker to have both failed. nerv is adding a temperature sensor next to its connector, to lower the current so the contacts stay under 90 °C before any fault. It reads the board, not the contacts, so the offset has to be measured first. At 25 A (42 °C rise, scaled from the rating) that starts to matter above about 48 °C air; at 26 A, about 45 °C. Reading "under 80 °C" as a rise, the 60 A for 1 min rating itself only holds up to about 40 °C.

**Order.** nerv acts first; the pack is the last resort, because **its trip drops the robot**.
- **About 4 A bypasses nerv's breaker** (the head's port and nerv's own logic; nerv, 2026-12-22). The pack and the connector carry that on top of what the breaker sees.
- nerv's breaker opens above about 32 A (36 A at the pack), after 0.69 s typical and 0.44 s at least: nerv is raising it from 0.48 s so that a stumble doesn't trip it. It opens at once at about 80 A (70–90 A), so up to about 94 A at the pack. That trip stays as it is.
- **Max (reference):** the fast tier starts at 94.5 A, so nerv is first, with almost nothing to spare.
- **Pro:** above 59 A the pack can open first. The robot therefore has to hold its total to **55 A** (rose, 2026-12-22): nerv hands each port a share, and the shares add up to 55 A or less. That is firmware only, on nerv, and not written. If it fails, the pack opens and the robot falls. The P50B is rated 60 A with no pulse rating.
- **From 27 A to about 36 A only nerv's firmware is in the way.** nerv reads the total to about ±0.6 A (its estimate) and the pack can trip from 27.0 A, so nerv's limit has to be **26 A**, for at most 4 s above it. That firmware isn't written. If it gets this wrong, the pack opens and the robot falls.

**Average.** A load that dips below 28 A restarts the 5 s timer. So nerv's firmware and ours both have to track a running average of I² over 60 s: nerv limits at 25 A rms, the pack warns at 27 A and opens at 28 A. The pack also warns when the 5 s timer starts, which leaves about 3 s.

**Every pack is fixed at the 30 A setting** (Coordinator, 2026-12-22), until the full's connector is designed. The higher pro and max settings in the table further up are not to be used on a robot. Nothing goes into the AFE's one-time memory, on any part, before it has been bench-tested.

### Discharge protection of the head pack

In the firmware library and tested against a simulated chip only. **On the do-not-order list until it has passed on hardware.** `F1` (10 A) and `F5` stay behind it.

| rule | value |
|---|---|
| overcurrent | 10 A for 1 s (`OCD3`); 20 A for 0.1 s (`OCD2`) |
| short circuit | 40 A (80 mV across 2 mΩ) for 30 µs |
| overcurrent while charging | 5 A for 0.1 s; also stops the charger |
| undervoltage | 2.985 V a cell for 1 s. Back on at 3.49 V, so a resting empty cell doesn't switch the head on and off |
| after an overcurrent | stays off until a charger feeds the pack for 15 s, or someone taps the button |
| after a short circuit | stays off until someone taps the button, and no charging until then |
| cell under 2.8 V for 10 s, no adapter | the pack switches itself off, before its own electronics drain the cell to 2.0 V |

- **Undervoltage and overcurrent no longer block charging.** With the first version of the charging rules, an empty pack could never have been charged again.
- **The button needs one more setting.** The AFE holds an overcurrent until it sees +200 mA of charge, latch or not. That level is now -100 mA, so only the latch holds it, and the button works without a charger.
- Tests: `firmware/tests/discharge_safety.rs`. 13 of 15 fail on the firmware before this change; the other two guard against going too far.
- **To check on the bench:** the latches hold for as long as nobody resets them; the FETs survive 40 A for 30 µs and a dead short; starting up doesn't trip it. nogn estimates a peak of 55 to 140 A into its empty 85 µF, above 40 A for 8 to 21 µs. That happens at every cold start, whether the plug or `Q2` closes the circuit, so the margin is thin. Plugging in with the pack asleep only avoids the spark.
- **For the LV rework:** a precharge FET and resistor on the AFE's `PDSG` pin, so the output comes up gently (about 0.13 A at 100 Ω). The finish rule is below. Slowing the main FET's gate instead would slow the short-circuit turn-off.
- **Too hot, or a broken sensor (#89):** a warning to the head at 52 °C (FETs 70 °C), then the chip cuts off at 57 °C (FETs 80 °C) after 20 s. A missing cell sensor cuts off after 60 s. Simulated chip only.
- **Latch, on the bench:** a short has to stay off for well over 30 s, both with the load still attached and after it is removed. TI's manual doesn't settle it.
- **Blocks un-parking the 2S pack:** its 1 s limit stops at 16.4 A, below its 20 A rating, and the current reading clips there too. Fix: set DA Configuration (0x9303) to 10 mA units and rescale both.

**Precharge finish rule, agreed with nogn.** On paper: not in the loon, the netlist or the firmware.

1. The pack feeds the output through the precharge FET and about 100 Ω. The main FET stays open.
2. **The main FET closes only when the output is within 0.5 V of the pack.** The AFE checks this every 250 ms, so it normally closes within about 0.5 s.
3. **The AFE's own precharge timer is set to 0 (none), read back like every other setting.** When that timer runs out it closes the main FET whatever the output voltage is. If the setting can't be confirmed, both FETs stay off.
4. After 0.75 s without reaching 0.5 V, the firmware opens everything, reports a precharge fault, and stays off until someone taps the button. No automatic retry, and at least 1 s off before any reclose, so nogn's delay can start again from zero.
5. If the firmware is dead, the watchdog opens everything after 5 s. The resistor has to survive that into a dead short (about 1.6 W at 100 Ω).
6. nogn holds its converters off for at least 1.1 s after the rail appears (TPS3760, 1.9 s typical), and draws under 1 mA until then (calculated).

**It must never close into a rail that didn't rise.** Bench test: a shorted output, a 100 Ω load, and firmware stopped during precharge. The main FET must stay open in all three.

### What the robots draw

rose's estimates, 2026-12-22: calculated or scaled from slow-walking recordings, ±30 %, nothing measured. Pack at 36 V, the worst case.

| | mini | full |
|---|---|---|
| highest average (stairs) | 11.5 A | 25.9 A; 34 A at +30 % |
| longest time above 28 A | 0.45 s | 1.05 s |
| highest peak | 64 A for 0.3 s (46 A at 50 V) | 109 A for 0.3 s or more, being redone |
| verdict on the 30 A lead | fits, with the robot's total capped at 55 A | **doesn't fit: bigger connector** |

- **The mini's full stumble needs about 2.3 kW,** and a 55 A cap gives at most that, on a full pack only.
- **The full's requirement, noted only, nothing designed:** 26 A average and 26 A rms over 60 s (34 A at +30 %), 60 A for 1 s, 109 A for 0.3 s (142 A at +30 %). That needs max: 109 A is 55 A a cell, against a 60 A rating. Max's own 120 A tier really trips from 108 A, so it needs another look then.
- **Near empty, undervoltage trips first** (2.53 V a cell, 251 ms), so the limit has to fall with charge and temperature.

**Falling limit for the mini's pack, for peaks up to 1 s.** The current that leaves 2.7 V a cell, capped at 55 A. The 26 A and 25 A rms limits still apply to anything longer.

| cells at rest | pack at rest | new cells, warm | **use this: aged cells, 10 °C or more** | 0 to 10 °C (guess) |
|---|---|---|---|---|
| 4.17 V | 50 V | 55 A, 2,280 W | **55 A, 2,020 W** | 24 A |
| 3.83 V | 46 V | 55 A, 2,060 W | **55 A, 1,800 W** | 19 A |
| 3.67 V | 44 V | 55 A, 1,950 W | **48 A, 1,550 W** | 16 A |
| 3.50 V | 42 V | 55 A, 1,840 W | **40 A, 1,280 W** | 13 A |
| 3.33 V | 40 V | 48 A, 1,570 W | **31 A, 1,010 W** | 11 A |
| 3.17 V | 38 V | 36 A, 1,160 W | **23 A, 750 W** | 8 A |
| 3.00 V | 36 V | 23 A, 740 W | **15 A, 480 W** | 5 A |

- Calculated with 157, 243 and 723 mΩ for the pack (13, 20 and 60 mΩ a cell). The cold figure is a guess and has to be measured. Under 0 °C there is no figure: don't walk on it until there is.
- **At rest, not under load.** At 55 A a new pack drops 8.6 V.
- In service the pack works this out from its own measured resistance and sends it as `discharge_limit_A`. The table is for simulation, and as the fallback.

**Too low to walk (agreed with rose in outline, 2026-12-22).** The mini keeps the single 12S1P pack. It sheds load instead of tripping the pack: arms first (about 470 W of rose's worst case), then the waist, the lighter leg, and the loaded leg last. Whether it may walk depends on the power the pack can give for 1 s, so one rule covers cold and old packs.

| pack can give for 1 s | at rest, new, warm | at rest, aged, 10 °C or more | what the mini does |
|---|---|---|---|
| both reserves for walking (below) | 42.1 V and up | 45.8 V and up | walks |
| less than that, **or under 10 % charge** | 42.1 V | 45.8 V | stops walking and starts to sit down |
| under 750 W | 36.0 V | 38.0 V | must already be sitting, leg motors off |

- 1,300 W is rose's figure (±30 %): walking averages 406 W with 606 W over the worst second, and sitting down takes up to about 500 W.
- **The 10 % floor is ours, for new packs.** They still give 1,300 W when almost empty, where the voltage falls so fast that little is left for sitting down.
- **Do not walk below 10 °C cell temperature.** Provisional and calculated. The pack reports its lowest and highest cell temperature (0x310), and the body enforces it. If that message is missing, it doesn't walk.
- **Product limit: the mini doesn't walk on a pack at 0 to 10 °C.** Even a full one gives only about 790 W. This rests on a guessed 723 mΩ, so cell resistance at 0, 10 and 25 °C is an early bench test (`battery/BMS.md` §9). Under 0 °C there is no figure.
- The pack should send this as `discharge_power_1s_W`, next to `discharge_limit_A`. **Not written yet, there is no HV firmware.** If the message stops, the robot treats it as 0 W and sits.
- **Run time down to the walking limits: an estimate, not measured.** Worked out from the discharge curve on Molicel's public P50B sheet (version 1.1, 0.2C, read from the picture), from full (49.8 V) at rose's average of 406 W. The range covers 30 % more or less power and cells 0.05 V higher or lower.

  | walks down to, at rest | new cells, 13 mΩ | aged cells, 20 mΩ, 80 % capacity |
  |---|---|---|
  | old limits: 38.7 V new, 42.2 V aged | about 25 min | about 16 min |
  | **accepted now: 42.1 and 45.8 V** | **about 20 min (14 to 30)** | **about 9 min (6 to 15)** |
  | after the dip test: 40.6 and 44.4 V | about 23 min | about 12 min |

  Assumes an aged cell has the same curve, only shorter. Not covered: cold cells, standing, getting up. The robot can still stand and sit on what is left.

**Getting up (rose and nerv, 2026-12-22; calculated).** Voltage at rest, with 15 % more pack resistance than guessed and 10 mΩ for lead, FETs and fuse (estimate). A full pack is at 49.8 V.

| the robot needs | cells | 36 V at its input | 35 V, the lowest allowed for now |
|---|---|---|---|
| 1,000 W for 2 s: calm rise, feet side by side | new, room temperature | 41.3 V (28 A) | 40.4 V (29 A) |
|  | aged, 10 °C or more | **44.0 V** (28 A) | 43.3 V (29 A) |
| 750 W for 2 s: rose's simulated rise plus a third. **For comparison, not a rule** | new, room temperature | 40.0 V (21 A) | |
|  | aged, 10 °C or more | 42.1 V (21 A) | |
| 1,470 W for 1 s: rough rise | new, room temperature | 43.8 V (41 A) | 43.0 V (42 A) |
|  | aged, 10 °C or more | 47.8 V (41 A) | 47.2 V (42 A) |

- New cells at 10 °C: use the aged row, there is no figure for them.
- **rose's proposal, not final:** under the first row the robot stays seated. From there on only the calm rise, capped at 1,000 W (54 W of it for the head and nerv, with the head not charging) and 3 s at most. rose has simulated it (rose#177, nothing measured): a rise in 3 s needs at most about 550 W over its worst second, about 19 A at 36 V, so 1,000 W covers it. The rule is now 3 to 5 s; 41.3 and 44.0 V stay until a real rise has been measured. **Until then only under the overhead support** (Coordinator).
- **Use the 36 V column. 35 V is the limit, for two reasons (nerv):**
  - nerv's breaker passes 29 A for ever, but may open from 29.8 A on. The calm rise puts 26.3 A through it at 36 V and 27.0 A at 35 V. The head and nerv's logic don't count.
  - The head needs 34 V at its own plug, 35 V at nerv's, unless its own pack is charged.
- **The rough rise isn't possible yet,** at any voltage: nerv's breaker may open after 0.44 s. nerv needs new port transistors before a longer delay. rose itself is fine with 33 V, and nerv's logic with 30.5 V.
- **At most 14.5 A per leg for 2 s** (nerv's port trips), so both legs have to carry about the same.
- **At most 4 s above 26 A.** Our slow trip can start at 27 A and opens after 4.9 s at the earliest, so a rise that takes longer has to stay under 26 A.
- **Walking needs two reserves (rose; partly guessed, not simulated):** 1,300 W for 0.3 s to catch a stumble, and 1,000 W for 1 s for everything longer. Voltage at rest, with the 15 % and the lead:

  | reserve | lowest input | new, room temperature | aged, 10 °C or more |
  |---|---|---|---|
  | 1,300 W for 0.3 s | 33 V | **40.5 V** (39 A) | **44.4 V** (39 A) |
  | 1,000 W for 1 s | 35 V | 40.4 V (29 A) | 43.3 V (29 A) |

  - **For now 42.1 V new and 45.8 V aged:** 1,300 W with 35 V at the input, until the bench has shown that the head gets through a dip to 33 V: 100 dips each, with a cold, aged head pack (nogn, nerv). **After that 40.6 V new, 44.4 V aged** (the higher row, and 0.1 V for a second stumble, below). Accepted by the Coordinator (2026-12-22), both steps, never below 10 °C. They replace 38.7 and 42.2 V, which let the pack fall to 32.4 V, left out the lead and had no margin.
  - **33 V only for the 0.3 s, and only with a charged head pack,** which walking needs anyway: the head's 48 V switch may open in the dip, and the head then runs from its own pack until nerv's plug is back at up to 37 V. rose and nerv agree for their side. By nogn's calculation the head runs on without a gap; not allowed before that bench test.
  - Both rows use the resistance after about 1 s. The pack sags less in 0.3 s, but there is no figure for our cells. **Bench: resistance after 0.3 s and after 1 s.** If it's 10 % lower after 0.3 s, the lower row decides for aged cells.
  - **After a 1,300 W peak, 5 s without another one** (nerv, until its bench test 22): a second within about 2.7 s may open nerv's breaker. The pack itself has no problem with it, its slow timer starts again below 27 A.
  - **The second catch below doesn't count as protection** until nerv's bench test 22 has passed (Coordinator).
  - **After a stumble (rose, not programmed):** the robot finishes its step and stands still for the rest of the 5 s. If it stumbles again, everything together stays at about 1,030 W, for up to about 1 s. The pack can do that straight after the peak: 29 A for 1.3 s is far from the 4.9 s of the slow trip, and at the limits above the input stays at 36.8 V new and 37.9 V aged. **With the lower limits it needs 40.6 V new instead of 40.5,** or the input falls just below 35 V.
  - One leg may draw rose's 35 A for 0.3 s. nerv's leg port opens at once from 38.9 A on.
- **nerv's breaker limits walking too (nerv, calculated):** more than 29 A through it for at most 0.3 s, until it may wait longer.
- **Our other trips aren't in the way:** 29 to 59 A opens after 4.9 to 6.1 s, undervoltage at 30.4 V. nerv wants a new transistor before it gives its breaker a longer delay.

**Warming the mini's pack before walking.** Calculated from 0 °C surroundings, with about 1.2 kJ/K for the pack (1.2 kg) and 0.75 W/K lost to the frame. The energy comes from the pack.

| | to 10 °C | to 15 °C, for margin |
|---|---|---|
| 40 W heater film | 5.5 min, 3.7 Wh (1.7 %) | **9 min, 5.9 Wh (2.7 %)** |
| 100 W heater film | 2 min, 3.5 Wh (1.6 %) | 3 min, 5.3 Wh (2.5 %) |
| no heater, robot sitting and wasting 340 W in its motors | 11 min, 65 Wh (30 %) | not practical: about 40 min and more than a full charge |

- **So it takes a heater.** The board has no output for one and the pack has no film, so both would be new. 40 W is gentler: at 100 W the cells next to the film get much warmer than the rest.
- Once walking, an aged pack warms itself with about 21 W and loses 7.5 W at 10 K above the frame, so it should stay warm. Standing by needs about 7.5 to 11 W of heating, or 3.5 to 5 % of the pack an hour.
- Cheaper where it works: keep the robot indoors or on its charger, and warm the pack from the wall.

**Temperature of the mini's pack while walking (with rose; limits accepted by the Coordinator until measured, 2026-12-22). By hand, nothing measured.**

- **In the mini's chest the air may reach about 70 °C with an aged pack** (rose, 2026-12-22, rough sum with our worst case of 38 W; 0.31 Ω × I² for other currents). So the forecast of walking time has to follow how fast the hottest cell really warms up, not only the current, and the 5-minute warning has to come for heat as well as for charge. Firmware requirement.
- **Heat at 11 A:** about 18 W new (13 mΩ a cell), 28 W aged (20 mΩ). The cells alone store 0.85 kJ/K, the whole pack 1.0 to 1.2.
- **Cooling hardly helps during a walk:** about 0.2 to 0.3 W/K from the cells to the air (both steps are guesses). Air is the weaker step, so thermal pads don't fix it. The frame can't take the heat: its rail reaches 45 to 60 °C, so the pack stays clear of it, and the 0.75 W/K into the frame, used above, no longer holds.

**The stop is at 50 °C since 2026-12-22 (Coordinator), so take off about a fifth.**

| walking until 55 °C, no cooling counted | new | aged |
|---|---|---|
| start at 30 °C | **19 to 25 min** | **13 to 16 min** |
| start at 45 °C | 8 to 10 min | 5 to 6 min |

**Charge can end the walk sooner.** At today's voltage limits (42.1 and 45.8 V) that's about 20 min new (14 to 30) and **about 9 min aged** (6 to 15), see the run time table above. The shorter of the two counts.

**Rules**
- **Hottest cell at 48 °C (was 55):** the robot finishes the step and sits. No new walk.
- **Start allowed up to 45 °C.** nerv works out the expected walking time from temperature, charge and the pack's age, tells the person, and refuses under 5 minutes. Getting up counts as part of the walk, with its higher current.
- **Warming faster than expected:** stop earlier and report it. Proposed: over 1.5 times what current and measured resistance predict, over 3 minutes.
- **From 60 °C less current, but never under 20 A** while the robot isn't sitting. That still covers sitting down: at 20 A an empty pack gives about 660 W, and sitting needs up to about 500 W (rose), 650 with 30 % on top. It doesn't cover a stumble, so by then only sitting down from standing is allowed.
- **Charging** only below 45 °C, again from 43 °C after at least 5 minutes. So not straight after a walk.
- **A missing or stuck sensor counts as too hot.** Stuck: no change over 3 minutes of walking, or more than 8 K away from the other one (proposed).
- The pack reports its lowest and highest cell temperature every 100 ms (0x310), with a count that changes only after a fresh measurement (`battery/BMS.md`, section 6, proposed). No message or a count that stands still: no walk. There is no HV firmware yet.

**Is 55 °C at the sensor low enough? By hand, yes.**

| on top of 55 °C | |
|---|---|
| sensor and chip | 2 K |
| from the can to the middle of the cell at 11 A | 2 to 6 K (assumes 0.5 to 1 W/mK across the winding, a guess) |
| a peak of 30 A for 5 s | about 1.5 K |
| a hotter cell without a sensor | 5 K, a guess |
| **worst sum** | **about 70 °C** |

- Molicel's public P50B sheet cuts discharge off at 80 °C. Its 60 °C is for the surrounding air.
- **After stopping:** the middle of the cell only gets cooler, the can and the sensor may still rise by 1 to 3 K. Finishing the step and sitting adds under 1 K.

**Not every cell has a sensor: four for 12 cells** (Coordinator, 2026-12-22). Two are on `J2` (pins 14 and 15), two on the new 4-pin plug `J7`, read by the chip's pins 28 and 32. In the Loon and placed, not routed.
- **If a sensor wire touches a cell tab, the protection chip can break.** Its sensor pins take about 2.1 V at most (SLUSE13B), one cell already gives over 3 V, the top one 50 V, and nothing sits in between. It's the same on every sensor of both boards. On `J2` the 50 V tap (pin 13) even sits right next to the first sensor (pin 14); on LV it's pins 4 and 5.
  - What a broken chip does with the FETs can't be predicted. What's left is the backup overvoltage chip, HV's own short-circuit trip, and the main fuse. **Undervoltage, heat and slow overcurrent protection are gone.**
  - The firmware sees it as a dead or implausible sensor or a chip that doesn't answer, and then has nothing safe left to switch with.
  - **To change at the re-route, not drawn:** swap pins so that a B− wire lies between the top tap and the first sensor, and a resistor plus clamp at every sensor pin, if the reading stays good enough. Until then: insulated sensor beads, their wires apart from the tap wires.
- **If the bench test shows that two are enough,** `J7` can stay empty. Both then have to sit at the hottest places, and the resistance check has to work.
- **A sensor that was fitted and goes missing counts as too hot.** To write (firmware): how many are fitted is a setting of the pack.
- **The resistance check:** the same current heats the worst cell most. The firmware compares every cell with the pack's own median at the same temperature. One more than 30 % above it, again in a repeated measurement, means no walk.

**Standing for an hour isn't possible: a full new pack lasts about 28 minutes** (rose, 2026-12-22: 370 W, 8 A; air in the chest 33 to 40 °C, rail 41 to 48 °C; calculated). Starting at 30 °C the pack ends at about 45 °C, starting at 45 °C at about 55 °C.
- **Rule (Coordinator, 2026-12-22):** nerv keeps working out the expected walking time while the robot stands. When it falls under 5 minutes, the robot warns and then sits down. The 55 °C rule applies while standing too.
- A foil towards the rail has to be an insulated film, stuck down all round.
- **The case under rose's flange (2026-12-22, for the drawing, nothing drawn yet):** the lid is flat and 1 mm lower over x 24 to 42, from rail to rail: wall 1.5 mm there instead of 2.5. No screws, display or labels in that strip. That gives 1.5 mm to the flange (z 208.5). The case itself is made for 100 N and 1 mm; a drop test with a dummy pack shows whether the frame keeps the rest away.

**Bench, first of all:** one full discharge at 11 A in the closed case at 30 °C, with an extra sensor in the middle of the pack and one on every cell for that run. Then 5 s at 30 A at the end, and 30 minutes of watching it after the stop.

**Supercapacitors for the missing 0.3 s peak: dropped.** By hand, with Maxwell 2.7 V 100 F cells (12 mΩ, 21 g):

| | 20 in series: 5 F, 0.24 Ω |
|---|---|
| mass, volume | about 420 g and 510 cm³, about 35 % of the 1.2 kg pack |
| price | about $120 to 200 in cells |
| effect | holds the pack to 30 to 43 A in a 2.3 kW stumble, but the bus falls to 32 V from 42 V |
| inrush | needs its own charging circuit: hours through our 1.5 kΩ precharge, about 50 s at 5 A |
| short circuit | adds about 210 A, on the robot's side of the pack's FETs, where the pack can't switch it off |

1 F would be smaller, but with 1 Ω the bus collapses at 42 V, and even with low resistance the pack still peaks at 42 to 70 A.

**Coming back after a trip** takes a deliberate action: a charger, or a reset asked for by a person at the pack. Never an automatic retry, and never over CAN. **Corrected (audit, 2026-12-22): that only holds for overcurrent.** After a short circuit, undervoltage, heat or a watchdog fault the AFE can come back by itself, see "Off stays off".

## HV short circuit: fails as drawn

multisim, 2026-12-22, on 49a372a. Predicted, with FETs built from the datasheet. **The re-route stays on hold** until the turn-off circuit passes from an 85 °C start with margin and one slow FET, and Cam has answered on the lugs. **Nothing below is in the loon.**

| one slow FET | junction (limit 175 °C) | times over the limit curve |
|---|---|---|
| max as drawn, 25 °C | 189 °C | 2.9 |
| max as drawn, 85 °C | 260 °C | 5.8 |
| pro as drawn, 85 °C | 193–214 °C | 1.9–4.2 |
| max with the four changes, 85 °C | 117–166 °C | 0.66–**1.63: still fails** |
| pro with the four changes, 85 °C | 106 °C | 0.55 |

- **Why:** the slow FET turns off last and takes all 748 A. Then the load's inductance pulls P+ below the AFE's ground, so the AFE can't pull the gates down and the FETs stay half on.
- **The four changes, only together** (in the loon since 2026-12-22; `D25` is the freewheel diode, `D26`–`D28` the extra clamps; not placed or routed yet)**:** a strong freewheel diode from P− to P+; `R34`–`R37` 47 → 4.7 Ω; `R78` 4.7 kΩ → 1 kΩ; six SMDJ51A instead of three. The FETs then reach 96–99.6 V of their 100 V.
- **The real board is probably worse than this.** multisim's 664 A at switch-off matches 15 µs alone. The shunt filter (two shunts, 100 Ω per line each, 100 nF across and 100 nF from each side to `B_NEG`: 15 µs) delays the trip further: **about 840 A on max and 530 A on pro** (a small model of ours, 1 µH). Until multisim has run it with the filter, no pass or fail above counts.

**Every short-circuit pass on HV is withdrawn, for the voltage (multisim) and for the load on the transistors (audit), 2026-12-22.** The model had inductance only in `D25`'s own leads (5 nH, some runs 10 or 20). The bar, the FETs, the shunts and the clamps were at 0, so **all FET voltages for shorts on HV in this file are too low,** in every table and run up to now. **The transistors' share of their limit came from the same model, so it's open too, `f35ba09` included.** Wherever this file says an HV short "passes", read "open". The 90 V limit, the layout rules and the 60 / 70 mΩ rules stay as they are, provisional. **The new runs with the whole loop are in: at 20 nH it fails, cold at 70 mΩ and also at 25 °C with 60 mΩ (multisim, 2026-12-22).** Until a changed design has passed and audit has read it: no routing on the power path, nothing powered. See "Loop through `D25`".

**What counts as a pass (Coordinator):** 1,200 A on max and 610 A on pro, 85 °C start, one slow FET, **0.7 of the limit curve or less** (0.8 until 2026-12-22; there was no good reason for HV to go higher than LV), and no FET above 90 V. The latch must win over any stuck AFE output. If max can't pass, it gets a lower limit.

**Result with the filter in (multisim, 2026-12-22, predicted).** 85 °C start, one slow FET, trip 15 % high, 0.3 to 1.0 µH. Its engine hasn't passed its planted-fault test yet, so this approves nothing.

| hard short at the pack | current at turn-off | times over the limit curve | highest voltage | pass (0.8 then, 90 V)? |
|---|---|---|---|---|
| **pro, 2 × 100 V as fitted, 160 A trip, all four changes** | 457–565 A | **0.55–0.67** | **83 V** | **yes** |
| pro, 2 or 4 × 150 V | 455–564 A | 0.65–1.07 (pulsed-current limit, scaling uncertain) | 92–93 V | no |
| max, 4 × 100 V, 200 A trip, filter as drawn | 618–897 A | 0.82–1.16 | 92 V | no |
| max, 4 × 150 V, 10 nF filter | 347–493 A | 0.59–0.90 | 91 V | no |

**Pro stays on two 100 V FETs (Coordinator, 2026-12-22).** The rerun on the frozen engine passes: 0.46–0.67 of the limit curve, at most 83 V and 111 °C, 0.3 to 2 µH. Still predicted, and subject to the engine's planted-fault test. Four FETs hardly help (0.46–0.63), because the slow one takes nearly all the current anyway. The 150 V parts switch faster, which pushes the voltage up. *Open again, see "Every short-circuit pass on HV is withdrawn".*
- **Trip:** 160 A, the AFE's fastest setting, filter as drawn (15 µs).
- **All four changes are needed.** Without the freewheel diode 1.95; without the three extra clamps 98 V; with only the new trip 2.18.
- **Run again with `D25`'s own figures on this netlist (multisim, `b7bcee5`, 2026-12-22).** 85 °C start, slowest FET, trip 15 % high, 0.3 and 1.0 µH loop, 2 to 10 nH in the diode's leads. Predicted only: a pass approves nothing.
  - **Pro passes every case with one `D25`:** 271 to 391 A in the diode, `Q5` at most 136 °C and 78 V. Without lead inductance 416 A and 1.72 V, the upper limit. *Open again, see "Every short-circuit pass on HV is withdrawn".*
  - **Max fails.** One diode: 10 of 12 cases. Two in parallel: passes at 1 µH (89.4 V against a 90 V limit), fails at 0.3 µH, where 900 A flows before the chip turns off. Next to try: the smaller sense filter. It also fails the plug-in run (0.84 against 0.8).
  - **Layout:** keep `D25`'s loop as short as possible. From 2 to 10 nH costs up to 19 °C at `Q5`.
  - **Candidate: ST STPST80H100-Y,** 100 V, 80 A, surface mount (HU3PAK, cooled from the top). Rated 900 A for 10 ms, about 4,000 A²s, so nearly 700 times the pulse. ST's thermal model gives about 12 K of heating.
  - **Its voltage drop at 417 A is about 1.7 V,** from ST's own line (0.47 V + 3 mΩ), which is meant for normal currents, so this is stretched well past the sheet's data. multisim assumed 0.7 V + 3 mΩ, 1.95 V, so the real part should be slightly better. To be run with the real figures and the package's inductance.
  - On max, one would drop about 3.2 V at 900 A; two in parallel about 1.8 V if they share evenly.

**Does the pack stay on while nerv clears a fault?** The AFE's trip level is ±15 % (TI), so pro really trips from 136 A and max from 170 A.

| | peak at the pack | as the AFE sees it | pro's 136 A is above that by |
|---|---|---|---|
| nerv's input breaker, latest start, steady | 94 A | 94 A | 45 % |
| **one limb shorted,** on top of a 64 A stumble | up to 140 A (nerv's model) | 84–96 A by our model | **42 %** |
| same, if the peak were 210 A | 210 A | up to 125 A | 9 % |
| nerv's own bus shorted | 260–523 A (multisim) | 77–105 A from no load; about 103 A from 40 A | 30 % |

- multisim gets 10–16 A for the limb short, against our 84–96 A. We include the 64 A already flowing, which is probably most of the difference; to be confirmed.
- **A short on nerv's own bus doesn't need the 25 %:** nerv's breaker then cuts the whole robot anyway. The limb short does.
- **nerv keeps 1 nF at its sense pin,** so its breaker takes up to 5.4 µs from 94 A (its calculation), 4.3 to 6.9 µs in all (multisim). With 521 A for 6.9 µs on top of 30 to 64 A our AFE reads up to 159 to 184 A, so **the pack may open together with nerv.** At 1 µH (259 A) it stays on. That loses nothing, and the pack's FETs then turn off at most about 521 A, less than the 565 A that passed.
- A minimum pack cable length would lower these peaks. Not decided.

**Max: not solved.** With the filter as drawn it just meets the mark at a short of 840 A or less. Adding resistance is out (Coordinator).
- **Next to simulate: 4 × 100 V FETs, 200 A trip, 10 nF filter (1.5 µs).** By our model the FETs then turn off about 340 A at 1 µH and 480 A at 0.3 µH. A shorted limb reads 123 to 129 A against 170 A, 32 % margin. At a 210 A peak it would trip.
- If that fails, max gets a lower limit. A 160 A trip alone hardly helps, because the current rises too fast (549 instead of 604 A at 1 µH). Two pro halves, each with its own FETs and trip, would each see pro's short.

**FET temperature on the discharge side, pro.** Board under the FETs at 65 °C, 10 K/W from each FET's case into it (a deliberately high guess, which assumes all the heat vias are there), one FET taking 20 % more than its share.

| pack current | how long | 2 × 100 V, as fitted | 4 × 100 V |
|---|---|---|---|
| 28 A | for ever | 71 °C, 0.7 W | 66 °C, 0.4 W |
| 60 A | for ever (nothing allows it) | 94 °C, 3.9 W | 71 °C, 1.7 W |

**With 100 V parts, two look enough.** Four would save about 5 K at the current the pack can really hold, and double the gate charge to about 680 nC, which can slow the turn-off.

**Latch: the stuck output is solved in simulation.** In the loon since 2026-12-22, together with the four changes and `R39` (`R99`–`R101`, `D29` and `D30` are the small parts):
- `Q21`, ZXMP10A13F (P-channel): source on `AFE_DSG`, drain to `R78`, gate through 470 kΩ to `PACK_POS`, 15 V zener gate to source.
- `Q22`, MMBT5401 (PNP): emitter on `AFE_DSG`, collector on `Q21`'s gate, base through 100 kΩ to `AFE_DSG` and through 470 kΩ and a BAS21 to `LAT_N`.
- Both buses are off within about 1 ms with the output stuck at 11 or 13 V, and the turn-off is no slower. If `Q21` fails open the gates stay off; if it fails shorted, today's fault is back (reasoned, not simulated).
- **Still open:** tripping the latch into 560 A gives 2.2 with today's gate resistors; not yet run with the four changes.
- `R39` goes from 10 MΩ to 470 kΩ: at plug-in the FETs are half on for 0.75 ms with `Q21`, and reach 33 °C.

**Charge side stays at 100 V.** It only blocks when the charge FETs are off and P+ is above the pack.

| case | across the charge FETs |
|---|---|
| charger or motor spike, clamp `D1` at its 93.6 V limit, pack at 30.4 V, discharge side on or off (its body diodes conduct this way) | 63 V |
| same, plus the charge current (28 A) being cut in 0.5 µs through 0.3 µH of pack wiring | about 80 V |
| the discharge side opening on a short | none: the current runs through the charge FETs' body diodes |

By hand, under the 90 V limit; multisim gets 57 to 64 V by formula. Below 30.4 V the pack is out of use: at 3 V or less left in it, the first case would pass 90 V. Nothing on today's robot can push current back.

**Plug-in with the pack on.** nerv: head and neck have a seat check; the limb plugs (XT30) and the brake board don't, with about 20 µF assumed behind a limb plug, ramped by the port to about 1 A.

## Max: smaller shunt filter

multisim, predicted, 2026-12-22, on `e6d4abf`: with `C1`–`C3` at 10 nF, max passes its short circuit at 85 °C with one slow FET: 0.65 of the limit curve at 0.3 µH and 0.45 at 1 µH (0.80 allowed), with one `D25`. With 22 nF one case fails. **So max gets 10 nF and one `D25`; pro keeps 100 nF.** *Open again, see "Every short-circuit pass on HV is withdrawn".*
- A shorted limb on top of 64 A reaches 68 % of max's lowest trip. The pack stays on.
- **Max is parked (Coordinator, 2026-12-22)** until the two points below are settled. Pro goes on without it.
- **Not checked:** normal motor ripple against the faster filter.
- **Still fails:** plugging a max pack in, 0.84. multisim is trying a lower `R39`.

## What a person has to check

multisim's blind test (2026-12-22): its tool caught 4 of 10 planted faults, gave up on 1 and missed 5, with no false alarms. **So a pass from it approves nothing.** These are the kinds of fault it missed. No order before every row has two readers, and the last row a meter.

First reader: the hart worker, 2026-12-22. Read from KiCad 10.0.9's netlist of the committed schematic (111 pins, none wrong) against the makers' data sheets. **Second reader: the Loon audit (loon-sot), 2026-12-22**, at 7abf814 plus the two changes in e6d4abf. It agrees with every "right". It didn't have the makers' sheets for the zeners (BZX384, BZT52), MMBT5401/5551, BAS21, BAT54S, ES1D and 1N4148WS, so those rest on one reader. This covers the schematic only. The board file is older and has to be read again after the re-route.

| what | as drawn | checked against | result |
|---|---|---|---|
| **Sense polarity** | `SRP` (`U1.18`) through `R4`/`R57` to the B− side of the shunts, `SRN` (`U1.20`) through `R5`/`R58` to the P− side | TI SLUSE13B table 6-1: charging makes `SRP` positive to `SRN` | right |
| **Sense side** | each shunt has its own pair: `R4` on `SH2_P`, `R5` on `SH2_N`, `R57` on `SH3_P`, `R58` on `SH3_N`. With `R5` on the wrong side every trip level would double | the shunt's pads 1 and 4 carry the current, 2 and 3 sense; pad 2 sits next to pad 1 | right. The footprint waits for an exact shunt part |
| **Gate clamps** | band to the gate: `D8`, `D9`. Band to the source: `D6`, `D29` (P-channel) | KiCad pin 1 = band; 16 V against 20 V allowed and 13 V at most from the AFE | right |
| **Rail clamps** | band to plus: `D1`, `D21`–`D23`, `D26`–`D28`. `D25`: band to P+, anode to P− | one-way parts drawn with KiCad's two-way symbol, so **the schematic doesn't show the direction. Read the silkscreen on the board** | right in the netlist |
| **Pin clamps** | band to the pin: `D11`, `D12`, `D17`, `D18` (one-way TVS since the fix). `D24`: 1 = B−, 2 = +3.3 V, 3 = the pin | KiCad's BAT54S pins | right |
| **AFE outputs** | `DSG` 43 → `Q21` → `R78` → `Q5`–`Q8`. `CHG` 45 → `R77` → `Q1`–`Q4`. `PDSG` 39 → `R60` → `Q9` | SLUSE13B table 6-1 | right |
| **FET direction** | charge FETs: source on B+. Discharge FETs: source on P+. Drains joined | IPT015N10N5; pads 1 gate, 2 source, 3 tab | right |
| **`COUT` divider** | `R74` = `R75` = 22 kΩ: half | `CFETOFF` allows 6 V. TI gives `COUT` at least 6 V, so at least 3 V here, but **no maximum**; 12 V would be too much | right by the "6 V" name; measure it |
| **Latch divider** | `R88` 470 kΩ, `R89` 100 kΩ to `Q24`'s gate: 5.3 V at 30 V, 8.8 V at 50.4 V, 14.5 V at the 82.4 V clamp | 2N7002: 20 V allowed, on from 2.5 V | changed 2026-12-22, second reader still to come |
| **5 V feedback** | `R92` 316 kΩ, `R93` 100 kΩ: 4.99 V | LM5164: 1.2 V reference | right |
| **`PACK`, `LD`, `DSG` pins in a spike** | 10 kΩ and 68 V zeners; for `DSG` 1 kΩ and a 75 V zener | 85 V limit, P+ up to 93.6 V | `PACK`, `LD` right. **`DSG` failed, now fixed:** `D18` is an SMF60A instead of the 75 V zener, see below |
| **`PACK`, `LD`, `DSG` pins with P+ below B−** | 10 kΩ, then clamp diodes `D31`, `D32` from a small bias (`R102`, `D33`, `C74`) | the pins allow −0.3 V. After a short, `D25` lets P+ dip to −2.6 V (multisim, simulated) | `DSG` right (0.0 V). **`PACK` and `LD` failed (−0.57 V for up to 0.1 ms), now fixed in the loon:** about −0.12 V calculated, not simulated yet. See below |
| **Supply feeds** | AFE: `D7`, `R23` 100 Ω. Buck: `D10`, `R90` **4.7 Ω, not kΩ**. Backup chip: `R26` 300 Ω. 5 V → `REGIN` and `BREG` | about 0.25 V lost in `R90` at full load; 85 V limit on the AFE and backup chip against the 82.4 V clamp | right, with only 2.6 V to spare |
| **Unplug line `S3`** | 10 kΩ, then `Q23` (gate on +3.3 V, source on the chips' pin), then `D24` | pack voltage on `S3` when P− opens first | **failed, now fixed** with `Q23`, see below |
| **XT30(2+2), head pack side and robot** | which contact is +, and the CAN_L / CAN_H order | Amass's sheets and photos have no marks; + follows from the shell's shape | **needs a meter on a real mated pair before any order.** The Coordinator will ask Cam once the plugs are here |

### The rows that failed (2026-12-22, fixed in the loon, not simulated or tested)

**`DSG` pin (`U1.43`) in a long spike.** P+ at `D1`'s 93.6 V limit, worst part tolerances, 1 kΩ in `R78`. The pin allows 85 V.

| clamp `D18` | pin, board at 25 °C | pin, board at 85 °C | lowest clamp voltage at −20 °C |
|---|---|---|---|
| BZX384-C75 (before) | 81.3 V | **85.1 V: fails** | 66.8 V |
| **SMF60A (now)** | 73.9 V | 78.3 V | 63.7 V |

- In normal use the pin reaches at most 63.4 V (a full pack plus the driver's 13 V maximum), so the new clamp stays off. At −20 °C that leaves only 0.3 V.
- **Maker: Littelfuse, order number SMF60A.** Its own sheet (SMF series, revised 10/09/14) gives 66.7 to 73.7 V at 1 mA and at most 1 µA at 60 V. It doesn't give the drift with temperature. 0.1 % per °C is Littelfuse's typical figure for its low-voltage SMF parts, assumed here. The old zener's figures are from distributors.
- **If the clamp does conduct a little in the cold, it does no harm.** It conducts only above its own voltage, so it can't pull the pin below about 63 V at −20 °C. With a full pack that still leaves the FETs 12 V of gate drive; they are fully on at 10 V.
  - **Heat:** at 1 mA, the current its voltage is specified at, 0.06 W. That warms it by about 14 °C, which raises its voltage again.
  - **Reading error:** the current returns to B−, ahead of the shunts, so the current reading doesn't see it. That is at most 1 mA missing from the count.
  - **Not known:** how much current the chip's charge pump can give; TI doesn't say. If it is less than the clamp takes, the pin settles at the clamp's voltage, which is the case above.
- **To check on the bench:** `DSG` at −20 °C with a full pack: at least 10 V above the pack, FETs fully on.
- multisim's short-circuit runs reach 66.7 V at most. They don't include a long overvoltage on the bus, which is the case above.
- `D17` on the charge side can stay: that rail is clamped at 82.4 V.

**`PACK` and `LD` below B− after a short.** multisim: −0.57 V for 33 to 102 µs, with the 68 V zeners already conducting. The pins allow −0.3 V.
- **A Schottky diode alone can't do it.** One that stays under 0.3 V at 0.2 mA and −20 °C leaks so much at 85 °C that the reading through 10 kΩ would be off by about 0.4 to 1.4 V (estimate).
- **A diode in series with `LD` is dangerous.** The AFE turns the discharge FETs off by pulling `DSG` down to the level of `LD` (TI SLUSE13B 16.5). If a diode kept `LD` up after P+ collapsed, the FETs could stay on into the short.
- **Now:** `D33` holds a small rail one diode drop above B−, and `D31` and `D32` are one drop below it. The two drops cancel at any temperature. `C74` supplies the current during the dip.

| P+ dips to | pins, −20 to 85 °C | with 50 mV between the diodes |
|---|---|---|
| −2.6 V | −0.11 to −0.14 V | −0.19 V |
| −5 V | −0.18 to −0.23 V | −0.28 V |

- **The FET drive isn't touched.** In normal use both diodes are reverse biased and `LD` still follows P+ through its 10 kΩ.
- **Without the bias it doesn't work:** −0.66 V at −20 °C, −0.47 V at 85 °C, as before the fix. Calculated, with the diode's voltage assumed.
  - **The short itself pulls +3.3 V down:** no difference. `C74` holds the bias for the 0.1 ms (its time constant is 47 ms).
  - **Asleep, +3.3 V off:** the FETs are off too, so there is no short current and no dip.
  - **A short at the moment of waking:** `C74` needs up to 8.5 ms after +3.3 V to charge. multisim: a short after 1 ms fails (−0.45 V for 33 µs), after 10 ms it passes. The reset chip (`U8`, LV `U6`) holds the processor for at least 120 ms, so nothing can switch the FETs on earlier.
- **The bias can't fake a charger or a removed load.** With P+ shorted it lifts the pins by less than 0.1 V. With P+ open it reaches 0.65 V at most (−40 °C): below `LD`'s wake level (0.8 V or more) and far below the 4 V that counts as "load removed". "Charger present" needs more than the pack voltage. `LD`'s own pull-up isn't affected, because the diode blocks that way.
- The bias costs 0.06 mA.
- **Head pack (LV):** it had no clamp on these pins at all, so the same circuit is in its loon (`R56`, `C57`, `D13`–`D15`). **Still open there:** how far its output dips, its `DSG` pin (straight to the gate through 1 kΩ, no `Q21`), and the charger's battery-side pins if it is charging at that moment. Asked of multisim.

**`S3` into +3.3 V.** Before: 4.7 mA at 50.4 V, 9 mA at the 93.6 V limit. The regulator can't take current in, and the sleeping RP2350 uses well under 0.1 mA, so +3.3 V passes the RP2350's 3.63 V limit in about 0.2 ms (multisim's figure, same result). `R98` also ran at 0.22 W, several times what its size takes.
- **Now:** with pack voltage on `S3`, `Q23` turns off. Only its leakage is left: 1 µA at 25 °C, 60 µA at 125 °C (onsemi).
- **Plugged in:** `Q23` needs 2 V at most and gets 3.3 V, so `S3` reads about 0.3 V, as before.
- **Asleep with +3.3 V on:** the same as awake; the gate is held by the rail.
- **Asleep with +3.3 V off (chip shut down):** the gate is tied to the rail, so it isn't floating: 2.5 µF hold it, and `R53` joins it to `Q23`'s source. Leakage through `Q23` flows out through `R53` and lifts the source above the gate, which holds it off more firmly.
- **Unplugged when the board wakes:** nothing pulls `S3_DFETOFF` low, so `R53` lifts it to 3.3 V: "unplugged". The same with pack voltage on `S3`.
- **Plugged in when the board wakes:** `Q23`'s own diode pulls the pin to about 0.6 V first. That leaves 2.7 V on its gate against 2.1 V needed at −20 °C, so it turns on and the pin falls to 0.3 V: "plugged in".
- **If `Q23` fails shorted,** the old problem is back.

## Two safety rules that rest on firmware

| rule | does the hardware enforce it? | what is left |
|---|---|---|
| FETs no earlier than 50 ms after +3.3 V | **Yes, both boards, now.** After power-up the AFE keeps the FETs off until it gets a command, and only the processor can send one. `TLV803R` (HV `U8`, LV `U6`) holds the processor in reset for 120 to 280 ms | nothing in the firmware. LV's library had no such wait; it now has 50 ms as a second lock (#124) |
| the AFE opens the FETs when the firmware dies | **Partly.** Firmware that never got as far as setting up the AFE can't have the FETs on. After that it rests on the AFE's own watchdog, which the firmware has to switch on (5 s). The order below is fixed for both boards. LV's library keeps it; HV has no firmware yet | the bench test below, on each board type |

**Fixed order, both boards (Coordinator, 2026-12-22).** Firmware may only send the command that enables the FETs after these steps, every time it or the AFE starts:
1. All FETs off.
2. Write the watchdog's delay (5 s), its enable bit, and "open the FETs on the watchdog" for the charge and the discharge side.
3. Read all four back. If one is wrong, the FETs stay off.

So firmware that dies either never enabled the FETs or is caught by the watchdog. LV's tests hold each of the four at a wrong value in turn: at the first start, at a restart with the FETs already on, and while running (found within 10 s).

The AFE could keep the watchdog setting in its one-time memory. Nothing gets burnt in before a bench test.

**Bench test, must pass before the first real pack is connected.** Current-limited supply instead of cells, a resistor as load, FETs on:
1. Stop the processor with the debugger. Both FET gates have to be off within 6 s.
2. Again with the processor held in reset, and with the I²C lines cut.
3. **Deliberate fault:** load firmware with the watchdog setting left out. It has to refuse to switch the FETs on.
4. **Deliberate fault:** the same with that check removed too. The FETs then stay on after the processor stops. This shows that test 1 really tests the watchdog.
5. Let the processor run again. Write down whether the output comes back by itself.
6. Power up ten times with a scope on +3.3 V and both gates: at least 50 ms between them, with a program that asks for the FETs at once.

**The AFE may not sleep while the processor runs, both boards.** By factory default it sleeps at low current, measures only every 5 s, and needs up to 1 s for fresh values when the load returns (TI SLUUBY2B, 7.3). LV's library now switches that off and reads it back (draft PR); HV's firmware has to do the same.

## Processor supply

TI promises 3.0 to 3.6 V from the AFE's `REG1`; the RP2350 wants 3.135 to 3.63 V. The AFE's 5 V setting would need a regulator behind it anyway, so each board gets its own: **TPS70933** (LV `U7`, HV `U9`), and `REG1` only switches it on.

| | LV | HV |
|---|---|---|
| fed from | the cells after `D4`, through `R59` 22 Ω and `C60` | the 5 V buck |
| +3.3 V, all of TI's tolerances added (1 %, line 10 mV, load 50 mV) | 3.20 to 3.39 V, also with an empty 6 V pack | 3.20 to 3.39 V |
| heat in it, 16 mA / 50 mA | 0.14 / 0.39 W at 12.6 V, about 10 / 28 K | 0.03 / 0.09 W |
| **extra current, pack shut down** | **0.15 µA** typical | 0.15 µA from the 5 V rail, less from the cells |
| **extra current, AFE awake** | **about 17 µA:** 15 for `R58`, 2 for the regulator | 17 µA from the 5 V rail (`R106`) |

- **TI gives no maximum for the shutdown current,** only 0.15 µA typical at 2.7 V. To be measured.
- **Why LV takes it from the pack and not from the AFE's own 5 V supply:** at a 6 V pack that one sags to about 3.5 V, too low for 3.3 V behind it.
- **LV's `Q10` is gone (2026-12-22, not simulated).** Shorted, it put up to 12.6 V on the AFE's `REGIN` (6 V at most). If the AFE broke down inside, that voltage could reach the processor over the shared lines and kill both at once (audit).
  - `REG1` only switches `U7` on: about 12 µA. The AFE's `BREG` pin gives 2.5 mA or more by itself (SLUSE13B, 7.11), so the diode `D35` from `BREG` to `REGIN` is enough. No wire from the pack leads there any more.
  - **`D35` open or shorted:** open, `REGIN` stays at 0 V, `U7` never comes on and the FETs stay off. But `BREG` then climbs to about 11 V, and TI allows 5.5 V between it and `REGIN`: `U1` may be damaged, so the board has to be replaced. Shorted, all 22 nF of `C12` sit on `BREG`, where TI allows 150 pF. Whether `REGIN` stays under 6 V then isn't shown.
  - **Bench, with `D35` bridged:** `REGIN` under 6 V, cold and warm, with a 6 V and a full pack.
  - It also takes the 12 V away from `U7`'s enable pin (7 V at most).
  - **To check on the bench:** TI only shows this with a transistor. `REGIN` and `REG1` have to come up and stay steady, cold and with a 6 V pack.
  - `C12` is 22 nF; TI allows 15 to 27 nF.
- A second 10 µF sits beside the processor's input capacitor, because the maker's curve for the loss at voltage isn't available.
- Pins from TI's sheet (DRV package): 1 out, 3 ground, 4 enable, 6 in, pad ground. The enable pin pulls itself up, so `R58` and `R106` hold it low while `REG1` is off.

## `Q7`'s heat while an empty pack charges (LV)

`Q7` drops the difference between the charger's system voltage and the pack. Lowest pack that may charge: 6.0 V.

| case | in `Q7` |
|---|---|
| before: system at 9.2 V + 2 %, 256 mA + 20 % | 1.04 W |
| charge current set too high: the charger's own clamp, 384 mA + 15 % | 1.50 W |
| system voltage set to its highest, 16.1 V | 4.6 W |
| **now:** system 0.2 to 0.46 V above the pack, plus 2 %, 384 mA + 15 % | **0.28 W at most** |

**A bigger FET alone doesn't fix it.** The heat has to leave through a 63 × 24 mm board with one face against the cells. Calculated as a plate with one 1 oz plane and a 15 × 10 mm drain area, 8 W/m²K, and the AO4407A's 24 °C/W to its leads:

| in `Q7` | board on average | board under `Q7` | inside `Q7` |
|---|---|---|---|
| 1.04 W | +86 °C | +102 °C | +127 °C |
| **0.28 W** | **+23 °C** | **+27 °C** | **+34 °C** |

So about 89 °C inside `Q7` with 55 °C air in the head (150 °C allowed). The air flow beside the pack is a guess, and the charger's own losses come on top.

- **If the setting is wrong:** the firmware reads it back before any current and every 10 s, and doesn't charge if it doesn't hold.
- **If the firmware itself is wrong:** at 1.5 W the board sensor `TH1`, beside `Q7`, reaches 80 °C and the AFE opens the pack after 20 s, without the processor. At 4.6 W that is too slow, and `Q7` would burn out first.
- **Gate:** 8.5 to 11.5 V below the system voltage; the AO4407A allows 25 V. At a 6 V pack only about 6 V is left, enough for 0.4 A (threshold 3 V at most).
- **Bench:** `Q7`'s and `TH1`'s temperature at 6.0 V, at the normal setting and at 9.2 V.

## LV: short on the output

multisim's run of 76422723, 60 mΩ in total: 217 to 234 A through `Q2`, rated 132 A for a pulse. It takes about 6 kW for 2 µs and reaches its 30 V breakdown. `Q1` carries the same current.

- **Where the time goes:** 30 µs is our own setting, and the sense filter adds a 30 µs time constant. Both were there for the head's inrush. The precharge agreed with nogn removes that reason.
- **What limits the current (our estimates, no maker gives a minimum):** new, warm, full P28A cells 8 mΩ each, fuses 7, FETs 2, shunt 2: about 35 mΩ, so about 360 A today. With P50B cells about 26 mΩ. Copper isn't counted.
- **AFE delay:** TI gives 0.6 µs typical and no maximum at the fastest setting. 3 µs is the cautious case, 8 µs the stress case.
- **Passes in simulation (multisim, `b313d30`, 192 cases, nothing measured).** Worst 0.39 at 35 mΩ and 0.50 at 26 mΩ, with the AFE taking 8 µs. A second short 1 s later gives the same.

  | part | choice |
  |---|---|
  | `Q1`, `Q2` | Infineon BSC007N04LS6, 40 V, on its own land (joined source lead). The CSD18510Q5B failed (up to 1.50) |
  | cell side | two SMDJ15A, `B_PROT` to `B_NEG`: 29 V at most (53 V without) |
  | across the output | a third BSC007N04LS6 as a diode, beside `D1` |
  | `SRP`, `SRN` | a small P-FET in each line, gate on ground, and two BAT54 between the pins, one each way (0.43 V of the 0.5 V allowed) |
  | gate stage | HV's: FMMT593, 1N4148WS, 1 kΩ, 4.7 Ω, 16 V clamp. Third `NEG_CLAMP` diode at `DSG` kept |
  | sense filter, trip | 100 + 100 Ω, 10 nF across, nothing to ground; AFE at its fastest |

- **The head has to say why it was off.** It gets no power during a trip, so it can only read the reason after a person has pressed the button. The pack now keeps it: code 8 for a short, 9 for overcurrent, in the frame's `stop` byte for 10 minutes after the restart. During the trip the pack's own LED blinks three times.
- **A start without the precharge is safe too:** 333 of 333 cases (multisim, `9dde267`), 23 to 85 µF, -20 and 85 °C. 202 A at most and 0.23 of the safe area, 0.42 when closing onto a dead short with a slow gate. The AFE will usually trip on such a start: a false trip, no damage.
- **In the loon now:** `Q1`, `Q2`, `Q11` (the diode), `D17`/`D18`, `R18`, `D19`, `Q12`, `R60`, `D20`, `D21`, `Q13`/`Q14`, `D22`/`D23`, `C14`.
- **Passes as drawn (multisim, rose `d8cc770`, our `5508cba6`, read from the loon; nothing measured).** 576 shorts, 333 starts and plug-ins, and 1,024 load cases (20 and 40 A, 0.1 to 1 µH, 2 to 85 µF at the head), no failure:

  | worst case | short | start, plug in | pack cuts the load | load drops | limit |
  |---|---|---|---|---|---|
  | `Q2`, share of its safe area | 0.50 | 0.37 | 0.04 | 0.04 | 0.7 |
  | `Q13`/`Q14` gate to source | 12.6 V | 13.5 V | 12.2 V | 13.5 V | 16 V (ours) |
  | output, highest | 12.6 V | 18.4 V | 12.2 V | 18.1 V | 25 V |
  | `SRP`, `SRN` lowest | 0.0 V | 0.0 V | 0.0 V | 0.0 V | −0.3 V |
  | `SRP` to `SRN` | 0.44 V | 0.43 V | 0.38 V | 0.20 V | 0.5 V |

  Not in that model: `U7` with `R59`/`C60`, `F5`, `D3`, `D4`, `Q6`, and the insides of `U1` and `U5`. The AFE's gate supply was an ideal 11 V behind 2.5 kΩ, so whether it can feed the 50 µA through `R107`/`R39` on HV isn't shown: measure the gate voltage on an evaluation board, cold and warm.
- **`Q13`, `Q14`:** `D24`, `D25` (13 V, 2 %) from gate to source and one `R61` (220 Ω) from both gates to GND keep them under 16 V, see the table. `R61` is small so the gates are back at GND in about 0.3 µs, long before the output goes below it.
- **The precharge also protects the head's board:** its battery FET (`Q15` there) allows 132 A, and a start without precharge pushes up to 202 A through it (nogn). nogn is looking for a stronger one.
- **Goes together with** the precharge and the AFE's fastest trip in the firmware. Neither is done: the firmware still sets 30 µs. With the new filter and 30 µs the short has not been simulated, so **no board without both.**
- **Not known:** the leakage of `D17`/`D18` at 12.6 V. They sit on the cells all the time, so it counts in storage. Littelfuse's sheet wouldn't download.
- **Not in the model:** the spread between two BAT54, trace inductance in the FET loop, nogn's own input parts, bounce in the plug.
- **Space:** parts now cover about 58 % of both sides of a 63 × 24 mm board, 50 % before.
- **Pass:** 0.7 of the safe area or less for the worst single part, every pin inside its limits, and again with a second short 1 s later. Fuses don't count.
- **The layout may start as far as the short is concerned.** It waits for the final plug and the precharge parts.
- **For the new layout: every power net's copper areas are drawn in the loon** (Coordinator's rule, from audit, 2026-12-22). The committed board has 10 that exist only there: `B_NEG` (front and back), `B_FUSED`, `B_PROT`, `FET_MID`, `VBAT_OUT` (two), `CHG_VSYS`, `CHG_SW1`, `CHG_SW2`. The new board has to pass `shared/copper-check`. `CHG_BAT` and the other power nets in the loon's list need the same look.

**HV pro, fails with today's parts.** What counts is 68 to 70 mΩ (P50B 20 % better than its *typical* 6.5 mΩ, since no maker gives a minimum) and an AFE that is one whole 15 µs step late. The limit is 0.7 of the safe area. **Blocks an order until one of the two ways below is drawn.**
- **Worse than first reported (multisim, rose `d8cc770`):** its rule for HV was looser than for LV. With the same rule today's FET gets **1.12 at 0.3 µH and 1.9 at 0.6 to 1 µH**, not 0.85, because the gate falls slowly at the end. A shorter filter alone doesn't help: 15 µs late, the current is at its final 728 A either way. Without extra delay 47 nF gives 0.66 and 27 nF 0.60.
- **Limb short on top of 64 A, 7 µs filter:** the AFE reads up to **96 A with 1 nH in each shunt's sense loop, 106 A with 2 nH.** (Earlier 105 and 118 A: that model counted the inductance double.) The lowest trip is 136 A.
- **Way 1: Infineon IAUTN10S7N009** in all of `Q1`–`Q8`, 47 nF, 85 °C, lowest against highest threshold, 68 mΩ. **Passes, barely:**

  | AFE late by | 0.3 µH | 0.6 µH | 1 µH | 2 µH |
  |---|---|---|---|---|
  | 0 | 0.52 | 0.42 | 0.36 | 0.29 |
  | 2 µs | 0.58 | 0.48 | 0.40 | 0.32 |
  | 15 µs | **0.68** | 0.64 | 0.57 | 0.45 |

  It switches off in 3 µs instead of 7 to 18. The chart is read by eye, about ±5 %, so 0.68 could be 0.71. Below about 66 mΩ it fails. `VDS` up to 87 V, our limit is 90. Latch, plug-in and normal switching haven't been run with its larger gate.
- **Way 2: our own hardware trip with today's IPT015N10N5.** 0.3 µH, 68 mΩ, AFE 15 µs late, gate pulled down 0.5 µs after the trip:

  | filter | 170 A | 200 A | 220 A | highest limb reading with 0 / 1 / 2 nH |
  |---|---|---|---|---|
  | 4 µs | 0.56 | 0.59 | 0.61 | 105 / 112 / 129 A |
  | **5.5 µs** | 0.60 | **0.63** | 0.65 | 97 / 102 / 115 A |
  | 7 µs | 0.64 | 0.67 | 0.68 | 91 / 96 / 106 A |
  | 10 µs | 0.69 | 0.71 | 0.73 | 85 / 87 / 95 A |

- **Decided (Coordinator): way 2, then with 5.5 µs and 200 A; now 4 µs, see the next section.** It doesn't rest on a delay TI doesn't specify.
- **Or show that the AFE isn't late.** TI gives 0.6 µs typical and no maximum. Under about 1 µs, 47 nF passes with today's FET (0.66 when not late, 0.73 at 2 µs late). It takes a BQ76952 evaluation board, several chips and temperature. A measurement of a few chips is no guarantee for all of them.
- **Helps, but doesn't replace it:** a stronger freewheel path takes the junction from 143 to 123 °C and raises the voltage to 87 V, against our 90 V limit.
- The real delay goes on the bench list for the first board, behind a current-limited or fused supply.
- **Joining the cells at −20 °C:** `PACK` and `LD` reach −0.39 and −0.40 V for 0.1 µs, behind 10 kΩ. The clamp's bias isn't up yet at that moment. Accepted as it is, but outside TI's −0.3 V.
- **Pins:** multisim's tool knows `U9` now, and HV pro as drawn at `5508cba6` passes its standard run. That run uses 84 mΩ and no late AFE, so it doesn't settle the short.

### HV pro: our own hardware short trip

**Redrawn on 2026-12-22, no place on the board yet. As first drawn (`f08bc721`) it didn't work.** Everything here is predicted or worked out by hand. The parts are in the Loon for max too, but nothing was run for max.

- **What was wrong (multisim, from the netlist):** `Q26` was an NPN and left `TRIP_N` at about 3.4 V. In a short the output is near 0 V, so the gates stayed about 3 V above it and the FETs half on for 130 to 220 µs, with either FET. The earlier figures assumed a pull straight to B− and are withdrawn. The self-test didn't show it, because there the output is at 50 V.
- **What changed:** `Q26` is a BSS123, `R116` is gone, `Q22` gets its own 47 kΩ (`R132`), the filter was 6 µs (now 4), `Q5` and `Q6` are IAUTN10S7N009, and a new reading, `TRIP_LOW`, shows whether `TRIP_N` really gets low.
- **multisim's run of that drawing (`6d7ca4eb`), with all tolerances: passes at 68 mΩ, fails at 50 mΩ.** Changed since; the new run is below: *Open again, see "Every short-circuit pass on HV is withdrawn".*

  | dead short, 85 °C start, one slow FET, worst of all corners | 68 mΩ | 50 mΩ |
  |---|---|---|
  | 6 µs, `R34`/`R35` 4.7 Ω (`6d7ca4eb`) | 0.63, 88.9 V | **0.89, 94.8 V** |
  | **4 µs, `R34`/`R35` 10 Ω (drawn now; multisim changed the values by hand)** | 0.58, 83.6 V | **0.72** in one corner, 0.68 in the next, 89.0 V |

  Limits: 0.7 of the safe area and 90 V.

  **The 0.72 exception at 50 mΩ is no longer needed when warm** (grid with `R117` at 5.1 kΩ below). Cold, 50 mΩ fails, also at −10 °C. **60 mΩ at −10 and −20 °C goes over 90 V with 10 or 20 nH in `D25`'s path, so the cold limit is now 70 mΩ, provisional (audit, 2026-12-22),** see "a pack under 60 mΩ".

  **Before any short test, measure the pack's real resistance,** warm and fully charged, where it's lowest, with the leads and busbars as they will be used. **Under 60 mΩ: no short test,** recalculate with the measured value first. Under 50 mΩ the design doesn't hold as calculated.
- **Also changed:** `C90` is out. `R135` (47 kΩ) holds `Q36`'s base at 3.3 V: without it `D39`'s leakage lifts the base to 37 V in the simulation, 5 V allowed. `Q26` has to be onsemi's BSS123L, threshold 2.0 V at most (sheet Rev. 2, 1 mA, 25 °C; about 0.1 V more at −20 °C). Other makers go up to 2.8 V.
- **Shown by multisim:** the latch holds without firmware and without 3.3 V, the reset clears it, steps on P+ do neither. **The new self-test fails on the old circuit (`f08bc721`), as the Coordinator asked:** `TRIP_LOW` stays at 0 V there.
- **multisim's run of `d9dcd079` (rose `a0d430d3`): it meets the Coordinator's marks.** All at 85 °C: 0.2, 0.3 and 0.5 µH, `Q12` gain 20 and 100, `Q26` threshold 1.0 and 2.15 V, trip fast and slow. Cold isn't repeated, and the model isn't accurate to 0.01. *Open again, see "Every short-circuit pass on HV is withdrawn".*

  | dead short, worst corner | 50 mΩ | 60 mΩ | 68 mΩ | 70 mΩ |
  |---|---|---|---|---|
  | share of the safe area | **0.71** (allowed 0.72) | 0.62 | 0.61 | 0.60 |
  | highest voltage on a FET (allowed 90 V) | 87.8 V | 85.2 V | 83.7 V | 83.3 V |

- **Changed after that run: `R117` from 10 to 5.1 kΩ. multisim ran the whole grid again (`9ca51d1f`).** Limits: 0.7 of the safe area and 90 V.

  **OPEN, not a pass (audit, 2026-12-22).** In all 142 rows of the warm and cold grid the printed share is only the peak current against the chart's 1 µs line, not the energy. multisim runs them again with audit's count. *Voltages and shares are both open since then: the loop was incomplete.*
  **multisim, 2026-12-22: audit's ten worst corners of this grid (`9ca51d1f`) run again with that count: 0.55 to 0.68, under the mark of 0.7. The other 132 rows are "bounded, not rerun" (audit):** its bound puts them at 0.69 at most, and no corner that was rerun went over the bound. **Commit: rose#95 `f35ba09`, `hart-check/runs/hv_q5_counts_9ca51d1f_c908f2a8.txt`, 18 runs.** multisim is now rerunning every row of both files instead of leaving them to a bound, 216 with the coldest ones, which have no `Q5` line.

  *All open again, voltages too low: only `D25`'s own leads were in the model. "Passes" below means in those runs.*

  | dead short, worst corner | 50 mΩ | 60 mΩ | 68 mΩ | 70 mΩ |
  |---|---|---|---|---|
  | 85 °C | 0.68, 87.7 V | 0.62, 85.1 V | 0.58, 83.6 V | 0.57, 83.2 V |
  | −10 °C | **over 90 V in 6 of 24 corners, 92.1 V at most** | passes with 5 nH at `D25`, **not with 10 or 20 (90.5 and 91.8 V)** | not run | not run |
  | −20 °C | **over 90 V in 6 of 24 corners, 92.7 V at most** | passes with 5 nH at `D25`, **not with 10 or 20 (91.1 and 92.4 V)** | passes with 5 nH | not run |

  - **Warm, everything passes without an exception.** *By the count used then, so open again.* *Open again, see "Every short-circuit pass on HV is withdrawn".*
  - **Cold, 50 mΩ fails our 90 V limit.** The FETs are rated for 100 V. It happens only with the slow trip and `Q12` at a gain of 100, which is unlikely in the cold; at 20 it passes.
  - A pack with 50 mΩ at −20 °C is unlikely too: cells get more resistance in the cold, and the public sheet's 6.5 mΩ (AC) a cell already makes 78 mΩ for twelve. **Not measured.** **Decided (Coordinator, 2026-12-22):** 60 mΩ is the design limit at −10 °C and below, 50 mΩ when warm. *Replaced by audit the same day: 70 mΩ cold, 60 mΩ warm.* At 0 °C, 55 mΩ is still to be run. The resistance measured before a short test decides, and the temperature is written down with it.
  - `R80` stays: with 1 kΩ it fails by far.
  - **Where 60 mΩ comes from (by hand, lowest case, nothing measured).** Accepted by the Coordinator for the cold, 2026-12-22, as our own allowance. **For the cold it no longer does: 70 mΩ has to be measured (audit).**

    | part | mΩ | basis |
    |---|---|---|
    | 12 cells, warm, 20 % under typical | 62 | public sheet: 6.5 mΩ AC typical, no minimum given; the 20 % are our allowance |
    | wiring: main fuse, bars, shunt, FETs, leads, lowest | 3 to 4 | estimated |
    | **sum, warm** | **about 65** | |
    | the same at −10 °C | 65 or more | the cells' part rises in the cold; the copper's falls by about 15 %, 0.5 mΩ |

    The first microseconds see the AC figure. The DC figure (12.8 mΩ a cell, 154 for the pack) comes later. **At 60 °C the cells may be lower than typical,** which is why 50 mΩ stays the warm limit.
- **Gates after the self-test (multisim):** 8.7 V at the lowest, above 9 V after 7 ms. At −20 °C with a weak gate supply (50 µA, a guess) they stay at 8.4 V. That is enough: the makers specify the FETs down to 7 V (`Q5`/`Q6`, 1.02 instead of 0.88 mΩ at most) and 6 V (the others, 2.0 instead of 1.5 mΩ). **Lower limit before the robot may draw current: 7 V.**

| step | how |
|---|---|
| sense | `R108` to `R111`, 20 Ω from each sense pad, and 2 × 100 nF C0G: **4 µs** (±6 %). Not shared with the AFE's filter |
| compare | `U10`, TI INA301A1, amplifier and comparator in one; `R112` 24.9 kΩ sets 199 A. **By hand 195 to 207 A** with a 1 % shunt and TI's limits (SBOS713A), without the shunt's drift. Answers in 1 µs, 1.5 at most |
| supply | +3.3 V. It draws 0.5 mA, so it has to be off in storage. TI gives its accuracy at 5 V |
| pull | `Q26` lifts the 6 V alert pin to the gate stage's level and pulls `TRIP_N` to about 1 V. `Q14` then ties the gates to the output through `R117`, 5.1 kΩ (10 until 2026-12-22); `Q22` takes the AFE off through `R132`, 47 kΩ |
| remember | twice: `U10`'s own latch at once, then `Q27`/`Q28` from `B_FUSED` within about 1 ms (by hand). **The second needs neither the 3.3 V nor the processor.** About 90 µA while it's set |
| tell the processor | `TRIP_LOW`, high = `TRIP_N` under about 2 V (`Q36`). `TRIP_SENSE_N`, low = tripped. `DSG_SENSE_N`, low = the discharge gates really are up |
| reset | a rising edge on `TRIP_RST` clears both, through `C89`, so a pin stuck high can't hold them open |

- **Why through `Q14` and not to B−:** with 50 V staying on the output, a pull to B− takes 2.5 A, and later the gates come back to 7.9 V and switch on again. Through `Q14` it's 10 mA for as long as it lasts, and the gates stay under 0.4 V (multisim).
- **Earlier, by filter time, not the worst case:** multisim, one corner only, changes made to the netlist by hand (IAUTN on `Q5`/`Q6`, filter 6 % long, 207 A, slowest comparator, 0 nH, `Q12` gain 20, 0.3 µH, 85 °C, the AFE staying on; limit 0.7):

  | filter | 68 mΩ | 50 mΩ |
  |---|---|---|
  | 4 µs | 0.51 | 0.58 |
  | 5 µs | 0.53 | 0.61 |
  | 6 µs | 0.56 | 0.63 |
  | 7 µs | 0.61 | **0.73, fails** |
  | 8 µs | 0.65 | **0.84, fails** |

  - **The IPT015N10N5 fails in `Q5`/`Q6` (9.1):** its threshold is too low for the 3 V that remain. All four as IAUTN gives the same as two, so `Q1` and `Q2` stay.
  - The FETs see about 80 V, 88 to 90 V with a high-gain `Q12` (limit 90).
  - **`Q12`:** 0.9 to 1.7 A for a moment, rated 2 A peak.
  - Infineon has no simulation model for this FET. multisim built one from the datasheet's curves, read by eye.
- **After a trip or a self-test the AFE's gate supply is empty** (multisim, from TI's start-up time). `R132` takes about 1.2 mA, the supply makes about 86 µA: 5 ms after a trip the charge gates are off too, and 30 ms after the reset the gates are only back to 5.5 V. The short itself is cut long before that. **To write (firmware):** switch the AFE's outputs off right after reading the self-test, and wait at least 100 ms before switching on again. TI doesn't say how that supply behaves when overloaded: bench.
- **Found on the way:** `R117` takes 0.5 W for as long as something outside holds the output at 50 V, 0.66 W at 58 V. It's a 2512 with 1 W now.
- **Self-test at every start, before the robot may draw current.** After the precharge the discharge FETs go on, then:
  1. `TRIP_T1_N` low: worth 165 A (157 to 173). It must not trip.
  2. `TRIP_T2_N` low as well: worth 240 A (229 to 252). It must trip, **`TRIP_LOW` has to be high when read 50 to 100 µs after the test trip, and `DSG_SENSE_N` has to go high.** Earlier there can be a short false high. `DSG_SENSE_N` reads the gates themselves. `TRIP_LOW` shows that they'd also go low with the output at 0 V, which the gates can't show here. It has to be read before the latch `Q27` helps, from about 155 µs on (multisim). Nothing else may hold P+ up meanwhile.
  3. AFE outputs off, tests off, reset, at least 100 ms wait, outputs on, and the gates have to come back.
  - multisim: the gates fall in under 1 µs. (Back after 0.29 ms was with an ideal AFE supply; see above.) With nothing on the output it sags from 50 to 35 V in 3 ms, so the test has to be short.
  - Any step wrong: output off, with its own stop code. A FET that has failed short shows earlier: the output is live before the precharge starts.
  - The test can't find a loose sense wire at the shunt, a wrong shunt, or a fault that comes later.
- **After a trip** the FETs stay off without any firmware. The firmware records it and applies the button rule. **To write (firmware):** if the latch is set at a cold start and no stop is on record, it may only be from the 3.3 V coming up. Reset it, then precharge and self-test as usual. A short that's still there stops the precharge.
- **Margin against false trips** (the lowest trip is about 195 A). What the filter shows, 0 / 1 / 2 nH per shunt, multisim:

  | case | at 6 µs, **to be run again at 4 µs** |
  |---|---|
  | plugged live into 4.5 µF, 0.3 µH; a charger with an empty output is the same | 49 / 60 / 78 A |
  | same with 10 µF | 95 / 104 / 125 A |
  | limb short on top of 55 A, with nerv's present breaker | 92 / 98 A / not run. nerv's final breaker isn't fixed yet |
  | robot's highest current, 55 A, with ripple | by formula it would take about 170 A of ripple peak at 20 kHz |
  | dead short on nerv's own bus | trips: over 500 A, no filter time tells the two apart |
  | live into 55 µF or more (nerv's hot-swap failed short, or a torc without nerv) | trips. The precharge keeps this from happening in normal use |

  **At 4 µs, slowest to fastest filter (`d9dcd079`):**
  - Live into 4.5 µF: 110 A at most. Live into 10 µF: 122 A without shunt inductance, **164 A with 2 nH per shunt, only about 30 A under the lowest trip.**
  - Limb short with nerv's new breaker and 55 A already flowing: 104 A, 132 A with 2 nH. Only nerv's port opens.
  - **With `R117` at 5.1 kΩ, live into 10 µF:** 122 / 134 / 164 A at 0 / 1 / 2 nH. Extrapolated, about 3 nH would trip.

  **So the shunt's inductance counts, and `R2`/`R3` are now a fixed part: Vishay WSLF25121L000FEA,** 1 mΩ ±1 %, 6 W at 70 °C, under 2 nH by its sheet ([30193](https://www.vishay.com/doc?30193)). Its drift of up to 170 ppm/°C is about 1 % over 60 K, so the lowest trip is about 193 A, not 195.
  - **Ageing (same sheet, test limits in percent only):** 1.0 % each for load life and 170 °C storage, 0.5 % each for thermal shock, short overload, humidity and soldering, 0.1 to 0.2 % for the rest. With 1 % the trip stays within about 191 to 209 A, with all ten added (4.6 %, very unlikely) 185 to 217 A. By hand.
  - **No substitute from another series.** Vishay's WSK2512 allows 1 % plus 0.5 mΩ in each test: on 1 mΩ the trip could move to about 129 or about 410 A. Its pads differ too. The WSLF's pad drawing is the same for every value, 1 mΩ included, and ours has that outline.
  - **To do at the re-route:** the loop of the sense traces adds to those 2 nH, so they run as a tight pair straight from the sense pads. multisim is asked to run 3 nH, 2 for the part and 1 for the loop.
  - **Footprint redrawn on Vishay's land** (kore found the old one too short and too far apart): 1.80 × 3.40 mm a side, 3.40 mm apart. The sense pad sits in the middle of each side, and its trace leaves at the inner edge. kore compares it again.

- **The FET, IAUTN10S7N009, on `Q5` and `Q6`:** required, approved by the Coordinator (2026-12-22).
  - **Own footprint** with Infineon's land and paste (`lib/Q5_IAUTN10S7N009_pins.md`). KiCad's fits the pins and pads, but prints a third less solder under the tab (audit). The IPT015N10N5 stays on KiCad's: its tab is smaller, so the new land isn't for it. Not checked until we have Infineon's PG-HSOF-8 drawing.
  - **Price and stock** on 2026-12-22, one public page: Avnet by the reel, none in stock, 3.97 to 4.53 each, no currency given ([Findchips](https://www.findchips.com/search/IAUTN10S7N009)). The IPT009N10NM8, only for comparison: also none in stock, 2.48 to 2.83 at Avnet ([Findchips](https://www.findchips.com/search/IPT009N10NM8)). Nothing ordered or asked for.
- **For the bench:** `Q12`'s gain at 1.5 A, cold; the gates' fall time after a trip; whether `U10` gives a false alert while its supply comes up.

## Storage

How long a pack that is switched off can lie, from its own electronics alone. Added up by hand, nothing measured; the cells' own loss comes on top.

| draw at the cells | LV | HV |
|---|---|---|
| AFE, shut down (TI's maximum) | 3.1 µA | 3.1 µA |
| backup overvoltage chip (TI's maximum) | 2 µA | 3.5 µA |
| 5 V buck, always on (TI's maximum), and its feedback | – | about 28 µA |
| processor's regulator: TI gives 0.15 µA typical and no maximum, **we count 1 µA** | 1 µA | about 0.2 µA |
| gate resistor `R17` | 1.3 µA | – |
| heartbeat's comparator `U9` (TI's maximum, 6 µA typical) | 13 µA | not drawn yet, comes on top |
| cell-side clamps: **10 µA each is a guess** until the maker's sheet is read | 2: 20 µA | 6: 60 µA |
| **total, cautious** | **about 40 µA** | **about 95 µA** |
| **time to lose 20 % of the charge** | **about 1.6 years** (P28A, 2,800 mAh) | **about 1.2 years** (pro, 5,000 mAh) |
| time to lose 2 %, about what an emptied pack may have left (our guess) | about 2 months | about 6 weeks |
| the same with the heartbeat's `Q15` set, 70 µA more (30 before `R77` was changed) | **about 3 weeks** | – |

- **Storing half full** (head pack, P28A). Half ages the cells less than full, and the self-drain allows it:

  | from half full | monthly loss | until a cell is at 3.0 V (about 5 % left) | left after 6 months |
  |---|---|---|---|
  | electronics 1.0 %, cells 3 % (**both partly guessed**) | 4.0 % | about 11 months | about 26 % |
  | the same with cells at 5 % | 6.0 % | about 7.5 months | about 14 % |
  | HV pro, cells 3 %, same curve assumed | 4.4 % | about 10 months | about 24 % |

  - **The display isn't the real charge:** the firmware counts evenly from 3.0 to 4.15 V. Half full is 3.67 V on Molicel's public curve (0.56 A, read off the drawing), and that shows as 58 %. "50 %" on the display is really about 35 %, and lasts about 8 months. So the instruction says 60 %.
  - **So: 60 % on the display, off, back to 60 % every 6 months.** Guessed: the cells' own loss and the clamps' leakage. **A warm store shortens all of these times,** by how much isn't worked out. Also not counted: one cell losing faster than the others.
- **Waking an empty pack from the neck** (rose#156, simulation only): it wakes on a new rise of the charge voltage from below 0.5 V, not on a steady voltage. It sends messages at once, asks for charge, and stays on 10 s without an input. Then 256 mA until every cell is above 3.0 V. Tested with cells from 2.05 V up.
  - **Not after a stop** (short, overcurrent, heat): the pack wakes, says why, takes no charge and needs its button.
  - **Not below 2.0 V in any cell:** dead for good.
- **So a pack that ran empty has to be charged within a month.** With `Q15` set there's no margin left in that, so the firmware has to see `SUP_SENSE_N` high before it shuts down. Below 2.0 V a head pack's cell counts as dead for good. It's in `battery/README.md`, for the user instructions.
- **The clamps are the biggest part and the least certain one.** HV's work at 50.4 V with a 51 V rating, so near their limit when full, and warm they leak more.
- **To measure on the first boards:** the current from the cells when switched off, at 25 and 45 °C, full and nearly empty.

## Custom symbols and footprints

Every symbol and footprint we drew, on both boards, against the maker's datasheet. `LOON.md` wants the checker to be someone other than whoever drew the part. This is a summary, not the per-pin record `LOON.md` asks for next to each part; those still have to be written.

| part | board | kind | result | source |
|---|---|---|---|---|
| BQ76952 | both | symbol | matches, 48 pins | TI SLUSE13B |
| RP2350A | both | symbol | matches, 60 pins + pad | RP2350 datasheet, figure 2 |
| BQ77216 | HV | symbol | was wrong; corrected here. Second check by the Loon audit, 2026-12-22: all 24 pins match, and the BQ7721603 has the same pins | TI SLUSE36L |
| IAUTN10S7N009 (`Q5`, `Q6`) | HV | KiCad symbol, our footprint `Infineon_PG-HSOF-8-9` | drawn from Infineon's page 10, record in `lib/Q5_IAUTN10S7N009_pins.md`. Second check by the Loon audit, 2026-12-22: right |
| INA301 (`U10`) | HV | our symbol, KiCad's `VSSOP-8_3x3mm_P0.65mm` | drawn from TI's pin table, record in `lib/U10_INA301_pins.md`. Second check by the Loon audit, 2026-12-22: right, land too | TI SBOS713A |
| ISO1042DWVR (`U5`) | HV | our symbol, our footprint `TI_DWV0008A_SOIC-8W_9.1mm` | drawn from TI's pin table and land, record in `lib/U5_ISO1042_pins.md`. **Second check open** | TI SLLSF09F |
| UCC12050DVER (`U6`) | HV | our symbol, our footprint `TI_DVE0016A_SOIC-16W_8.1mm` | drawn from TI's pin table and land, record in `lib/U6_UCC12050_pins.md`. **Second check open** | TI SNVSB38D |
| LM5164DDAR | HV | KiCad library symbol and `Texas_HSOP-8-1EP_3.9x4.9mm_P1.27mm_ThermalVias` | 8 pins and pad match. Land changed to TI's size (2.95 × 4.9 mm pad, 2.71 × 3.4 mm opening) after the Loon audit | TI SNVSAU4D |
| R_2512_Kelvin | HV | footprint | not checked against the shunt's datasheet: no exact shunt part chosen | – |
| M5_Lug, Busbar_BB1..BB4 | HV | footprint | our own metalwork, no datasheet; being redrawn with the lug layout | – |
| ST HU3PAK (`D25`) | HV | footprint `ST_HU3PAK` | drawn from ST's land. Record in `lib/D25_STPST80H100_pins.md`, second check by the Loon audit, 2026-12-22: right | ST DS14555 |
| Fab_Note, HV_Power_Keepouts | HV | footprint | no pins | – |
| TDSON-8-1_GSD | HV | footprint | not used any more; remove | – |
| BQ7718 | LV | symbol, footprint `TI_DPJ0008A_WSON-8-1EP_4x3mm_P0.65mm` | pins match; the land was wrong (fault 26), now drawn from TI's. Record in `hart-bms-lv/lib/U2_BQ7718_pins.md`, second check still to come | TI SLUSAX1L, drawing 4218853/A |
| BSC007N04LS6 (`Q1`, `Q2`, `Q11`) | LV | KiCad library symbol, footprint `Infineon_PG-TDSON-8_FL` | drawn from Infineon's land: one joined source lead, so KiCad's `TDSON-8-1` doesn't fit. Record in `hart-bms-lv/lib/Q1_BSC007N04LS6_pins.md`, second check still to come | Infineon rev 2.3, figures 1 and 2 |
| AOTA-B201610S3R3-101-T | both | footprint `L_Abracon_AOTA-B201610` | drawn from Abracon's land; its dot goes to the output side. Record in `hart-bms-lv/lib/L_AOTA-B201610_pins.md`, second check still to come | Abracon rev A, RP2350 datasheet figures 25 and 26 |
| BQ25713 | LV | symbol | matches, 32 pins | TI BQ25713 datasheet |
| SFH-1212A | LV | symbol, footprint | **wrong:** pack current goes through the heater (fault 11) | Dexerials SFH-1212A/1412A |
| AMASS XT30PW(2+2) | LV | footprint | **wrong, the connector won't fit** (below). Not used on HV, which has M5 lugs | Amass drawing, as recorded in `electronics/nerv/LAYOUT_NOTES.md` |
| PowerPad_1x02, WeldTab_21700, SWD_Pogo | LV | footprint | bare copper pads, no part to match | – |

**XT30PW(2+2), LV `J3`.** Positions in mm from pin 1, along the power row and then toward the mating face:

| pin | Amass drawing (nerv's footprint) | ours |
|---|---|---|
| 1 | 0, 0 | 0, 0 |
| 2 | 5.0, 0 | 5.0, 0 |
| 3 | 8.85, 1.23 | 8.75, −1.0 |
| 4 | 8.85, 3.23 | 8.75, 1.0 |

Both signal holes are about 2.2 mm out. nerv's `AMASS_XT30PW22_M` has the right handedness for `J3` on the top side when rotated 180° in KiCad terms: pin 2 and the signals run up the board, mating face to the right. Two things stop a straight swap:

- **Position.** The pin row sits 11.73 mm behind the mating face. For the face to stay where the pack CAD puts it, the row has to move about 4 mm inboard, next to `L1` and into the charger parts.
- **Height.** The body is 5.2 mm and stands on the board. The CAD draws it sunk through the board, which a hole in the footprint doesn't allow. In `pack-head-open.loon` the board top is at 23.4 mm, so the connector reaches 28.6 mm in a 26 mm bay. In `pack_head_parts.loon` it reaches 29.9 mm in a 30 mm case, leaving nothing for the lid. **The connector can't be mounted on this board as drawn in either CAD file.**

nerv's notes also say one dimension in the Amass drawing is ambiguous, and nobody has checked it on a real part.

The connector itself is dropped: the Coordinator approved solder pads and a short lead. The pack end is the female half. Agreed with nogn, and checked against the Amass drawing (XT30PW(2+2)-M.G, LCSC file A815AE62…): looking into nogn `J12`'s face with nogn's board below it, `VBAT` is left, `GND` middle, `PACK_CHG` the upper signal pin (away from the board) and `PACK_HDQ` the lower. Swapping those two puts up to 20 V on the data pin. A real mated pair must be metered before any order.

## Nothing in the packs may touch the frame

The robot's metal frame is tied to pack minus at one place only, on nerv, through a high resistance (Coordinator, 2026-12-22). nerv keeps the whole list. Checked in both committed board files, the loons and the pack design; nothing is built.

| | HV packs | head pack |
|---|---|---|
| mounting holes in the board | none | none |
| metal tabs of the JST plugs | no net | no net |
| cable shields | none; CAN is isolated, its ground isn't pack minus | none |
| case | PC/ABS | plastic |
| live metal inside | four M5 lugs and busbars (B+, P+, B−, P−), main fuse, and the heat area under `Q1`–`Q8` (`FET_MID`, full pack voltage) | plug, cell connections |
| can't be made neutral | every cell's can is that cell's minus | same |

- **HV, rule:** any heat spreader stays inside the plastic case, connected to nothing, with no screw to the outside. The gap pad alone doesn't count as insulation: add an insulating sheet. If it fails on a plate that touches the frame, the frame gets pack plus, not minus.
- **Both, rule:** the cell sleeve doesn't count as insulation against metal. Between cells and any metal of the robot there has to be plastic housing, on the head pack also under a clamp.
- **Case screws** only go into inserts that reach no board, bar or cell.
- **The head pack's minus is nogn's ground.** Whatever touches ground on nogn's board ties the frame to pack minus as well.
- **Chargers:** one with its minus tied to mains earth makes a second connection if the frame is earthed. To check when choosing one.
- **First pack built:** resistance from each terminal to the outside of the case and to every case screw.

## Lugs

See `renders/lug-proposal.png`. On paper only; nothing has been test-fitted.

| question | answer |
|---|---|
| thread and torque | stock M5 clinch nut (PEM type S, shank 2) pressed into the 2 mm bar from below; M5 × 6 screw, about 3.2 mm of thread, **2.5 N·m** (about 2.5 kN of clamp, K = 0.2) |
| what stops it spinning | the nut's teeth in the copper. PEM's figure for this nut is 5.3 N·m in 1.5 mm copper. The screw pulls the nut into the bar, not out of it |
| what stops it loosening | medium threadlocker, a paint stripe across head and ring, and a torque recheck after 24 h, because copper and tin settle |
| what the ring clamps on | the copper bar directly. No spring washer; one flat steel washer under the screw head. The nut sits 0.6 mm below the bar's top face, so it can't hold the ring off. The board isn't in the clamped stack |
| what is under the nut | 0.6 mm to the pocket floor, of which 0.25 mm is an insulating sheet bonded to that floor. The gap pad and any metal plate stop at least 5 mm short of every lug, so the pad is never the insulation |
| `BB2` (P+) to `BB3` (B−) | was 1.5 mm, and 0.7 mm from `BB2` to the shunts. Now 3.0 mm and 2.2 mm, with a 1 mm rib of flame-rated (V-0) plastic between the bars and polyimide tape on their tops and facing edges |

Costs: PEM's edge rule (7.1 mm from hole centre) grows the bar eyes from 10 to 14.2 mm. The nut's dimensions and copper figures come from search extracts of PEM's sheets, not the sheets themselves, so they need confirming before the bars are drawn. The rib and the sheet aren't in Loon yet.

## Short circuit: what has to survive

The FETs must interrupt the short themselves. The fuse can't save them: its melting energy (42,500 / 62,500 A²s for BF1) takes at least 40–400 ms at these currents, and the FETs have to open in tens of microseconds. The fuse is there for FETs that have already failed short.

**It isn't shown that they survive.** At turn-off each FET can carry about 230–280 A with 50–100 V across it. The IPT015N10N5's limit curve allows roughly 400 A at 50 V for 10 µs but only about 50 A for 100 µs, at 25 °C. The AFE turns `DSG` off in up to 20 µs with 20 nF; four of these FETs are about 64 nF. Turning off faster raises the voltage spike from the pack's inductance instead: 1 µH at 920 A stores 0.42 J.

In the loon: a local PNP turn-off transistor per bank (`Q11`, `Q12`) and cell-side clamps (`D21..D23`). The `SCD` delay becomes 15 µs, which gives 470–670 A instead of 570–920 A. This has to pass in simulation at 1,200 A with one slow FET before the re-route, or the FETs change.

### One pro pack against nerv's input fuse (nerv, 2026-12-22)

By hand, nothing measured. At 50.4 V, short right behind nerv's fuse, nerv's own lead not counted (it only lowers the current).

| pack's resistance | short | basis |
|---|---|---|
| 83 mΩ | about 610 A | 12 cells at 6.5 mΩ (public sheet, AC, **typical**) and 5 mΩ of wiring |
| **65 mΩ** | **about 775 A** | the same 20 % lower, our allowance, and 3 mΩ. The maker gives no minimum |
| 60 mΩ | 840 A | our limit for any short test |
| 50 mΩ | **about 1,010 A** | the warm limit our own trip is designed for; hot cells may be under typical |

- **nerv's fuse has to take 840 A, not 775,** because the rule below allows packs down to 60 mΩ. A fuse for 1,000 A then has **16 %** in hand (audit). At 50 mΩ it would have none.
- **Rule (Coordinator, 2026-12-22): a pack under 60 mΩ, warm and full, isn't used on nerv.**
  - **It's meant to carry the voltage limit too, not shown yet.** With about 5 nH in `D25`'s path and nothing else in the loop (multisim, 2026-12-22, predicted, rose#95 `ab1a61e8`, `hv_240_rerun_counts.txt`). All 240 rows assumed 5 nH from `PACK_NEG` through `D25` to `PACK_POS`. 13 go over our 90 V, up to 92.7, all at 50 mΩ and cold. No `Q5` share is over 0.70, at 60 mΩ and up at most 0.62.
    - **With 10 or 20 nH, 60 mΩ isn't enough in the cold.** `Q5`/`Q6`, 0.3 µH, `c908f2a8`, figures from multisim's message:

      | loop | 5 nH | 10 nH | 20 nH |
      |---|---|---|---|
      | 60 mΩ, −20 °C | 88.6 V | **90.1 V** | **91.4 V** |
      | 60 mΩ, −10 °C | 88.1 V | 89.6 V | **90.9 V** |
      | 70 mΩ, −20 °C | 85.8 V | 87.2 V | 88.4 V |

    - **These voltages are too low** (multisim, `ff25c489`): the rest of the loop wasn't in the model. The cold rows for `c908f2a8` are in its file now, with that note. For `9ca51d1f` the same rows are about 1 V higher.
    - The shares didn't change in these runs, but they're open too now. The transistors are rated 100 V: the margin is gone, not the part.
    - **audit's decision, 2026-12-22.** The acceptance of `Q5` at `f35ba09` is withdrawn too, until the new runs.
      1. 90 V stays.
      2. Warm and full: at least 60 mΩ, as before, **not proven for 90 V:** warm with the longer loop still has to be run.
      3. **Cold, provisional until the run with the whole loop: at least 70 mΩ at the coldest temperature the pack may be used at.** One pack of each kind is measured as in the warm rule, with the same tester, at 0 °C and at −10 °C (the firmware stops below −10). The reading minus the tester's error has to be 70 mΩ or more.
      4. **Until that's measured and multisim's runs pass: no powered test on nerv with cells below 20 °C.** **Replaced (audit, 2026-12-23): no battery on nerv with power, at any temperature, until a new version has passed in simulation and been measured. No layout of this board either.**
      5. **`D25`'s own path at most 10 nH, the whole way round at most 20.** *The 20 are withdrawn (audit, 2026-12-23), not strict enough. New target 10 nH, a starting point and not a pass.* `D25` may go by the lugs. (Replaces "right next to `Q5`/`Q6`, 10 nH for everything" from earlier the same day.)
    - **Loop through `D25`, both places (hart, by hand from the drawing, ±50 %).** `D25` isn't placed yet. The plug and the cable aren't in this loop: `D25` takes over their current. Under everything lies the whole `B_NEG` plane on `In1.Cu`, 0.2 to 0.4 mm down (0.30 nominal, in the Loon).

      ```
                 Q5     Q6     Q7     Q8                shunts   P- lug
      x (mm)     33     46     59     72                92-97    104
                 |      |      |                          |
      P+ bar  ===+======+======+======+===================+=== P+ lug
                               B                          A
      A = by the lugs (chosen)     B = in Q7's place (not used)
      ```

      | part of the way | A, by the lugs | B, in `Q7`'s place |
      |---|---|---|
      | bar, 4.7 mm wide, `Q6` to `Q5` | 46 to 59 mm: 2 to 5 nH | 13 to 26 mm: 0.6 to 2 nH |
      | P− copper from the shunts, 10 mm wide | about 5 mm: 0.2 nH | about 30 mm, new: 0.7 to 1.3 nH |
      | `D25`, 19 mm, up to 3.5 mm above the plane, and its pads | 5 to 8 nH | the same |
      | FETs (assumed) | 2 to 3 nH | the same |
      | shunts `R2`/`R3` | 1 to 2 nH | the same |
      | clamps `D21`–`D28`, not placed (assumed) | about 2 nH | the same |
      | **all of it** | **12 to 20 nH** | **11 to 18 nH** |

      - **A is chosen (audit).** B gains only 1 to 2 nH, takes `Q7`'s and part of `Q3`'s place, which max needs, and a cut in the `FET_MID` copper.
      - **What the re-route has to keep (audit):** `B_NEG` on `In1.Cu` unbroken under the whole bar and `D25`'s pours, plus a few mm on each side: no slot, no row of vias across it, no other net in between. Its distance from `F.Cu`, 0.30 mm (0.20 to 0.40), stands in the Loon and goes into the order notes. `D21`–`D28` are placed together with `D25`.
      - **The plane, checked with the zones filled (hart, KiCad 10.0.9, today's board):** no gap under the bar's copper except the P+ lug's hole at its end. Within 3 mm beside it: vias at (53.8, 57.5), (54.3, 58.4), (39.6, 58.8) and (66.0, 59.2), and the pins of `J4` (x 36 to 44, from y 58.8), which run together into one slot along the bar. All of these move at the re-route. The via at (87.4, 47.6) is where `D25` could go.
      - **Why 0.30 and not 0.20 mm (audit agreed, 2026-12-22):** PCBWay's published 1.6 mm stackups with 2 oz inside (and 2 oz outside) have 0.29 to 0.34 mm after pressing, because thick copper needs two sheets of prepreg. The bar is then 3.0 to 3.9 nH, at 0.40 mm 3.9 to 5.0, which the table above already includes. **That uses up the margin: after the re-route the sum is done again with the real copper and the fab's stated distance.**
      - **`D25`'s cathode joins P+ between the FETs and the P+ lug,** so its current doesn't have to go round the lug's hole (audit).
      - **RESULT: 20 nH FAILS (multisim, 2026-12-22, `hv_whole_loop.txt`, rose `9d20d95f`, on `c908f2a8`, predicted).** Highest voltage across `Q5`, limit 90 V, 0.3 µH unless noted:

        | whole loop | 60 mΩ, −10 °C | 70 mΩ, −10 °C | 60 mΩ, 25 °C | 60 mΩ, 85 °C |
        |---|---|---|---|---|
        | 10 nH | 89.1 V | 86.3 V | not run | not run |
        | 15 nH | **92.9 V** | 89.9 V | not run | not run |
        | 20 nH | **96.4 V** | **93.2 V** | **94.6 V** | 85.7 V |
        | 30 nH | **about 100 V, breakdown** | **about 100 V, breakdown** | **fails** | **fails** |

        - At 20 nH and 0.2 to 0.5 µH: 60 mΩ at 25 °C 92.8 to 94.6 V, 70 mΩ at −10 °C 91.5 to 93.3, at 0 °C 90.8 to 92.4, all over. 60 mΩ at 85 °C 82.1 to 87.0 V passes, with up to 0.64 of the limit curve (0.70 allowed).
        - Cold at 20 nH it takes 85 mΩ to pass (88.8 V, only 0.3 µH run); 80 gives 90.3.
        - At 30 nH only 60 mΩ at 85 °C and 0.2 µH passes (86.0 V, 0.68).
        - **Two of the fallbacks below don't solve it,** run with the whole way held at 15 nH, −10 °C: two `D25` 95.2 V at 60 mΩ and 92.2 at 70, so they help only as far as they shorten the way. `D25`'s anode on `B_NEG` 92.4 and 89.6 V, and the shunts then see the current for 34 to 37 µs more; what the AFE does with that isn't checked.
        - **Not covered:** 85 °C only with `Q12` at gain 20, the hard case for the load but the gentle one for the voltage; gain 100 can be higher. The 13 mm between `Q5` and `Q6` aren't split.
        - **What it means (hart):** by the table above the way is 12 to 20 nH, and about 10 is needed. Placing alone won't get there. A higher cold limit for the pack doesn't help either, because 60 mΩ already fails at 25 °C.
        - **hart's recommendation, nothing drawn or run, for audit once work goes on:**
          1. **First: a gentler switch-off where it's too fast.** In the runs over 90 V the current is gone in about 1.7 µs at 0.22 to 0.39 of the limit curve, so there's room to be slower. Hot with gain 20 it takes 6 to 9 µs at up to 0.64, so there's none. The spread comes from `Q12`'s gain. So the gates should be emptied at a rate set by a resistor, not by that gain: slower at the fast end, no slower at the slow end. multisim runs that at 20 nH, hot with gain 100 too.
          2. **Together with it: the shorter way.** The small flat diode right at `Q5`/`Q6` (fallback 3 below) is the only one of the three not run yet.
          3. If both together don't pass at 20 nH: other transistors. The 150 V parts were too close to their load limit in the earlier runs, so that's the last way, not the first.
      - **What has to pass: the whole way at 20 nH, at most 90 V.** multisim also runs 30, because these figures can be off by half.
        - Passes at 30: done, no further proof of the inductance.
        - Passes at 20, not at 30: worked out again from the finished copper before an order, and the first board is checked with a small current step.
        - Fails at 20: a choice between a second small diode at the transistors, clamps with a lower voltage, and a higher pack limit. Two more ideas from hart, not decided: two `D25` in parallel, or its anode on `B_NEG`; then the shunts see the current until it has died away.
      - **NEW VERSION (hart, 2026-12-23), replaces the proposal below: two diodes in series per branch, `R34`/`R35` 15 Ω, and a faster trip filter, `R108`–`R111` from 20 to 14 Ω, 1 % (4 to 2.8 µs).** **Not settled, see the sweep below.** hart's own runs, multisim hasn't confirmed them. Not in the Loon.
        - **Why series:** one diode shorted leaves the branch working. The middle of each pair is checked at every start. Anodes on `B_NEG`. **The proposal below is rejected (audit):** one shorted diode there would short the pack.
        - **audit's marks:** 90 V; 0.70 for the flat and calculated part of the limit curve; 0.5 for the steep part. The curve's bend slides from 100 V at 1 µs to 53 V at 10 µs, and it must also pass with the bend 15 V lower in between.
        - Common to all: 60 mΩ unless noted, `run=short board=pro`, 207 A unless noted. Shares: flat and calculated part / steep part, the worse of the two bends.

        | case, filter 15 Ω | loop | hot slow, 0.2 µH | hot fast | cold | 25 °C |
        |---|---|---|---|---|---|
        | all good | 20 nH | 75.2 V, 0.618 / 0.389 | 79.9 V, 0.610 / 0.292 | 85.9 V, 0.257 / 0.096 | 84.3 V, 0.326 / 0.136 |
        | **all good** | **30 nH** | **78.3 V, 0.610 / 0.381** | **82.7 V, 0.608 / 0.301** | **88.8 V, 0.265 / 0.102** | **85.9 V, 0.330 / 0.150** |
        | one branch open | 20 nH | 75.3 V, 0.642 / 0.411 | 79.8 V, 0.610 / 0.321 | 86.8 V, 0.258 / 0.103 | 85.3 V, 0.326 / 0.142 |
        | one branch open | 30 nH | 77.6 V, 0.674 / **0.597** | – | **90.4 V**, 0.266 / 0.109 | – |
        | one branch open | 25 nH | 76.4 V, 0.655 / 0.419 | – | 88.6 V, 0.262 / 0.106 | – |
        | one diode shorted | 30 nH | 78.0 V, 0.606 / 0.362 | – | 87.1 V, 0.262 / 0.101 | – |
        | all good, trip at 217 A | 30 nH | 78.0 V, 0.631 / 0.397 | – | – | – |
        | one branch open, 217 A | 20 nH | 75.2 V, 0.657 / 0.419 | – | – | – |
        | one branch open, 217 A | 25 nH | 76.5 V, 0.662 / 0.423 | – | – | – |
        | *15.9 Ω, all good* | 30 nH | 78.1 V, 0.630 / 0.394 | – | – | – |
        | *15.9 Ω, all good, 217 A* | 25 / 30 nH | 75.5 V, 0.682 / **0.616**; 77.5 V, 0.663 / **0.578** | – | – | – |
        | *15.9 Ω, one branch open* | 20 nH | 75.5 V, 0.641 / 0.411 | – | – | – |
        | *15.9 Ω, one branch open, 217 A* | 20 / 25 nH | 74.8 V, 0.678 / 0.434; 76.3 V, 0.681 / **0.624** | – | – | – |

        Also at 30 nH, all good: 0.5 µH 81.6 V, 0.456 / 0.251; 70 mΩ cold 85.7 V, 0.242 / 0.093.
        - **Not solved: with the highest trip (217 A) it fails at 25 nH, also with 14 Ω.** Sweep by hart, hot slow, steep part, mark 0.5:

          | filter | 14 Ω | 14.5 | 15 | 15.2 | 15.45 | 15.7 | 15.9 | 16.5 |
          |---|---|---|---|---|---|---|---|---|
          | all good | **0.573** | – | **0.633** | – | **0.606** | – | **0.616** | – |
          | one branch open | 0.419 | 0.424 | 0.423 | 0.413 | **0.619** | 0.416 | **0.624** | **0.653** |

          Flat part 0.646 to 0.692, voltage 75.2 to 77.2 V, both fine. **The jumping comes from the counting:** the worst points sit at 74 to 75 V and about 1.5 µs, and the lowered bend is at about 73.6 V there. A point just beside the line counts as flat (0.70 allowed) or as steep (0.5). **So the single passes at 217 A in the table above, 30 nH included, prove nothing.**
        - **audit, 2026-12-23: the lowered bend stays as it is, 15 V over the whole stretch from 1 to 10 µs.** From now on by distance: every point over 0.5 stays at least 15 V below the normal bend. If no filter value between 14 and 16.5 Ω passes in multisim's sweep, the circuit changes, not the mark. No value changes before that.
        - Other runs with 14 Ω at 25 nH: one branch open, 207 A, 76.6 V, 0.641 / 0.410; hot fast 80.9 V, 0.604 / 0.332; cold 88.8 V, 0.260 / 0.103; all good, cold 86.9 V, 0.258 / 0.099. 15 Ω, one branch open, cold, 217 A: 89.1 V, 0.267 / 0.107.
        - **It fails with one branch open at 30 nH:** 0.597 over 0.5, and 90.4 V.
        - **The steep part jumps,** from about 0.42 to 0.6, as soon as the switch-off starts a little later. So the distance to 0.5 looks larger than it is.
        - hart's estimate of the loop is 15 to 20 nH, ±50 %. **The bare board's loop is measured before anything is fitted, pass at 25 nH or less, measuring error included** (audit agrees).
        - **Price of the faster filter, by hand:** short current peaks trip a bit sooner: about 216 instead of 235 A at 3 µs, 195 instead of 199 at 10 µs (for 15 Ω, 14 a little lower). Plug-in, normal switching and a short at a leg have to be run again.
      - **Older proposal, rejected (hart, 2026-12-23): two small flat diodes right at `Q5` and `Q6`, and `R34`/`R35` from 10 to 15 Ω.** Only scanned by hart, to pick values: a copy of multisim's `9d20d95f`, plus one diode model of our own. **It counts only after multisim's runs and audit's reading.** Not in the Loon yet.
        - **Diodes:** two in parallel, one beside each transistor, cathode on `PACK_POS` at the source pads, anode straight to `B_NEG` on `In1.Cu`. So bar, shunts and P− copper aren't in their way. Candidate: Vishay V15PM10, 100 V, 15 A, SMPC (TO-277A), 1.1 mm high, 220 A for a 10 ms half sine ([sheet](https://www.vishay.com/docs/87624/v15pm10.pdf)). By its curve about 0.65 V + 13 mΩ, read by eye up to 30 A and extended by hand to 390. The sheet gives no rating for a few µs. By I²t (about 240 A²s) the pulse is far below, which isn't proof.
        - **Layout limit:** at most 5 nH for each diode's way, vias included (by hand about 2 to 3).
        - `D25` stays: it takes over within a few µs and carries the rest.

        Common to all: `run=short board=pro u10a=207 vgr=2.15 pump=50`. "Cold" is −10 °C, `beta=100 load=0.5`; "25 °C" is `beta=100 load=28`; "hot, fast" 85 °C, `beta=100 load=28`; "hot, slow" 85 °C, `beta=20 load=28`, 0.2 µH. 0.3 µH unless noted, 60 mΩ except "cold 70". Voltage across `Q5` / share of its limit curve. Marks 90 V and 0.70.

        | change | cold 70, 20 nH | cold 60, 20 nH | 25 °C, 20 nH | hot fast, 20 nH | hot slow, 20 nH | 25 °C, 30 nH | hot slow, 30 nH |
        |---|---|---|---|---|---|---|---|
        | none (10 Ω) | **93.2** / 0.26 | **96.4** (multisim) | **94.6** / 0.36 | **90.4** / 0.59 | 82.1 / 0.64 | **fails** (multisim) | 86.0 / 0.68 (multisim) |
        | 15 Ω | 87.2 / 0.25 | – | 88.1 / 0.34 | 84.5 / 0.57 | 76.0 / **0.72** | – | – |
        | 22 Ω | 81.7 / 0.25 | – | 82.4 / 0.35 | 79.7 / 0.57 | 70.5 / **0.81** | – | – |
        | 33 Ω | 75.5 / 0.26 | – | 76.8 / 0.36 | 74.0 / 0.68 | 64.5 / **1.02** | – | – |
        | 15 Ω, `R117` 3.3 kΩ | 87.2 / 0.25 | – | 88.1 / 0.34 | 84.4 / 0.57 | 76.3 / **0.71** | – | – |
        | one diode, 8 mΩ, 3 nH, 10 Ω | 86.8 / 0.25 | – | 88.5 / 0.35 | 86.2 / 0.57 | 78.2 / 0.63 | – | – |
        | the same, 8.2 Ω | 89.0 / 0.25 | – | **90.8** / 0.36 | 88.5 / 0.59 | 80.4 / 0.64 | – | – |
        | two diodes, 6.5 mΩ and 2 nH together, 10 Ω | 86.9 / 0.25 | 89.1 / 0.27 | 88.3 / 0.34 | – | 77.7 / 0.63 | **92.9** / 0.36 | 80.1 / 0.63 |
        | the same, 12 Ω | 85.9 / 0.25 | 89.2 / 0.27 | 88.1 / 0.34 | – | 76.4 / 0.63 | 89.1 / 0.35 | 78.2 / 0.63 |
        | one diode, 13 mΩ, 3 nH, 12 Ω | 86.2 / 0.25 | 89.1 / 0.27 | 87.9 / 0.34 | – | 77.2 / 0.63 | 89.1 / 0.35 | 78.4 / 0.67 |
        | one diode, 13 mΩ, 5 nH, 12 Ω | 86.5 / 0.25 | 89.0 / 0.27 | 86.3 / 0.34 | – | 76.3 / 0.64 | 89.3 / 0.35 | 78.8 / 0.69 |
        | **two diodes, 6.5 mΩ and 3 nH together, 15 Ω: proposed** | – | **87.0 / 0.27** | **85.5 / 0.34** | **80.4 / 0.63** (0.2 µH) | **73.6 / 0.64** | **87.1 / 0.34** | **76.5 / 0.64** |
        | **the same with one of them open: 13 mΩ, 5 nH, 15 Ω** | – | 86.8 / 0.27 | 85.3 / 0.34 | 79.6 / 0.63 (0.2 µH) | 74.1 / 0.67 | 86.9 / 0.34 | 77.0 / 0.68 |

        - **The proposal passes every corner run, with 2.9 V and 0.06 to spare, and with one small diode open 3.1 V and 0.02.** The chart is read by eye, 5 to 10 %, so 0.02 is no real room.
        - A small diode peaks at 217 to 299 A alone, the pair at 292 to 388 A together, 2 to 4 mJ.
        - A gentler switch-off alone can't do it: at 15 Ω the voltage passes, but the slow hot case goes to 0.72. `R117` hardly helps.
        - Returning the gate stage to P+ behind the bar instead of at the transistors gains about 3 V more together with the diode. Alone it goes to 0.71 to 0.76 when hot. Left out.
        - **Not run:** 0.5 µH, 10 nH, 70 mΩ and 0 °C with the final values, `D25` open, the 13 mm between `Q5` and `Q6`, the AFE's inputs while the current through the shunts dies away (14 to 24 µs instead of 2 to 8), normal switching and plug-in with 15 Ω.
        - **The lowest loop hart can defend by layout alone is about 15 nH, not 10** (by hand 12 to 20, ±50 %). With the two diodes the long way matters much less: even 30 nH passes.
      - **Prepared on paper in case 20 nH fails (hart, nothing drawn). It has failed, see the result above: 1 and 2 don't solve it, 3 isn't run.** In audit's order:
        1. **Two `D25` in parallel,** side by side by the lugs: 2.5 to 4 nH instead of 5 to 8, about 3 to 4 less for the whole way.
        2. **`D25`'s anode on `B_NEG`:** takes the shunts out, 1 to 2 nH. The trip and the current reading need a new check.
        3. **A second, small, flat diode right at `Q5`/`Q6`,** which takes the first moment while the current moves over to `D25`. It gets around the bar and most of `D25`'s height. Needs P− brought 45 to 60 mm to the left.
        - **More clamps at `Q1`/`Q2` rather than lower ones (audit agrees; more clamps or two `D25` come first).** The next lower clamp in the series, the 48 V one, starts at about 53 V warm and about 51 V at −20 °C (typical figures for that series, to be checked against the sheet). A full pack has 50.4 V, so that's too close.
        - **No clamp straight across the transistors:** if it fails short, which is how clamps usually fail, the pack can't switch off any more.
  - **It's the fast resistance that counts:** the real part **at 1 kHz only.** The first millisecond of a pulse already has part of the slow one in it and makes a pack look safe (audit). Not the value after seconds (12.8 mΩ a cell, DC, on the sheet): that's about twice as high and makes a pack look safe. **The 775 A are based on the fast one,** the sheet's AC figure. The sheet doesn't name its frequency; 1 kHz is usual.
  - Measured at the pack's plug, four-wire, output on, no load, full, the cells at 40 °C or more. **40 °C isn't the warmest case** (audit): one pack of each kind is also measured at 55 °C, where the program switches off, and the difference is added to the 60 mΩ. **The reading minus the tester's error has to be 60 mΩ or more.** The tester has to stand 50.4 V.
  - Every single pack, before its first use on nerv, and again after any change of cells.
  - **Never two packs in parallel on one nerv.**
  - nerv shows from the fuse's sheet that the 1,000 A hold for DC at 50.4 V with this circuit's inductance, 0.3 to 3 µH (estimated).
- **The pack's own main fuse is now the MEGA 70 V, 100 A,** not the BF1: 24,000 A²s typical (sheet) instead of 42,500. By that it melts after about 40 ms at 775 A and 0.23 s at 320 A. The 24,000 are typical: nerv's fuse opens first only if its whole clearing I²t stays well under the MEGA's **lowest** melting value, which the sheet we have doesn't give. With our FETs failed closed it then has to break the full current alone.
- **Our own trip, if it works** (195 to 207 A, only drawn, not on the board yet): open after about 8 µs and 730 A at worst with 0.3 µH and 50 mΩ, about 22 µs and 300 A with 3 µH and 65 mΩ. By hand, 2 µs for the gates assumed. With 3 µs for the gates and the slowest comparator about 10.5 µs and 830 A (audit).
- **multisim, 2026-12-22, a short behind nerv with the AFE dead: our own trip alone ends it in all 24 runs that gave a result** (board `c908f2a8`, rose#95 `db718b1`, `hv_c908f2a8_short_577_840A.txt`). Slowest FET, 207 A unless noted, 85 °C, whole loop 60 to 87 mΩ, from 28 A. Predicted, nothing measured.

  **Result with audit's count (multisim, 2026-12-22): it passed, no run turned into a fail. *Open again, the loop was incomplete.*** Predicted, nothing measured. 85 °C, 207 A, the worst of all counts, mark 0.7, board `c908f2a8`:

  | loop | 0.3 µH | 0.2 µH |
  |---|---|---|
  | **60 mΩ, our rule** | **0.56** | **0.63** |
  | 50 mΩ, ruled out by our rule | 0.60 | 0.69 |

  - `Q12`'s gain of 20 or 100 gives the same, because the peak current decides. The 1.56 below sat in the tail, at 0.6 A and 12.6 µs: not a real load.
  - **60 mΩ is a measurement every single pack has to pass, not an assumption (Coordinator, 2026-12-22).** That result (open again) depended on it entirely: a tenth to spare at 60 mΩ, nothing at 50. **No measured value written down for that pack: it isn't connected to a robot.** How it's measured: "Rule (Coordinator, 2026-12-22): a pack under 60 mΩ" above.
  - **So no change to the circuit, unless the new runs fail:** no second `Q12`, no coil. If more room is ever needed, the coil helps and speed doesn't: 0.5 µH gives 0.47, 0.7 µH 0.42.
  - ***Withdrawn by audit the same day, open until the new runs.* Was: a pass on paper inside the 60 mΩ rule,** 0.63 at most, 0.69 with 10 % of reading error. Commit: rose#95 `f35ba09`, `hart-check/runs/hv_q5_counts_9ca51d1f_c908f2a8.txt`, 18 runs; the figures in the table are read from it. The chart is read by eye, 5 to 10 %, and the heat model doesn't see hot spots. It isn't a signature for the board: the heartbeat, the redraw and the sheets are still open.
  - Still to run: staying off for a few ms afterwards, nerv's surge curves. The text below is how we got here.

  | loop | peak | current gone after | `Q5`: energy, share of its limit |
  |---|---|---|---|
  | 60 mΩ, 0.3 µH | 602 A | 15.4 µs | 34 mJ, 0.56 |
  | 60 mΩ, 1 µH | 399 A | 13.2 µs | 11 mJ, 0.37 |
  | 60 mΩ, 3 µH | 285 A | 21.5 µs | 5 mJ, 0.26 |
  | 87 mΩ, 0.3 µH | 494 A | 12.5 µs | 27 mJ, 0.46 |
  | 87 mΩ, 3 µH | 272 A | 22.8 µs | 5 mJ, 0.25 |

  - **840 A is never reached,** the trip is faster: 603 A at most. By hand we had the peak too high and the time too short.
  - **Not a clear pass at 0.3 µH.** **The 0.56 isn't an energy count (audit, corrected 2026-12-22):** it's the peak current against the chart's 1 µs line, 602 A of 1,790 × 0.6 at 85 °C. A count with the whole energy as one pulse exists too, it came out lower. The engine's stricter count gives **1.12 to 1.56 at 85 °C, over the limit,** 0.89 with 2 nH in each shunt, and 0.65 at 25 °C. Our mark is 0.7. At 1 and 3 µH it stays at 0.59 or less. **So this isn't solved.**
    - **audit, 2026-12-22, by reading the code and by hand: neither number is right.** The stricter one very likely overstates: it divides all energy so far by the power of the moment, so the last 1 or 2 A become a pulse of 200 to 400 µs, although everything is over after about 15. multisim has to confirm that this is the instant.
    - **The count that holds: the strict one, but the pulse is never longer than the time that has really passed since the transistor started to carry voltage.** Mark 0.7. audit's upper bound with it: **0.71 at 60 mΩ, 0.66 at 87, 0.67 with 2 nH.** The real value should be lower. **So it may pass today, with little to spare.** 50 mΩ and 0.2 µH aren't in that.
    - **The shares in the earlier HV tables of this page probably come from the peak current too,** by the same sum: 734 A at 50 mΩ and 0.2 µH gives their 0.68. So those passes have to be run again with this count.
    `Q5` carries the current alone for 6 to 10 µs at up to 79 V; faster gates would help most.
  - **What a faster switch-off costs in voltage** (hart, read from multisim's earlier runs of `9ca51d1f` and `6d7ca4eb`; nothing new simulated). 60 mΩ, trip at 207 A, slowest FET:

    | `Q12`'s gain | 0.2 µH, 85 °C | 0.3 µH, 85 °C | highest at −10 and −20 °C |
    |---|---|---|---|
    | weak, 20 | gone after 7.8 µs, 75.6 V | gone after 9.4 µs, 79.7 V | |
    | strong, 100 | gone after 2.6 µs, 82.7 V | **gone after 2.2 µs, 84.8 V** | **89.5 V** |

    - **So the slowness is the weak `Q12`, and speed costs 5 to 7 V.** The strong one is already at 89.5 V in the cold, with our mark at 90 and the FETs rated for 100. **There's no room to make every board faster, only to bring the weak ones up to the strong ones.**
    - **Smaller gate resistors are the wrong way:** 4.7 instead of 10 Ω adds 4 to 8 V and saves the weak case only about 0.6 µs (50 mΩ).
    - **The direction to try:** more drive for the weak case, a second `Q12` beside the first or a stronger `Q14`, whose current feeds it. `R34`/`R35` stay at 10 Ω or go up a little, so the strong case doesn't get faster.
    - **That alone probably isn't enough.** By hand the stricter count then comes to about 0.8 to 0.9, not under 0.7, because the first microseconds carry 600 A either way. That's an estimate from the ratio of the two counts in multisim's short runs. **It rests on the count that overstates, so it says little now. The weak `Q12` is tried first (audit).**
    - **What would help more: inductance.** At 1 µH the stricter count passes with today's circuit, 0.53 to 0.59. So a floor of about 1 µH for the loop, next to the ceiling of 2.5. It doesn't help a short right at the pack's own plug unless it sits inside the pack.
      - **The coil is plan B, not drawn (audit).** 1.05 µH alone breaks our own split of at most 1 µH up to the plug. Only 0.7 fits, and only if the pack's own wiring stays at 0.3 or less. Then the pack's share is used up and nothing is left over: 2.5 µH in all are 42 µs at 60 mΩ and 50 at 50 mΩ, the most nerv's fuse was tested with.
      - Before it's drawn: the strong `Q12` in the cold with the coil, ringing with nerv's ceramics when plugged in live, the shunt's reading beside it, and how it's held at 600 A. It doesn't help a short ahead of it.
      - **As a coil inside the pack, by hand, nothing drawn: without a core.** Then it can't saturate, at 603 A or any current. Only a coil that keeps its value at 603 A counts (Coordinator).
      - **Size:** 1.05 µH is 8 turns of 6 mm² wire, about 28 mm across and 30 long, 34 g, 2.2 mΩ, 1.7 W at 28 A. 0.7 µH, enough on top of 0.3 in the wiring: about 23 × 30 mm, 27 g, 1.8 mΩ, 1.4 W. **Whether that fits into the 95 × 97.5 × 122 mm is not checked.**
      - **Place: between `PACK_POS` and the plug,** after the FETs and after `D25`. Then `D25` takes the coil's current when the FETs open, and the coil adds little to their voltage. On the cells' side its energy would go into the FETs and clamps.
      - **Voltage:** at 1 µH multisim has 80.5 V with a weak `Q12`, against 79.2 at 0.3, half of the inductance on each side. **The strong and cold case with 1 µH hasn't been run;** at 0.5 µH it's 88.6 V.
      - **Energy in 1 µH:** 80 mJ at the 399 A multisim sees, 182 mJ at 603 A.
      - It also slows the surge after a plug bounce. **But it uses up part of the 2.5 µH ceiling** nerv's fuse needs, and its field could disturb the shunt's reading close by.
    - A shorter filter than 4 µs lowers the current too, but then a bounce of the plug trips more easily.
    - **Next: multisim runs these with both counts.** Nothing is changed in the drawing before that.
  - **Not shown:** that it stays off afterwards, above 85 °C, and from exactly 0 A (12 runs without a result; from 0.5 A it passes with 581 A, 13.7 µs).
  - **A gap: nerv's breaker with only its shared gate line broken stays half on, 10 to 90 A for 0.1 to 0.5 ms. Neither our own trip (from 193 A) nor the AFE's short-circuit trip (from 136 A) sees that.** Ours acts once nerv's transistor has run away and about 200 A flow. With the gate itself open it stays fully on, up to 771 A if nobody ends it: that's the case in the table. **nerv holds each gate at its own pad now, multisim runs that case again. The half-on state has to be gone there;** our trips don't have to see it (Coordinator).

**Plug opens for a moment under load and closes again:**
- **nerv's surge of 284 A (300 µs break, 28 A, 300 µF) trips the pack,** its surge of 206 A probably doesn't; figures from nerv's real curves further down. Then the pack stays off until the whole start-up test. 75 to 96 A don't trip it.
- **Signal contacts open as well for more than 0.28 to 0.39 ms: `S3B` switches the pack off for good.** No surge then, but the robot falls.
- **Gap found, fix chosen ("Off stays off" below): `S3` has no filter.** It goes straight to the AFE's `DFETOFF`. TI gives no time for that pin, and says the AFE switches the FETs on again by itself once the pin is back (SLUUBY2B 6.5). **So a short break of `S3` alone could make our own pack open under load and close again, onto an empty bus and without precharge: just the surge nerv is worried about.** Fix in `NEXT_LAYOUT.md`.

**Trip current over time, for nerv's and our order** (by hand; from 28 A, then a constant current; the time until the filter reaches the trip level). For the FETs to open add 1 to 4.5 µs on our own trip. On the AFE's add its delay, for which TI gives no maximum, and up to 20 µs for the gates.

| current | own trip, 193 to 207 A, 4 µs ± 6 % | AFE, 160 A ± 15 %, about 15 µs |
|---|---|---|
| up to 135 A | never | never (its slower steps: 80 A for 100 ms, 68 A for 0.4 s, 28 A for 5 s) |
| 150 A | never | 27 µs or never |
| 200 A | 9 µs or never | 11 to 39 µs |
| 250 A | 2 to 7 µs | 7 to 20 µs |
| 300 A | 0.7 to 4.6 µs | 5 to 14 µs |
| 400 A | 0 to 2.8 µs | 2.5 to 9 µs |
| 775 A | 0 to 1.2 µs | 0 to 4 µs |

- Corrected after audit's reading: the first figure now counts the shunts' inductance, 2 nH each at most (Vishay). With it half of a fast edge goes straight through our own filter.

**The pack's part of the shared table with nerv: lowest and highest trip for each duration** (all trips together, by hand). A constant current for that long. **Below the lowest nothing trips, above the highest it surely trips, in between it depends on the board.**

| lasts | lowest | highest | which one is lowest |
|---|---|---|---|
| 2 µs | 255 A | not sure to trip | own trip |
| 3 µs | 235 A | 695 A | own trip |
| 5 µs | 215 A | 370 A | own trip |
| 10 µs | 199 A | 235 A | own trip |
| 20 µs | 162 A | 209 A | AFE short circuit |
| 30 µs | 147 A | 207 A | AFE short circuit |
| 50 µs | 138 A | 205 A | AFE short circuit |
| **0.1 to about 90 ms** | **136 A** | 185 A | AFE short circuit |
| 0.1 s | 71 A | 185 A, 89 from about 0.11 s on | AFE, 80 A step |
| 0.4 s | 59 A | 89 A, 77 from about 0.45 s on | AFE, 68 A step |
| 1 s | 42 A | 77 A | overload stop |
| 2 s | 35 A | 77 A | overload stop |
| 3 s | 33 A | 60 A | overload stop |
| 5 to 6 s | 27 A | 45 A at 5 s, 29 A from 6.1 s on | AFE, 28 A step |

- **Corrected after audit's reading (2026-12-22):** the lowest values up to 50 µs count the shunts' inductance (2 nH each at most) and no longer the comparator's delay. They're for a current that jumps at once; real leads are slower, so multisim's curves count in the end. The AFE's times of 99 and 425 ms are nominal, TI gives no tolerance.
- Up to 90 ms from 28 A before, from 1 s on from 26 A before (lowest) or 0 (highest). The highest at 3 and 5 µs also count from 0 (audit; from 28 A 630 and 350). The own trip and the overload stop are only drawn; the AFE's settings are planned. Filter tolerance of the AFE ± 10 % and its delay of up to 15 µs are assumed, TI gives no maximum.
- **It's also the pack's limit for a sit or a stumble:** the averages count, so several peaks add up.
- **Coming back by itself:** never, for any of them. Own trip and overload stop latch in hardware, for the AFE's trips that's firmware that doesn't exist yet.

**Order wanted (Coordinator, 2026-12-22):** 1. neither trips on walking, a stumble or a bounce of the plug; 2. a short behind a port switches off only that port; 3. with a dead short on the bus either may open first, both within their limits, neither comes back by itself. The surge gets smaller first; our trip goes up only as a last choice.

- **Aim before that (Coordinator):** nothing trips on a stumble or a bounce of the plug, and in a real short nerv's breaker comes first. Better to make the surge smaller than to move our trip up.
- **For a surge: peaks up to 130 A trip neither, however long they last under 100 ms, if they stay under 70 A after that.** Higher ones depend on how fast they die away.
- **A dead short right on nerv's bus: either may open first. By hand nerv's next breaker does** (`electronics/nerv/TRIP_ORDER.md`, nerv's own simulation, not confirmed by multisim). Before that it would have tripped ours as well. nerv's peaks of 169 to 216 A, zero after 3 to 11 µs, put through our filters by hand as a triangle, 0.3 to 2 µH, from up to 64 A: **at most 181 A at our own trip (acts from 193) and 112 A at the AFE (from 136). Only 6 % in hand at 2 µH.**
- **6 % is too thin to rely on (Coordinator, 2026-12-22). Until multisim confirms it, the pack may trip first, or both may.** What the robot does then:
  - **The legs lose power either way,** because a dead short on the bus also ends with nerv's breaker open. A standing or walking robot falls. So the order doesn't decide whether it falls, and until this is confirmed it stays in the overhead support.
  - **What's different if the pack trips:** all 48 V are gone, nerv's own supply too. nerv can't report or store anything any more, the brake has no supply from the pack, and a head without cells goes dark.
  - **The pack stays off.** Our own trip latches in hardware (drawn, not on the board yet). For the AFE's trips that needs firmware that doesn't exist yet. The pack's processor runs from the cells and has to store which trip it was, also firmware to write.
  - **No restart by itself or by a button alone:** find the short first, then the whole start-up test with precharge.
- **nerv's two plug curves through our filters (by hand, shunts at 0 and 2 nH):**

  | break | peak | at our own trip, 193 to 207 A | at the AFE, 136 to 184 A | pack |
  |---|---|---|---|---|
  | 100 µs, no motor capacitors, 28 A | 206 A | 158 to 174 A | 109 to 111 A | **probably stays on,** 10 % between two hand sums |
  | 300 µs, 300 µF, 28 A | 284 A | 263 to 272 A | 229 to 230 A | **trips for sure** if nerv doesn't cut the surge short |
- **So the plug decides, not the trips:** nerv asks for no break over 10 µs and at least 300 µF on the bus (`UPRIGHT_TRIAL.md`).
- **Inductance:** nerv's planned fuse is tested with a time constant of up to 50 µs (nerv, from the maker's sheet). At our lowest 60 mΩ that's 3 µH for the whole loop. **Goal 2.5 µH: at most 1 µH for the pack up to its plug, 1.5 for the rest.** Assumed, to be measured on the first pack.

### Dead chest blowers: the pack switches itself off

Coordinator, rose and nerv, 2026-12-22. **On paper. No firmware for it exists on either side, nothing is tested.** The chest gets to about 50 °C, 60 or more is possible (rose, by hand). So 15 minutes after sitting down everything goes off, without the main computer.

- **nerv** reads the blowers' speeds and the air, sits the robot down, knows from joint angles and its own tilt sensor that it's sitting, and opens all ports and its breaker after 15 minutes. Its own supply and the panel sit ahead of the breaker, 5 W and more. **Only the pack can cut those.**
- **First and second way are the plan, together. The third is the last resort and stays last (Coordinator, 2026-12-22).**
- **First way, the normal one: nerv asks over CAN.** The pack switches its discharge side off if all three hold: nerv says "sitting, breaker open", the message is fresh and complete (counter, checksum, several in a row), and the pack itself has measured under **0.8 A** for 10 s. **Never on the message alone,** or one wrong message drops a standing robot.
  - **Not in use for now (nerv, 2026-12-22):** nerv's proof of "really sitting" waits until rose has simulated whether the motors can still catch the robot while the torque is taken away slowly. Until then nerv doesn't send "sitting, breaker open". So only the second and third way are left, and the second waits for the two measured currents. **Until one of the first two works, a robot with dead blowers has only the last cut.**
- **Second way, works with nerv dead: the pack by itself.** A cell at **48 °C** or more **and** under 0.8 A without a break for 15 minutes: off. (Corrected 2026-12-22: it said 50 °C, but there the pack already cuts, see the third way. Proposed, for the Coordinator and audit.)
- **Neither can act while the robot stands:** standing on its own takes at least 3 A, probably 7 to 12 (nerv, estimated). With the breaker open nerv and the panel take 0.2 to 0.3 A. The 0.8 A lie between, a factor of 2.7 to the lower side and about 4 to the upper. Both ends to be measured. Hanging in the support it may draw less; switching off is harmless there.
- **The 0.8 A don't count until both ends are measured (Coordinator, 2026-12-22):** sitting with the breaker open, and the lowest current of a robot standing on its own, also leaning or with locked joints. Same bench list as the friction. audit agrees with 48 °C, 0.8 A and 15 minutes on paper, under the same condition. Until then neither way is switched on in firmware or goes into a robot, or a wrong number could drop a standing robot.
- **One minute before, there's a warning. Who can notice it (Coordinator's question, 2026-12-22):**

  | way | how a person is told | if that's missing |
  |---|---|---|
  | **1, nerv asks** | nerv, over the panel's sounder and light. The panel hangs ahead of the breaker, so it still has power. Agreed by nerv and kore: red slow blink with four quick beeps every 3 s, then the known "last 20 s", red fast blink and fast beeps | sounder broken: silent. The robot has been sitting with its ports off for 15 minutes by then |
  | **2, nerv dead** | **nobody is told today.** The panel gets its 5 V from nerv, so it's dark and silent. The pack's four lights are on its board, inside the chest | at under 0.8 A nothing holds the legs any more, once that's measured. So nothing falls, but nobody is told either |
  | **3, too hot** | nerv alive: panel sounder and red light from `sit_now` at 48 °C. **nerv dead: nobody is told today** | **the robot may be standing, and then it collapses without warning** |

  - The head's speaker is planned, not built, so it doesn't count here.
  - **Decided (Coordinator, 2026-12-22): a sounder on the pack itself,** in the next layout, loud enough through the closed chest. It has to work with nerv dead and the panel dark, so its own power from the cells and its own trigger. How: `NEXT_LAYOUT.md`, row 10. **Until it exists and has been heard, ways 2 and 3 have no warning when nerv is dead: only in the overhead support, nobody near.**
- Whichever way comes first ends it, the other then does nothing. Neither ever switches back on.
- **Third way: the cut by cell temperature, whatever the robot is doing. At 50 °C, but not in the first 20 s after `sit_now`; from 55 °C at once** (`battery/BMS.md` §5a). **Then the legs lose all power at once. A standing or crouching robot collapses, without holding itself. Nobody may be under it or right beside it.**
- After any of the three it stays off until a person starts it, with the whole start-up test. The pack stores which way it was.
- Both new ways are firmware. If the pack's program hangs, only the last one is left, in the AFE.
- **The blowers can also be off on purpose:** with a cell in the head, "gas" stops them for good (kore and the Coordinator, 2026-12-22, on paper). Then the chest warms up the same way, and the same ways switch the pack off.
- **Sensing dead blowers besides their speed (rose, 2026-12-22, proposed):** one sensor in the air at the top, under the neck plate between the shoulder motors, 55 °C for a minute; one beside the pack. Up to about 45 °C is expected in normal walking, by hand. The heated-box test sets the real value.
- **"Sitting" for nerv means all of this, read by itself (nerv, 2026-12-22, not programmed):** its own sitting motion has reached the end; hips, knees and ankles of both legs within 4° of rose's end pose; its tilt sensor is still; for 10 s nothing moves and hardly any current flows; **and the proof: it takes the torque away slowly, and the robot stays put.** Only then do the 15 minutes start. In doubt: not sitting, legs stay powered, loud warning.
- **Decided (Coordinator, 2026-12-22): the sit has to end in a pose that holds without power and without relying on friction:** by its shape, a hard stop or the floor. rose has it. Friction changes with wear and warmth, so nothing may depend on it. It's measured all the same (today's pose needs about 2 N·m per joint, by simulation), on the bench list with rose and brake.
  - **Today's pose doesn't meet it,** sideways only friction holds it. **rose has found one that does, in simulation (2026-12-22, nothing drawn):** rests that only touch when the leg is folded, thigh in a groove at the pelvis, calf in one at the thigh. It holds with no friction at all and the motors off, also on a 3° slope and with a 10 N push there; 20 N only on a flat floor. `body/sit/SIT.md`, #192. **Still missing: arriving in it from a real sit without friction, and the rests on a drawing. Until then nothing changes below.**
- **Until that pose exists:** the legs stay powered, there's a loud warning, and if nobody comes the third way ends it, with a robot that collapses. **So until then only in the overhead support.**

### Off stays off

Coordinator and audit, 2026-12-22. From the drawing, the settings and TI's manual (SLUUBY2B). **No firmware for it exists, nothing is simulated or measured.**

**`S3` comes off the AFE's `DFETOFF`.** It can open alone: a worn contact, a broken wire, `J6` pin 3, `Q23` or `R98`. Then only `S3B` and the latch switch cut, and both latch.
- `S3B` never acts under 0.28 ms and always from 0.39 ms (by hand). **A break of 1 ms still drops the robot, for good.** A longer filter isn't possible: the pack has to be off before the power contacts part.
- **A third way stays, in the program:** `UNP_SENSE` says `S3B` or the latch switch is open, and `DSG_SENSE_N` says the gates are still on a few ms later: `DSG_PDSG_OFF()` to the AFE. It needs neither `SUP_H` nor the latch.
- `S3` alone open: report it, the robot sits down, no new start until it's found.

**The AFE's own trips:**

| trip | comes back by itself |
|---|---|
| `OCD1` to `OCD3` | only with charging current, if the recovery threshold is set that way |
| **`SCD`** | **after its recovery time alone** (factory: 5 s) |
| **`CUV`** | when all cells are over 3.24 V, which they can reach without load |
| temperature, host watchdog | when the cause is gone |

**So:**
1. **Every AFE trip that opens discharge sets our own latch.** The processor sees `AFE_ALERT`, sends `DSG_PDSG_OFF()`, then `LOW_TEST` or `UNP_TEST` high until `TRIP_SENSE_N` is low.
2. **`Protections:Recovery:Time` and `SCD:Recovery Time` to 255 s,** the most the AFE takes. With the processor hung, the heartbeat sets the latch after 24 s at most, 40 with every allowance (audit), long before. This is what makes it independent of the program. The first one also delays coming back after charging and temperature faults, from 3 to 255 s: fine, our own rule waits 5 minutes there anyway.
3. **`SCDL` on, latch limit 1.** `SCDL_CURR_RECOV` and load detection off, `Counter Dec Delay` 255 s. To check on the bench: whether the counter running down lets it go by itself. By TI's table 5-14 it doesn't, the text isn't clear. Not critical, because 255 s are longer than the heartbeat.
4. All read back before every start. Anything different: FETs stay off.
5. **After an AFE reset: FETs off, treated as a trip.** The factory setting does that: `Mfg Status Init` 0x0040, so `FET_EN` is 0 and no FET goes on without a test command. Body diode protection works in that state too, but it needs one FET already on, and both are off (audit).
6. **One way remains that no time stops: the AFE's body diode protection.** With discharge off, the charge FETs on and enough charging current it switches discharge on by itself, for as long as that current flows (SLUUBY2B, end of 5.2.3.1). Only our own latch holds against it. After a short circuit it can't happen as long as the charge FETs open too: `SCD` in `CHG FET Protections A` (bit 7, on at the factory, 0x98) stays on and is read back. After overcurrent and undervoltage they stay on, so there it takes a charging current from outside. For that nerv's input diode has to have failed: a second fault, not impossible (audit).
7. **Bench, before anyone is near:** each trip once under load, with the processor running and once stopped. The output must not come back within 5 minutes. If 1 or 2 doesn't work there, it needs hardware.

## When the charge switches open by themselves

**The pack hangs on `VIN_RAW`, the pack side, see [`electronics/BUS_VOLTAGE.md`](../BUS_VOLTAGE.md).** Its parts on the output are meant for short events up to 94 V, as long as nerv's clamps live, not for a lasting 94 V (`R78` below).

For `electronics/BUS_VOLTAGE.md` (brake and audit asked, 2026-12-22). `Q1`–`Q4` let current into the cells. **From the drawing and the planned settings. No HV firmware exists, nothing is simulated or measured.**

| cause | opens at | after | who does it |
|---|---|---|---|
| **cells warm** | **over 45 °C, under −10 °C** | the firmware's reading, about 1 s, then 0.5 s of warning over CAN | firmware. The AFE's own backup temperature and delay: **not set for HV yet** (LV: 52 °C) |
| one cell too full | 4.25 V, really 4.235 to 4.265 V (chip at 0 to 60 °C), 4.225 to 4.275 V outside that | 0.5 s | AFE, without the processor once it's been set up |
| backup, one cell too full | 4.30 V, really 4.28 to 4.32 V, 4.25 to 4.35 V outside that | 1.8 to 2.2 s | `U2` and its latch, alone. **Opens the discharge side too, stays off** |
| a cell-sense wire broken | – | about 4 s | `U2`, the same |
| too much charge current | 25 A (`battery/BMS.md`) | 1 s | **not in the HV settings yet** |
| short circuit, FETs or chip too hot, processor hung, the pack's 5 V gone | – | short circuit: µs, processor: 20 to 24 s, 5 V: under 1 ms | several, mostly both sides |

`U2` doesn't measure temperature: its input for that sits on a fixed resistor.

- **The common case is a warm pack, not a full one.** Walking is allowed up to 48 °C, but above 45 °C charging is blocked. While the robot draws current the AFE closes the charge switches anyway, to spare their body diodes. When the current turns round it opens them again; TI gives no time, it decides every 250 ms. **So with cells between 45 and 50 °C the pack doesn't hold the voltage down, at any charge level.**
- **It's a case for the brake's sums, not a footnote (Coordinator, 2026-12-22):** walking warms the pack, and walking is when a stumble happens. So the braking energy has to have somewhere to go with a pack that takes nothing.
- **A full pack, by hand, 20 mΩ a cell:** a cell resting at 4.15 V passes 4.25 V from about 5 A inwards. 5 A for 0.5 s is about 130 J. **So one fall with 170 J can just do it,** an aged or cold pack sooner. A short, hard burst is over before the 0.5 s, and then the cells take it.
- **So don't count on the pack as a clamp.** Healthy, cool and not full it takes energy; nothing guarantees that.

**What 64 to 94 V from outside do then:**
- **The cells are safe as long as `Q1`–`Q4` hold:** they block the difference, about 44 V with a full pack and 64 V with an empty one, and are rated 100 V. The discharge switches don't help: their body diodes conduct inwards.
- **`D1` (SMDJ58A) sits right on the pack's output, whatever the switches do.** It starts at 64.4 to 71.2 V and reaches 93.6 V at its rated current. It's made for a pulse of about 1 ms, **not for 170 J.** Then it fails, probably short, as brake writes about nerv's. A short there pulls the pack side down; the pack's own short trip cuts the cells off, and nerv's side has to break its own current. If it fails open, nothing on our side limits the voltage.
- **Not good for a lasting 94 V: `R78`.** With the discharge side off or on, about 19 mA run from the output through it into `D18`: about 0.4 W in a part for 0.1 W. It burns, most likely open, and then the discharge side stays off. `PACK` and `LD` get about 3 mA and stand it. The other parts on the output haven't been checked for a lasting 94 V, only for a short spike.
- **Nothing else in the pack takes energy.** The clamps `D21`–`D23` sit on the cells' side, behind the open switches.

## Backup overvoltage latch

**When it trips, the robot loses power at once and may fall.** It stays off until someone opens the pack and shorts `TP4` to `TP5`. If a cell is still too high, it trips again.

- `U2` turns on a two-transistor latch (`Q15`, `Q16`) fed from the cells, so it needs neither the AFE nor the MCU.
- The latch ties both gate drives to their sources through `Q13` and `Q14`. 4.7 kΩ from each AFE pin lets it win against an AFE output stuck high (2.3 mA against about 5 mA available, by hand).
- Both banks open, because robot current through the charge FETs' body diodes would be about 90 W at 100 A.
- Latched drain on the cells: about 0.4 mA, about 10 mAh a day.
- It doesn't cover a charge FET that has failed short.

**One failed part.** A latch part that fails "on" opens the output: noticed at once. One that fails "off" is silent, so production has to trip the latch once and check it, and every battery service again once the test pads exist (`battery/SERVICE.md` step 9, `NEXT_LAYOUT.md`). A leaking `Q13` could hold the charge bank off while the AFE reports it on: firmware must compare `BAT` and `PACK` and raise a fault at a drop of about 0.5 V or more. The RP2350 reads the latch on GPIO8 (low = latched), but that doesn't find a silent failure.

**Threshold.** Our design limit is that the backup acts before any cell passes 4.35 V, tolerance included. It is deliberately conservative. `U2` is therefore the BQ7721603: 4.30 V, 2 s.

| | chip at 0–60 °C | −40–110 °C |
|---|---|---|
| main protection, AFE `COV` 4.25 V, 0.5 s | 4.235–4.265 V | 4.225–4.275 V |
| backup, BQ7721603 4.30 V, 1.8–2.2 s | 4.28–4.32 V | 4.25–4.35 V |

- **Order.** The main protection acts at least 1.3 s before the backup. Outside 0–60 °C the two bands overlap by 25 mV: a cell held at 4.25–4.275 V could trip the backup alone. Setting the AFE one step lower (4.20 V) would remove the overlap, but then the 50.4 V "full" charge setting would trip it.
- **What can push a cell that high.** Today only a charger. nerv has no brake, and its input diode lets no regen into the pack.
- **If nerv becomes two-way,** the limits in `battery/BMS.md` §5 hold every cell at or under 4.20 V, 50 mV below the backup's lowest trip at any temperature.
- **Warning.** If a cell is still above 4.28 V after the AFE should have acted, the pack sends a fault frame, about 1 s before power is lost.

**A broken cell-sense wire also trips it** (4 s delay): the robot then loses power because of a loose sense lead. The firmware has to warn when a cell reading jumps.

**Head pack.** Same limit, so its `U2` changes from BQ771806 (4.35 V) to BQ771800DPJR: 4.30 V, 4 s, same package, same pins and same active-high output.
- Highest trip 4.324 V at 60 °C and 4.344 V at −40 °C. By interpolation it stays under 4.35 V up to about 100 °C; TI's figure at 110 °C is 4.354 V.
- It covers 2 to 5 cells; our 3-cell wiring is TI's.
- The charger is set to 12.45 V ±0.5 %, at most 4.17 V a cell. If firmware never sets it, its 3-cell default (12.6 V) gives at most 4.22 V. The lowest trip at 0–60 °C is 4.276 V, so there is 55 mV or more if the cells are equal. This trip blows the fuse for good, so imbalance matters:

| charger setting | charger's highest total | a cell trips the backup if it runs above the other two by |
|---|---|---|
| 12.45 V, set by firmware | 12.512 V | 158 mV |
| 12.6 V, chip default | 12.663 V | 82 mV |

- **The charger doesn't react to one high cell.** The BQ25713 sees only the total, so it keeps charging.
- **What should stop it first:** the AFE, now set to open charge at 4.20 V after 0.25 s, well before the backup's 4 s. The firmware used to leave it at the factory 4.35 V, above the backup's 4.30 V, so the fuse would have blown first (fault 19).
- **Now in the firmware library:** the AFE stops charge at 4.20 V, and the firmware at 4.17 V on the highest cell. Balancing isn't switched on yet.

## Stopping charge permanently

For a charge FET that has failed short. The interrupting fuse is Littelfuse MEGA 70 V, 100 A (pro) and 125 A (max): 2,500 A at 70 V DC in Littelfuse's sheet (09/07/2023, read from a reseller's copy), twice the 1,200 A estimate. The sheet gives no time constant for that rating; ours is about 24 µs with 1 µH assumed. The 125 A part carries 101 A at 65 °C and 90 A at 85 °C. Max now opens at 67.8 A at most when sustained, in the AFE's hardware, so that is enough. Pro: 84 and 75 A against 61.6 A.

**Decided (Coordinator, 2026-12-22): a second charge switch, on both packs,** instead of a Setfuse. The Setfuse couldn't be shown safe on max: it may open before the MEGA, above its 1,000 A rating.

**Open item: the MEGA's time constant.** Its sheet gives none for the 2,500 A at 70 V rating. Our worst L/R is about 24 µs (1 µH and 42 mΩ, both assumed). DC fuses are usually tested with time constants in milliseconds, which is harder on them, but that isn't stated for this part, so it proves nothing. **24 µs is not a pass:** the simulation has to run a range, up to milliseconds. Ask Littelfuse when Cam allows it.

## Second charge switch

Designed on paper. **Not in the loon yet:** it splits the B+ bar, so it goes in with the new lugs and bars.

`J1` (B+) → **`Q19`, `Q20` (new)** → `CHG_MID` → `Q1..Q4` → `FET_MID` → `Q5..Q8` → P+

| new part | connection |
|---|---|
| `Q19`, `Q20` IPT015N10N5 | sources on `B_FUSED`, drains on `CHG_MID`, 47 Ω per gate, 16 V zener and 10 MΩ gate to source |
| `U8` BQ76200PW, high-side driver with its own charge pump | `BAT` (2) and `PACK` (11) from `B_FUSED` through a diode and 100 Ω, 1 µF and a 75 V zener; `VDDCP` (1) 470 nF to `BAT`; `CHG` (16) to the gates; `DSG_EN`, `PMON_EN`, `PCHG_EN` to `B_NEG`; `CP_EN` to `CHG_EN` |
| `CHG_EN` (4) | pulled up from `B_FUSED` by 2.2 MΩ, clamped at 5.1 V. Pulled low by the latch (BAT46, from `LAT_N`) or by the MCU's test transistor |
| `CHG_MID` | replaces `B_FUSED` on `Q1..Q4` sources, `D8`, `R38`, `Q11`, `Q13` and the right-hand part of `BB1` |
| test reading | `FET_MID` through 4.7 MΩ / 300 kΩ to RP2350 pin 40 (ADC); test transistor on pin 14 |

**Independence**

| | first switch | second switch |
|---|---|---|
| sense | AFE `U1` | `U2`, own filters |
| driver and gate supply | AFE charge pump | `U8`, own charge pump |
| supply diode and filter | `D7`, `R23` | own |
| latched off by | – | `Q15`/`Q16`, needs no MCU or AFE |
| MCU can | open and close (through the AFE) | only open |

- Nothing on CAN can clear the latch.
- The latch also opens the first switch and the discharge FETs, as before: otherwise robot current would run through the body diodes.
- **Still shared:** the cell harness `J2` (a broken wire trips `U2`, so it fails open), the cells and the B+ lug. I found no single part whose failure closes both switches.

**Test at every start.** Charging stays off (`charge_limit_A` = 0) until both switches pass. Each is opened in turn while the other stays on:
- **On a robot:** with a small load, the drop from B+ to `FET_MID` must rise by about 0.5 V, the FETs' body diodes. A shorted switch shows no change. That is about 36 steps of the RP2350's converter, compared with a reading taken just before.
- **On a charger:** the current must fall to zero while P+ stays above B+.
- No result counts as a failure. The minimum load for a clear reading has to be measured.

**One surge, both switches**

| event | first switch | second switch |
|---|---|---|
| short on the output | carries the current, blocks nothing: `DSG` opens it | same |
| B+ kicks up to about 82 V as the short opens | AFE pins limited by 4.7 kΩ and 75 V zeners (85 V maximum) | `U8` limited by 100 Ω and a 75 V zener (`BAT` 86 V maximum, because its output sits 14 V higher and may reach 100 V) |
| surge or wrong charger on P+, up to 93.6 V at `D1` | one switch may take all of it: about 63 V with the pack at 30.4 V, FETs rated 100 V | same |

They share the FET type, but not the driver, clamp, supply filter or place on the board. **The shared FET type is a weakness:** a surge that kills one can kill the other. By hand only so far. Simulation has to show that one event can't short both, and has to run the surge again with one FET already shorted.

**Cost:** about $8–9 a pack at 100. Two FETs at $3.23 (DigiKey, undated listing), driver $0.5–2 (LCSC to Mouser listings), small parts about $0.5 [est].
**Loss:** 0.1 W at 12 A; about 3.3 W cold and 5 W hot at 66 A.
**Board space:** the FETs need about 21 × 12.5 mm. A home for everything, on paper only, not tried in the layout tool:

| part | place (mm) | what has to move |
|---|---|---|
| clamps `D21..D23` | stacked at x 2–12, y 30–50, between the B+ and B− lugs | `R55`. Tight: the B− eye starts at y 51.4 |
| `Q19`, `Q20` | stacked at x 15–27, y 18–39; current runs left to right into `BB1` | – |
| driver `U8` and its parts | x 22–27, y 40–52 | `D9`, `R39`, `R34` |

## 5 V supply and isolated CAN

In the loon, not simulated or built.

- **5 V cut-off, for `U7`'s upper transistor shorting (drawn 2026-12-22, not simulated, not placed).** Without it the 5 V line passes 6 V after 1 to 10 µs, reaches about 49 V after 1.5 ms and stays there. That takes the AFE, the processor and our own short-circuit trip with it. The circuit is nerv's, with values for this board:

  | part | does | why not nerv's value |
  |---|---|---|
  | `F1` Bel 0685F1250-01 | opens the feed. 63 V DC, breaks 50 A at that voltage | same part |
  | `R90` 2.2 Ω, pulse-proof 2512 | keeps the fault under 24 A at 58 V, half of what `F1` breaks | nerv's 1 Ω would allow 48 A here |
  | `D40` SMBJ12A | holds `+5V_RAW` under 20 V until `F1` opens; sees the converter side only, never 58 V | same part |
  | `U11` TPS259470A | opens at 5.65 to 5.87 V, lets go at 5.14 V or higher | same part, larger divider, see below; limit 1 A, not 2 |
  | `R143` 1 Ω behind it | holds the current back while `U11` opens | nerv has 50 mΩ, for 1 A of load. We need about 0.27 A, so more fits |
  | capacitors | 5 × 22 µF ahead, 4 × 22 µF behind, all 25 V | nerv has 5 × 22 and 4 × 100 |
  | `D41`, `Q37` | switch `U7` off above about 7.5 V if its feedback is lost | same idea |

  **Highest 5 V, by hand: 5.47 V.** The weakest chips take 6 V: the AFE's `REGIN` and `U6`. Counted at 58 V, coil saturated to 0.5 µH, input capacitors full and 10 % over, only the over-voltage input acting.

  | case | highest 5 V |
  |---|---|
  | `U11` reacts in 2.4 µs, twice TI's typical. Capacitors ahead 40 µF, behind 24 µF, about a third of what's printed on them | 5.47 V |
  | three times TI's typical, 3.6 µs, same capacitors | 5.88 V |
  | its fast current trip works too (1 µs) | 5.28 V |

  - **"With the maker's worst times" can't be met on paper:** TI gives 1.2 µs typical and no maximum. As for nerv, twice that is assumed and a bench test decides, before `U1` is fitted.
  - **`U11` has to come back after its own test** (found by audit, 2026-12-22). It lets go only at 1.076 V or less on its input. With nerv's divider that's 4.82 V, below what `U7` makes, so it would have stayed off until the cells were disconnected. With `R138` = 37.9k it lets go at 5.14 V or higher; `U7` gives 5.07 V at most. 0.07 V are left for ripple, to be measured.
  - **The price:** if the feedback is lost, +5V can stand at up to 5.87 V for good, 0.13 V under the weakest chips' limit.
  - **Hot and cold, audit's sum with Samsung's typical curves** (trip at 5.81 V): 5.45 V at 2.4 µs and 5.95 V at 3.6 µs, worst at 85 °C. The capacitors keep 43 to 46 µF ahead and 34 to 37 µF behind. So three times TI's typical delay is the end of the road; the bench test runs warm and cold.
  - Lowest 5 V: about 4.6 V, `U6` wants 4.5.
  - `R90` takes about 0.1 J in 0.1 ms while `F1` opens. The resistor type isn't chosen; its maker's pulse curve has to allow that.
- **FETs off without 5 V, processor or AFE (drawn 2026-12-22, not simulated).** `Q39` holds `Q40` off for as long as +5V is there. Without it `R147` turns `Q40` on straight from the cells:
  - **Discharge:** through `D42` it sets the latch of our own short-circuit trip, so the FETs stay off when the 5 V comes back.
  - **Charge:** through `D43`, the way the overvoltage latch does it. No latch of its own.
  - **5 V too high:** `Q38` does the same at once, at about 7.5 V ahead of the cut-off, while the 3.3 V is still up.
  - **5 V fading, new since multisim's run (2026-12-22): `U12` switches the FETs off at 4.06 to 4.23 V.** Before that it was left to `Q39`'s threshold, down to 1.0 V when hot. `U10` is dead below 2.7 V, so only the AFE was left in between.
    - **What failed without it:** a dead short in that gap reached 0.94 of the safe area at 85 °C (limit 0.70) and up to 91.5 V at 25 °C. Just before it, between 3.3 and 2.85 V, up to **1.78:** `U10` trips, but loses its supply before the latch has set, and the gates come back up into the short.
    - **The part: TI TPS3700,** the same as LV's `U9`. Falling threshold 0.387 to 0.400 V, rising 0.404 at most, −40 to 125 °C (SBVS187G p. 6). With `R160` and `R161` (0.1 %) and 25 nA into its input: off at 4.06 to 4.23 V, on again at 4.28 V at most. (`R160` was 316 kΩ at first: 3.89 to 4.05 V, too little time.)
    - **Its output stays low down to 0.8 V,** also when its own supply is too low (same page, note 3). A reset chip such as TI's TLV803E doesn't fit: 4.2 V ±2 % reaches into the normal dips, and the next one down is 3.3 V. Diodes' APX803S at 4.00 V would fit, but takes only 6 V and is made for 85 °C.
    - **Fast enough by hand, not guaranteed. Worst case to run: 54 µs, three times typical (Coordinator).** With about 15 µs for the slowly growing overdrive, 5 µs until `U12` has emptied `C98` and 5 µs until `R147` has charged `Q40`'s gate (audit), that's 79 µs: +5V is at 3.5 V by then. **If multisim's worst corner leaves under 10 µs, the circuit changes (Coordinator).** It falls by about 7 mV per µs (0.3 A, capacitors at half their value, multisim). **Run by multisim at `99762bd2`, worst corners (2026-12-22): it passes with at least 36 µs to spare at 0.42 A on +5V, 20 at 0.5 A, 10 at 0.6 A, none at 0.7 A.** **Not counted as passed yet (Coordinator): it only holds up to about 0.6 A.** Highest load with the FETs on, by hand: 0.46 A, of which the board 0.12 (no maximum from the makers, about four times typical for the processor) and `U6` with its output shorted 0.345 (TI: 245 mA typical, no maximum; 1.4 times assumed). multisim gets 0.5 A to run. Starting and `Q17` switching on take more, but only with the FETs off. **To measure on the bench: over 0.6 A it no longer holds.** FETs off 69 to 106 µs after 4.06 V, not my 79. All shorts from 0 to 90 µs after 4.06 V pass, 0.67 of the safe area at worst. The older "94 µs" and "passes from 3.4 V up" are withdrawn: that model set the latch too fast. **`C87` must not get smaller,** it carries the latch across 0.1 to 0.2 ms at 30 V, hot. TI gives 18 µs typical and no maximum. **`Q40` has to be onsemi's BSS123L** (21.5 pF, 2.0 V at most); others take 10 to 25 µs or more there. **If +5V itself is shorted it falls much faster; a short on the output in the same moment isn't covered.**
    - **Normal dips stay above it, narrowly:** with the output live +5V is 4.6 V or more, against 4.23: 0.37 V. The start-up test (0.2 to 0.4 V lower) and `Q17` can reach the threshold, but both only run with the FETs off.
    - **The CAN supply would have set it off (own calculation, 2026-12-22):** when `Q17` switched on, `C31` charged with 0.9 to 3 A and +5V dipped to 3.87 to 4.10 V. `C69` is 1 µF and `R96` 22 kΩ now: 4.32 V at the lowest, 0.09 V of margin, and only with the FETs off. Assumed: 4.9 V ahead of `R143`, 0.17 A of other load, 30 µF left of the four capacitors, `U11` at its lowest limit (0.85 A), FET figures from memory with a wide range, `U6` at TI's 245 mA for a shorted output, which is a typical value; TI gives no inrush figure. multisim and the bench have to confirm.
    - **Coming back:** `C98` is 10 nF now (audit) and holds the FETs off for at least 0.2 ms after `U12` lets go, also hot, where `Q39` turns on at 0.4 V already (audit's estimate). The trip's latch needs 0.15 ms at 30 V by hand. multisim has to confirm both. The discharge side only comes back through the firmware's `TRIP_RST`. **The charge side has no latch and comes back by itself,** as before.
    - **Power-up and waking:** the latch sets itself while the 5 V isn't up, as before. `U12` holds until 4.28 V; TI needs up to 0.45 ms after 1.8 V until the output is right.
    - **Storage:** about 3 µA more from the cells.
    - **One part fails:** `R160` open, `R161` shorted, `C102` or `U12`'s output shorted, `Q42` stuck on: FETs off.
    - **No monitor:** `R161` open, `R160` shorted, `U12` dead with an open output, its pin 2 or 5 open. **That gap is wider than before `U12` came in,** because `C98` delays `Q39` too: about 1 to 4 ms after +5V has gone (audit). So the start-up test looks for it now, step 3 below. `Q42` or `R162` open: the test fails, no start.
    - **`Q42` leaking when hot** would raise the threshold, about 0.3 V per µA (audit). It only sees 0.5 V. Bench, hot.
    - **`Q17` (CAN supply) may only be switched on while the FETs are off.** Then clear the latch and read it back. `Q17` also switches off slowly, 0.1 to 0.2 s (audit). With the output live that leaves 0.37 V, from 4.6 V. Bench: the lowest +5V with CAN busy, hot and cold.
    - **Not simulated with the real part.** Signed by audit on paper at `eba2d8d5`: `U12`'s pins and nets, `U10` pin 2, `U3` pin 27, `R160`, `Q42`, `R162`, `R163`, `R165`, `Q39` and `Q40` for their steady levels. At `99762bd2` also `R164`, `R166`, `C103` and `OVL_MID`, if the threshold measured hot stays at 45 A or less. Not signed: the timing.
  - **A short in that state:** the FETs are off, so none flows.
- **Slow overload stop without AFE or processor (Coordinator; second version drawn 2026-12-22, not simulated).** `U10` gives out 10 mV per A. `R164`, `R166` and `C103` average it over 3 s (2.6 to 3.4 by tolerance), `U13` makes 1.21 times that, and `U12`'s second comparator pulls `SUP_H` low, which sets the latch.
  - **It opens at an average of 33 A, 31.8 to 34.6 by hand** with every tolerance added up: `U12` 0.396 to 0.404 V, `U10` and shunts 1.6 %, `R167` and `R168` 0.1 %, 0.2 A of offset, 0.2 nA into `U13` (0.06 A), and `C103` leaking ten times more when hot than its sheet gives at 20 °C (0.3 A). That fits the planned 33 ± 2, and the pack may go to 55 °C (Coordinator, nerv and rose agree).
  - **Why it was redrawn:** the first version (38 to 45 A, 10 µF ceramic with 300 kΩ) depended on a leakage no sheet gave. Now it's 1 µF of film (WIMA SMD-PPS, SMDIC04100TB00K, 3,000 s at 20 °C) with 3 MΩ, and an op amp (TI OPA333) with 0.2 nA at most at 25 °C; for −40 to 125 °C TI only gives 0.15 nA typical.
  - **The threshold still gets measured hot and cold before any cells are connected (Coordinator, audit).**
  - **`U13` dead or its output low: no overload stop.** Its output high: FETs off. Step 4 of the start-up test finds the first.
  - **Which opens first,** AFE at 27.0 to 29.0 A for 4.9 to 6.1 s, this one at 31 to 35 A, robot at 26 A before it:

      | steady | AFE | overload stop | first |
      |---|---|---|---|
      | 28 A | maybe, after 4.9 to 6.1 s | never | AFE, or none |
      | 30 A | after 4.9 to 6.1 s | never | **AFE** |
      | 33 A | after 4.9 to 6.1 s | after 2.9 s at the earliest, or never | either |
      | 36 A | after 4.9 to 6.1 s | after 1.6 s at the earliest, 8.8 at the latest | either |

    - **What mustn't trip it, on the worst case of 31 A and 2.3 s, 26 A before:** getting up at 26 A: average 26. A stumble of 40 A for 0.3 s: 27.7 A. 55 A for 0.3 s: 29.5 A. **55 A for 1 s: 36 A, trips.** So 55 A only for 0.3 s and not twice within 3 s. The AFE's 5 s don't start to count in a stumble that short.
    - **The price (nerv):** a limb that draws too much may take up to 2.4 s to open its own port. Then the pack can go first, and the whole robot is off instead of one limb.
  - **3 s instead of the first 10 s:** the leakage error grows with the averaging time, and nerv's loads don't need more (2026-12-22, rose's estimates): 42 A for 0.3 s averages 28 A, 68 A for 0.3 s 31 A, 55 A for 1 s 36 A, getting up at 32 A for 5 s 31 A. **Above 38 A the robot may stay 1 s at most.** The earlier "55 A for 4 s" would trip.
  - **What the cells take until the processor's cut-off,** just under the stop, by hand, one P50B in parallel, 63 J/K, no heat leaves:

    | cells | 40 s, from 60 °C | 20 s, from 60 °C | 40 s, from 55 °C | 20 s, from 55 °C |
    |---|---|---|---|---|
    | aged, 20 mΩ | 85 °C | **72 °C** | 80 °C | 68 °C |
    | **one bad cell, 40 mΩ (twice an aged one)** | **110 °C** | **85 °C** | **105 °C** | **80 °C** |

    - Self-heating starts at 86 to 95 °C. 60 °C is today's 55 °C stop plus 5 K for the reading, 55 °C is a 50 °C stop plus the same.
    - **Decided (Coordinator): both, 20 s and a 50 °C discharge stop.** The 20 s wait for lymb's time. Either one alone is too little for the bad cell. rose needs 20 s as a *minimum*, so the heartbeat's tolerance comes on top: at 45 A and 24 s an aged cell ends at 70 °C, the bad one at 86 °C. **So its upper end has to stay under 24 s.**
    - **After the cut nothing much flows in:** the heat arises evenly inside the cell. The welds and strips add about 1 K (about 1 mΩ assumed); a bad cell loses heat to its neighbours. In 12S1P nothing shares the current, so a bad cell means more resistance, not more current. The pack should refuse a cell above 30 mΩ (firmware, *proposed*).
  - **Above it,** from 26 A before: 45 A opens after 2 to 12 s, 60 A 1 to 3 s, 80 A 0.6 to 1.6 s, 135 A 0.3 to 0.7 s, 195 A 0.2 to 0.4 s. **Between about 45 and 59 A it comes before the AFE's 5 s.** That's harmless: both open and stay open. **It can also come before nerv's breaker (audit):** at 94 A for up to 0.69 s. On pro the AFE does that anyway; on max it's new. The robot loses power.
  - **Dirt on the board is ten times worse than before:** 1 GΩ from the pack to `OVL_AVG` moves the stop down by about 15 A, so it trips too early. Same rules as `GSN_L`: no pack voltage beside it, not under the coating, short track, the four parts right at `U13` pin 3. **New: a ring of `OVL_FB` around it on both sides,** which stands at the same voltage and catches the leakage.
  - **Blind without +3V3,** because `U10` is. The 3.3 V watch (`U16`, below) covers that.
  - **`R165`, 2.2 kΩ:** pin 6 sits beside +5V. A solder bridge there can't hold `SUP_H` up against `U12`, `Q38` or the heartbeat (audit).
- **When `U12` itself dies, both halves go:**
  - **Outputs open or no supply:** no 5 V monitor and no overload stop. Left are the AFE's trips, `U10`'s short-circuit trip, `U11`, `Q39` the fuse and the heartbeat. Nobody notices until the next start, where steps 3 and 4 below find it.
  - **An output shorted low, or pins 4 and 5 bridged:** FETs off.
- **Start-up test, at every start with the discharge FETs off** (firmware, none exists yet). **New: from step 2 on the charge FETs have to be switched on,** because the watch is only armed while a gate is driven (`Q46`, see "Storage" below). With the discharge FETs off nothing can flow out of the pack. **But current can flow in through their body diodes, for about 25 s (audit).** So first: P+ below B+, every cell inside its normal charge limits for voltage and temperature. During the test: stop at any charge current above the measuring error. For a very empty pack the rules for the slow charge come first. **And the AFE's `SFMODE_SLEEP` has to be 0, written and read back:** with it the discharge gates carry no real drive in sleep, and the watch is disarmed while current can flow. The steps:
  1. `CUT_TEST` high for 0.3 ms: `U11` has to open, so +5V drops by 0.2 to 0.4 V (by hand), read on `SUP_ADC`. No drop means `U11` or `R139` is shorted or `R138` is open: no start. `D46` in series with `D44` makes one shorted diode harmless; two of them would raise the cut-off to about 7 V.
  **Before each of the next steps:** `TRIP_RST`, and read back that the latch is clear. Otherwise a latch that step 1 has set lets step 2 pass with a broken path (audit).
  2. `SUP_TEST` high: the trip's latch has to set, `TRIP_SENSE_N` low. That proves `Q38`, `Q40` and `D42`.
  3. `LOW_TEST` high: `U12` has to set the latch at the normal 5 V, because its threshold is 5.6 to 5.8 V then. No latch: no start.
  4. `TRIP_T1_N` low: worth 165 A at `U10`, so the overload stop has to set the latch. **0.5 to 0.9 s by hand,** 0.67 for a good circuit. The time is stored; **from then on ±25 % of it,** because one shorted resistor halves it. **Earlier fails too:** `C103` open or too small, `R164` or `R166` shorted. Later or never: one of them open, `C103` shorted, `U13`, `U12` or `R165` open. No start. `TRIP_T1_N` stuck low trips the pack, so it can't blind the stop.
  5. `V33_TEST` high: `U16` has to set the latch at the normal 3.3 V. No latch: no start.
  5b. The unplug lines, `UNP_TEST`: see "Pack pulled under load" below.
  6. **Heartbeat, the whole 20 to 24 s:** stop with the pin high and measure until the latch sets. 20.0 to 24.0 s, or no start. It has to be high, because that also finds `R174` open. **So every start takes about 25 s longer.** A quicker test would need a pin that can feed the clock, and one that sticks high would stop the clock.
  7. All test pins low, outputs off and read back. Wait until `SUP_H` has come up again, then clear the latch with `TRIP_RST` and read it back. **No standing up or walking for another 10 s,** until `C103` has drained.
  - **A failed test means the pack doesn't switch on. At least once a day,** when the robot sits or hangs in its support. This firmware has to exist before the first power-up with cells (Coordinator).
  - **Signed by audit on paper** (loon-sot, 2026-12-22, `c41d6a5c`): `U11`, its divider, the start-up test and `Q37` to `Q41`. Not simulated, not measured, not the layout. Void if `R138`, `R139`, `R154`, `R143`, the capacitors, `U7`'s divider or `L2` change.
  - **If a step fails, the pack stays off and says why:** a stop code of its own on CAN and on the LEDs.
  - **Not found by it, so on the list for checking by hand** (first power-up, after any 5 V fault; which of them come every 3 months is in `battery/SERVICE.md`): 
    - `U12`'s real threshold, 4.06 to 4.23 V, at the first power-up. `D43`, `R151`, `R150`, `R152` or `D40` open; `Q37` dead. `D51` open: the test can't see it, because the charge side arms the watch then; it matters when only the charge FETs are off.
    - `D44` and `D46`: **not with `CUT_TEST` held high, that switches off the processor's own supply** (audit). Asleep, with 9 V from outside, see `NEXT_LAYOUT.md`.
    - Bridge `D41` with the pack disarmed and look at both transistors separately, because one hides the other: `Q37` has to switch `+5V_RAW` off, `Q38` has to pull `SUP_H` low while +5V is still up.
    - `Q39` shorted *is* found: the latch in step 2 doesn't set (audit).
  - **The latch sets itself every time the cells are joined,** because the 5 V isn't up yet. It has to be clear before the pack is stored: set, it draws 90 µA.
- **One part that fails and switches the pack off while the robot walks** (audit, 2026-12-22; only the parts of this circuit). All to the safe side for the battery, but the robot falls:

  | fault | parts |
  |---|---|
  | open | `F1`, `R90`, `L2`, `U11`, `R143`, `R139`, `R149`, `R160`, `Q39` |
  | shorted | `C98`, `U12`'s output, `R161`, `C102`, `Q38`, `Q40`, `D41`; `D43` as soon as the firmware switches the charge side off |

  `R143` is a 1 W type now, because it takes up to that at the cut-off's 1 A limit.
- **Leakage at `TRIP_N`, open:** `Q40` is a second BSS123 beside `Q27`. A few µA can set the latch, and onsemi allows 60 µA each at 125 °C and 100 V. multisim has to run it hot.
- **HV pack in storage, calculated:** about 0.11 mA from the cells, 0.16 at most (the cut-off's share is 0.08 to 0.11; the converter alone 0.01 to 0.025). The self-switch-off doesn't stop this, because the converter stays on.

  | the mini's 5 Ah pack, down to 2.0 V a cell, where it must not be charged again | new, typical | aged (80 %), highest draw and 10 µA self-discharge |
  |---|---|---|
  | stored at 50 % | about 2.5 years | **about 16 months** |
  | **left empty, at 3.0 V a cell** | about 7 weeks | **about 2.5 weeks** |

  The empty row is the problem. It assumes 160 mAh between 3.0 and 2.0 V, 80 aged, scaled from the P28A: a guess. **Switching the converter off in storage is drawn since 2026-12-22 (right on paper by audit's reading, not signed, not simulated).** The table is for the circuit before that. Two changes:
    - **`R147` only gets a supply while a gate is really driven:** `Q46` (charge gates against `B_FUSED`) and `Q34` (discharge gates against P+) turn on `Q47`, that `Q48`. Before, losing the 5 V always set the latch from the cells, 19 and 90 µA. It takes about 5 µA more from the AFE's gate supply, of about 86.
    - **`D52` keeps `Q48` on once `Q40` has acted.** Otherwise the charge gates would drop, disarm the watch, come up again, and so on.
    - **`U7` only runs while the AFE is awake:** its 1.8 V turns on `Q50` and `Q49`. The AFE wakes from the button or a charger without any 5 V. TI wants nothing external on that pin; this takes up to 2.6 µA. Audit's judgement, not TI's: yes, if `R193` sits right at the pin and the bench compares cell readings with and without it.
    - **Then about 0.02 mA by hand:** AFE, `U2`, the switched-off converter (3 µA, 15 at most), leakage. Without the converter's maximum an aged, empty pack lasts months. To be measured.
    - **If the 5 V dies while the gates are driven,** the latch and `Q48` stay on and draw about 0.11 mA, as before.
    - **New ways to lose the 5 V while walking,** all to the safe side for the battery: `Q49`, `Q50`, `R144`, `R192` or `R193` open, `R194` or `R195` shorted. **New ways to blind the whole cut-off:** `Q46` and `Q34` both dead, `Q47`, `Q48`, `R187` or `R190` open, `R188`, `R189` or `C113` shorted. Steps 2 to 6 find each of them at the next start.
    - **`Q39` to `Q41` with their new supply: signed by audit on paper at `788d4cea`,** together with the heartbeat, conditions there.

  **An empty pack that sat too long** must refuse to be charged for good, below the maker's lowest voltage, and say so. LV's firmware does that at 2.0 V a cell; HV has no firmware yet, so it's a requirement.

  Until it's built and measured: never store it empty.
- **Heartbeat on HV: FETs off 20 to 24 s after the processor's last sign (Coordinator; second version drawn 2026-12-22, signed by audit on paper, not simulated).** Long, because the robot has to sit down first (16 s at most).
  - **Circuit (second version, 2026-12-22):** `U14` (TI TPL5010) ticks every 1.42 s, `U15` (74HCT4040) counts the ticks, and every rising edge on `HEARTBEAT` sets `U15` back to zero. At 16 `Q43` pulls `SUP_H` low, which sets the latch. `U18` (SN74LVC1G97 as an OR) then holds the clock, so it stays there until the processor is back.
  - **Audit found a fault in the first version: its clock would never have started.** `U14` only sends WAKE if it got a DONE before (SNAS651A 8.3.1), and DONE hung on WAKE. It would have failed to the safe side, no start. **Now DONE is on ground and the pulses on RSTn get counted:** without a DONE `U14` pulls RSTn low for 0.32 s, waits 1.096 s and does it again. **To try on a breadboard before the re-route.**
  - **20.4 to 23.6 s, by hand, all added up:** 15 to 16 ticks; per tick 0.6 % setting, 0.5 % clock, 1.8 % over temperature (TI's maximum, 25 ± 45 °C), 0.7 % step, 0.24 % ageing, the resistor next to nothing. Allowed: 19.8 to 24.2 s. **TI gives no limits for the 0.32 s;** 10 % off would make it 19.9 to 24.1 s. Bench, and step 6 at every start.
  - **While charging: 1.4 to 3.0 s.** `U17` compares the shunts' voltage, averaged over about 3 s, with 1 mV: more than about 2 A into the pack (1.4 to 2.6). Then count 2 is enough, through `Q44`. **Below 2 A of charge current the 20 to 24 s apply.** After the cut the current is gone, so `U17` lets go after a few seconds and the charge side comes back, until count 16 holds it for good: a few rounds within the 24 s. The discharge side stays latched from the first one.
  - **Braking current:** if the robot pushes more than 2 A on average over 3 s into the pack **while the processor hangs,** it counts as charging, and the robot loses power during the sit. **rose: a sit stays under 0.7 A even without any losses, so 2 A stays** (calculated; walking, stumbling and pushing aren't covered, see `battery/BMS.md`).
  - **No restart by itself:** the latch stays until the firmware's `TRIP_RST`, and that only comes after the whole start-up test.
  - **A pin that's stuck, high or low, doesn't count as a sign,** because the edges go through `C108` and `C109`. Two, so that one may short.
  - **What if the clock or the counter stops? (Coordinator's question)** Then nothing would count, so it's watched:
    - **Once a minute** the firmware holds the heartbeat back until `HB_SEEN` goes high (count 1, **1.7 s at most;** a good board needs up to 1.51 s if the 0.32 s is 10 % off, audit), goes on at once, and `HB_SEEN` has to go low. That proves clock, counter and reset. During that second a hang cuts after 18.9 s at the earliest instead of 20.4.
    - **If it fails: the pack asks the robot to sit, then switches off, and doesn't start again** until the test passes. The processor is alive in that case, so all its other protection works meanwhile.
    - **At every start** the whole count is measured, step 6. Only that finds a dead stage 2 to 5 of the counter, `Q43`, or `Q44`'s side partly: `Q44` needs a charge current, so it's on the list for the bench.
    - **Not covered:** the clock dies and the processor hangs within the same minute, or a dead stage 2 to 5 and a hang in the same run. Then the AFE's own trips, `U10`, the overload stop and the 5 V and 3.3 V watch are left.
  - **One part fails:**

    | part | running | found |
    |---|---|---|
    | `U14` or `U18` dead, `R169` or `R171` open | no count, or a wrong time | within a minute, or step 6 |
    | `U15` dead, `R174` open with the pin high | no count | within a minute, or step 6 |
    | `U18` pin 6 open or stuck low | past 16 it counts on: the latch still holds the discharge side, the charge side comes back after another 23 s | not by itself: bench list |
    | `U18` output stuck | no count | within a minute |
    | `Q43` open | **no cut-off** | step 6 |
    | `Q43` or `Q44` shorted, `R173` or `C108` open | FETs off, at once or after 20 to 24 s | – |
    | `D48` open | the counter's reset pin goes below ground, limited by `R173` | not by itself |
    | `U17` output stuck high, `D49` open | cuts after 1.4 to 3.0 s also while driving | not by itself: bench list |
    | `U17` output stuck low, `D49` shorted, `R175` open | while charging 20 to 24 s | bench list |
  - **Signed by audit on paper (2026-12-22, `788d4cea`):** `U14`, `U15`, `U18`, `Q43`, `Q44`, `U17`, and `Q39` to `Q41` with `Q46` to `Q48`. By reading and sums. Conditions:
    1. **Breadboard before the re-route:** `U14`, `U18` and `U15` together. They have to start at every power-up, also with a slowly rising and a briefly dipping 5 V. 20 to 24 s, cold and warm. Measure the 0.32 s. Look at `HB_CLR` and `HB_C1` with a scope: `HB_CLR` falls over about 0.5 ms, TI wants under 500 ns there. By audit's judgement one tick shifts at worst.
    2. multisim reruns the timing of `Q39` to `Q41`.
    3. The start-up test, the list for checking by hand and `SFMODE_SLEEP` as written above. That firmware doesn't exist yet.
    - **Not part of it:** the layout, anything measured, the netlist comparison, and the bench list for `D49`, `U17` and `U18` pin 6.
    - **Void since the unplug lines (`R207`, `R208` on `SUP_H`) were drawn,** until audit has read them. **Void if** `U14`, `U15`, `U18`, `R169`, `R171`, `C108`, `C109`, `R174`, `R175`, `C98`, `R147` to `R149` or `R186` to `R190` change, or anything new joins `SUP_H`, `SUP_G` or `SUP_N`.
    - **Not signed, only right on paper:** the 3.3 V watch and the overload stop (`U16`, `U12`, `U13`, `C103`) until multisim has run them; `U7`'s switch (`Q49`, `Q50`) until the bench has compared the cell readings.
- **3.3 V watch (`U16`, drawn 2026-12-22, right on paper by audit's reading, not signed, not simulated).** Below 2.90 to 3.00 V on +3V3 it pulls `SUP_H` low; it lets go at 3.03 V at most. `U9` gives 3.20 V or more, `U10` needs 2.7 V. So the case "AFE dead, FETs on, no 3.3 V" cuts at once, and the robot falls. `R182` open or `R183` shorted: FETs off. `R183` open, `R182` shorted or `U16` dead: step 5 finds it. A TPS3700 of its own, because `U12` has no comparator left.
- **Pack pulled under load: FETs off in hardware (Coordinator, drawn 2026-12-22, not simulated, not audited).** Until now `S3` only went to the AFE, and TI gives no time for that pin. `S3` stays as it is; two new lines pull `SUP_H` low, each with its own filter.

  | line | opens | filter | part | then |
  |---|---|---|---|---|
  | **`S3B`**, short signal contacts of its own in the plug | about 1.9 mm before the power contacts | **0.28 to 0.39 ms** (`R196`, `R198`, `R199`, `C116`) | `U19`, a new TPS3700 | FETs off after **about 0.5 ms at most** |
  | **`LSW`**, a switch in the pack's latch, closed = latched | when somebody starts to open the latch | **30 to 64 ms** (`R200`, `R202`, `R203`, `C117`) | `U16`'s second comparator | same |

  - **All times by hand,** tolerances added up. 0.5 ms = filter 0.39, comparator 0.04 (TI only gives 18 µs typical), `C98` 0.03, `SUP_G` 0.02, gates 0.01.
  - **Two lines, not one wire in series.** One wire would need the switch's slow filter for the plug as well, and a switch stuck closed would go unnoticed. Either line alone is enough.
  - **1. Both directions of the filter.** `S3B`: 0.95 ms until the power contacts part at 2 m/s, 1.9 ms at 1 m/s (speeds assumed, the 1.9 mm without tolerances). Against bouncing: 0.28 ms, connectors are normally tested for gaps over 1 µs. Two or three contacts side by side. `LSW`: 30 ms against a bouncing switch; **the latch has to open the switch at least 100 ms before the power contacts part. Hard requirement (Coordinator),** because the 0.95 ms only holds up to 2 m/s and with the full 1.9 mm. What remains: a contact really open for longer than that drops a walking robot. On nerv's list for free walking.
  - **2. Full current.** 55 A at 50.4 V, by hand:
    - Cell side, 1 µH: 1.5 mJ in the wiring, about 8 to 10 mJ in the six clamps together, because the cells push on meanwhile. Each is good for joules in one pulse (5 kW, 1 ms).
    - Voltage across the FETs: about 70 V hot with the six sharing, about 86 V if one hot clamp took everything. Limit 100 V, our mark 90.
    - Robot side, 3 µH of cable: 4.5 mJ, runs out through `D25` in about 4 µs against the robot's charged capacitors, in about 0.2 ms if the robot is shorted. The contacts have to stay closed that long.
    - multisim has to run exactly this, hot, with the slowest FET.
  - **3. It latches.** `SUP_H` low sets the own trip's latch through `Q40` and `D42`. Plugging in again or a bounce doesn't clear it, only `TRIP_RST` after the whole start-up test. **The charge FETs come back by themselves** once both lines are closed again; the output stays off.
  - **4. What it shares with the AFE's own switch-off:** the FETs `Q1`, `Q2`, `Q5`, `Q6` and the transistors that pull their gates down. **One of those FETs shorted defeats both.** The two new lines share with each other: `SUP_H`, `Q39`, `Q40`, `D42`, +5V, +3V3 and the test node `UNP_G`. `U16` dead leaves `S3B`, `U19` dead leaves `LSW`.
  - **5. Start-up test, new step 5b,** plugged in, discharge FETs off, latch cleared before:
    1. `UNP_SENSE` has to read 3.3 V, both lines closed. Otherwise no start.
    2. `UNP_TEST` high for 300 ms: both lines count as open. `UNP_SENSE` goes to 1.35 V. **The latch has to set after 0.2 to 0.7 ms.** Later or never: `S3B`'s path is broken. Earlier: `C116` is open.
    3. `UNP_TEST` low, `TRIP_RST` after 8 ms: **the latch must *not* clear,** because `LSW`'s filter still holds for 20 to 45 ms, while `S3B`'s is long done and `SUP_H` is back after 3 ms at most. If it clears, `LSW`'s path is broken.
    4. `TRIP_RST` again after 80 ms: now it has to clear.
    - It proves everything from the cut-off transistors to the latch, not the contacts, the switch or their wires.
  - **6. Switch or contact stuck closed.** `UNP_SENSE` tells which line is open: 3.3 V none, 2.27 V `S3B`, 1.65 V latch, 1.35 V both. **With the pack out, both lines and `S3` have to be open.** One still closed: stored, no start until service. `S3B` works alone meanwhile. Pulled awake, the processor also checks that the latch came first. **Not noticed:** a fault that comes after the last removal.
    - **Pulled while asleep (Coordinator, drawn 2026-12-22):** a third short contact, `S3W`, wakes the pack for that check through `C119` and `Q58`, 0.6 to 1.2 s of pulse by hand. **2.5 µA while plugged in, nothing while stored outside.** TI gives no shortest time for `TS2`, so bench.
    - `D55` (12 V) holds `Q58`'s gate under its 20 V, also with `R212` or `R213` shorted or P+ on the contact, and above ground when plugged in; `R215` limits the current (audit). Its leakage takes the top off the pulse first and little of its end. To measure hot. It needs a contact of its own: on `S3B` the pack would wake itself again each time it fell asleep.
    - **The button isn't touched by it:** `D56` keeps the pulse off the button's line (audit). Without it, a broken `S3W` wire would look like a press, and a press clears the lock after a short. Price: about 0.5 V stay on `TS2` while the button is held, TI wakes for sure below 0.7. Bench, cold.
    - **Rules:** back to sleep 2 s after waking at the earliest. `UNP_SENSE` tells why it woke. If the pack doesn't fall asleep, it reports that.
    - **Faults:** `C119` shorted: `TS2` stays low as long as the pack is out, it never sleeps and drains. `R212` to `R215`, `C119`, `Q58` open: no wake-up. `Q58`, `D56` and `D34` leaking hot, together over about 0.7 µA: it wakes for nothing. Bench: asleep for some hours at the warmest storage temperature.
    - **The pack reports it (0x360, `battery/BMS.md`):** checked and fine, not removed since the last start, removed and the check failed, or unknown. nerv starts a different pack only with "fine", the same one also with "not removed". Otherwise "unlatch the pack and latch it again".
    - **Gap:** the same pack, pulled asleep, with the wake-up broken as well, says "not removed". The processor can't check the wake-up by itself: it has no way to read `TS2`. **So a regular test: at the first build and at every battery service, every 3 months at the latest (Coordinator, `battery/SERVICE.md`), pull the pack while it's asleep and read that it stored a removal** (audit asked for one).
    - **The switch has to be open whenever the pack is out,** also with the handle folded back.
  - **One part fails and the robot falls while walking:** `R197`, `R201`, `R204`, `Q51` to `Q54` or `R205` open, `C98`, `Q55` or an output of `U19` shorted, either wire broken. Two more wires that can do that; they need the same care as `S3`.
  - **One part fails and a line is blind,** the other one stays, found at the next start: `R196`/`R200`, `R198`/`R202`, `R207`/`R208` open; `R199`/`R203`, `C116`/`C117`, `D53`/`D54` (to ground), `Q56`/`Q57` (gate to source) shorted; `U19`. **A wire chafed through to ground is only found at the next removal.**
  - **Why two transistors per line:** `Q51`/`Q53` keep pack voltage out, like `Q23`. Their body diode conducts towards the plug, so switched off they couldn't open a closed line. `Q52`/`Q54` sit the other way round for the test.
  - **Contacts and switch carry 33 µA:** gold contacts only.
  - **`J6` now has 8 pins:** 5 `S3B`, 6 latch switch, 7 its return through `R204`, 8 `S3W`. The big robot's AS150U has no contact left and no latch switch: `S3B` joined to `S3`, 6 to 7, 8 open. It then has one contact for both and no early warning.
  - **Charging or testing outside the robot** needs a mating plug that joins `S3` and `S3B` to P−, and the latch in its closed position.
  - **`D24` at the old `S3` is a BAV199 now (audit, 2026-12-22).** The BAT54S leaks typically 2 µA at 75 °C and 30 µA at 125 °C, up to ten times that, and `R53` only gives 33 µA: hot, an open `S3` could have been missed. The BAV199 leaks 80 nA at 150 °C.
    - It clamps only at up to 1.0 V. `U1`'s pin allows −0.3 V, the RP2350's −0.5 V. So `R216` (10 kΩ) to `U1`: under 0.1 mA. `R217` to the processor is **1 kΩ, not the 10 audit asked for:** its inputs can push out up to 120 µA (erratum E9), and with 10 kΩ a plugged-in `S3` would read high. At most about 0.5 mA then, during a spike below ground. **A judgement, not covered by the sheet:** Raspberry Pi gives −0.5 V and no current. Audit accepts it for short spikes, not for a lasting negative voltage. Measure the pin while unplugging under load. The 120 µA are a typical figure, but 8.2 kΩ or less is enough by Raspberry Pi, and here it's 4.3.
    - `R98` went from 4.7 to 3.3 kΩ for the same reason. With pack voltage on `S3` *and* `Q23` shorted it takes 0.76 W and burns, as the 4.7 did with 0.54.
  - **Condition for the heartbeat's signature (audit): leakage at `SUP_H`, hot.** The node has 194 kΩ and stands at 2.94 V. Five TPS3700 outputs may take 1.5 µA together, then `Q38`, `Q43` and `Q44` may leak about 3 µA before `Q39` lets go and the robot falls. multisim hot, and the bench.
  - **Read the latch only once `TRIP_RST`'s pulse is over,** up to 4 ms (audit).
  - **`U16` also carries the 3.3 V watch:** if it dies, that and `LSW` go together. Step 5 finds it. **The check for a shorted FET before each start has to stay.**
- **LV's trouble with the charge in the AFE's gate supply (`C10` there, `C23` here), checked for HV by reading:**
  - **Discharge side: not the same.** The trip cuts the AFE off the gates (`Q21`, `Q22`) instead of pulling against it.
  - **Charge side: possible for a few ms.** There `Q13` pulls against the AFE through `R77` (4.7 kΩ), which gives up to 2.3 mA at first. `Q13`'s base gets about 0.1 mA at 50 V, only 0.06 at 30 V: cold and with a weak transistor about 1.7 mA by hand (gain 30 assumed). Until `C23` is empty the charge FETs could be half on, then the AFE's 0.1 mA is no match. It matters only while current flows *into* the pack. multisim has to run it: 30 to 33 V, −10 °C, weakest `Q13`, full `C23`, 28 A of charge current.
- **For the re-route:** `C103` is 10 × 7 mm with its pads and 5 mm high, too tall for the 4.1 mm the front has in the upright trial now. All in all 57 more parts than before. **`C103` takes only 210 °C inside while soldering (WIMA), less than a lead-free oven:** soldered by hand afterwards, 260 °C and 3 s a side, unless the assembler confirms the 210. Its land is checked by audit (`WIMA_SMD-PPS_2824.land.json`). `R193` right at `U1` pin 24. **The upright trial has to be placed again.**
- **If `U9` (5 V to 3.3 V) shorts,** the 3.3 V line gets 5 V. The processor (3.63 V) is lost; the AFE's lines (6 V) and the short-circuit trip take it. The AFE's own watchdog opens both FET banks after 5 s. **Accepted by the Coordinator (2026-12-22) on these conditions:**
  1. **The firmware sets the watchdog and reads it back before the FETs may close.** The order is fixed in "Two safety rules that rest on firmware". HV has no firmware yet.
  2. **The bench shows it** with a halted processor, and again with a safety loop that hangs while the rest runs: tests 1 to 4 there.
  3. **No processor pin can hold the FETs on,** whichever way it sticks. By reading the circuit, not tested:

     | pin | stuck low | stuck high |
     |---|---|---|
     | I²C | no valid message, so the watchdog runs out | the same |
     | `AFE_RST_SHUT` | normal | the AFE shuts down, FETs off |
     | `S3_DFETOFF` | **the robot plug's own "off" line stops working,** and nobody can notice while it's plugged in. The watchdog doesn't use it | FETs off, if the AFE is set to use it |
     | `TRIP_RST` | normal | clears the trip once, on the edge, through `C89`. It can't hold it open. **A pin that keeps toggling clears it again and again,** so never drive it from a PWM, PIO or DMA: those can keep running after the program stops |
     | `TRIP_T1_N`, `TRIP_T2_N` | adds test current to the short trip, so it trips early | normal |
     | `CUT_TEST` | normal | `U11` opens, the 5 V goes, FETs off |
     | `SUP_TEST`, `LOW_TEST` | normal | the trip sets, FETs off |
     | `SUP_ADC`, `SEC_TRIP_N`, `LAT_SENSE_N`, `TRIP_SENSE_N`, `DSG_SENSE_N`, `TRIP_LOW` | readings, each behind a transistor | the same |
     | `CAN_PWR_EN`, `CAN_TX`, `CAN_RX`, `AFE_ALERT`, LEDs, button, flash, crystal, debug pins | nothing to do with the FETs | the same |

     **Open: the AFE itself breaks and kills the processor.** Then its watchdog can't be relied on, and the FETs can stay on. The fix is a heartbeat as on LV, drawn together with the storage change after multisim (Coordinator, 2026-12-22). Our own short trip doesn't need either chip, but only acts at about 200 A.

     **Rules for the firmware (audit, 2026-12-22):**
     - Any valid I²C message feeds the watchdog. So only the main safety loop may talk to the AFE, never a DMA or a second task.
     - The AFE's own trips may not switch the FETs back on by themselves within those 5 s.

     **One edge case:** a processor that dies while its `TRIP_RST` pin rises clears a trip once. A short that's still there trips again at once.
  4. **The pack takes those 5 s.** At 30 A one cell warms by about 1.4 K in 5 s (20 mΩ, 70 g, by hand). The most the AFE lets through is 77 A for 6.1 s on the pro: about 11 K. That limit is the AFE's own and is the same with a working processor.
  5. **The AFE's short-circuit and overcurrent trips work without the processor.** They're set once and then run in the AFE by themselves, and so does our own short trip. The bench has to show it: trip each one with the processor halted, inside those 5 s.
- **LV's `U7`, same fault: cut-off and FETs-off path drawn (2026-12-22, not simulated, not placed).** Without them the 3.3 V line passed the processor's 3.63 V (absolute maximum) in under 1 µs, 6 V after about 0.1 ms, and ended at about 12 V. That could have damaged the AFE through its data lines, with the FETs left on.
  - **Cut-off `U8`,** the same chip, opens the 3.3 V line. With everything at its worst:

    | | V |
    |---|---|
    | highest from `U7` in normal use (1 %, line 10 mV, load 50 mV) | 3.39 |
    | `U8` opens at the earliest / latest (its reference, resistors at 0.1 %, leakage) | 3.44 / 3.57 |
    | **highest on +3.3 V,** `U8` at three times TI's typical 1.2 µs, capacitors at a third | **3.58** |
    | processor's absolute maximum | 3.63 |

    0.05 V are left, but now with the worst case instead of the typical one. It holds because `R59` lets only 0.4 A through once `C60` is down to 100 nF: the line climbs by about 0.02 V per µs. TI gives no maximum for the delay, so the bench decides. **At the other end only 0.04 V are left to a false cut-off,** plus what the regulator overshoots when the load drops. That has to be measured too.
  - **It comes back after its own test, but not after a real overvoltage.** `U8` lets go only at 3.13 to 3.25 V, under what `U7` gives. `C69` and `C70` in series (audit) pass only the edges of the test pulse: the rising one opens `U8` with 1.40 V or more, the falling one pulls its input to 0.85 V or less, under the 1.076 V at which it lets go. With one of the two shorted it still works and the trip point stays; a single capacitor that shorts would have moved it to about 4.5 V, and the test would still have passed. (Audit's figures, my own calculation agrees; pulse 80 to 150 µs, `U7` at 3.25 to 3.39 V.) A processor that dies in between does the same, because its pin falls.
  - **After a real overvoltage it stays off** until the AFE has shut `U7` down and woken it again. So `U7`'s overshoot when the load drops must not reach 3.43 V. To be measured.
  - **AFE's data lines:** at most those 3.58 V, limit 6 V. `D26` also keeps the pack's voltage off `REG1` if `U7` shorts to its enable pin.
  - **FETs off without processor or AFE: by heartbeat since 2026-12-22,** described below ("Heartbeat"). It replaced a first version that watched the reset line and the height of the gates. If the 3.3 V goes, the heartbeat stops too. If `U8` is shorted as well as `U7`, `Q18` acts at once, from 6.0 to 7.3 V, cold and tolerances included; a zener keeps its base at 0 V until then, so heat alone can't turn it on.
  - **Start-up test:** the processor opens `U8` for 0.1 ms and has to see its own supply sink against `+3V3_RAW`. No change: the FETs stay off, and the LEDs say why.
  - **Not tested by it, on the hand-check list** (audit):
    - Hold the reset line low for at least 10 s with the pack on: both gates have to go down and stay down. Measure them one at a time, because one side alone can fail.
    - `C71`, `C72`: measure each one, one shorted shows nowhere else. `Q19`, `D39`, `R87`, `R89`: pull the AFE's supply down with the pack disarmed, `SUP_OVB` has to rise.
    - `D34` and `R80`: raise `+3V3_RAW` until `Q18` pulls `SUP_H` low, 7.3 V at most. Before `U7`, `U8` and the processor are fitted, because `U7`'s output takes 7 V at most.
  - **AFE dead with its FETs on: the processor stops the heartbeat.** Every way to the gates that the processor had went through the AFE. The firmware on main (rose#206) still drives the older pin `AFE_DEAD` and gets changed in one go later. On this circuit it gives no heartbeat, so the FETs stay off. The times below are for noticing; the heartbeat's own delay comes on top.

    | the AFE | how it's noticed | heartbeat stops after |
    |---|---|---|
    | has no supply | its `REG1` stops, so `U7` and the 3.3 V go too. The heartbeat stops by itself | right away |
    | is silent on the bus | no valid answer for 2 s | about 2 s |
    | answers, but measures nothing new | no new round of measurements for 3 s | about 3 s |
    | stays on when told to switch off | its FET status, or an output still live, 1 s after the order | about 1 s |

    - The reason goes to flash, so that a restarted processor doesn't start the heartbeat again.
    - **If the processor is what failed** and the AFE still works: the heartbeat opens the FETs, and so does the AFE's watchdog after 5 s. The AFE's own trips stay.
  - **`U1` breaks inside and passes its supply to a data line: the FETs can stay on, with the processor dead (by hand, 2026-12-22; not simulated).** The sagging supply doesn't save us.
    - **What reaches the processor's pin:** only 4.7 kΩ (`R26`, `R27`) or 10 kΩ (`R28`) leads away from it, so 2 mA at most flows and nothing sags. The processor's pins take 5.5 V.

      | pack | supply after `D3` | hard short, pin still whole | partial short, 1 kΩ inside `U1` |
      |---|---|---|---|
      | full, 12.6 V | 12.3 V | about 12.1 V | about 10.6 V |
      | nearly empty, 9 V | 8.7 V | about 8.6 V | about 7.7 V |
      | 6 V | 5.7 V | about 5.6 V | about 5.2 V |

    - **`U1` only loses its supply below 4.7 V** (it's sure to have stopped below 2.8). Through `R11` that takes about 76 mA with a full pack, 40 mA at 9 V, 10 mA at 6 V. A broken pin may take that much or not. A partial short of 5 mA costs `U1` 0.5 V.
    - **And `R11` isn't the only way in:** `VC16` is on the pack through 20 Ω (`R10`).
    - **The cut-off doesn't see it either.** If the broken pin feeds the 3.3 V line from inside the processor, `U8` and `D34` watch the wrong side of it, and the reset line stays high.
    - `F1` is left, and `U1`'s own trips if they still work. Nobody can count on that.
  - **Heartbeat: both FETs off without either chip (Coordinator, 2026-12-22; fourth version, drawn, not simulated; audit found the third right on paper and asked for the changes at `GATE_ARM`, not signed).** The processor has to keep the pin `HEARTBEAT` moving. If it stands still, the FETs go off. That also catches a program that hangs.
    - **Circuit:** each edge pumps a little charge through `R83`, `C71`, `C72`, `D36` and `D37` into `C68`. `U9` (TPS3700), two comparators with their own 0.4 V reference, holds `Q15` off while `C68` stands above 1.0 V. Without pulses `C68` runs empty through `R79` and `R84`, `U9` lets go, and `Q15` pulls both gates down through `R74` (4.7 kΩ) and `R75` (470 Ω) against the AFE's 0.1 mA. `Q17` holds it from the cells until the heartbeat is back.
    - **`U9` lives on the pack,** 1.8 to 18 V through `R86` and `C73`, not on the 3.3 V. With no supply its output is open, so the FETs go off (TI SBVS187G).
    - **What starts `Q15` is the live output, not the gates:** through `R72` and `R82` from `VBAT_OUT`, from about 2.6 V up, about 3 V with 0.5 µA of leakage at its gate. In normal running nothing of it loads the gates.
    - **How long after the last pulse: 0.20 to 0.6 s,** by hand (was 0.23; `U10`'s leakage on the same line takes 0.03 s, audit), with the diodes, `C68` (10 %, X7R over temperature), the resistors and TI's threshold all at their limits.
    - **Gate check for half-on FETs (`D39`, `Q19`, `U9`'s second comparator):** it measures `Q2`'s own gate against the output. TI promises 8 V. If it's less than 2.5 to 6 V (audit; `D39` leaks before its 3 V), `U9` shuts out the heartbeat and the FETs are off within about 10 ms (`C75` and `R88`, about 3 ms of it). **Between 2.5 and 4 V `Q2` could be half on unseen:** multisim runs the heat there. If that's too hot: a P-FET with a tighter threshold and a higher zener. The reason doesn't matter: a sagging AFE supply or a worn-out gate drive inside `U1`. It replaces the second version's look at the AFE's supply.
      - **A load step, a motor start or a sagging pack can't set it off by hand,** because it measures against the output itself, which moves with them. A short can: then off is right. multisim checks all four.
      - **It loads the gate with about 10 µA.** Whether `U1`'s pump carries that easily is for multisim.
      - **`GATE_ARM` for switching on:** the gate is still low then, so the check would lock itself out. A rising edge on that pin charges `C75` through `R89`, `C74` and `D40` (BAV199). The grace lasts 1.3 to 2.0 ms after a short pulse and 7 to 11 ms if the pin stays high (audit, by hand, with `C75` 4.7 nF and `C74` 22 nF). A falling edge does nothing, and `U9`'s pin 3 never goes below 0 V. multisim sets `C74` and `C75`.
      - **multisim ran the gate check at `59aa3f57` (2026-12-22, predicted). The check works, the cut-off behind it didn't, heartbeat included:**
        - `R75` was too weak against the charge in `C10` (470 nF): `Q2` half on for about 10 ms, up to 130 W, +84 °C at 20 A. With a diode inside `U1` from the pack to its gate supply, which TI doesn't draw, it would never have gone off. At 7.5 V `Q17` didn't hold.
        - **Changed as multisim asked: `R75` 4.7 kΩ to 470 Ω, `R77` 1 MΩ to 220 kΩ.** With these, `Q1`'s gate at 0 V, the load staying on and that diode assumed: current gone after 5.3 to 5.9 ms from 9.9 V up, at most +12 °C. 9.6 ms at 7.5 V and 8 A.
        - **Left: 7.5 V, a weak pack, and a load that really keeps drawing 20 A below 3 V: never off.** A converter gives up before that (nogn, `5e9fc06d`: its converters stop at about 7.1 V, so at 3 V only a short draws 20 A), a partial short of about 0.15 Ω doesn't. It takes that short *and* a failed gate or processor.
          - **`F1` doesn't end it in time:** at 20 A up to 2 minutes by its sheet, under 12.5 A over an hour. `Q2` half on takes 16 to 26 W and passes 175 °C after about 1 to 3 s (by hand, about 0.4 J/K guessed for the part and its copper).
          - **`U1`'s own trip does, if `U1` still works:** 20 A for 0.1 s, at most about 0.43 s. By hand `Q2` gets about 25 to 50 K warmer. A dead processor alone is covered that way. At such a load the pack also sinks to about 3.8 V, near where `U1` loses its supply (2.8 to 3.8 V) and lets go by itself.
          - **Left: `U1` stuck on *with* its trips dead, a partial short of about 0.1 to 0.15 Ω, and a weak pack.** Reason: `Q15` gets its voltage from the output, which is too low then. **Drawn since (Coordinator, 2026-12-22), not simulated, not audited: a second source from +3V3,** next point.
          - **Open until multisim and audit are through.**
        - **`Q15`'s second source:** +3V3 through `Q22`, `R99` and `R101` (2 × 49.9 kΩ), `D43` and `D44` to `SUP_G`. Two resistors, because a single one that shorts could have killed `U9`'s output and with it the heartbeat's cut-off (audit). `U9` holds it down with 27 µA while the heartbeat is there.
          - **Enough voltage at an almost empty pack (by hand):** the 3.3 V fall behind the pack by about 0.8 V. At a pack of 3.8 V (20 A, 186 mΩ) they give 3.0 V and `Q15` gets about 2.3, cold 2.2; about 2.1 with the output at 0 V, because `R72` and `R82` load the gate then (audit). Step 1 tests exactly that. At 3.4 V: 2.7 and about 2.0. onsemi's 2.0 V at most is for 1 mA; the start needs under 0.1 mA, then `Q17` takes over. Below about 3.4 V only the output's way is left, and `U1` is about to lose its supply.
          - **`Q22` only closes above 2.6 to 2.8 V on +3V3** (`U10`'s free half, `R96`, `R97`). Asleep it's open.
          - **Going to sleep (gap found by audit, closed 2026-12-22, not simulated):** `U6` resets the processor at 2.58 to 2.70 V, its pin lets go, and with +3V3 still over 2.63 V `Q22` could have closed for a few ms and set `Q15`. Not a danger, but 70 µA in storage, and after the last look. Now `D45`, `C80` and `R100` hold `Q21` on for about 0.3 s longer. **Bench: record +3V3, `FEED_TEST` and `SUP_G` while it shuts down, cold and hot, then read the storage current.**
          - **Can the output feed the 3.3 V? Not with one fault.** `D43` and `D44` are in series. Both shorted: 14 µA at most. **Can a diode disable the cut-off? No:** shorted changes nothing, open takes away only this source. `SUP_G` shorted to ground is the same single fault as before.
          - **`FEED_TEST`** (processor pin 17) high switches the source off, for the test of the other way and before sleep. **It comes back up to 2 s after the pin goes low.** Stuck high: only this source gone, no next start. Stuck low: step 1b fails, no start.
        - No false cut in 108 runs, and every stuck gate that isn't seen is harmless (360 runs, at most 0.8 W). Both with `R76` and `R77` at 470 kΩ, so they get repeated with the drawn values. The LFP cases are still to come.
        - The gate voltage falls to 7.6 V at 7.5 V, not the 8 V TI promises. The two checks take 15 of the at least 43 µA the supply gives.
      - **`Q1`'s gate has the same check of its own (drawn 2026-12-22, not simulated, not audited):** `D41`, `Q20` and a second TPS3700, `U10`. It measures `Q1`'s gate against `B_PROT` and pulls the heartbeat's input down (`SUP_HD`) if it stands less than 2.5 to 6 V above. By hand about 10 ms, against limits of 0.22 s at 8 A and 37 ms at 20 A. Before, only the firmware saw it, after 0.6 s.
        - **Its own quiet pin, `CHG_ARM`** (processor pin 16), through `R94`, `C77` and `D42`, only for the start-up test and for switching on. `Q2`'s check never gets quieted by it.
        - **`Q1` is never opened on purpose while the output is live,** see the rule below. Bench: trip `Q1` through the AFE on the neck under load, and nogn has to keep running (audit).
        - It loads the gate drive with another 10 µA or so. multisim: do both together still leave 8 V?
        - 13 parts. `U10`'s other half isn't used, input on ground. Another 6 µA all the time, 13 at most, on top of the storage table.
        - **`Q2`'s check is faster now:** `C75` 4.7 nF and `C74` 22 nF, drawn 2026-12-22, agreed by audit on paper. `Q1`'s keeps 10 and 47 nF, the slower time helps there. By hand (audit):

          | time until it acts | `Q1`'s check | `Q2`'s check |
          |---|---|---|
          | gate falls, no pulses | 0.7 to 2.0 ms | 0.3 to 0.9 ms |
          | after a short pulse | 2.7 to 4.3 ms | 1.3 to 2.0 ms |
          | pin stays high | 15.6 to 24.4 ms | 7.3 to 11.4 ms |

          The 4 ms at 20 A are met, except with the pin stuck high.
    - **Rules for the firmware:**
      - One edge in each pass of the main loop (1 ms), and only after the checks have run. **Lowest rate: 500 edges a second** (400 before `U10`). Below that it isn't sure to hold. Never from a timer, PWM, PIO or DMA.
      - **After any start: no edge on `HEARTBEAT` before the checks have run,** and setting the pin high for the test counts as an edge.
      - `GATE_ARM`: rising edges only during the start-up test and just before switching on, then low. Otherwise low and still.
      - **`CHG_ARM`: like `GATE_ARM`, only in the start-up test and just before switching on** (audit's proposal, third version, 2026-12-22). It works because **`Q1` never gets opened on purpose while the output is live.** The two earlier rules let `Q1` open and kept the check quiet meanwhile; the AFE can't close it again fast enough then (TI SLUUBY2B, 5.2.3.2 and table 6-9: up to 250 ms, and not at all while `AFE_CFETOFF` is asserted).
        1. **Full, too hot or too cold for charging: the "may charge" line to nogn goes off,** 30 mV per cell and 2 K before the AFE's limits, or as soon as the AFE's early warning comes. `Q1` stays closed.
        2. Behind it nogn's comparator at 10.8 to 11.05 V, without a program.
        3. **Only if both fail, or current still flows with the line off: `Q1` opens, and the check switches the whole pack off.** Accepted as the safe side, because on the neck nogn runs from the 48 V. *nogn has to confirm that their board keeps running when the pack drops out there.*
        4. **`SLEEPCHG` = 1, written and read back,** or no sleep while the output is live. TI's default 0 opens `Q1` at every sleep.
        5. `CHG FET Protections A` = 0x18 or 0x98, no other value: otherwise fast trips can take up to 250 ms longer. Cell overvoltage delay above its default of 74 steps, so that the early warning comes 250 ms ahead or more.
        - **Charging a very empty pack (audit: the lower limit is right, on these conditions, 2026-12-22; nogn agrees to the currents).** With a cell under the undervoltage limit the AFE keeps `Q2` open while the charger holds the output up, and `Q2`'s check then switches everything off. So the pack could never be charged again. For this slow charge the firmware lowers the limit to **39 steps, 1.973 V** (40 would already be 2.024 V):
          1. Changing the AFE's settings opens both FETs and stops its measuring (SLUUBY2B 7.6). So with everything off: write the limit, read it back, whole start-up test, close `Q1` and `Q2`, and **only then the "may charge" line.** Not at all with a cell under 2.0 V.
          2. The line asks for 2.5 V, because nogn's charger only gives a tenth down there: about 0.07 A, about 0.05 A of it for the cells. At 7.1 V in all it goes down to 0.7 V. More than 0.4 A for 5 s: line off, FETs off.
          3. **30 minutes a round, two rounds at most,** counted in flash. Not over 7.1 V by then: refused for good, with a message.
          4. The 48 V goes away or no current flows: FETs off at once. The head may not run from the pack meanwhile; the pack says so on the data line.
          5. Every cell over the normal limit: line off, FETs off, normal limit, read back, whole start-up test.
          6. The low limit is only in RAM, and every start writes the normal one first.
      - **Before the FETs close: set the AFE's gate supply to 11 V and read it back** (audit). With 5.5 V TI only promises 3.5 to 4.5 V of gate drive, and asleep with "source follower" none. Either would trip the gate check.
      - If `SUP_SENSE_N` goes low, stop the heartbeat at once and store the reason. The output only comes back through the whole start-up test and precharge.
      - **Restarts (Coordinator):** the head comes back by itself only after the start-up checks have passed. **After three restarts without 10 minutes of clean running in between, it stays off until somebody presses the button.** No heartbeat at all from then on. The count sits in flash, is raised at each start before the first edge, and is cleared by 10 minutes of clean running or the button. That needs no clock, and it survives a lost supply. A normal switch-off and wake-up doesn't count. The 10 minutes are our choice.
      - **The reason** goes into the flash with the count: the chip's reset cause and `SUP_SENSE_N` at the start. The watchdog's scratch registers alone aren't enough, a chip-level reset clears them (RP2350 datasheet).
      - **The count in flash (Coordinator):** each start adds one small record with a running number and a checksum to a sector, before the first edge. Two sectors take turns; the full one is only cleared after the other holds a valid record. A sector holds 256 records, so 100,000 clearings mean about 25 million starts per sector.
        - **A record that got cut off counts as one more restart,** never as zero. So it can lock too early at worst, not never.
        - **Never locked for good:** the button writes a new record with count 0. Both sectors empty means a new board: count 0. Both unreadable: locked until the button. If the new record doesn't read back right, the flash is broken and it stays off.
        - Clearing after 10 minutes only adds a record, about 3 ms, with the output live. A sector is only erased at a start, before the first edge.
      - **`Q1`'s driver alone (Coordinator's idea, no new part):** if the pack gives more than 2 A and `Q1` is commanded on, the firmware compares the cells' sum with the AFE's `PACK` reading. **More than 0.2 V + 15 mΩ × current, three times in a row: heartbeat off, FETs off, stays off until the button.**
        - By hand the path has about 13 mΩ (`F1` 7.3, `F5` 1.3, both FETs, copper), so 0.03 V at 2 A and 0.27 V at 20 A. A dead `Q1` adds 0.4 to 1 V. With all of it the limit lies between, at 2 A (0.23 V against 0.43) and at 20 A (0.50 against 0.67).
        - **The `PACK` reading may be off by 0.5 V (TI), too much as it is.** So the firmware takes the difference at no load, both FETs on, at each start and subtracts it. Without that value: no start. How far it drifts with heat isn't in the sheet; bench.
        - **Time: about 0.6 s,** three readings 190 ms apart (one place in three loops of 63 ms). Half that with TI's fast setting. Then `Q1` had 7 W at 8 A or 18 W at 20 A for that long. **That's too slow:** the limit is 0.22 s at 8 A and 37 ms at 20 A (multisim).
        - A half-open `Q1` that drops less than the limit isn't seen: up to about 1.6 W at 8 A, 4.6 W at 20 A. `TH1` has to see that. The 15 mΩ is set again for the real board.
        - It also sees `Q2`, slower than the gate check. If `U1` doesn't answer at all, the heartbeat stops anyway.
      - **Going to sleep: first `FEED_TEST` high, and it stays high until the 3.3 V are gone** (new, 2026-12-22). Otherwise `Q15` sets itself and draws 70 µA in storage: **an emptied pack then lasts about 3 weeks instead of 2 months,** see "Storage". The same happens when the pack is switched off while the program hangs. **Firmware test: the pin is high before the shutdown command, in every way into sleep, and never goes low again.** Then: output under 1 V, pins still, `SUP_SENSE_N` has to be high. If it's low: pulse both pins until it's high, stop, look again after 1 s, three tries. If it stays low, store the fault and shut down anyway, because staying awake drains far more; the pack then has about 3 weeks. **Needs its own firmware test (Coordinator),** with the pin low at the start, on the second look, and for good.
      - No flash erase while the output is live, or it has to be shorter than 0.20 s together with everything else.
      - A restart of the processor has to be shorter than 0.20 s, or it cuts the head off. Accepted, that's the safe side (Coordinator). A restart through the reset line takes 120 to 280 ms by itself, so it usually cuts the head off. Not measured.
    - **Start-up test, before the head draws anything.** `Q2` is off throughout. Any step that fails: no start. Not written yet, and whether the AFE can precharge this board that way isn't checked.
      - **Order changed (audit, 2026-12-22): 1b comes before 1,** so that 1 also proves that the second source comes back. Otherwise an open `R100` could stay hidden.
      1b. Output at 0 V, `FEED_TEST` high, pulse all three pins until `SUP_SENSE_N` is high, stop, wait 1 s so `C68` runs empty: it has to stay high. This is after the checks, never before.
      1. Output still at 0 V, pins still, `FEED_TEST` low for 2 s: `SUP_SENSE_N` has to be low now. That proves the second source, and that it comes back. Then `FEED_TEST` high, pulse until it's high again, stop, 1 s: it has to stay high.
      2. `FEED_TEST` still high. Precharge, pins still: `SUP_SENSE_N` has to go low and stay low. That proves the way from the output. **Then `FEED_TEST` low for good, and wait 2 s before any load** (audit).
      3. Heartbeat, and a rising edge on `GATE_ARM` and `CHG_ARM` every 1 ms, low and high again in the same pass: it has to go high.
      4. Heartbeat goes on, `GATE_ARM` stops, once high and once low: it has to go low within 10 ms with the pin low and 30 ms with it high, because `Q2`'s gate really is low. That tests the gate check.
      5. Both again until it's high, then only the heartbeat stops: measure the time until it's low. 0.17 to 0.7 s, or no start. The firmware also compares it with the board's first value.
      4b. The same with `CHG_ARM` alone stopped while `GATE_ARM` goes on, `Q1` off: it has to go low within the same times. **In step 4 `CHG_ARM` goes on, so each check has to pull it low by itself.** If one doesn't: no start.
      6. Both again, `Q1` and `Q2` on, both read back as on, then the last rising edge on `GATE_ARM` and `CHG_ARM`, both pins low 1 ms later: `SUP_SENSE_N` has to stay high. `CHG_ARM` never stops before `Q1` is on.
    - **One part or the pin fails** (by reading the circuit). "Test" is the start-up test, "hand check" is at the first build and **at every battery service** (`battery/SERVICE.md`, every 3 months at the latest):

      | what | open | shorted |
      |---|---|---|
      | `HEARTBEAT` pin | FETs off. The same if it's stuck high or stuck low | – |
      | `R83` | FETs off | harmless |
      | `C71` or `C72` | FETs off | harmless, the other one still blocks. Hand check |
      | `D36` | FETs off: nothing refills | FETs off |
      | `D37` | FETs off | FETs off: `SUP_H` only swings by about 0.05 V |
      | `C68` | off sooner after the last pulse | FETs off |
      | `R79` | FETs off | shorter time; the test measures it |
      | `R84` | **`U9` never lets go by the heartbeat. Test, step 2 or 5** | FETs off |
      | `U9` | a pin open: FETs off, except pin 4 (**test, step 2 or 5**) and pin 1 (**gate check gone; test, step 4**). Pin 3 open isn't clear; test, step 4 | pin 6 to ground: **`Q15` can't switch on; test, step 2.** Pin 1 to ground: FETs off |
      | `U9`, two pins bridged | – | 1–2, 2–3: FETs off. 5–6: its supply breaks down, FETs off. **4–5: the pack's voltage on a 7 V input, `U9` can break. If its output sticks low, the test finds it at the next start** |
      | `R86` | FETs off | harmless, less filtering |
      | `C73` | harmless | FETs off |
      | `Q15` | **can't switch on. Test, step 2** | FETs off |
      | `R72` or `R82` | **`Q15` can't switch on. Test, step 2** | harmless, faster. Two in series, because one alone would put `U9`'s output straight on the pack's |
      | `R73` | harmless | `Q15` can't switch on. Test, step 2 |
      | `C67` | harmless, faster | **`Q15` can't switch on. Test, step 2** |
      | `R76` | leakage of `Q17` can set `Q15`: FETs off | `Q17` can't hold, as in the next row |
      | `Q22`, `R95`, `R96`, `R97`, `R99`, `R101`, `D43`, `D44`, `U10`'s second half | second source gone, or closed too low (`R97`, `R95`): **test, step 1,** or 70 µA in storage | `Q22`, `R97`, `Q21`: test, step 1 or 1b. `D43` or `D44`: harmless, hand check |
      | `D45`, `C80`, `R100` | `D45`: step 1b. `C80`: 70 µA in storage possible. `R100`: the source doesn't come back after `FEED_TEST`, step 1 because it runs after 1b | `C80`, `R100`: step 1b. `D45`: 70 µA in storage possible |
      | `U10` dead | – | `Q1`'s check and the second source gone together: step 1 and 4b. In a run it takes a second fault to matter |
      | `U10`, pins 4 and 5 bridged | – | the pack's voltage on a 7 V input, `U10` can die in any state. If it pulls down `SUP_VDD`, `U9` lets go and the FETs go off. **Keep the two joints easy to inspect** (audit) |
      | `Q17`, `R77`, `D32`, `R78` | **FETs switch on and off again and again instead of staying off.** Test, step 2: `SUP_SENSE_N` has to stay low | `Q17`: FETs off. `R78`: harmless by hand, multisim to check. `R77`: more current through `Q17`'s base, multisim to check. `D32`: harmless by hand |
      | `R74`, `D30` / `R75`, `D31` | **that one gate isn't pulled down.** Hand check, one gate at a time | `R74`/`R75`: harmless. **`Q2` shorted, or 12 V from outside on the output, with `Q15` holding:** about 24 mA through `Q12`, `R75`, `D31` for good. 0.27 W in `R75`, a 0.75 W type for that. It empties a full 5 Ah pack in about 9 days |
      | `D38` | the test fails: no start | about 20 V from the gates can reach the processor and kill it. Then no heartbeat, FETs off |
      | `Q19` | FETs off after the grace | drain to source: **gate check gone; test, step 4.** Gate to source: FETs off |
      | `D39` | FETs off after the grace | **acts later, at about 1 to 3 V. Hand check: measure the gate voltage at which it acts, not just whether** (audit: enough) |
      | `R87` or `R90` | FETs off after the grace | harmless: at most 4.4 V on `U9`'s pin 3, which stands 7 V. That's why there are two |
      | `R88` | **gate check unsure; test, step 4** | FETs off after the grace |
      | `R89` | no grace: no start | harmless |
      | `D40` | no grace: no start | lower half: no grace, no start. Upper half: trips later (about 16 ms), and a falling edge switches the head off. Hand check |
      | `C75` | shorter grace: no start, or harmless | FETs off after the grace |
      | `C74` | no grace: no start | the pin held high keeps the gate check quiet; **test, step 4** |
      | `GATE_ARM` pin | stuck: no start | – |

      **`Q1`'s check fails the same way, part for part:** `Q20` as `Q19`, `D41` as `D39`, `R91`/`R92` as `R87`/`R90`, `R93` as `R88`, `C76` as `C75`, `R94` as `R89`, `D42` as `D40`, `C77` as `C74`, `CHG_ARM` as `GATE_ARM`. Where that table says step 4, it's step 4b here. New:

      | what | open | shorted |
      |---|---|---|
      | `U10` | pin 1 or pin 3: **this check gone or unsure; test, step 4b.** Supply or ground: the same | pin 1 to ground: FETs off. Supply to ground: FETs off, `U9` loses its supply too |
      | `U10`, pins 4–5 bridged | – | pin 4 is `FEED_IN` now, so this row is the one in the table above: the pack's voltage on a 7 V input |
      | **`U10` broken inside, its supply on pin 1** | – | **up to the pack's voltage on `SUP_HD` through `R86`: the heartbeat looks alive for good, and `U9`'s pin 4 gets more than its 7 V. Test, step 5, at the next start, not before** (audit) |
      | `C78` | harmless | FETs off |
      | `CHG_ARM` keeps pulsing | **`Q1`'s check asleep.** Only by a program that pulses it wrongly and still makes the heartbeat. `Q2`'s stays awake | – |

    - **A broken `U1` with 12 V on the processor's pins or on the 3.3 V:** a steady voltage doesn't get through `C71` and `C72`, and a single jump lifts `SUP_H` by about 0.2 V. Nothing else leads from the 3.3 V to it. **A supply that keeps jumping** can hold the FETs on, by hand from about 12 jumps of 12 V per second, or 75 of 3.3 V; audit gets 10.5 and 51 at worst. The reset chip `U6` allows at most 8 restarts per second. Restarts by the program don't go through `U6`; for those there's the rule "no edge before the checks". multisim gives the rate, audit judges it.
    - **Heat while the FETs are half on, by hand** (output 12.3 V down to 9 V; assumed, not from nogn): up to about 26 W in `Q2` at 8 A and 66 W at 20 A. **Limit (Coordinator): off at half the time in which the hottest FET reaches 150 °C from a hot start, at worst tolerance.**
      | from 85 °C, ±40 % (multisim, `lv_half_on_heat_a244fdd2`) | to 150 °C | **limit, half of that** |
      |---|---|---|
      | `Q2` half on, with or without `Q1`, 8 A | 46 ms | **23 ms** |
      | the same, 20 A | 8 ms | **4 ms** |
      | only `Q1`'s gate low, 8 A | 0.45 s | **0.22 s** |
      | the same, 20 A | 74 ms | **37 ms** |

      - **Not met:** the gate check's 10 ms is enough at 8 A, not at 20 A. The heartbeat alone (0.20 to 0.6 s) is too late everywhere. The firmware's look at `Q1` (0.6 s) is too late too. **For `Q1`'s driver alone there's now a check in hardware, about 10 ms by hand; open until audit and multisim have been through it.**
      - **On hold (Coordinator):** nothing gets reworked until it's decided whether the head keeps cells, see `battery/HEAD_BATTERY_OPTIONS.md`.
    - **Storage:** off, the AFE pulls the output to 0 V through 80 kΩ, so nothing starts. `U9` draws 6 µA from the cells all the time, 13 at most; it's in the table under "Storage". The firmware may only shut down once the output is under 1 V. If `Q15` is set anyway, for example with the head's supply still on the plug, or through leakage in `Q17` (audit: about 0.4 µA is enough; its sheet says 0.05 µA at 25 °C and 50 µA at 100 °C), that draws about 70 µA more until the next wake-up. The FETs are off then anyway.
    - **To measure on the bench:** the time after the last pulse, cold and warm, and the gate voltage at which the gate check acts.
    - **What's lost:** without 3.3 V the FETs used to go off within 35 ms, now within 0.6 s. The Coordinator accepts up to about 1 s. Audit found nothing that counted on the 35 ms; the firmware (rose#206) hasn't been read for it. The AFE's own trips work meanwhile.
    - **`D38` can't lift `SUP_H`:** if it shorts, the gates' 20 V go to one pin of the processor, and only `C71` and `C72` lead on from there.
    - **HV gets the same, before the re-route (Coordinator),** drawn together with the storage change after multisim. **nerv asks for something else there (2026-12-22): if this cut-off opens HV's FETs, all motors lose power and the robot falls.** **Decided (Coordinator, 2026-12-22), for driving only: a hung processor cuts after 40 s at most, with conditions:** (a) `U10`, `U12` and the gate check work without processor and AFE, and `U10` is tested at every start; (b) while charging it cuts at once; (c) nerv starts to sit on the first missed messages; (d) no restart by itself afterwards; (e) shorter if rose's sit needs less. Warning on CAN where the pack still can. Meanwhile the AFE goes on tripping on shorts, overcurrent, heat and cell voltages by itself. The gate check stays quick, because half-on FETs burn in seconds, and a short or a dangerous cell cuts at once. 
      - **Condition (a), drawn 2026-12-22:** `U10` runs on +3V3, and `U9` makes that only while the AFE's `REG1` is on. If the AFE dies with its FETs on and `REG1` off, `U10` is dead too. `U16` now watches +3V3, so this case cuts at once and the robot falls. Not simulated, not audited.
      - **Not an accepted risk (Coordinator): AFE dead, FETs on, slow overload,** under `U10`'s lowest trip of about 195 A. The pro's fuse (MEGA 70 V, 100 A) by its sheet: never at 100 A, 120 to 1,800 s at 135 A, 20 to 450 s at 150 A, 1 to 15 s at 200 A.
      - **By hand that's too much for the cells in 40 s, so the fuse doesn't cover it.** P50B, one in parallel, 12.8 mΩ, 70 g, no cooling, about 0.9 J per gram and kelvin (assumed): about 30 K warmer after 40 s at 60 A, 50 K at 80 A, 150 K at 135 A, 300 K at 195 A. From about 80 A up a cell can go off before the fuse opens. nerv's own limit is 26 A, so it takes a fault outside as well.
      - **So there's a slow overload stop now, at 33 A ± 2 averaged over about 3 s** (drawn, not simulated), see "Slow overload stop" above, and the 3.3 V watch it needs.
      - LV's values can't be copied anyway: at 58 V the voltage across each of `R72` and `R82`, at `Q15`'s gate (20 V at most) and across `Q17`'s parts has to be checked, also with one part failed.
  - **One part that fails and switches a running head off,** all to the safe side for the battery: `U7`, `U8`, `R59` or `R67` open; `C34`, `Q15` or `Q18` shorted; `U6`; the reset pin on the debug plug; and the heartbeat's parts as in its table.
  - **A short while the AFE is dead: `F1`'s job.** LV has no short-circuit trip of its own, and the heartbeat is far too slow for it. The UMT-H 10 A opens at the latest after 6 ms at 400 A, 90 ms at 100 A, 0.55 s at 60 A and 1.1 s at 50 A; from 20 A within 2 minutes. Below that nothing opens.
  - **Costs:** 55 parts, about 150 to 200 mm² by estimate, and about 0.6 mA more while awake (22 mA today). The next layout has to find the room.
  - **It doesn't fit the board of today. With skul's extra space it fits one new board, on paper.** 84 % of 66 × 20 mm would be full, about 73 % of the mini's box as it was. skul found room towards the front, over the middle cell (x to 10, y −27 to 30, z 116 to 126.5). That makes one board of 64 × 23.4 mm plus 54 × 9.8 mm, with a side of about 2,010 mm².

    A script placed all parts (outlines from KiCad 10.0.9's footprints, both sides, new `F1` and `F5`, wire pads instead of the old plug), without overlaps:

    | board | filled | gap between outlines 0.25 mm | 0.5 mm |
    |---|---|---|---|
    | without the extra space | 73 % | 11 parts left over | not run |
    | **with it** (rerun with the heartbeat's third version) | **54 %** | all fit | all fit |
    | with it, nothing underneath in the extra part | **63 % of the usable area** | all fit | **all fit** |

    **Accepted by the Coordinator as a trial layout (2026-12-22).** Before it counts it has to show: routing with the 20 A path in poured copper, heat, how it's fixed, and that nothing presses on the parts.

    - **The last row is the one to plan with.** `F1` is 5.4 mm tall and sets the height: 0.3 mm insulation, 1.5 mm for parts underneath, a 1.0 mm board and `F1` make 8.2 mm. The box has 8.5 mm inside with 1 mm walls (z 116 to 126.5). In the extra part the middle cell's housing (top at about z 116.4, x −3 to 4) comes close, so nothing goes underneath there for now.
    - **At the +y end the case has to step down:** from y 34.7 to 36.2 its top may only reach z 125. The charger's end, so only low parts there.
    - **The board has to be 1.0 mm thick.** With 1.6 mm it doesn't fit under `F1`'s height.
    - **Two boards aren't needed for the area,** and one has no plug between the protection and what it protects.
    - **Not shown:** that it can be routed. Copper for 20 A, vias, fixing points, heat, and room for the wires at their pads aren't in it. That takes a real layout.
    - **The pro's head takes the same board** above its crosswise cells: x −13 to 22.5, y −33.25 to 33.25, z 137 to 147.5 (skul, plain boxes, not measured). Heat, fixing and the lead's way are open.
    - **Three or six cells in the pro isn't decided.** This board is meant for three. With six (3S2P) the worst short goes from 400 to about 580 A by hand. `F1` breaks 1,500 A, but the FETs were only simulated for three.
- **`U7` LM5164**, 100 V buck, 5.0 V, 303 kHz. Feeds the AFE's `REGIN` (which makes 3.3 V) and the CAN part. Replaces `Q10`, which would have run about 2 W in a SOT-23.
- **Input surge.** `R90` (2.2 Ω) with 4.4 µF is damped against 1 µH of wiring (about 1 Ω would be enough), so plugging in shouldn't ring towards 100 V. `D21..D23` hold the cell side near 82 V. The part's limit is 100 V.
- **`U5` ISO1042 and `U6` UCC12050** replace the ISOW1044 (2026-12-22): its 45 V between the CAN lines isn't enough if pack voltage gets on one, see `PACK_PLUG_CAN.md`. `U5` is 2.8 mm tall, `U6` 2.65.
- **Storage.** The buck idles at 10.5 µA typical, 25 µA maximum, and stays on. The 5 V cut-off adds about 90 µA (above). The CAN supply `U6` would draw 0.1 mA even when disabled and about 50 mA when idle, so `Q17` cuts its supply until the MCU turns it on.
- **Isolation:** the `In1.Cu` plane still runs under `U5` and `U6`. It has to be cut back in the layout.

## Still planned, not in the loon

- **Second charge switch:** above. Goes in with the new lugs and bars.
- **Undervoltage:** nerv has no firmware, so hart's firmware must open the discharge FETs at 3.0 V/cell (36 V), after the falling `discharge_limit_A`; see "Near empty" above. The AFE's 30.4 V trip stays behind it.
- Placement of the new parts is provisional; it gets redone with the lugs.
