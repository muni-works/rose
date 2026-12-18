# kore v0 BOM (main parts)

- **Stock:** CircuitHub `search_parts` (read-only), 2026-12-17, unless noted. CircuitHub returns stock but no prices.
- **Prices:** [S] where a page gave one, else [E]/[G].
- **Passives:** about 480 parts: 0201/0402 caps and resistors, 0603/0805 bulk caps, 6 PMIC inductors. Counts are in `kore.loon`. They aren't listed; all are commodity parts.

| ref | part | qty | CircuitHub stock | LCSC | q100 $ each | note |
|---|---|---:|---:|---|---:|---|
| U_SOC | Rockchip RK3588 | 1 | 0 | C5156490 listed; stock not read | 66 [S spec §12] | **source via LCSC/JLC or a broker** |
| U_DRAM0/1 | Micron MT62F2G32D4DS-020 WT:D, LPDDR5 8 GB x32 | 2 | **1,050** | 0 (all variants) | 35–58 [S LCSC family, 200 pcs] | 16 GB total; ≈ $90 for the pair [E] |
| U_PMIC | Rockchip RK806-1 | 1 | 0 | C5156483: 13–700, ~$2.5–2.8 @500 [S, search snippets, undated] | 3 [E] | |
| U | Rockchip RK860-2 | 2 | 0 | not checked | 1 [G] | as brain |
| U | Rockchip RK860-3 | 1 | 0 | not checked | 1 [G] | |
| U_EMMC | Lexar/FORESEE FEMDNN064G-A3A55, eMMC 5.1 64 GB | 1 | 0 | not checked | 10 [G] | alt KLMCG4JETD-B041 (0), SDINBDG4-64G (0): LCSC |
| U_PHY | Realtek RTL8211F-CG (or -VD for 1.8 V RGMII, see OPEN) | 1 | 0 | not checked | 1.2 [G] | LCSC/JLC staple |
| U | Diodes PI6C557-05BLEX, 4-output HCSL clock generator | 1 | **2,621** | — | 2 [G] | PCIe Gen3 jitter grade to confirm |
| Y | 25 MHz 3225 crystal (PCIe clock gen) | 1 | not checked | | 0.2 [G] | |
| U | TI LSF0108RKSR | 1 | **19,498** | | 0.6 [G] | |
| U | TI LSF0102DCUR | 1 | **100,378** | | 0.3 [G] | |
| U | TI TPS259472ARPWR eFuse 5.5 A | 1 | **36,582** | | 1 [G] | the -470 (latch) variant has 0, so this is -472 [S] |
| U_RTC | HYM8563TS | 1 | not listed | LCSC staple [G] | 0.2 [G] | PCF8563TS is pin-compatible [G] |
| U | SY8089AAC | 2 | not checked | LCSC | 0.1 [G] | NLDO 1.1 V + VDD2L 0.9 V |
| U | SGM2576 | 1 | not checked | LCSC | 0.2 [G] | |
| Y | 24 MHz 3225, 32.768 kHz 3215 | 2 | not checked | | 0.3 [G] | |
| D | BAT54C, B5819W | 2 | not checked | | 0.05 [G] | |
| PCB | 10-layer 69.6 × 45 × 1.2 mm, gold fingers (see STACKUP) | 1 | | | 25–35 [E] | |
| assembly | 2 × BGA-315, BGA-1088, BGA-153, ~550 placements | | | | 15–20 [E] | |

**Estimated total at q100: about $215–235** [E]:
- SoC $66
- DRAM $90
- eMMC $10
- PMIC and power ≈ $10
- PHY, clock, translators, RTC ≈ $8
- PCB $30
- assembly $18

This matches the spec's ~$215. DRAM price is the main uncertainty.

**Sourcing:** every Rockchip part, the Realtek PHY and the eMMC show 0 at CircuitHub. Build at JLCPCB/LCSC, or consign those parts. The only part CircuitHub can supply is the LPDDR5, which LCSC has none of. So a CircuitHub build needs consigned Rockchip parts, and a JLC build needs consigned DRAM.
