**2026-12-23: circuit for the first robot (90 x 75 mm). Reviewed by the coordinator. Routed, routing reviewed. Not released for order. DO NOT ORDER.**
- `nerv.loon` and `nerv.kicad_sch` are new. **`place/`, `fab/`, `renders/`, `SPEC.md`, `VALUES.md` and the text below still describe the old 85 x 56 board.**
- Pack: 12 cells, own BMS, XT60. Charging goes straight to the pack, never through this board. Gone: Ethernet, neck and hart CAN, panel and HAT plugs, the INA228, port 5.
- New: computer's fused 48 V plug, small brake on `VBUS48`, charging contact on `J4` (the socket sits low at the rear of the chest), clamps, port transistors made for inrush.
- Fixed: `J1` polarity, CAN pins of `J11` to `J14`, `D1`'s clamp voltage, endless retry after a trip.
- Open: the motors' input capacitance (330 uF each assumed), `R10`'s pulse curve, power copper, `Fuse_Bel_0680L_2410` pads not yet compared by a second person.
- **Checks:** `./build.sh` makes the schematic and the board from `nerv.loon` and compares every pin with its pad, every pad with its footprint, polarity, voltages and ERC. It stops at the first new finding.
- Placement and all copper are in `nerv.loon` (303 parts on the board, 809 vias, 57 power areas). Plugs: battery, brake resistor, converter and legs (`J11`, `J12`) at the bottom, arms (`J13`, `J14`), USB and `J4` at the top.
- **KiCad 10.0.9, areas refilled: 0 errors, 0 unconnected, 0 shorts** (`./drc.sh BOARD OUT`). 0.3 mm for every net that can reach 30 V in a fault, 0.5 mm between bare pads, 0.2 mm on inner layers. The exceptions are in `nerv.kicad_dru` (pads of one part, tracks leaving 0.5 mm pitch chips). Signed in `nerv.signed.json`. **The 0.3 mm only count under solder mask: never open the mask over tracks of these nets.** The script first sets the class to 5 mm and expects errors, so a clean result means the rules counted.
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

  So 30 A lasting is too much without a way for the heat into metal. The copper itself is fine: 0.4 to 0.7 W per net, no via above 2.7 A.
- Found while placing: `Q8`'s footprint had its drain on ground, and the USB plug's shield wasn't connected. Both fixed, every pad now has a matching pin.

**Known hidden fault, accepted for the first robot:** a dead brake comparator (`U22`) can't be seen at start. It shows at the first real braking: bus above 54.5 V and `BRK_D` doesn't move. Then the program stops the robot and refuses to arm again.

**Added after the review, and why**
- `C58` to `C60`, `C1` moved to `VIN`, beside `RS1`; `FB1` removed: they carry the current when a short is cut.
- 100 ohm and 100 nF at the supply pin of all five TPS48111 (`R106`/`C64`, one pair per port): with real track inductance the jump at the pin would pass the chip's 60 V/us limit. With the filter it's about 2 V/us.
- `R107`, `C36`, `C37`, `C39` at `U2`'s sense pins, 100 ns: the same jump there.
- `C7` removed, `C61` to `C63` added (9 x 2.2 uF on `VBUS48`): `C7` is rated for 148 mA of ripple and would see 0.3 to 0.6 A in braking.
- `D1`, `D79` and `D3` are 8.0SMDJ54CA, the 8 kW version on the same pads. With 5 kW clamps `U1`'s gate reached 103 V in the worst short, with these 98 V.
- `D4` is now an ES5D (5 A lasting): it carries up to about 4 A in a stumble.
- 10k in the current-reading lines and the port fault line to `U7`: a dead port chip can't put the battery's voltage on `U7`.
- `R114`, `R115`, `C65`: `U7` reads the brake's 12 V supply on `PB0`, so a failed supply shows before arming.
- `D43` from `HS_EN` to `STOP_CLR`: the stop button opens the main breaker by itself, also with `U4`, `Q6`, `U6` or the program dead. `D43` and `D9` are BAV21WS: a hot Schottky would leak enough to move the breaker's 33 V cut-off by volts.
- `D42` at `J4`: static on the button's cable could short `Q7`'s gate, then the button would do nothing.
- `F3` 7 A and a 2.2 to 2.4 ohm resistor (were 2 A and 6.8 ohm): the old fuse would open in the middle of a stumble, and no fuse could tell a stumble from a stuck `Q8`.

**Rules for the program (not written yet)**
- Arming: only after the stop button was seen open and closed once since power-on, `STOP_CLR` high, no charging plug.
- Start: pre-charge through `R10` with all ports off, then the breaker, then the ports one after the other.
- Messages from the computer end: stop. Watchdog on the program itself.
- Every stop that isn't the button or a fault on an arm's port (switching off, low battery, messages end): lower the arms gently first, up to 180 degrees at 60 degrees/s, about 4 s, then cut the ports. The button cuts at once, in hardware.
- `BRK_OK` low for 1 s: open the main breaker. **Test this on the bench before any motor is connected.**
- Bus above 54.5 V and `BRK_D` doesn't move: stop, don't arm again.
- Brake supply (`BRK_VS`, x 6) below 10 V or above 16 V: don't arm.
- Low battery: the robot sits down and switches its motors off at 42 V at the latest, read as an average without the sag under load. Accepted: if the brake's transistor sticks on there, a resistor pair at the end of its tolerance goes up to 19 % over TE's pulse table.
- Stop button seen (`STOP_CLR` low): also take `HS_INP` low. If `U4` is dead and `HS_INP` stays high, the breaker closes again as soon as the button is let go. **So the button has to be one that stays pressed until it's turned.**
- Clearing a trip: always with `BUS_CUT` for the breaker and `P*_ENM` low for a port. After a short circuit TI's chip only resets with its enable pin below 0.3 V; the stop button's diode doesn't pull that low, and `HS_INP` alone isn't enough.
- Tool coupling (chuk), contacts at 150 and 330 degrees: ground on the head, tool motor on an arm. **Whatever drives them stays off until it has read which tool is attached.** nerv has no driver for them and no wires to them.
- `U7`: spare pins to analog mode, also `PB3` and `PB4`. `U18`: `GPIO0` and `GPIO1` to outputs.
- **Pack: 15 A average for good.** More only for a short time: 20 A for 60 s, 30 A for 20 s, then back to 15 A or less for 5 minutes. **These times are guesses** until the first heat measurement on the bench. After that the robot slows down, then sits down.
- **No motor is enabled before its torque limit was written and read back**, the waist's and neck's too. Without the limits one arm could draw 35 to 53 A (lymb, calculated). Neck (skul): two RS05, 0.35 N m turning and 0.5 N m nodding, under 0.5 A together; with failed limits roughly up to 14 A. The computer drives them, so its program checks them. Waist: asked rose.
- **Arm port above 14.3 A on average for 2 s** (`P*_IMA` reads to about +-5 % at 15 A at worst). In this order, from lymb: stop moving and hold; 1 s later, if it's still too high, lower the torque limits; then lower the arm gently; switch the port off last, at the latest 20 s after the start. Not the limits first: nobody has measured whether a loaded motor lets go for a moment when its limit changes. A jammed arm holds and reports, the 20 s still count. Leg ports: same limit, their order of steps isn't agreed yet.
- **Brake heat:** add up the energy that goes into the brake resistors: `VBUS_ADC` squared over the lowest resistance the pair can have, while `BRK_OK` reads low. Both go to `U7`'s converter; read them together, at least 5000 times a second. The sum falls by 1/3000 of what is left every second. **Above 20 kJ: don't enable the motors again** (rose, by hand, for a chest already at 45 C; the first run with a sensor on the rear plate replaces both numbers). The hardware also brakes while the program restarts, and nobody counts that, so after every reset start at 10 kJ or at the value saved in `U27`, whichever is higher. No cooling counted for the time without power, because nerv has no clock that runs on. The 50 C rule stays as the second check.
- Watchdog in `U7` with its own oscillator, started before the first port is switched on. A restart releases `P*_ENM`, and the ports' pull-downs switch them off.
- Board at 50 C (motion chip, transistor sensors): the robot sits down. The board is warmer than the air, the offset isn't known, so the board's reading counts as the air's.

**Port trips.** Arms: 17.9 A (17.1 to 19.2) after 0.22 s, `R502` and `R602` 33.2k. Legs: 24 A after 0.22 s, may go down to the same value once rose has the leg currents. All: 45 A at once.
- Arm wire, 16 AWG: levels off below 150 C at 17.9 A, also in 80 C air. With torque limits set an arm draws 10 A at most. Only a control fault on an empty battery gets to 19.6 A for 0.3 s (lymb, calculated, +-30 %).
- Plug, XT30PW(2+2) (Amass data sheet): 15 A rated, below 60 C rise after 4 h; 30 A for 1 min; up to 120 C. With 16 AWG it gives 20 A for a 60 C rise. So 17.9 A means about +48 C (fine up to 72 C air), 19.2 A about +55 C (up to 65 C air), 24 A about +78 C (only up to 42 C air).
- The neck shares an arm's port. A short in the neck drops that arm. Accepted for the first robot; the neck's cable must be guided well (skul).

**Voltages still over the rating (46 rows, `nerv.volts.over`).** The coordinator accepted all except `U1`'s gate, which waits for the simulation with the maker's model.

| Rows | What | What it means |
|---|---|---|
| 35 | A dead TPS48111 (five of them) puts its supply on its own small pins, their timer capacitor and temperature transistor | The chip is lost anyway. `U7` sits behind 10k |
| 4 | `Q9` shorted: the brake's 12 V supply goes to 57 V (`Q8`, `U22`, `C54`, `C56`) | The brake is lost. The program sees it in `BRK_VS` |
| 3 | `U6` shorted: `+3V3` goes to 5.1 V, `U4` takes 4.6 V, `U26` 4.8 V (two rows) | `U4` is the stop latch and may die. The button still opens the breaker through `D43`. `U26` is only the motion chip |
| 1 | `U1`'s gate 101 V, takes 100 V | Everything at its limit at once. Simulated 98 V, see below |
| 1 | `U5`'s `PGOOD` if `U5` is dead | Behind 100k |
| 1 | `D5` | A Zener, conducts on purpose |
| 1 | `U24` on USB: 5.5 V, made for 5.25 V | Highest USB voltage allowed |

**Simulation with the makers' models (ngspice, 2026-12-23)**

| Part | Model | Result |
|---|---|---|
| `U1` LM5050-1 | TI's own (SNVM010), rewritten line by line for ngspice | Dead short right at a plug, full pack, 0.3 to 1 uH and 40 to 80 mOhm in the pack and its wires. Gate at most 95 V with cold clamps, 98 V with warm ones (101 V if the wires are only 0.3 uH). TI allows the gate 14 V instead of the model's 11.5 V, that would add 2.5 V. Limit 100 V |
| `Q8` CSD19532Q5B | TI's own (SLPM094A) doesn't work in ngspice: 105 nC gate charge, the data sheet says 48 | My model kept: 62 nC and 9.4 nC gate to drain (sheet 48 and 8.7). About 5 W in `Q8` at 600 W braking, 1 W at 60 W |
| TPS48111 | TI's is encrypted, only runs in PSpice | My model from the data sheet's numbers |
| Infineon and Nexperia transistors, Littelfuse clamps | Their sites refuse automatic downloads | Models from the data sheets' numbers |

---

**2026-12-22: rev A3 (JLC-stock build). Layout and fab files regenerated; NOT orderable.**
- **Blocker, also in A2:** high-current nets are joined by ~0.11 mm tracks, including the 30 A input `F1` → `Q1`. Measured table in `fab/FAB_README.md`. Needs a power-copper pass.
- ERC 0 errors, DRC 0 errors / 0 unconnected on a KiCad refill, parity and BOM/CPL clean.
- Open: flagged BOM lines (`Q4/Q11–Q15/Q21–Q25`, `RS15`, `U3`, `J5`, `J7`), and the `RS1` 50 A / 0.5 s pulse rating.

---

**2026-12-20: PR #9 review fixes + `klik` v0.1 HAT update complete (local verification passed, awaiting Cam's go before push/fab).**
- **Schematic & ERC (`nerv.loon` → `nerv.kicad_sch` → `erc.rpt`):** 309 parts, 233 nets. KiCad 9.0.3 ERC = **0 errors**, 4 benign warnings (strapped `U25`/`U26`/`U21` I/O pins tied to `GND`/`+3V3`).
- **PCB & DRC (`place/nerv_card_fin.kicad_pcb`, `place/nerv_card_fin.kicad_pro`, `place/fp-lib-table`):** 85 × 56 mm, 8-layer JLCPCB controlled-impedance stackup (`JLC08161H-3313`, matte black ENIG). KiCad 9.0.3 DRC = **0 errors**, **0 unconnected**, 10 benign warnings (9 zone-entry `track_dangling` where tracks terminate inside copper pours, 1 `copper_sliver`; 0 silkscreen, 0 via_dangling, 0 starved_thermal, 0 lib_footprint_issues, 0 hole_to_hole @ 0.254 mm JLCPCB 8L spec).
- **Review fixes addressed:**
  1. High-current copper pours & stitching: filled all 25 zones including `P1_SRC`–`P5_SRC` and `P1_SH`–`P5_SH` (`P2_SH` 22.9 mm², `P5_SH` 18.7 mm²) with multi-via stitching on `P2_SH`.
  2. Full 8-layer `JLC08161H-3313` stackup populated in `nerv_card_fin.kicad_pcb` (`F.Cu`/PP-3313/`In1.Cu`/Core/`In2.Cu`/PP-2116/`In3.Cu`/Core/`In4.Cu`/PP-2116/`In5.Cu`/Core/`In6.Cu`/PP-3313/`B.Cu`).
  3. Tightened `.kicad_pro` DRC rules to JLCPCB 8L spec (`min_hole_to_hole = 0.254 mm`, `min_hole_clearance = 0.19 mm`, `min_via_diameter = 0.35 mm`, `min_via_annular_width = 0.10 mm`).
  4. Regenerated `nerv.kicad_sch`, `vcad.kicad_sym`, `erc.rpt`, `SPEC.md`, and `STATUS.md` from `nerv.loon`; documented `LM74700` (65 V abs max) vs `SMBJ58A` (93.6 V clamp) recommending `LM5050-1-Q1` (100 V) + `BAV21` for rev B, and verified `XT90PW(2+2)`/`XT30(2+2)` polarity against `hart` and `torc`.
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
- **EN/UVLO threshold is 1.0 V** (Table 5-1), not 1.2 V. The input divider changed to 470k / 16.2k, which is 30 V on. Port ENs (3.0 V from the MCU, ~0.35 V when STOP pulls them through a BAT54) clear the threshold both ways.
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
- **Power button 10 s hard cut:** firmware only for now. A hardware push-button controller is open.
- **No OV cut-off on the input.** TVS + INA228 alert only.
- **Coverage gap:** `netcheck.py` reads literal `part`/`r`/`c` forms only. The function-generated port, CAN and LED blocks were spot-checked against the KiCad netlist by hand.

## 3D models (2026-12-17)
- **Source:** XT30PW(2+2)-M (LCSC C19268030), XT90PW(2+2)-M (C3040694) and Bel 0826-1X1T-HT-F (C3179450, sibling of our HS-F) come from LCSC/EasyEDA, downloaded with Cam's OK. The original OBJ + STEP files are in `nerv.3dshapes/easyeda/`, so the STEPs can go into the shell CAD.
- **Alignment:** `lib/obj2wrl.py` pin-aligns each model to our footprint.
  - XT30: exact (0.00 mm).
  - Bel: all pads matched to within about 1 mm.
- **XT90 land FIXED (2026-12-17), from the Amass spec sheet p.2 (安装孔尺寸示意图).** The EasyEDA model was right and our land was wrong:
  - Signal holes: D1.8 at 0.65 and 4.65 mm from the power row, on the mating-face side (was 4.65/9.40, on the rear side).
  - Hold-downs: two 1.50 × 0.60 slots, 18.90 apart, at 9.40 mm (was round D1.7 holes at 15.2).
  - Body: 20.8 × 27.6 × 10.2 mm, with the rear wall 3.0 mm behind the power row.
  - The model now pin-aligns to 0.03 mm.
  - Signal map: CAN_H on the 0.65 hole (nearer the rear), CAN_L on 4.65, the same rule as the XT30. Check it against hart's harness.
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
- Neck J15 = JST GH-10 mirroring nogn: 48V 48V GND GND CANH CANL EN ESTOP T1_P T1_N. Port 5 re-limited for it: 10 mΩ shunt, IOC 2.5 A, ISC 5 A.
- New MCU I/O: HEAD_EN on PE7 (pin 37), HEAD_ESTOP on PE9 (pin 39). Not on v0.3's GPIO list; check pin conflicts in firmware.
- OPEN:
  - CLOSED (nogn 2026-12-18): NECK_EN 3.3 V through 1 kΩ gives ~2.97 V at nogn's TPS26631 SHDN (10k/100k there). nogn fitted its split CAN terminator and strapped its PHY as T1 follower; the GH-10 order matches.
  - Whether HEAD_ESTOP should also set the hardware STOP latch. It is MCU-only now, because with no head fitted it would stop the whole body.
  - DLW43MH201XK2L pinout vs the Coilcraft 1812CAN land.
  - GH-10 is 1 A per pin, 2 pins for 48 V.
