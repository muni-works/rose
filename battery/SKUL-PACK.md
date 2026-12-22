# skul head pack: 3S1P Molicel P50B (beta, ~10 units)

> **Old pack, do not build or print.** The P28A pack (18650) replaced it on 2026-12-22. The plug opening of its case is about 4.3 mm off. The STL files named below are deleted; commit `b2c627c1` had them. See [fab/skul/DO_NOT_PRINT.md](fab/skul/DO_NOT_PRINT.md).

Requested by the skul session 2026-12-16. Cells (3S1P P50B) locked by Cam; protector BQ77915, charger BQ25713 on the NX hat
(skul's picks). Design only: nothing ordered, built or tested. Tags: [page] SOURCES.md, [est], [unverified].
Status: revision history through rev D; current board is `electronics/hart-bms-lv`, see below.
Files: `fab/skul/strips.dxf` (nickel), `fab/skul/jig.stl` (source `cad/skul-weld-jig.loon`), `fab/skul/case-base.stl`, `fab/skul/case-lid.stl`. Python generator removed under the no-Python rule; artifacts kept.

## 1. Fit: the envelope is 1–1.5 mm short in length

| axis | stack | total | envelope |
|---|---|---|---|
| y (across cells) | 3 × 21.0 cell (touching) + 0.6 heat shrink | **63.6** (64.2 at +0.2 cell tolerance [unverified]) | 66 ✓ |
| z (height) | 21.0 cell + 0.6 heat shrink | **21.6** (21.8) | 22 ✓ tight |
| x (cell axis) | 70.0 cell + 2 × 0.15 Ni + 2 × 0.15 folded lead tab + 2 × 0.3 heat-shrink end | **71.2** (71.5) | **70 ✗** |

**Ask: grow the pack bay to 72 × 66 × 22 mm** (strap slots at y ±35.3 are unaffected). There's no way to fit
nickel and insulation on 70 mm cells inside 70 mm. No holder fits either, so the cells are glued (see 6).

## 2. Cell layout and nickel

Cells flat, side by side along y (c1, c2, c3 at y = 0, 21, 42), axes along x, alternating polarity:
- end A (+x): link **N1** c1(+) → c2(−); **B+** tab on c3(+)
- end B (−x): link **N2** c2(+) → c3(−); **B−** tab on c1(−)
- nickel: 0.15 × 8 mm pure Ni, 2 links + 2 lead tabs, each with a sense tab (`fab/skul/strips.dxf`). 4 A through 0.69 mΩ per link
  is ~11 mW: pure Ni is plenty [out/design.txt].
- B+ leaves at +x, B− at −x: run the B− lead back along the 2 mm side gap (y > 63), inside the heat shrink.

## 3. Protector (BMS) — on the NX hat, not in the pack

The envelope leaves no room for a board: 2 mm in y, 0.2 mm in z, nothing in x. So:
- **BQ77915 + 2 back-to-back N-FETs + shunt on the NX hat**, at the pack input, ahead of the BQ25713. It protects the cells
  just as well if the harness is short and fixed (non-removable pack). Ship mode and wake-on-charger as skul specified.
- The pack carries only cells, nickel, NTC and leads. If Cam later wants the protector inside the pack (e.g. for UN38.3 as a
  standalone battery), the bay grows ~4 mm in x for a 66 × 8 mm end board.
- No off-the-shelf 3S module fits; at beta quantity the hat PCB carries it anyway.

## 4. Connector, wires, fuse, NTC

| item | pick | why |
|---|---|---|
| power | **XT30** (pack side female, 18 AWG silicone, ~80 mm) | ~4 A load + ≤3 A charge; XT30 is ~15–30 A class [unverified]; polarised; same family as the hart mini (LV) |
| taps + NTC | **JST-GH 6-pin**, 26 AWG: B0 (B−), B1 (N1), B2 (N2), B3 (B+), NTC, NTC | separate sense from power; locking |
| fuse | **on the hat at the XT30 input, SMD 10 A, ≥ 32 V** (e.g. Littelfuse 456-class nano [unverified part]) | above 4 A load + 3 A charge, below 18 AWG ampacity; backs up BQ77915 OCD/SCD |
| tap fusing | 0.5 A fusible link (or 0805 0.5 A fuse) on each tap at the hat | a pinched tap wire can't become a short |
| NTC | 10 kΩ B3950 bead, kapton-taped to the **middle cell (c2) at mid-length on top**, the hottest spot | wired to BQ77915 TS; BQ25713 TS if the hat routes it |

## 5. Insulation

- Keep every cell's factory wrap intact; reject any cell with a nicked wrap.
- Fishpaper ring (adhesive, 21 mm OD) on all 3 **+** ends, under the nickel.
- 0.1 mm kapton strip between cells along the contact lines (adjacent cans differ by up to 8.4 V).
- Fishpaper sheet 0.3 mm under the pack (dock side, over the 3 mm floor and its pogo hardware) and over the + end tabs.
- Outer: 0.3 mm PVC heat shrink (flat width ~ 95 mm [est]) over everything, leads out at one end.
- Strap: put a 1 mm foam pad between the strap and the heat shrink. The strap must not cross a weld.

## 6. Assembly steps (hand build, per pack)

1. Measure each cell: OCV and 1 kHz ACIR. Match 3 within 10 mV / 0.5 mΩ. Charge or discharge to ~3.7 V.
2. Fishpaper rings on the + ends. Kapton strips on the contact lines.
3. Place cells in the jig (`fab/skul/jig.stl`, 63.4 mm channel) with alternating polarity per 2. Bond with 2 thin lines of
   silicone RTV or cyanoacrylate gel (not hot glue on the cans). Let it cure in the jig.
4. Spot-weld N1 and the B+ tab on end A, then N2 and the B− tab on end B: 2–4 welds per cell, test welds on a scrap can first.
   **Never solder to a cell.**
5. Solder the leads to the nickel tabs, away from the cell: 18 AWG on B+/B−, 26 AWG taps on the sense tabs. Strain-relieve with kapton.
6. NTC on c2, kapton over it.
7. Check: every node voltage in order (B1 ≈ 1 cell, B2 ≈ 2, B3 ≈ 3); no continuity from any tab to the can of another cell.
8. Fishpaper bottom sheet, heat shrink (slow heat, no hot spots on welds), crimp XT30 + JST-GH, label (serial, 3S1P P50B,
   10.8 V, 54 Wh nameplate, date, and **"Store at 60 %, recharge every 6 months, within a month if empty"**).
9. First power-up on the hat through a current-limited supply. Then the BQ77915 trips: OV, UV, OCD, short (into a load),
   ship mode + wake.

## 7. BOM per pack (beta)

| item | qty | $ each | tag |
|---|---|---|---|
| Molicel P50B | 3 | 8.00 | [unverified street; page-read 21700 price ceiling $15.95, P45B] |
| Ni strip 0.15 × 8, ~120 mm | 1 | 0.50 | [est] |
| XT30 pair | 1 | 1.00 | [est] |
| JST-GH 6-pin pigtail | 1 | 1.50 | [est] |
| 18 AWG silicone, 26 AWG | lot | 0.50 | [est] |
| NTC 10k B3950 | 1 | 0.30 | [est] |
| fishpaper rings + sheet, kapton | lot | 0.40 | [est] |
| PVC heat shrink | 1 | 0.50 | [est] |
| **pack total** | | **~$29** | |
| on the hat: BQ77915, 2 N-FET, shunt, fuse, tap fuses | 1 set | ~5.00 | [est; ti.com price behind login] |

Bench tools for the beta: capacitive or DC spot welder (~$100–300 [unverified]), ACIR meter (~$30 [unverified]), current-limited
supply, the jig print.

## 8. Hand-build for ~10? Yes

- About 30–40 min a pack once the jig and welder are dialled in [est], so 10 packs is about a day plus cell matching.
- Risks: weld quality (pull-test a coupon every session); heat shrink over welds; the length (fix the bay to 72 mm first).
- Buy ~36 cells to match 30 [est].
- Shipping betas: a 54 Wh 3S1P battery is under 100 Wh, so the 173.185(c) small-battery rules apply. Packs without UN38.3 may
  only ship under the low-production / prototype provisions (173.185(e)) [unverified: read before mailing any beta].
  Handing betas over in person avoids this. USPS needs UN38.3 [unverified].

## Needs from skul / Cam
- Bay x from 70 → **72 mm** (or accept a 1 mm squeeze on the heat-shrink ends; not recommended).
- Protector on the hat (3), and the hat's XT30 + JST-GH footprints, the fuse and the tap fuses.
- Who welds: a beta-bench spot welder is a purchase (Cam's go).

## Rev B: smart pack (Cam, 2026-12-17)

The charger and protection move off the head board (nogn replaces the nx-hat) and into the pack.

**Inside the pack:**
- BQ25713 buck-boost charger: 5–20 V in, 2 A input limit, charges to 12.45 V (4.15 V/cell).
- BQ40Z50-class SBS gauge and protector, plus a second-level backup protector: BQ77915 or the gauge's own second level.
- Charge/discharge FETs, a sense resistor, a 10 A fuse, and an NTC on the middle cell.
- Ship mode: entered by an SMBus command or the pack's own button. Wake: the button, or voltage on the charge input.
- **Storage:** half charged and switched off (hold the button 3 s), charge every 6 months. A pack that switched itself off empty: charge within a month, or a cell may go below 2.0 V and the pack is finished. Calculated; see `electronics/hart-bms-lv/DESIGN.md`.

**Interface to nogn:**
- XT30PW 2+2: VBAT (protected, 9–12.6 V, ≤5 A), GND, SDA, SCL.
- SMBus at 0x0B, 3.3 V open-drain, using nogn's pull-ups.
- JST-PH 2-pin: PACK_CHG, GND. The 2 A polyfuse sits at PH's rated limit.
- No wake or present pin.

**Open:**
- The PCB is about 66×20 mm. The bay grows to 94×66×22 with the board on the end (preferred) or 72×66×26 with it over the cells. skul has to confirm.
- The rev A hat parts (BQ77915, FETs, shunt) move here.
- BOM: about $15 more per pack [est].

## Rev C: one connector (Cam, 2026-12-17)

nogn has no edge room left for a JST-PH charge lead, so everything goes through the single XT30PW 2+2. We picked **option C**: separate output and charge pins.

| XT30PW pin | use |
|---|---|
| 1 | VBAT out: protected, 9–12.6 V, ≤5 A |
| 2 | GND |
| S1 | PACK_CHG in: 5–20 V, ≤2 A, nogn polyfuse. Signal-pin rating ~3 A per nogn [unverified] |
| S2 | HDQ: single-wire gauge bus, 3.3 V, 10k pull-up on nogn |

**Gauge:** BQ40Z50 → BQ34Z100-G1, which speaks HDQ. The BQ40Z50 has no single-wire mode, so it can't sit on one pin. With the BQ40Z50 gone, the BQ77915 becomes the primary protector and drives the FETs. The BQ25713 charger is unchanged, fed from S1.

**Address:** none. HDQ is a point-to-point bus, so the earlier 0x0B no longer applies.

**Wake:** voltage on S1, or the button.

**Rejected:**
- **A, one bidirectional port:** the pack would run as a power bank. Its OTG output would feed nogn, and nogn would have to reverse current back into the same port to charge. That means arbitration on both sides, plus the risk of driving 20 V into a 12 V rail.
- **B:** moves the problem rather than solving it.

## Rev C bay (skul, 2026-12-18, rose claude/desk-head 6bd4ca2)

**Bay:** 72×66×26, option (b), with the board laid over the cells. Option (a) at 94 mm long doesn't fit between the back wall and the display.

**Lead:** one XT30PW lead to nogn J12. The lead exits at the pack's bottom (−z) end.

**Board:**
- about 66×20 mm, 1.6 mm thick, with the components on top facing away from the cells
- a fishpaper sheet and 1 mm foam pad between the board and the cells
- keeps the 4 mm of headroom

**Heat:**
- The BQ25713 dissipates about 1–1.5 W at 2 A in [est]. Put the charger and inductor at the end of the board away from the NTC cell.
- Keep the NTC on the middle cell.
- Derate charge to 1 A if the NTC reads over 45 °C.

## Rev D: schematic pre-check (hart, 2026-12-19) — blocker before drawing

Datasheets read for the three rev C parts (TI BQ77915 SLUSCU0L, BQ25713 SLUSD83C, BQ34Z100-G1 SLUSBZ5D; full PDFs pulled from ti.com 2026-12-19). Nothing drawn yet.

### Blocker: the BQ25713 needs an I²C host, and the pack has none

- BQ25713 is an I²C-programmed charger. `ChargeCurrent()` resets to zero at power-up and again on any watchdog timeout (default 175 s), so with no host it never charges [datasheet §9.3.10.1, REG0x03/02].
- Rev C's only pack interface is HDQ from the BQ34Z100-G1. Nothing in the pack can write BQ25713 registers.
- BQ25713 is also an NVDC power-path charger (VSYS, BATDRV, 4 external FETs, ACP/ACN input sense, COMP1/COMP2 network). Rev C wants a plain charger into the cells and a separate protected VBAT out. Most of the power path would go unused.

Options (Cam's call):

| | option | adds | cost |
|---|---|---|---|
| A | **BQ24610 stand-alone buck charger** (3S, resistor-set 4.15 V/cell = 12.45 V, no host) | 24-pin QFN, 2 FETs, inductor, thermistor, 5–28 V in [BQ24610 datasheet SLUS892D] | **Input must exceed pack voltage by headroom: ~14 V min, so PACK_CHG becomes 15–20 V, not 5–20 V.** Works because nogn's PD sink asks for 20 V (CORTEX.md); a 5 V USB source would not charge |
| B | Small MCU on the pack that programs BQ25713 and bridges to HDQ | MCU + firmware in the pack | keeps 5–20 V in; most parts; firmware to certify |
| C | Jump to hart-bms-lv now (BQ76952 + RP2350 + BQ25713, BMS.md §2) | the planned end state | delays the beta; needs the lv board spin |

**Decision (Cam, 2026-12-19): C.** The head pack rev C board becomes hart-bms-lv (BQ76952 + RP2350 + BQ25713 block); the BQ77915 + BQ34Z100 + BQ25713-without-host path is dropped, so the BQ77915/BQ34Z100 notes below are reference only. Original recommendation, not taken: A for the ~10 beta packs. Same cells and connector. B and C stay as the later path through hart-bms-lv. Needs skul or nogn to confirm PACK_CHG is always a 20 V PD contract.

### Other facts the schematic will use

- **BQ77915 is TSSOP-24, not 20.** Pins: VDD 1, AVDD 2, VC5..VC0 3–8, VSS 9, SRP 10, SRN 11, DSG 12, CHG 13, LD 14, LPWR 15, CBI 16, OCDP 17, TS 18, VTB 19, CCFG 20, CBO 21, PRES 22, CTRC 23, CTRD 24.
- **Variant: BQ7791500PWR.** OV 4200 mV / 1 s / 200 mV hyst; UV 2900 mV / 1 s; open-wire 100 nA; OTC 45 °C, OTD 65 °C, UTC 0 °C, UTD −10 °C; balancing starts at 3.8 V; load removal recovery [Table 6-1/6-2]. Fits P50B. The pack charges to 4.15 V (rev B), under the 4.20 V OV.
- **3S config:** CCFG to VSS = 3 cells. Short unused VC5 and VC4 to the highest used cell input VC3. Cells on VC0–VC3.
- **Current trips at RSNS = 5 mΩ [reading of Table 6-1 columns, confirm before ordering]:** OCD1 60 mV = 12 A / 180 ms; OCD2 180 mV = 36 A / 60 ms; SCD 120 mV = 24 A / 0.96 ms; OCC 60 mV = 12 A. The 10 A fuse sits under the OCD1 trip. Load: 4 A plus 2 A charge.
- **Reference values (datasheet §8.3):** RVDD 1 kΩ, CVDD 1 µF, RIN 33 Ω + CIN 1 µF with internal balancing, RDSG 4.5 kΩ, RCHG 1 kΩ, RGS 1 MΩ gate-source each, RLD 470 kΩ, RTS 10 kΩ 103AT, RTS_PU 10 kΩ to VTB. Low-side FETs in the PACK− leg, RSNS next to B−, LD through RLD to PACK−.
- **Hibernate wake:** PRES floating = hibernate (4.5 s). Drive PRES high through a resistor from PACK+ or the charge input to wake (10 ms). That fits "wake on S1 voltage or the button". Hibernate is 2 µA, but all protection is off in it.
- **BQ34Z100-G1 (TSSOP-14):** P2 1, VEN 2, P1 3, BAT 4, CE 5, REGIN 6, REG25 7, VSS 8, SRP 9, SRN 10, P6/TS 11, P5/HDQ 12, P4/SCL 13, P3/SDA 14. REGIN and BAT are limited to 5.5 V, so the pack needs a 3.3 V LDO from VBAT for REGIN, and a resistor divider (switched by VEN) from the 3S stack to BAT. HDQ is open-drain to 5.5 V, so nogn's 3.3 V 10 k pull-up works.
- **Gauge sense:** the gauge can share the 5 mΩ RSNS with the BQ77915; at 5 mΩ ±125 mV covers 25 A.
