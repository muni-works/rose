# nerv v0.3: open items (pins, footprints, values not verified from a datasheet)

Every line here blocks fab. "Checked" means read in the datasheet named; everything else is open.

## Pins and land patterns
| ref | part | what is checked | what is open |
|---|---|---|---|
| U1 | TPS48111QDGXRQ1 | pin map, SLUSEE5E Table 5-1 p.5-6; DGX0019A land 1.45 x 0.3 mm, 0.5 mm pitch, rows 4.4 mm (p.~37) | generated land (nerv:TI_DGX0019A_VSSOP-19) not compared pad by pad with TI's drawing; whether RISCP returns to the RSNS high side (as drawn) or elsewhere; VOS_SET in Eq.6 |
| U27 | ISOUSB211DPR | pin map, SLLSFC5D Table 4-1 p.3-4 | DP0028A land assumed 2.0 x 0.45 mm at 9.4 mm row pitch; read TI's land pattern |
| U22 | TPS26750SRSMR | pin map, SLVSH67 Table 4-1 p.4 (pin 21 NC per Fig 4-1) | RSM EP is 2.8 mm; KiCad EP 2.9 mm land used; ADCIN1/2 config divider values; PP5V tied to GND for a sink-only port and VIN_3V3 from +3V3 (dead-battery behaviour) not confirmed; which GPIO is EPR_EN / path enable is a config-tool choice; GPIO11 left open (table says O, text says tie to GND) |
| U21 | TPD4S480RUKR | pin map, SLVSH00 Table 4-1 p.3-4 | RUK EP 1.7 mm vs KiCad 1.65 mm land; EPR_BLK_G optional FET left off |
| U29 | TPS16630PWPR | pin map, SLVSET9G Table 5-1 (HTSSOP column) | PWP PowerPAD size; UVLO/OVP divider thresholds (reference voltages not read); ILIM and IMON resistor values |
| Q4, Q6 | 100 V N-FET LFPAK56 | LFPAK56 pin convention (1-3 S, 4 G, tab D) | MPN; Q4 SOA at 50 V for the 1 A, ~10 ms pre-charge pulse |
| U24 | SN74LVC1G3157DBVR | KiCad symbol pin numbers | TI pin names vs KiCad numbering (1 B2, 3 B1, 4 A, 6 S assumed); hold-cap leakage and charge injection (S1) |
| U8 | TLV62569DBVR | KiCad symbol pins | datasheet not read: FB 0.6 V, inductor, compensation C14 |
| T1 | isolation transformer (DNP) | — | Wurth 750315371 not in KiCad; Pulse PA2005NL land is a placeholder |
| J18 | USB-C PD receptacle (DNP) | — | GCT USB4081 (24P, 240 W) land; USB4135 6P land is a placeholder |
| J20 | Hirose DF40C-40DS-0.4V | KiCad land | per-pin current for VHAT (4 pins) and +5V (2 pins); stack height; hat pin map is nerv's proposal, no brain-family pin list found in the repo |
| D7-D9, D11 | CAN ESD | — | PESD2CANFD24LT-Q MPN and clamp vs a VBUS short (S7) |
| D1, D12, D13 | SMDJ58A, SMDJ60A, SMBJ51A | — | clamp at the expected surge (Littelfuse PDF not retrieved); D13 clamp exceeds the LM74700 75 V abs max (S7) |
| F1 | hat VBAT PTC | — | rating for a 40-50 W hat at 36 V (~1.4 A) |
| C84 | brake hold cap | — | dielectric and leakage; droop over a long enable (S1) |
| L1 | 47 uH | — | SRN6045TA-470M current rating vs 1 A + ripple |

## Circuit choices that need Cam or a bench
- **Blocks dropped from v0.2 to make room** (proposal; each is a loon block to restore): DRV8871 brushed driver (no 12 V rail now; decisions say DNP above 10S anyway), ADS1220 load-cell ADC, VAUX48 output (F1 now feeds the hat), XT30 2+2 wrist connector (bus B is a GH; wrist power comes off the bus-A harness), RJ45 + magnetics (MDI goes to a GH-4 and the hat). IMU kept.
- **Ethernet without magnetics.** J13 and the hat get the PHY's MDI directly. A pigtail needs magnetics (MagJack) at its far end, or the board-to-board link needs capacitive coupling and a CT bias rework (nx-hat.md "verify"). The 49.9 R + ETH_CT network is the v0.2 magnetics one, unchanged.
- **USB to hat vs to the isolator** is a 0 R stuffing choice (R73/R74 vs R75/R76), not a switch.
- **PD path has one blocking element** (U23 LM74700 + Q6), not the two in series that pd_epr.md describes. TPS26750 POWER_PATH_EN (6-12 V above GND, SLVSH67 5.9) cannot drive a 48 V high-side FET, so a TPS26750 GPIO drives the LM74700 EN instead. Which GPIO, and its config, is open.
- **SN6505 bus-powered option** (DNP) ORs an unregulated ~5 V into +5V through D18; at light load it can exceed 5.5 V (MCP2562FD VDD max). Needs an LDO or a different tap before it is ever fitted.
- **Brake hold (S1).** C84 holds VIN/31.1 while HS_EN is high. Droop, charge injection from U24 and a regen-raised VIN at the moment of enable are unproven; bench test before relying on the tracking threshold. The 60 V ceiling (U25) does not depend on it.
- **FET-short detection (S5)** is firmware only (VBUS_ADC high while HS_EN low). There is no hardware latch or second series element.
- **Hat VBAT is VIN (pre-switch)**, so an e-stop does not drop the brain; it can still read ESTOP_STATE.
- **Hat standoffs.** nx-hat.md asks nerv to carry the {0,92}x{0,58} M2.5 pattern. A 46 mm wide board cannot hold a 58 mm hole spacing. Needs an adapter plate or a different hat pattern.
- **Stackup.** vcad writes 1 oz copper by default; 2 oz outer is intended and must be set in the KiCad stackup before any DFM. The route uses F / In1 GND / In2 signal / B signal + GND (two planes left only 57% routable in a greedy pass; see STATUS.md).
