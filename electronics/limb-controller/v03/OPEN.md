# nerv v0.3: open items (pins, footprints, values not verified from a datasheet)

Every line here blocks fab. "Checked" means read in the datasheet named; everything else is open.

## Pins and land patterns
| ref | part | what is checked | what is open |
|---|---|---|---|
| U1 | TPS48111QDGXRQ1 | pin map, SLUSEE5E Table 5-1 p.5-6; **land checked pad by pad vs SLUSEE5E p.48: MATCH** (1.45 x 0.3, 0.5 pitch, rows 4.4 mm, pin 16 absent, no EP) | whether RISCP returns to the RSNS high side (as drawn) or elsewhere; VOS_SET in Eq.6 |
| U27 | ISOUSB211DPR | pin map, SLLSFC5D Table 4-1 p.3-4; **land: SLLSFC5D p.40 is 2.0 x 0.45 at 9.3 mm row pitch; was 9.4, fixed in gen_lib.py** | TI's wider HV land (1.65 x 0.45 at 9.85 mm) if creepage needs it |
| U22 | TPS26750SRSMR | pin map, SLVSH67 Table 4-1 p.4 (pin 21 NC per Fig 4-1) | **land MISMATCH (SLVSH67 p.65-66)**: TI pads 0.55 x 0.2 at ±1.925, EP 2.8; KiCad stock 0.7 x 0.2 at ±2.0, EP 2.9. Needs a nerv footprint (table in place/landcheck.md). DNP; ADCIN1/2 config divider values; PP5V tied to GND for a sink-only port and VIN_3V3 from +3V3 (dead-battery behaviour) not confirmed; which GPIO is EPR_EN / path enable is a config-tool choice; GPIO11 left open (table says O, text says tie to GND) |
| U21 | TPD4S480RUKR | pin map, SLVSH00 Table 4-1 p.3-4 | **land MISMATCH (SLVSH00 p.25-26)**: TI pads 0.6 x 0.2 at ±1.4, EP 1.7; KiCad 0.85 x 0.2 at ±1.45, EP 1.65. Needs a nerv footprint (place/landcheck.md). DNP. EPR_BLK_G now drives Q8 (gate-drive reference per SLVSH00 app figure still to confirm) |
| U29 | TPS16630PWPR | pin map, SLVSET9G Table 5-1 (HTSSOP column) | **land MISMATCH (SLVSET9G p.41-43)**: TI pads 1.5 x 0.45 at ±2.9, PowerPAD mask 2.96 x 2.96; KiCad 1.575 x 0.40 at ±2.8625, mask 2.75 x 3.43 (copper + via grid match). Needs a nerv footprint (place/landcheck.md); UVLO/OVP divider thresholds (reference voltages not read); ILIM and IMON resistor values |
| Q4, Q6 | 100 V N-FET LFPAK56 | LFPAK56 pin convention (1-3 S, 4 G, tab D) | MPN; Q4 SOA at 50 V for the 1 A, ~10 ms pre-charge pulse |
| U24 | SN74LVC1G3157DBVR | KiCad symbol pin numbers | TI pin names vs KiCad numbering (1 B2, 3 B1, 4 A, 6 S assumed); hold-cap leakage and charge injection (S1) |
| U8 | TLV62569DBVR | KiCad symbol pins | datasheet not read: FB 0.6 V, inductor, compensation C14 |
| T1 | isolation transformer (DNP) | — | Wurth 750315371 not in KiCad; Pulse PA2005NL land is a placeholder |
| J18 | USB-C PD receptacle (DNP) | — | GCT USB4081 (24P, 240 W) land; USB4135 6P land is a placeholder |
| J20 | Hirose DF40C-40DS-0.4V | KiCad land (40 x 0.2 x 0.7, rows ±1.54) | **Hirose catalog not retrievable (403), land UNVERIFIED**; per-pin current for VHAT (4 pins) and +5V (2 pins); stack height; hat pin map is nerv's proposal, no brain-family pin list found in the repo |
| D7-D9, D11 | CAN ESD | — | PESD2CANFD24LT-Q MPN and clamp vs a VBUS short (S7) |
| D1, D12, D13 | SMDJ58A, SMDJ60A, SMBJ51A | — | clamp at the expected surge (Littelfuse PDF not retrieved); D13 clamp exceeds the LM74700 75 V abs max (S7) |
| F1 | hat VBAT PTC | — | rating for a 40-50 W hat at 36 V (~1.4 A) |
| C84 | brake hold cap | — | dielectric and leakage; droop over a long enable (S1) |
| L1 | 47 uH | — | SRN6045TA-470M current rating vs 1 A + ripple |

## Circuit choices that need Cam or a bench
- **Blocks dropped from v0.2 to make room** (proposal; each is a loon block to restore): DRV8871 brushed driver (no 12 V rail now; decisions say DNP above 10S anyway), ADS1220 load-cell ADC, VAUX48 output (F1 now feeds the hat), XT30 2+2 wrist connector (bus B is a GH; wrist power comes off the bus-A harness), RJ45 + magnetics (MDI goes to a GH-4 and the hat). IMU kept.
- **Ethernet: decided (design call, bench-verify).** J13 pigtail = **magnetics at the far end** (a MagJack/RJ45 with integrated magnetics on the pigtail); nerv keeps the LAN8742A CT bias network as is, which is what a transformer-coupled link expects. Hat link = **capacitor coupling** (PHY-to-PHY on one chassis, <10 cm): series 100 nF on each MDI line **on the hat side**, the hat PHY keeps its own termination/bias, so nerv needs no change and a hat without the caps cannot short nerv's 3.3 V CT bias into its PHY. Both are documented TI/Microchip practice for board-to-board 100BASE-TX; not yet validated for the LAN8742A in voltage-mode-bias terms (bench).
- **USB to hat vs to the isolator** is a 0 R stuffing choice (R73/R74 vs R75/R76), not a switch.
- **PD path: two blocking elements now** (closed in schematic): Q8 (EPR blocking NFET on TPD4S480 EPR_BLK_G, receptacle side, body diode blocks toward the charger) then U23 LM74700 + Q6. J18/D13/U21 VBUS moved to the new receptacle-side net PD_VBUS_C. Open: Q8 orientation/gate reference vs the SLVSH00 application figure; which TPS26750 GPIO drives the LM74700 EN.
- **SN6505 bus-powered option** (DNP): fixed in schematic. U31 ADP7142AUJZ-5.0 (40 V in, 200 mA) regulates ISO5V_RAW to ISO5V_REG before D18, so this path can put at most 5.0 V - Vf on +5V. Open: ADP7142 pin map taken from the KiCad symbol, not yet read in ADI's datasheet; dropout vs the SN6505 output at full load (may need a 1:1.3 transformer).
- **Brake hold (S1).** C84 holds VIN/31.1 while HS_EN is high. Droop, charge injection from U24 and a regen-raised VIN at the moment of enable are unproven; bench test before relying on the tracking threshold. The 60 V ceiling (U25) does not depend on it.
- **FET-short detection (S5)** is firmware only (VBUS_ADC high while HS_EN low). There is no hardware latch or second series element.
- **Hat VBAT is VIN (pre-switch)**, so an e-stop does not drop the brain; it can still read ESTOP_STATE.
- **Hat standoffs.** nx-hat.md asks nerv to carry the {0,92}x{0,58} M2.5 pattern. A 46 mm wide board cannot hold a 58 mm hole spacing. Needs an adapter plate or a different hat pattern.
- **Stackup.** vcad writes 1 oz copper by default; 2 oz outer is intended and must be set in the KiCad stackup before any DFM. The route uses F / In1 GND / In2 signal / B signal + GND (two planes left only 57% routable in a greedy pass; see STATUS.md).
