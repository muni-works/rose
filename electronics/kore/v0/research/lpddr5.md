# RK3588 LPDDR5 x64 16 GB: part choice and wiring notes

Tags: [S] sourced (URL), [E] estimate/derived, [G] guess. Checked 2026-12-17.

Sources
- S1 ROCK 5B+ v1.2 schematic: https://dl.radxa.com/rock5/5b+/docs/hw/radxa_rock5bp_v1.2_schematic.pdf (sheet 12 SoC DDR, sheet 14 "LPDDR5_315P_2X32bit", sheet 30 RK806)
- S2 Micron Y42M LPDDR5X datasheet, Rev F 05/2024 (covers MT62F2G32D4DS-023/-026 :B): https://atta.szlcsc.com/upload/public/pdf/source/20250307/0606966335A9BFB6AD9A54E2E8686582.pdf
- S3 Micron Y52P LPDDR5X datasheet, Rev H 03/2025 (covers MT62F2G32D4DS-023/-026 :C): https://www.farnell.com/datasheets/4530575.pdf
- LCSC detail API, e.g. https://wmsc.lcsc.com/ftps/wm/product/detail?productCode=C21052284 (same data as the lcsc.com/product-detail/Cxxxx.html pages)
- CircuitHub: mcp__circuithub__search_parts (read-only)
- Local copies: ../dl_lp5/ (r5bp.pdf, a1.pdf = S2, f1.pdf = S3)

## 1. Topology

Use 2 x32 packages, 315-ball, one per RK3588 DDR channel. That is what ROCK 5B+ does [S1]. Each RK3588 channel (CH0 = sub-ch A+B, CH1 = C+D) is 2x16, which matches one dual-channel x32 315-ball LPDDR5 package. 16 GB = 2 x 64 Gb (8 GB) packages.
- A single x64 package (441-ball EK, 496/561-ball) exists (MT62F2G64D8 = 16 GB) but CircuitHub shows 0 stock for every variant [S CircuitHub], and it breaks from the Radxa reference. Not recommended.
- Board fit: 2 x 12.4 x 15.0 mm [S2] next to a 23 x 23 mm RK3588 [E, from ../dl2 datasheet] fits a 69.6 x 45 mm module [E]. ROCK 5B+ puts both packages on the top side.

## 2. Candidates (x32, 315-ball, 64 Gb = 8 GB each, need 2)

All 315-ball TFBGA "DS" parts are 12.4 x 15.0 mm, 1.1 mm max height [S2]. Pitch: 0.8 mm x 0.65 mm [G], from my memory of the JEDEC 315-ball outline. Read the S2 package drawing (Figure 14, p.28) before building the footprint.

| Part | Type / speed | LCSC (stock, price) | CircuitHub stock |
|---|---|---|---|
| Micron MT62F2G32D4DS-020 WT:D | LPDDR5 "64Gbit 32 315/315 TFBGA" [S CircuitHub]; -020 is probably 9600 MT/s [G] | not found | **1050, MOQ 1** [S CircuitHub] |
| Micron MT62F2G32D4DS-023 WT:B | 8533 MT/s [S2] | C20552410: 0 stock, $88.78 @1 / $35.43 @200 [S] | 0 |
| Micron MT62F2G32D4DS-023 WT:C | 8533 MT/s [S3] | C20554898: 0 stock, $4.86 @1 (listing price is plainly bogus) [S] | 0 |
| Micron MT62F2G32D4DS-026 WT:B | 7500 MT/s [S2] | C19711466: 0 stock, $145.67 @1 / $58.12 @200 [S] | n/a |
| Micron MT62F2G32D4DS-026 WT:C | 7500 MT/s [S3] | C22099911: 0 stock, $53.14 @1 / $21.20 @200 [S] | n/a |
| Micron MT62F2G32D4DS-023 AUT:C | automotive | C21052284: 0 stock, $96.28 @1 / $38.42 @200 [S] | 0 |
| Micron MT62F2G32D4DS-020 IT:D | industrial temp | n/a | 0 [S CircuitHub] |
| Samsung K3KL9L90CM-MGCT | LPDDR5X-7500 x32 64 Gb, BGA-315 [S LCSC/CircuitHub] | C50327267: 0 stock, $49.71 @1 / $48.20 @10 [S] | 0 |
| Samsung K3LKCKC0BM-MGCP | LPDDR5 2Gx32, PBGA315 [S CircuitHub] | not found | 0 |
| Samsung K3KL9L90DM-MGCU | 16 Gb only, too small | C52145345: 0, $86.04 [S] | n/a |

- LCSC labels several MT62F2G32D4DS listings "200-WFBGA (10x14.5)". That is wrong: the DS package code is the 315-ball TFBGA [S2]. Don't trust LCSC footprints for these parts.
- RK3588 LPDDR5 runs at 5500 MT/s at most [G, Rockchip marketing figure], so any of the speed grades above is fine.
- Not checked: Orange Pi 5 Plus/Max and Rockchip EVB DRAM part numbers, and Radxa's actual DRAM vendor. Radxa's schematic uses a generic symbol and no MPN. Board photos would settle it.

**Recommendation: Micron MT62F2G32D4DS-020 WT:D, qty 2.** It is the only 8 GB x32 315-ball part with real stock (1050 at CircuitHub, MOQ 1). It is JEDEC-ballout, the same footprint and wiring as ROCK 5B+, and 1.05 V VDD2H / 0.9 V VDD2L / 0.5 V VDDQ [S2]. Price: CircuitHub search returns none. Same-family LCSC listings suggest ~$35-60 each at 200 pcs [E].
- Caveat: S2 and S3 cover die revs :B and :C, not :D. Both revs have identical 315-ball maps (checked rows A, C, H, P, W of S3 against S2). I assume :D keeps the JEDEC map [E]. Get the :D datasheet (Micron Y52Q, https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/8885/315b-441b-561b-y52q-sdp-ddp-lpddr5x.pdf, not downloaded) before tapeout.
- The part has 4 die: 2 ranks per 16-bit channel [E, from D4 = 4 x 1Gb16 die over 2 channels, S2]. So CS1 must be wired, as on ROCK 5B+.

## 3. Wiring per ROCK 5B+ [S1 unless tagged]

### DRAM rails (each package)
| DRAM pin | V | Net on 5B+ | Source |
|---|---|---|---|
| VDD1 (4 balls) | 1.8 [S2] | VCC_1V8_S3 | RK806 BUCK10 (VCC10/VOUT10 -> VCC_1V8_S3 via R2211 0R) |
| VDD2H (61) | 1.05 [S2] | VDD2H_DDR_S3, tied to VDD2_DDR_S3 by a net-tie on sheet 14 [E] | RK806 BUCK6 (VDD2_DDR_S3), FB6 0.5 V ref, R2202 110K divider |
| VDD2L (16) | 0.9 [S2] | VDD2L_0V9_DDR_S3 | Separate SY8089AAAC buck (U2208) from VCC4V0_SYS, 2.2 uH, R2248 100K / R2249 200K, EN from VCC_1V8_S3 via 56K. 0.6 V x (1+100/200) = 0.9 V [E, assumes SY8089 VFB = 0.6 V] |
| VDDQ (40) | 0.5 (0.3 ODT-off mode) [S2] | VDDQ_DDR_S0 | RK806 BUCK9 (VCC9 -> VDDQ_DDR_S0), FB9 |
| ZQ_A | n/a | 240R 1% to VDDQ_DDR_S0 (R3900, R3901) | |
| RESET_n | n/a | DDR_RESET (shared by both packages) | |

### SoC DDR supply balls (RK3588 net -> rail)
| SoC pin group | LPDDR5 V (per 5B+ note) | Net |
|---|---|---|
| DDR_CHx_VDD_0..3, DDR_CHx_VDD_MIF_0/1 | 0.75-0.85 | VDD_DDR_S0 = RK806 BUCK5 ("Default 0.85V", low freq 0.75 V) |
| DDR_CHx_VDDQ_0..4 (DQ/CA IO except CK, CKE, reset) | 0.5 | VDDQ_DDR_S0 (BUCK9) |
| DDR_CHx_VDDQ_CK | 0.5 | VDDQ_DDR_CK_S0, tied to VDDQ_DDR_S0 by a net-tie [E] |
| DDR_CHx_VDDQ_CKE (LP5 CS + reset IO) | 1.05 | VDDQ_DDR_CKE_S3, fed from VDD2H_DDR_S3 via FB3802 120R bead + 100 nF (C1280) [E, from schematic layout] |
| DDR_CHx_PLL_DVDD | 0.75-0.85 | VDDA_DDR_PLL_S0 (source not traced [G], likely from VDD_DDR_S0 or a logic rail) |
| DDR_CHx_PLL_AVDD1V8 | 1.8 | VCCA_1V8_S0 = RK806 PLDO1 |

RK806 voltages are set in software (DTS / Rockchip DDR blob). The schematic shows only the BUCK5 default of 0.85 V. The others: BUCK6 1.05 V, BUCK9 0.5 V, BUCK10 1.8 V [E, from DRAM spec].

### ZQ / reset / CS
- SoC ZQ: DDR_CH0_ZQ_A, DDR_CH0_ZQ_B, DDR_CH1_ZQ_C, DDR_CH1_ZQ_D, each 240R 1% (R1200-R1203, 0201) to VDDQ_DDR_S0.
- DRAM ZQ_A: 240R to VDDQ_DDR_S0, one per package (R3900/R3901). The 315-ball x32 part has one ZQ ball (H15) [S2].
- Reset: SoC DDR_CH0_RESET_A (T4), _B (K7), DDR_CH1_RESET_C (E10), _D (C19) all join net DDR_RESET, which drives both DRAM RESET_n (H1).
- CS: DDR_CHx_LP4/4X_CKE0/LP5_CS0_y -> CS0_A/B. DDR_CHx_LP4/4X_CKE1/LP5_CS1_y -> CS1_A/B. The DDR_CHx_LP4/4X_CS0/CS1 balls are LP4-only and unused for LP5 [E].
- CK: DDR_CHx_CK/CKB -> CK_t/CK_c. In LP5 mode the SoC DQS pins drive RDQS_t/c and the SoC DM pins drive DMI. WCKxP/N -> WCKx_t/c.

### Channel map
| RK3588 | DRAM |
|---|---|
| DDR_CH0_*_A | U3900 channel A (DQ0-15_A, CA0-6_A, CS0/1_A, CK_A, WCK0/1_A, RDQS0/1_A, DMI0/1_A) |
| DDR_CH0_*_B | U3900 channel B |
| DDR_CH1_*_C | U3901 channel A |
| DDR_CH1_*_D | U3901 channel B |

- Swizzle: ROCK 5B+ connects 1:1 by net name (SoC DQn_x -> DRAM DQn). The schematic shows no bit or byte swap [S1].
- Whether Rockchip's DDR init allows DQ swaps within a byte, or byte swaps, under LPDDR5 [G: probably within-byte DQ swaps are OK because LP5 training is per-bit, but CA/CS swaps are not]. Confirm in the Rockchip RK3588 Hardware Design Guide (not public here) before routing. The safe choice is 1:1 like Radxa.

## 4. Ball map CSV
- File: MT62F2G32D4DS_pins.csv, 315 rows. It comes from S2 "Figure 11: 315-Ball Dual-Channel Discrete FBGA" (p.23), parsed from `pdftotext -bbox` word coordinates with ../py/lp5bbox.py.
- Counts: VSS 102, VDD2H 61, VDDQ 40, VDD2L 16, NC 12, VDD1 4, RFU 4, plus 75 signals. These match the ROCK 5B+ symbol exactly (VSS_1..102, VDD2H_1..61, VDDQ_1..40, VDD2L_1..16, DNU_1..12, VDD1_1..4, RFU_1..4).
- 78 of the signal balls were cross-checked against the ROCK 5B+ symbol pin numbers and all match. 4 checks failed because of a parser text-adjacency artifact, not real mismatches; for example, B3 = RDQS0_t_A appears in both sources.
- Row letters: Micron uses A-H, J-N, P, R, T, U, V, W, Y, AA (21 rows, with U). The Radxa/Rockchip symbol skips U and runs to AB, so Radxa V..AB = Micron U..AA. The footprint must use the vendor's lettering; the CSV uses Micron's.
- Names are JEDEC style. Micron prints _t/_c and RESET_N; the CSV uses RESET_n. There is a single ZQ ball, named ZQ_A.
