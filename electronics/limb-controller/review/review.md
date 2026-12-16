# nerv · limb-controller v0.2 · electrical and manufacturing review

**Release decision: HOLD. Do not fabricate, populate or power.** v0.2 is routed and passes KiCad
DRC with zero opens. That proves the copper matches its own netlist, nothing more. Eleven Stop
gates below are open. Several are circuit errors, not missing tests: the overcurrent trip sits near
200 A where 45 A was intended, there is no inrush control, the 48 V pours rely on 0.15 mm links,
and the TVS clamp exceeds the hot-swap controller's absolute maximum.

Review date 2026-12-16. Files reviewed are pinned by `checksums.sha256` (rose `main` @ 22962da,
limb-controller last touched e006953). Reviewer tools: KiCad 9.0.3 `kicad-cli` and its bundled
pcbnew Python. Nothing was simulated, quoted, ordered or built.

## 1. What is routed, and whether it rebuilds

| item | state |
|---|---|
| source of truth | `arm_controller.loon` (595 lines, 142 nets) → vcad → `arm_controller.kicad_sch` (generator "vcad", format 20250114) |
| board | `arm_controller.kicad_pcb`, KiCad 9 format 20241229, **6 layers** (F / In1 GND / In2 / In3 +3V3 / In4 / B), 150.1 × 46.1 mm, 1.6 mm, 1 oz on every layer |
| copper | 1,829 segments (1,744 at 0.15 mm, 85 at 0.50 mm), 914 through vias at 0.45/0.25 mm, 220 footprints, all on the top side |
| pours | F.Cu: VIN 763 mm² (7 islands), VBUS 457 mm² (14), VBUS_SW 88 mm² (3), BRK_R 127 mm², VAUX48 72 mm², GND flood (49). In1 GND and In3 +3V3 solid. B.Cu GND (27). 0.20 mm pour clearance |
| hand work | v0.2 widened to 150 × 46 mm; SPI_MOSI and IMU_INT closed by `astar_fix.py`/`pin_swap.py`; `manual_fixes.py`, `close_unconnected.py`, `drop_dangling.py` edit the routed board |
| last committed route.log | "Found 4 violations / Found 6 unconnected items", **older than** the committed `drc.rpt` (3 / 0). The final board state came from steps after that log |

**Reproducibility: not reproducible today (open, see R below).**
- `build.sh` and `route.sh` call a `vcad` binary with no pinned revision. None is installed on this
  machine, and the repo records no SHA. torc pins vcad `a5205cb` and checks 12 hashes.
- The route takes about 30 minutes and is not deterministic. Afterwards, five Python passes and
  hand fixes edit the board. So a re-run regenerates a different board.
- What is reproducible: `review/check.sh`. It verifies the hashes, then reruns every check in this
  review on a scratch copy with KiCad 9.0.3. Re-running it on 2026-12-16 gave identical counts.
- `netcheck.py` passes: 666 pins, 142 loon nets → 193 KiCad nets (the 51 extra are
  `unconnected-*` single-pin nets). That proves loon → schematic. Board ↔ schematic is the parity
  check below.

**Closes R:** record the vcad SHA that produced v0.2 (or the next revision) in `build.sh`. Make
`route.sh` replay the hand fixes. Commit the hashes of the routed outputs, as torc does.

## 2. KiCad DRC, ERC and parity, no exclusions

Run from a copy with the project library tables:

```sh
kicad-cli pcb drc --schematic-parity --all-track-errors -o drc.rpt arm_controller.kicad_pcb
kicad-cli sch erc -o erc.rpt arm_controller.kicad_sch
```

The project has `drc_exclusions: []` and no ERC exclusions. Rule severities are KiCad defaults.
A strict rerun with every `ignore` rule promoted to error added only two `footprint_type_mismatch`
items (U3 and U19: thermal-via footprints typed through-hole).

| check | result |
|---|---|
| DRC violations | **3**, all `silk_over_copper` warnings on ART1 (B.Silkscreen art at 60.4/62.6, 30.8 and the finish legend at 104.0, 32.6) |
| unconnected pads | **0** |
| parity "Footprint errors" | **84**, none functional (below) |
| ERC | **0 errors, 216 warnings** |

[drc.rpt](drc.rpt) · [erc.rpt](erc.rpt)

Parity breakdown:
- 51 `net_conflict`. Every one is "Pad missing net given by schematic (unconnected-…)": a no-connect
  pin named by the schematic but left with no net on the board. Zero conflicts between named nets.
- 11 `missing_footprint`: PF1–PF12, virtual PWR_FLAGs.
- 17 `extra_footprint`: LBB_J* connector labels, EGG1, ART1, RING1. Art, not circuit.
- 5 `footprint_symbol_mismatch`: H1–H4 and J4, where the exclude-from-BOM flag differs. Settle this
  in the source before BOM export.

ERC breakdown:
- 214 `lib_symbol_issues`: the project has no `sym-lib-table` for the embedded `vcad` library.
  Cosmetic, but add the table so ERC output is readable.
- U18 pin 29 `no_connect_connected`. The MCP251863 exposed pad is "NC" in DS20006624B Table 1-1
  p.5, and the schematic ties it to GND. Acceptable. Confirm with Microchip's land pattern.
- U16 pin 2 `pin_to_pin`. ISM330DHCX SDx tied to GND, which DS13012 Rev 7 Table 1 p.9 allows for
  unused aux pins ("connect to Vdd_IO or GND"). Real but intended.

The committed `drc.rpt` (2026-10-14) was run **without** `--schematic-parity`, so it never saw these 84.

**High-current connectivity test (torc method).** On a copy, every track narrower than 0.70 mm on
VIN, VBUS_SW, VBUS, BRK_R and GND was deleted (122 tracks), the zones were refilled and DRC rerun:
**17 opens.**
- 8 on VBUS: F.Cu pour fragments, and the B.Cu polygon to J5 pin 1 (the RS04 bus outlet).
- 5 on VIN, between pour fragments.
- 3 on VBUS_SW. 2 of these are the intended U1/U4 sense taps, 1 is a pour fragment.
- 1 on GND.

So parts of the 40 A path run through **0.15 mm** traces. At 1 oz that carries well under 1 A
(IPC-2221). This is gate S3.

## 3. Pin and interface review

Every claim cites the datasheet's printed page. Values marked ≈ are read off graphs.

**U1 LM5060 hot-swap** ([SNVS628H](https://www.ti.com/lit/ds/symlink/lm5060.pdf))
- Pin map in the loon matches p.3: 1 SENSE, 2 VIN, 3 OVP, 4 UVLO, 5 EN, 6 GND, 7 TIMER, 8 nPGD,
  9 OUT, 10 GATE.
- Abs max VIN/SENSE/OUT 75 V, GATE 79 V (p.4 §6.1). The p.5 footnote limits 75 V to disabled or
  momentary surge. Recommended VIN 5.5–65 V (p.4 §6.3).
- **Overcurrent.** VDS threshold = R1 × I_SENSE − V_OFFSET (Eq.1 p.19). I_SENSE is 16 µA typ,
  13.6–18.0 µA (p.5).
  - With R1 = 20 kΩ that gives 0.32 V typ, 0.265–0.367 V.
  - Divided by Q1 RDS(on): 1.5 mΩ max at 25 °C gives ≈213 A. ≈2.75 mΩ max at 150 °C gives ≈116 A.
  - DESIGN.md says 45 A. **Wrong by 2.5–5×.**
- The LM5060 has **no active current or power limit**. It only turns off on a VDS fault after the
  TIMER delay (p.16 §8.1.5). The DESIGN.md line "trips on overcurrent with a power limit" describes
  the LM5069, not this part.
- TIMER (C2 = 100 nF):
  - Start-up: 2 V × C / 6 µA = 33 ms (p.20–21).
  - Overcurrent: 2 V × C / 11 µA = 18 ms.
  - After a fault it latches off. Restart needs EN, VIN or UVLO toggled (p.16 §8.1.6).
- UVLO, R3/R4 220k/10k: 1.6 V threshold (p.6) plus the 5.5 µA bias (Eq.9–10 p.22).
  1.6 × 23 + 5.5 µA × 220k ≈ **38.0 V on**, 180 mV hysteresis at the pin (≈4 V at VIN).
- OVP, R5/R6 330k/10k: 2.0 V (1.88–2.12 V, p.6) × 34 = **68 V** (63.9–72.1 V). Non-latching,
  80 mA gate pull-down (p.22).
- EN: 2.00 V rising, 0.80 V falling, 6 µA pull-down (p.6). The DESIGN.md assumptions match.
- GATE: 24 µA source (17–31 µA), VIN + 12 V (p.6). **No GATE-to-GND capacitor is fitted.**
  The datasheet's inrush method is an external gate capacitor (p.19 §8.2.1.2.2, Fig 28 p.20).
  See S2.

**Q1/Q2 IPT015N10N5** ([Infineon Rev 2.4](https://www.infineon.com/dgdl/Infineon-IPT015N10N5-DataSheet-v02_04-EN.pdf))
- Pin 1 gate, pins 2–8 source, tab drain (p.1). The KiCad symbol maps 1 G / 2 S / 3 D onto
  PG-HSOF-8-1. Confirm in the footprint that every source pad carries the net.
- Ratings: 100 V. RDS(on) 1.5 mΩ max at 10 V (p.4 Table 4). Crss 80 pF typ and Ciss 12 nF at 50 V
  (p.4 Tables 5–6). Rth(j-c) 0.4 K/W max (p.3).
- SOA at 50 V (p.6 Diagram 3): ≈1 A for 10 ms, so a hard short at the output during the 18 ms
  timer exceeds Q1's SOA by about two orders of magnitude.

**Brake chopper** (U5 TLV7031, U6 UCC27511A, Q2, D4, J3)
- TLV7031 DBV: 1 OUT, 2 V−, 3 IN+, 4 IN−, 5 V+, push-pull ([SLVSE13J](https://www.ti.com/lit/ds/symlink/tlv7031.pdf)
  p.3 Table 4-1). The loon matches.
- Thresholds recomputed from R16/R17/R20 and the 1.65 V reference: **57.04 V on, 55.54 V off.**
  This matches DESIGN.md.
- UCC27511A DBV is **1 VDD, 2 OUTH, 3 OUTL, 4 GND, 5 IN−, 6 IN+** ([SLUSD95A](https://www.ti.com/lit/ds/symlink/ucc27511a.pdf)
  p.3). The loon ties 4 and 5 to GND, which is correct for this map: IN− is held low, so the driver
  is non-inverting.
  - VIH 2.4 V max (p.5), so it accepts 3.3 V logic through the BAT54 OR (D2/D3).
  - UVLO 4.2 V (p.5).
- D4 STPS10H100**SFY** is a **PSMC (TO-277A)** part, not SMC ([DS12906 Rev 1](https://www.st.com/resource/en/datasheet/stps10h100-y.pdf)
  p.1, p.5 §2.1). The `D_SMC` footprint is wrong. Change the land pattern, or pick an SMC MPN.
- Brake power depends on +3V3 (comparator, reference) and +12V (driver). Both are fed from VIN
  ahead of Q1, and Q1's body diode feeds VIN from a back-driven bus, so regen keeps the logic alive.
  A dead AP2112 or a shorted +3V3, though, disables the brake. See S1.

**U3 TPS3430 watchdog** ([SBVS366A](https://www.ti.com/lit/ds/symlink/tps3430.pdf))
- Pins (p.3): 1 VDD1, 2 CWD, 3 SET0, 4 CRST, 5 GND, 6 SET1, 7 WDI, 8 WDO, 9 NC, 10 VDD2,
  pad = GND. The loon matches; pin 9 is left open as required.
- SET0 = SET1 = GND selects a 1:8 window (p.18 Table 8-5). With CWD = 10 nF:
  - Upper limit t_WDU = **750 / 829 / 908 ms** (Eq.4, Table 8-4 p.18).
  - Lower limit t_WDL ≈ 94–114 ms.
  - CRST = 10 nF gives t_RST 29–37 ms (Table 8-2 p.17).
- DESIGN.md says "a hung loop takes motor power away within 200 ms". **It is ≈0.94–1.10 s:**
  t_WDU plus the 188 ms EN hold.
- A loop that kicks every 1 kHz tick kicks **inside the closed window** and causes a fault. The
  firmware must kick at 115–750 ms intervals, gated by loop health. See S5.
- SET0 high, SET1 low disables the watchdog (p.12). Both are hard-tied to GND, so firmware cannot
  disable it. Good.

**U2 SN74LVC1G11** ([SCES487J](https://www.ti.com/lit/ds/symlink/sn74lvc1g11.pdf) p.3)
- Pins 1 A, 2 GND, 3 B, 4 Y, 5 VCC, 6 C. The loon puts ESTOP1, WD_OK and MCU_EN on A/B/C, Y on
  EN_AND. Matches.
- R39 holds MCU_EN low, so firmware can drop the enable but cannot force it.

**Logic rails**
- LM5164 ([SNVSAU4D](https://www.ti.com/lit/ds/symlink/lm5164.pdf)): pins p.3 match. VIN 6–100 V (p.4).
  - VREF 1.2 V (p.5), so R29/R30 100k/11k gives 12.11 V.
  - RON 150k gives 200 kHz (Eq.1 p.10).
  - EN on at 1.5 V (p.5), so R26/R27 gives ≈16.5 V on.
  - 1 A rated.
- TPS54302 ([SLVSDG6C](https://www.ti.com/lit/ds/symlink/tps54302.pdf)): pins p.3 match. VIN 4.5–28 V,
  3 A. VFB 0.596 V (p.5), so R33/R34 gives 5.08 V.
- AP2112K-3.3 ([DS39724 Rev 2-2](https://www.diodes.com/assets/Datasheets/AP2112.pdf)): pins p.2 match.
  600 mA (p.8).
- **3.3 V budget:**
  - H723 at 550 MHz with all peripherals: 215 mA typ, **360 mA max at 85 °C** (DS13313 Table 20 p.98).
  - Plus LAN8742A, IMU, ADC, MCP251863 VDD, LEDs and pull-ups.
  - That puts the worst case near the AP2112's 600 mA. Dissipation (5.08 − 3.3) × ~0.45 A ≈ 0.8 W
    in a SOT-23-5 is not survivable without copper analysis.
- **12 V budget:**
  - DRV8871 at its 0.78 A trip (SLVSCY9B Eq.1 p.9).
  - Plus the 5 V buck input: 3 × MCP2562FD at 70 mA dominant, MCP251863 at 70 mA, and the AP2112 load.
  - Together this exceeds the LM5164's 1 A. DESIGN.md's own open item is confirmed. See S9.

**U10 STM32H723VGT6** ([DS13313 Rev 5](https://www.st.com/resource/en/datasheet/stm32h723vg.pdf), Table 7 pp.57–72, Table 8 pp.73–85)

| function | pin → port | AF | ok |
|---|---|---|---|
| CAN A | 81/82 PD0/PD1 | FDCAN1 AF9 | yes |
| CAN B | 91/92 PB5/PB6 | FDCAN2 AF9 | yes |
| CAN uplink | 59/60 PD12/PD13 | FDCAN3 **AF5** | yes; DESIGN.md asked for this check |
| I2C (INA228) | 95/96 PB8/PB9 | I2C1 AF4 | yes |
| SPI1 | 29 PA5, 30 PA6, 88 PD7 | AF5 | yes |
| RMII | 16 PC1 MDC, 23 PA1 REF_CLK, 24 PA2 MDIO, 31 PA7 CRS_DV, 32/33 PC4/PC5, 47 PB11 TX_EN, 51/52 PB12/PB13 | AF11 | yes |
| USB | 70/71 PA11/PA12 | OTG_HS embedded FS PHY | yes |
| SWD | 72 PA13, 76 PA14, 89 PB3 SWO | AF0 | yes |
| brushed motor | 67/68 PA8/PA9 | TIM1_CH1/CH2 AF1 | yes |
| NTCs, board ID | 22 PA0, 25 PA3, 15 PC0 | ADC | yes |
| e-stop, WD, misc | 1–5 PE2–PE6, 7 PC13 (IMU_INT, EXTI13) | GPIO | yes |

- Power pins: VBAT 6, VSS 10/26/49/74/99, VDD 11/27/50/75/100, VSSA 19, VREF+ 20, VDDA 21,
  VCAP 48/73.
  - The loon ties VBAT to +3V3 and VREF+ to VDDA (via FB1). Fine.
  - LQFP100 has no VDD33USB pin.
- VCAP: 2.2 µF per pin, ESR < 100 mΩ (Table 14 p.92). C26/C27 are 2.2 µF in **0402**
  (GRM155R61A225KE95D). Check DC bias at ~1.2 V and the ESR. They are probably fine; 0603 is safer.
- **USB has no VBUS sense.** J12 VBUS reaches only U14 pin 5. A self-powered device must not drive
  its D+ pull-up while the host's VBUS is absent. See S8.

**CAN** (MCP2562FD, [DS20005284A](https://ww1.microchip.com/downloads/en/DeviceDoc/20005284A.pdf))
- Pins p.4 match. VDD 4.5–5.5 V on +5V, VIO 1.8–5.5 V on +3V3 (p.9). STBY low = normal (p.3),
  with R41/R45/R49 pull-downs.
- Bus pins: **±58 V DC abs max** (p.8). J9 (XT30 2+2) carries VBUS beside CANB_L/H, and VBUS sits
  at up to 57.7 V with the brake engaged and 60 V at the motor's fault point. A miswire or pin short
  puts the transceiver at or past its limit, and the PESD2CAN (a 24 V-class part, datasheet not
  retrieved) conducts into the 48 V rail. See S7.
- **Bus A on lymb pro:** J1, 2× J2 and J4 are four RS04s on one bus. DESIGN.md's own figure is
  3 motors per bus at 1 Mbit/s for 1.1 kHz, so pro breaks the 1 kHz budget. J5 is a single XT30
  feeding four RS04s through a harness split.
- MCP251863 ([DS20006624B](https://ww1.microchip.com/downloads/aemDocuments/documents/APID/ProductDocuments/DataSheets/MCP251863-External-CAN-FD-Controller-with-Integrated-Transceiver-DS20006624.pdf)
  Table 1-1 p.5): TXCAN 28 → R77 → TXD 20, and RXD 11 = RXCAN 1, as Fig.1-2 p.6 requires.
  VCC +5V, VDD/VIO +3V3. Correct.

**Ethernet** (LAN8742A, DS00001989A Table 2-8 p.14)
- R57 pulls nINTSEL (pin 2) low, selecting REF_CLK-out mode, so 50 MHz from the 25 MHz crystal
  comes out of pin 14 to PA1 (Table 3-6 p.32).
- MODE straps are pulled high (all capable). PHYAD0 pulled down, so address 0.
- VDDCR has 1 µF ∥ 470 pF and RBIAS 12.1k (p.12–13). Correct.

**Sensors and the brushed driver**
- ISM330DHCX pins match DS13012 Table 1 p.9.
- ADS1220 ([SBAS501D](https://www.ti.com/lit/ds/symlink/ads1220.pdf) Table 5-1 p.4):
  - AVDD is pin 12 and pin 9 is REFP0. The loon puts AVDD_LC on both, with REFN0 (8) on GND.
    That is a valid ratiometric reference, not an error.
  - The ADS1220 is SPI **mode 1 only**, while the MCP251863 and IMU take mode 0/3. Firmware must
    switch modes per transaction.
- DRV8871 pins match SLVSCY9B p.3. VM 6.5–45 V. 82k sets 0.78 A (0.72–0.84 A).

**USB-C** (GCT USB4105-GF-A, drawing Rev B)
- USB 2.0, 16 contacts plus 4 shell tabs, 48 V DC. R53/R54 are 5.1k Rd. USBLC6-2SC6 pins match
  DS4260 Rev 7 p.1.
- J12 shell (S1) and GND go straight to the board ground, which is the 48 V motor return. See S6.

## 4. Stop gates

| # | gate | status | evidence | what closes it |
|---|---|---|---|---|
| S1 | **Regen energy, twin-RS04 shoulder** | **OPEN** | See S1 notes below the table | See S1 notes below the table |
| S2 | **Inrush** | **OPEN** | No GATE–GND capacitor. Q1 runs as a source follower, so output slew ≈ I_GATE / C_rss = 24 µA / 80 pF ≈ 300 V/ms (LM5060 p.6, IPT015 p.4). Into C7 (220 µF) that is ≈66 A, before the RS04 input capacitance on J5/J9/J17. The 33 ms start-up timer covers it, so Q1 sees VDS ≈ 48 V at tens of amps. Well outside SOA (≈1 A at 10 ms, p.6). DESIGN.md's "limits inrush by limiting the rise rate" has no component behind it | Add C_GATE + series R per LM5060 §8.2.1.2.2 (p.19–20). Size dV/dt for (C7 + worst-case motor input C, measured) at ≤5 A, with Q1 SOA checked at the start-up timer length. Resize C2. Measure the RS04 input capacitance |
| S3 | **48 V copper** | **OPEN** | Section 2 strip test: 17 opens. The VIN, VBUS and VBUS_SW fragments and the J5 bus-A outlet depend on 0.15 mm traces. Stackup is **1 oz** outer, where DESIGN.md says 2 oz. 40 A peak / 10 A continuous budget | Make VIN, VBUS_SW, VBUS, BRK_R and the GND return continuous pours or wide traces on ≥2 layers. Rerun the strip test to zero opens. Compute IPC-2152 temperature rise at 10 A continuous and at the peak profile. Choose 2 oz outer, or say why not |
| S4 | **Overcurrent / short circuit** | **OPEN** | VDS trip ≈116–213 A, not 45 A (LM5060 Eq.1 p.19, p.5; IPT015 p.4, p.8). No active limit (p.16). The 18 ms fault timer at 50 V exceeds Q1 SOA (p.6). F1 protects only the aux output | Choose a part with a real current or power limit (LM5069/LM5066-class, as DESIGN.md first intended) or a sense resistor with fast trip. Prove Q1 SOA for the worst short at max VIN. Define the input fuse (DESIGN.md names "ATM 50 A inline" in the cable, which is not on the board) |
| S5 | **E-stop and watchdog independence** | **OPEN** | See S5 notes below the table | See S5 notes below the table |
| S6 | **USB ground backfeed** | **OPEN** | J12 GND/shell go straight to the 48 V return; there is no isolation. If the XT60 negative opens or rises (connector, fuse, cable drop at 40 A), motor return current can flow through the USB ground to the host and its earth. USB4105 GND is rated 6.25 A total (drawing). A host on mains with an earthed PSU forms a ground loop through motor return currents | Decide: an isolated USB (e.g. ISOUSB211-class plus an isolated supply), or a documented rule (USB only with the XT60 connected, CAN/UDP for operation) plus a PTC/fuse in the USB ground path and a test that opens the XT60 negative with USB attached |
| S7 | **Transients** | **OPEN** | See S7 notes below the table | See S7 notes below the table |
| S8 | **USB VBUS sense** | **OPEN** | USB_VBUS goes nowhere but the ESD clamp. The device pulls D+ up on an unpowered host. Not a safety gate, but a USB-compliance and backfeed one | Divider from USB_VBUS to a 5 V-tolerant GPIO (or the OTG VBUS sense pin), and firmware gating of the pull-up |
| S9 | **Logic power budget and thermal** | **OPEN** | AP2112 at ~0.45–0.6 A worst case drops ~0.8 W in a SOT-23-5. The LM5164 1 A is shared by the DRV8871 (0.78 A trip) and the 5 V rail (CAN dominant 4 × 70 mA, AP2112 input) | A worst-case budget table per rail at 85 °C. A larger 3.3 V regulator (buck, or a 1 A LDO in a thermal package) and a ≥2 A 12 V buck, or drop the DRV8871 from +12V |
| S10 | **BOM and footprints match** | **OPEN** | D4 MPN is PSMC on an SMC footprint. BAT54,215 (SOT-23) on SOD-123 footprints (D2/D3/D10). The J9 XT30PB(2+2) footprint is a hand-drawn `art:` placeholder (DESIGN.md). The H1–H4/J4 BOM flags differ. F1 needs an MPN check. C26/C27 VCAP 0402 | Released land patterns for J9, D4, Q1/Q2 (paste windows on HSOF-8), J12. Parity clean of flag mismatches. Every placement priced |
| S11 | **Reproducible build** | **OPEN** | Section 1. Unpinned vcad, a non-deterministic router, hand passes | Pin vcad, script the hand fixes, hash the outputs, as torc does |

**S1 notes: regen energy, twin-RS04 shoulder.** Evidence:
- **Brake capacity.** The chopper engages at 57.0 V. 3.3 Ω then sinks 17.3 A (987 W). Holding VBUS
  under the RS04's 60 V overvoltage fault (RS04 manual p.31; max 60 V p.13) allows at most
  18.2 A ≈ **1.09 kW** of regen for the whole limb.
- **What the bus capacitance adds.** C7 + C8 hold only 0.04 J between 57 and 60 V. The
  bench-supply path cannot absorb anything, and Q1's body diode just carries the energy to VIN.
- **Twin-shoulder demand.** The twin J2 at 2 × 120 N·m peak (manual p.10) reaches 1.09 kW of
  mechanical power at only 4.5 rad/s. MIT mode commands up to 15 rad/s (p.43), so a hard
  deceleration from speed exceeds the brake by 2–4×, before copper loss is subtracted.
  - Phase resistance is not published, so net electrical regen is unknown.
- **Energy, by contrast, is small.** Pro arm KE is ≈27 J at 4.5 rad/s (J ≈ 2.7 kg·m², estimated).
  A full gravity drop is ≈100 J. The resistor's 200 W rating is not the binding limit; the
  chopper's power is.
- **RobStride's own discharge module** recommends 3 Ω/500 W to 10 Ω/200 W and turns on at
  64 ± 0.5 V, which is above the RS04 60 V fault (module manual p.2).
- DESIGN.md text still says "10 Ω / 100 W" in one place and 3.3 Ω / 200 W in another.
- The sim (sim/) modelled only 10–20 A pulses on a single bus.

What closes it:
- Define the worst-case regen power profile for lymb pro: twin J2 + J4 + J1 decelerating together.
  Measure phase R, or take it from RobStride.
- Then either cap the regen power in firmware, as a per-joint torque × speed limit with a
  hardware-independent backstop, or lower R to about 2.2 Ω. That needs Q2, D4 and J3 (an XT30 at
  26 A) re-rated, the resistor pulse energy confirmed, and the comparator re-centred.
- Bench test: back-drive a twin shoulder into a stop on a non-sinking PSU, and record VBUS.

**S5 notes: e-stop and watchdog independence.** Evidence:
- **Only one hardware channel.** The dual-channel e-stop (J2) wires only ESTOP1 into the AND gate.
  ESTOP2 goes only to MCU pin 2, so the second channel is software.
- **Single points of failure.** One AND gate (U2), one EN RC (R8/C3/D10), one controller (U1) and
  one FET (Q1). A FET that fails short, the most common failure mode, leaves the stop with no effect.
- **What is independent.** The watchdog (U3) and the AND gate share only +3V3. Losing +3V3 drops
  EN, which is fail-safe. Firmware cannot hold the enable on (R39 pull-down).
- **Watchdog timing.** The window is ≈0.83 s upper with a 1:8 closed window, so a 1 kHz kick faults
  (TPS3430 p.18). Power-off after a hung loop takes ≈1 s, not 200 ms.
- **Software e-stop mode (locked decision).** A shorting plug on J2 holds ESTOP1 high, so the
  hardware path is then only watchdog + MCU_EN.

What closes it:
- Decide the target category: wire ESTOP2 into the hardware path (a second AND input, or a series
  device such as a second FET or contactor), or state single-channel in the product claim.
- Fix the watchdog timing (CWD and SET) to the intended 200 ms, and document the kick rule.
- Add FET-short detection: VBUS_SW high while EN is low leads to a latched fault and a motor-side
  disconnect.
- Bench-measure the cut time.
- In shorting-plug mode, label the board "not a safety-rated stop", as already locked.

**S7 notes: transients.** Evidence:
- **The TVS clamp exceeds the controller.** D1 SMDJ60A clamps at **96.8 V** at its 31 A peak
  pulse current. Those are distributor values; the Littelfuse PDF was not retrieved. The LM5060 is
  75 V abs max (p.4), so the TVS does not protect U1 against a hot-plug spike.
- **Hot-plug ringing.** VIN has only 2.2 µF of ceramic (C1). An XT60 hot plug on a long lead can
  ring to nearly 2× VIN.
- **No VBUS TVS.** VBUS has none; the brake and C7 are its only clamp.
- **CAN pins.** CAN transceivers are rated ±58 V (MCP2562FD p.8) beside VBUS pins in the 2+2
  connector.
- **What does have margin.** INA228 85 V, LM5164 100 V, the 100 V capacitors.

What closes it:
- Pick a TVS whose maximum clamp at the expected surge stays under 75 V. This conflicts with a
  stand-off above 57.7 V, so U1 likely needs a higher-rated controller.
- Add a bulk electrolytic or RC damper at VIN, sized for the cable.
- Run a hot-plug test with a 2 m lead.
- Re-rate the CAN ESD against a VBUS short, or key the connector so CAN cannot touch VBUS.

Locked decisions that this review keeps:
- The e-stop input is optional: a hardware button, or a shorting plug plus a software stop.
- D4 stands: rose uses the software stop, and the pack's mate-last pin is the body's enable.

## 5. Manufacturing screen (DFM)

Screened against a generic four-layer, 1 oz, 0.15/0.15 mm, 0.2 mm drill profile, as the brief asks.
**The board is six layers**, so a four-layer fab profile cannot build it as routed. Signals sit on
In2 and In4, between the two plane layers. Moving to four layers is a re-route, not a fab option.

| rule | board | generic 4-layer | result |
|---|---|---|---|
| layer count | 6 | 4 | **fail**: needs a 6-layer quote or a re-route |
| min track / gap | 0.15 / 0.15 mm | 0.127 / 0.127 | pass |
| via | 0.45 / 0.25 mm, annulus 0.10 mm | 0.45 / 0.2, annulus ≥ 0.10–0.13 | **marginal**: 0.10 mm annulus is the floor at most fabs |
| min through drill | 0.20 mm (TH pad) | 0.20 | pass, at the floor |
| copper to edge | 0.30 mm | 0.30 | pass |
| hole to hole | 0.15 mm rule | 0.25–0.50 | **check** actual pairs before quoting |
| via-in-pad | **259 SMD pads** have a via centre inside the pad (all passives, QFN/LGA/QFP pins, every exposed pad) | open vias in pads wick solder | **warning**: needs filled + capped vias (VIPPO), or escapes outside the pads |
| 48 V spacing | 0.20 mm pour clearance between 48–60 V pours and the GND flood on F.Cu | IPC-2221B B2 (external, uncoated) 51–100 V: 0.6 mm; B4 (coated): 0.13 mm | **check**: passes only if solder mask counts as coating. Prefer ≥0.6 mm on the 48 V outer pours |
| copper weight | 1 oz all layers | — | see S3 |
| assembly | all 220 footprints on the top side; THT C7, J13, XT60/XT30 | single-side SMT + hand THT | OK |
| finish | ENIG, black mask, orange silk (`set_finish.py`) | cosmetic request | not verified as orderable |

`dfm_screen.py` reproduces the numbers. No vendor DFM was requested and no quote is attached.
`fab.sh` and `pcbway_bom.py` exist in the folder and were **not** run.

## 6. Cost

[bom.csv](bom.csv): 97 lines with a URL, unit price and stock note on each priced line. Prices come from **LCSC, read 2026-12-16**. DigiKey and Mouser blocked automated reads, so no DigiKey URLs are attached, unlike torc.

- **82 lines priced. Per board: ≈$67.62 at the smallest LCSC break, ≈$54.96 at the 100-board tier**, the latter using the largest visible break, so it is conservative.
- **15 lines unpriced. Do not count them as zero.** These are Q1/Q2 IPT015N10N5, U16 ISM330DHCX, the R14 WSK2512 shunt, the D5/D6 Würth LEDs, R3/R5/R16 (0603, no MPN), the shield can, TC2030, R68, mounting holes and PWR_FLAGs. The off-board 3.3 Ω/200 W brake resistor is also unpriced. A rough guess for the missing parts is +$20–30, which is not a price.
- Generic 1% 0402 resistors are priced once, as YAGEO RC0402FR-07 at $0.0011.
- Most expensive lines: STM32H723VGT6 $12.43, MCP251863 $6.88, LM5164 $6.65, 3× MCP2562FD $6.58, INA228 $6.39.
- **BOM and footprint problems (add to S10):**
  - STPS10H100SFY is TO-277A on a D_SMC footprint.
  - **BAT54,215 is SOT-23**, but D2/D3/D10 use SOD-123.
  - USB4105-GF-A is not stocked under that exact MPN; the variant (-120/-060) needs choosing.
  - The 390n GRM155R61A394KE15D is NRND.
  - EEU-FS2A221 is not stocked and the series may be discontinued.
  - XT30PW-M is an incomplete MPN.
  - Zero stock at read time: TPS3430, INA228, MCP251863, SMDJ60A, ABM8-40 MHz, the 12 pF capacitor and genuine AP2112K.
- DESIGN.md's estimate of $45–70 per board assembled at q10 is below the parts alone (≈$75–98 with the guessed remainder), before PCB, assembly and test.

## Decision sequence

1. Freeze the limb envelope that nerv must serve: lymb pro (4× RS04 on bus A, twin J2), the
   regen-power policy, the e-stop category, and USB isolation or no isolation. These are Cam's calls.
2. Redesign the power front end. Use a real current-limiting hot-swap with a gate capacitor, a TVS
   matched to the controller rating, the brake sized for the agreed regen power, a hardware second
   e-stop channel or an explicit single-channel claim, and watchdog timing that actually gives 200 ms.
3. Re-route with continuous 48 V copper (2 oz, ≥0.6 mm spacing), decide 4 versus 6 layers, and
   rerun `review/check.sh` until the strip test shows zero opens.
4. Then a priced BOM with no unpriced lines, a process-specific DFM review (with approval), and
   bench acceptance: inrush, short circuit, regen into a non-sinking supply, e-stop timing, USB
   with the XT60 negative open, and CAN pin shorted to VBUS. None has been performed.
