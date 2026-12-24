# kore v0: open questions (2026-12-17)

## Resolved since the first pass
- **HDMI lane order and termination.** nogn's loon @74ce4c8 gives L0..L3 = TX2, TX1, TX0, CK, with 100n series, 499R and DDC 2.2k at nogn's jack. kore now wires DC with no caps.
- **RK806 FB reference.** 0.5 V [S RK806 ds], so BUCK6 at 110k/100k gives 1.05 V and BUCK9 with FB tied to VOUT gives 0.5 V.
- **RGMII at 1.8 V on an RTL8211F-CG.** ROCK 5C does exactly this (VCCIO_PHY1 = VCC_1V8_S0) [S].
- **PCIe1 refclk.** It now comes from the SoC's PCIE20_2_REFCLK, as on the 5B.
- **PCIe1 CLKREQ.** Now `pcie30x1m1_0_clkreqn`, matching RK1.
- **RTC CLKOUT → CLK32K_IN.** Removed: CLKOUT is open-drain and no reference does it.

## For the nogn session (questions only; nogn's files weren't touched)
1. ~~**HDMI lane order on DP1 (63–83).**~~ resolved from nogn.loon (see above). kore follows the Jetson HDMI-on-DP convention [G]:
   - TXD0 = TMDS D2
   - TXD1 = D1
   - TXD2 = D0
   - TXD3 = CLK

   Which jack pins does nogn route each DP1_Lx to? Does nogn put ESD/CMC at the jack? kore AC-couples (220n) on the module.
2. ~~**HDMI 1.8 V sideband.**~~ resolved: nogn has the 2.2k to +1V8; kore keeps only 100k on HPD. kore puts 47k pull-ups to 1.8 V on DDC and 100k down on HPD. Confirm that nogn's 5 V shifters expect a 1.8 V push-pull/open-drain SoC side.
3. **PCIe PERST (181/183).** kore drives these through an LSF0108 FET with a 10k pull-up to 3.3 V on the module, so they're open-drain-like. OK? And WAKE (179) has a 10k on kore: does nogn also pull it up?
4. **Socket clearance.** What's the max bottom-side height under the module, and the edge thickness (1.2 mm assumed)?
5. **Pin 210 CLK_32K_OUT and Wi-Fi SUSCLK.** The AX210 wants 32 kHz SUSCLK. nogn has 210 NC; kore can drive it from the RTC CLKOUT if nogn wants it.

## Design (kore)
6. **RTL8211F straps: resolved** from Realtek datasheet Rev 1.7 Table 6. The ROCK 5C reading of pins 11–30 was wrong (e.g. pin 12 is PHYRSTB, 13 is MDC); now wired by pin name. Straps: CFG_EXT=1 and CFG_LDO=10 select a 1.8 V external I/O supply; PHYAD=1 and RXDLY on are the internal defaults. The 25 MHz clock goes into XTAL_OUT/EXT_CLK with XTAL_IN grounded. Still [E]: whether the strap pulls overpower the internal ones on a 1.8 V pad.
   - (a) the RTL8211F(D)-VD, which supports 1.8 V [G, check];
   - (b) run GPIO3's domain (VCCIO5?) at 3.3 V and move nogn's GPIOs off it.

   The bank-to-VCCIO map isn't confirmed; it needs Rockchip's RK3588 Hardware Design Guide.
7. **RK3588 bank → VCCIO domain table.** It isn't in the Rev 1.1 datasheet extract. kore assumes every GPIO1/3/4 pin used is in a 1.8 V domain (VCCIO1/3/4/5/6 all at 1.8 V), and PMUIO2 (GPIO0_B–D) at 3.3 V as on [5B].
   - RTC_INT_L (GPIO0_B0) is pulled to 1.8 V exactly as [5B] does, which implies GPIO0_B0 is in PMUIO1 (1.8 V). Confirm, along with FAN_TACH (GPIO0_A4).
8. ~~**LPDDR5 setpoints.**~~ VFB = 0.5 V is now sourced; the rest stays as written: BUCK6 = 1.05 V and BUCK9 = 0.5 V are set by FB dividers that assume a 0.5 V reference, inferred from brain's ratios [E]. Confirm against the RK806 datasheet's FB reference, or use RK806 internal (I2C/SPI) setting with FB tied as [5B+].
   - VDD2L SY8089: 100k/200k on a 0.6 V FB gives 0.9 V [E].
9. ~~**LPDDR5 DQ swizzle.**~~ Answered 2026-12-22: Rockchip allows no DQ or CA swaps on RK3588 (Hardware Design Guide V1.0, printed page 17). See `ORDER.md`.
10. **Micron :D die rev.** The ball map was checked against :B/:C (identical). Get the Y52Q datasheet for :D, and confirm "-020" speed and the package pitch. **The pitch is wrong: Micron has 0.8 × 0.7, our footprint 0.8 × 0.65. Must be fixed before any order,** see [FOOTPRINTS.md](FOOTPRINTS.md).
11. ~~Symbols not in the lib~~ **Done:** generated from datasheet pin tables. **Still wrong, must be fixed before any order: the RPW0010A (TPS25947) land pattern would short IN to OUT.** TI's drawing 4225183/A has pads 5 (IN) and 6 (OUT) as two bars side by side, 0.3 x 2.4 mm at x = -0.25 and +0.25. Ours are 0.9 x 0.35 mm, one above the other, so each touches both bars. The guess comes from `rpw_footprint` in `lib/gen_lib.py`. No design rule check can find this. nogn's footprint of the same name follows TI's drawing (`electronics/nogn/lib/nxhat.pretty/`). Found by nerv, checked against TI's sheet 2026-12-22. Not changed yet, because kore is on hold and the new pads need placement and routing around them.
    - **U4 checked pad by pad (2026-12-22) against TI's sheet SLVSFC9C, land pattern 4225183/A, top view: fails, do not order.** Library footprint, x to the right, y down, in mm:

      | Pad | Ours: centre, size | TI: centre, size | Result |
      |---|---|---|---|
      | 1, 10 | x ∓0.85, y -0.75, 0.5 x 0.25 | x ∓0.90, y -0.70, 0.6 x 0.3, plus a leg 0.25 x 0.65 at x ∓0.725, y -0.875 | right pin, too small, leg missing |
      | 2, 9 | x ∓0.85, y -0.25, 0.5 x 0.25 | x ∓0.90, y -0.225, 0.6 x 0.25 | right pin, slightly off |
      | 3, 8 | x ∓0.85, y 0.25, 0.5 x 0.25 | x ∓0.90, y 0.225, 0.6 x 0.25 | right pin, slightly off |
      | 4, 7 | x ∓0.85, y 0.75, 0.5 x 0.25 | x ∓0.90, y 0.70, 0.6 x 0.3, plus a leg 0.25 x 0.65 at x ∓0.725, y 0.875 | right pin, too small, leg missing |
      | **5 (IN)** | x 0, y 0.45, 0.9 x 0.35 | x -0.25, y 0, 0.3 x 2.4 | **touches the chip's pins 5 and 6** |
      | **6 (OUT)** | x 0, y -0.45, 0.9 x 0.35 | x 0.25, y 0, 0.3 x 2.4 | **touches the chip's pins 5 and 6** |

      - **Right:** pin 1 corner (top left from above), counting direction (1 to 4 down the left side, 7 to 10 up the right), and the nets on all ten pins against TI's pin table. Pin 2 (OVCSEL) is open, which TI allows: clamp at 5.25 to 6.2 V.
      - **Pitch:** ours is 0.5 mm throughout, TI's is 0.475, 0.45, 0.475.
      - **Back side:** U4 sits on the back and is mirrored correctly there, not a bottom view by mistake.
      - **No pin 1 mark** on the silkscreen. Add one with the new pads.
      - **Fix, once kore is off hold:** TI's pads as in nogn's footprint of the same name, whose copper pads have the same numbers as TI's drawing. Then place and route around them again.
    - **All other footprints:** every pad on the board matches its source (3871 pads, 548 parts, `shared/pad-check` against KiCad 10.0.9, without `--loon`). None was generated by vcad: all come from KiCad's library or `kore.pretty`. This doesn't prove that `kore.pretty` fits the real parts. Those are compared with the makers' drawings in [FOOTPRINTS.md](FOOTPRINTS.md).
    - **Fab files only from KiCad's own export,** never from vcad (they come out mirrored).
12. **SO-DIMM edge footprint is wrong, must be fixed before any order:** the gap at the key is 1 mm too small, so every finger misses its contact, see [FOOTPRINTS.md](FOOTPRINTS.md). NVIDIA's public drawing doesn't give the finger positions.
13. ~~**PCIe2 combo PHY refclk.**~~ now as 5B (SoC drives the slot). Old note: The 5B drives slots from the SoC's PCIE20 REFCLK; kore drives the AX210 from the HCSL buffer and test-points PCIE20_2_REFCLK. Check whether the combo PHY needs that ball as an input when the external clock is used (DT `rockchip,ext-refclk`?).
14. **POWER_EN threshold.** The eFuse EN ÷2 divider turns on at ~2.4 V. Confirm the TPS25947 EN/UVLO rising threshold (1.2 V [S? TI ds]) and the hysteresis.
15. **eFuse current limit.** R_ILM of 1.2k for ~4 A is [E]; compute it from the datasheet.
16. **VBUSDET tied high.** This assumes maskrom enumerates with VBUSDET high and no VBUS [E]. The 5B does the same [S*].
17. **Mainline DT.** kore needs its own `rk3588-muni-kore.dts`, since CSI, HDMI, I2C3/I2C8 and the GPIOs differ from the RK1's. Write it from `pinmap.csv`.
18. **Thermal.** Is RK3588 ~10–12 W sustained under nogn's plate OK? nogn says 40 W is budgeted.

## Sourcing / process (Cam's call)
19. Rockchip parts, the PHY and the eMMC: 0 at CircuitHub. LPDDR5: 1,050 at CircuitHub, 0 at LCSC. Pick the assembly house and the consignment plan.
20. ~~vcad CLI~~ **Done:** built from the tang-expr-bump worktree; `build.sh` runs (see README Status).

21. **PI6C557-05B.** It's a 25 MHz-crystal clock generator. Confirm the -05B meets PCIe Gen3 refclk jitter for the RK3588's PCIe3 PHY. Otherwise use an XO + Au5426-class buffer, as the 5B does.
22. **DDR pairing against the reference.** Pairs are generated by name (CA/CS/WCK/RDQS/DQ, CH0 A/B → DRAM0, CH1 C/D → DRAM1). They haven't been compared ball-by-ball with the 5B+ sheet 14, which uses Radxa's row lettering (no U, runs to AB).
23. **VCCIO domain per pin.** `pinmap.csv` has no domain column yet; it needs the RK3588 HW design guide's bank → domain table.
24. **LCSC stock** for the RK3588, RK860, eMMC and RTL8211F wasn't read (the search pages render empty). Fetch the product pages by C-number.
25. ~~Module holes~~ **Resolved** from the Jetson Orin Nano module drawing DS-11105-001 v1.5 fig. 5-1/5-2 [S]: 2× Ø2.75 on the far edge, 4× Ø3.2 plate holes around the SoC, a bottom-side bracket keep-out, PCB 1.20 ± 0.12, bottom parts ≤ 1.40 mm. Still [G]: the side latch notches and the key notch aren't in the outline (vcad's EcadBoard is a rectangle), and the finger x position. nogn is moving its H5/H6 to match; its taller socket leaves ~1.5 mm under kore [nogn, est].
26. **DDR placement:** the plate holes leave one DRAM on each side of the SoC. DRAM0 faces the CH0 edge; DRAM1 is right of the SoC, but CH1 leaves the top edge, so it routes around the corner. Length and skew are unchecked. Run brain's `search.py`-style anchor sweep once a fanout exists.
27. **`U1` (PI6C557-05B) S0 and S1 are open.** Whether the chip allows that, and which output it then selects, hasn't been checked against its sheet. Found by the connection check, 2026-12-22.
28. **Microphone switch: dropped** (Cam, 2026-12-22: none on the mini). nogn has taken out the switch and its mute signal, so its pin 126 is open. In these files `MUTE_STATUS` still goes from module pin 126 to the RK3588's ball A25 (`GPIO1_A1`). It's a leftover: no software may use it. Take it out in `gen_kore.py` at the next redraw, then generate `kore.loon` and `pinmap.csv` again. `lib/nogn_module_pins_74ce4c8.csv` stays, it's a copy of nogn's older state.
29. **Net classes, before the next layout** (audit, 2026-12-22). `kore.loon` has none, so KiCad checks every net at 0.09 mm, power and DDR pairs too. Add `EcadClass` and `EcadInClass`, then check with `shared/rules-check`.
30. **5 V input: the clamp doesn't protect the RK860** (kore and nogn, 2026-12-23). `U4` lets up to 6.12 V through, the RK860 takes 6.0 at most, and nogn's switch may leave up to 6.03 V on without a time limit. Proposed: TPS259474A, a cut-off at 5.49 to 5.70 V. **Before any 5 V from nogn.** See `INPUT_5V.md`, also for `C19` (22 nF makes the start far slower than planned).
31. **New pin table for nogn,** agreed on paper, not drawn: `PINS_NOGN.md`. Replaces `CAM_FSYNC` and `PWR_HOLD`, which could fight nogn's outputs.
