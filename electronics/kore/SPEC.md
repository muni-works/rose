# kore v0 spec: muni's in-house SoM on Qualcomm QCS8550 (draft, 2026-12-17)

> **Draft spec. Do not order.** No QCS8550 board exists yet. The only kore board is the RK3588 one in [`v0/`](v0), and it is unrouted: see the notice in [`v0/README.md`](v0/README.md).

**Decision (Cam, 2026-12-17):** pursue the QCS8550 for kore. Study: `../hat-skunkworks/README.md` sections 12–13.

**Goal:** an SO-DIMM 260 card, 69.6 × 45, in the Jetson/RK1 pin map. It drops into **nogn** (rose `claude/nerv-review`, `electronics/nogn`, commit 74ce4c8) in place of the Turing RK1.

**Labels:** [S] sourced · [E] estimate · [G] guess. Nothing here has been checked against the QCS8550 datasheet, which is behind Qualcomm's chipset program.

## Why QCS8550
- 48 dense INT8 TOPS [S, qualcomm.com QCS8550 page]: 8× the RK3588's NPU.
- Kryo 8-core up to 3.2 GHz [S].
- LPDDR5X, 4 × 16-bit, up to 16 GB [S].
- **500 bare SoCs in stock, MOQ 1** (CircuitHub, QCS-8550N-0-PSP1890+HS-MT-02-0-AC, 2026-12-17).
- A small module is feasible: Radxa's rCore-Q8550 is coin-sized [S, radxa.com].

## Blocker: chipset access
The companion PMICs (PM8550 family) show **0 stock**. The schematics, layout guides and BSP come through Qualcomm's IoT chipset program via a distributor. Cam contacts them; see the draft in section 5 below. Nothing more gets designed past block level until the docs arrive.

## 1. Block diagram (proposed)
```
SO-DIMM 260 edge (nogn)
 ├ VDD_IN 5 V ─ buck 5→3.8 V (VPH_PWR [G]) ─ PM8550-family PMIC set ─ SoC rails
 ├ POWER_EN ─ PMIC KYPD_PWR / PON [G]
 ├ FORCE_REC (214) ─ SoC FORCE_USB_BOOT → EDL mode [G]
 ├ USB0 (109/111) ─ SoC USB 2 (EDL flashing + ADB)
 ├ USB1 (115/117) ─ SoC USB 2 host → nogn hub
 ├ PCIE0 x4 slot ─ SoC PCIe Gen4 x2 [S, rCore board] (lanes 2–3 NC; Gen4 x2 ≈ Gen3 x4 bandwidth)
 ├ PCIE1 x1 ─ SoC PCIe Gen3 (from the x2 link) [S, rCore board] → nogn Wi-Fi
 ├ CSI0 x2 / CSI2 x2 ─ SoC CSIPHY (8 D/C-PHY lanes on SoC [S, brief snippet])
 ├ GbE MDI0–3 ─ **on-module USB3→GbE bridge** (RTL8153-class [G]) on the SoC's USB 3.1 port
 │                 (no native MAC confirmed on the SoC)
 ├ DP1 lanes ─ SoC DP 1.4 (over the USB-C combo PHY [S, brief]) → DP, **not HDMI TMDS**
 ├ I2C1, CAM_I2C, I2S0, ~11 GPIO (1.8 V) ─ SoC QUP/GPIO
 └ on module: LPDDR5X x64 16 GB (1 package [G]), UFS 3.1 128 GB [G], PMICs, RTC xtal
```

## 2. Fit against nogn's 162 used pins (module_pins.csv)
| nogn use | kore | status |
|---|---|---|
| VDD_IN 5 V, ~8 A budget | QCS8550 peak ~10–15 W [G], so ≤ 3 A at 5 V | OK |
| POWER_EN 237, 100k pull-down | PMIC power-on input | OK [G] |
| FORCE_REC 214 jumper | EDL (FORCE_USB_BOOT) | OK [G] |
| PCIE0 x4 → NVMe | Gen4 x2 | OK at half the lanes, ~same bandwidth |
| PCIE1 x1 → Wi-Fi (AX210) | Gen3 x1 | OK [G] |
| CSI0 x2, CSI2 x2 + CAM_I2C (MAX9296A) | CSIPHY ×4+ | OK |
| USB0 → USB-C dev | USB 2 / EDL | OK |
| USB1 → hub | second USB 2 host | **check** that the SoC has 2 USB controllers [G] |
| GbE MDI 184–204 → PoE RJ45 | USB3→GbE bridge on module | OK, at the cost of the USB3 port |
| DP1 → HDMI type A (nogn) | DP only | **conflict**: same as the RK1. nogn needs a DP→HDMI bridge, a DP connector, or the panel via DSI |
| HDMI_CEC 94, HPD 96, DDC 98/100 | DP AUX/HPD | partial |
| I2C1 189/191 3.3 V | QUP I2C + level shift (SoC I/O 1.8 V [G]) | needs a level shifter on the module |
| I2S0 → amps | LPASS I2S/MI2S | OK [G] |
| GPIOs 118–218 (1.8 V) | TLMM GPIO | OK |
| PMIC_BBAT 235 | PMIC coin cell | OK [G] |

## 3. Board estimate
- 69.6 × 45 SO-DIMM, **10–12-layer any-layer HDI** [G]. Qualcomm 0.35–0.4 mm BGA plus LPDDR5X at 4200 MT/s.
- Heat: 10–15 W peak [G] through nogn's module plate and fan (≤ 26 mm budget).

## 4. BOM estimate (kore only)
| item | q1 | q100 | label |
|---|---:|---:|---|
| QCS8550 | $150 | $110 | [G] (no public price) |
| PMIC set (PM8550 family, 2–4 parts) | $40 | $25 | [G] |
| LPDDR5X 16 GB | $90 | $70 | [G] (DRAM prices high in 2026 [S, tomshardware DDR5]) |
| UFS 128 GB | $20 | $14 | [G] |
| USB3→GbE + misc, xtals, passives | $25 | $12 | [G] |
| PCB 10–12L HDI + assembly | $400 | $60 | [G] |
| **kore total** | **≈ $725** | **≈ $290** | [G] |

Compare: an Orin NX 16 GB is $999 (157 TOPS sparse); kore is ≈ $290 at q100 for 48 TOPS dense, and muni owns it.

## 5. Draft for Cam: request for chipset access (not sent)
> To: Arrow (or Avnet) Qualcomm IoT team
> Subject: QCS8550 chipset + PMIC access for a robotics compute module
> We're muni, a robotics company in [city]. We're designing a 69.6 × 45 mm compute module on the QCS8550 for our robots: about 100–500 units/yr initially [G], growing.
> We'd like:
> (1) access to the QCS8550 hardware documentation, reference schematics and layout guidelines through Qualcomm's IoT program;
> (2) availability, MOQ and lead time for QCS8550 (QCS-8550N-0-PSP1890+HS-MT-02-0-AC) plus its PMIC set and the recommended LPDDR5X/UFS;
> (3) BSP access (Qualcomm Linux) and any design-service partners you recommend.
> Can we set up a call?

## 6. Open
- the chipset program: terms, NDA, MOQ
- SoC Ethernet MAC: does one exist?
- USB controller count
- I/O voltages
- whether PCIe Gen4 x2 + Gen3 x2 is the SoC's full set
- DP vs nogn's HDMI (talk to the nogn session)
- thermal at 15 W in skul's head

## 7. nogn's answer (nogn session, 2026-12-17, against module_pins.csv @ 74ce4c8)
**Works, except the display.** kore must provide:
- **A DP→HDMI bridge on kore** (or a DP++ level shifter, if the SoC's DP is dual-mode). nogn drives DP1 (63–83) as HDMI TMDS into an HDMI-A jack for the Waveshare 3.4" panel. nogn has no room for the bridge (44 parts over), the panel is HDMI-only, and nogn routes no DSI pins.
- **2.2k pull-ups to 3.3 V on I2C1 and CAM_I2C**, on the module, per the Jetson spec. nogn fits none of its own.
- **3.3 V-tolerant open-drain pins:** PCIE_WAKE 179, PCIE0_CLKREQ 180 (10k pull-up to +3V3_M2 on nogn), and the PCIe1 CLKREQ 182 / PERST 183.
- **POWER_EN that accepts ~3.0 V** (3.3 V minus a Schottky drop, through a diode-OR, with 100k to GND).
- **CSI on the Jetson devkit mapping:**
  - CAM0 data on 4/6 and 16/18, clock on 9/11 (CSI1_CLK).
  - CAM1 on CSI2 22/24 and 34/36, clock 28/30.
- **A second USB 2 host.** Without it nogn loses the mic array and display touch.
- **PMIC_BBAT 235:** nogn has a CR1220 there. kore may charge-block it but must not drive it.

Also from nogn:
- SYS_RESET 239 and MODULE_ID 217 are NC.
- PWR_HOLD 127 and PD_IRQ 128 are 1.8 V GPIOs.
- NVMe at Gen4 x2 is fine.
- 15 W is fine for heat (skul is budgeted for 40 W).

## 8. Open risks worked (2026-12-17)
Source: upstream Linux `arch/arm64/boot/dts/qcom/sm8550.dtsi`. qcs8550.dtsi includes it, so it's the same silicon. Stock is CircuitHub, same day.

**R1. Only one USB controller. Confirmed, and it breaks the section 1 plan.**
- sm8550.dtsi has only `usb_1` (dwc3), with an eUSB2 HS PHY and a USB3/DP combo PHY. The combo PHY's SS lanes are shared with DP0.
- So there is no second USB 2 host. The one port is either a device (EDL/flash) or a host, not both.
- eUSB2 isn't USB 2 at the pins, so it needs a **repeater**: NXP **PTN3222**, 35k in stock.

**Fix: hang everything off PCIe instead.** PCIe is confirmed: `pcie0` Gen3 x2 and `pcie1` Gen4 x2, two controllers.
- `pcie1` Gen4 x2 → PCIE0 pins → NVMe. Unchanged.
- `pcie0` Gen3 x2 → **PCIe switch** (Diodes **PI7C9X2G404**, 4-port Gen2, 925–1,398 in stock). The switch feeds:
  - the AX210 Wi-Fi on PCIE1 pins (x1)
  - a **GbE NIC**, **Intel I210-IT** (2,866 in stock) → MDI 0–3. This replaces the RTL8153.
  - a **USB 3 xHCI**, **Renesas µPD720202** (1,653 in stock) → USB1 pins → nogn's hub. This is the second USB host.
- Native `usb_1` → PTN3222 → USB0 pins (device, EDL, ADB). Its SS lanes are left to DP.

**R2. Display.**
- One DP controller (`mdss_dp0`), on the USB-C combo PHY. Qualcomm alt-mode DP isn't known to support dual-mode (DP++) [G], so a passive HDMI level shifter (TI TDP158, in stock) is **not safe**.
- **Fix:** a **DSI → HDMI bridge, Lontium LT9611UXC**, from `mdss_dsi1`. It's the bridge Qualcomm's own RB5 reference board uses [G, from memory], and Linux has a driver (`lt9611uxc`).
  - 0 in Western stock; buy from LCSC or a Lontium agent (to check).
  - Fallback: DP0 → an active DP→HDMI bridge, e.g. Parade PS176 (not found at CircuitHub).

**R3. PMIC chipset.** Upstream boards show what kore needs:
- Core set: **PMK8550** (clock), **PM8550**, **PM8550VS** ×1–4, **PM8550VE**. PM8550B (charger) and PMR735D are optional.
  - RB5 Gen2 uses the full set (PM8550VS ×4).
  - The IMDT QCS8550 SOM drops PM8550B, which fits kore: no battery on the module.
- **All 0 stock** (PMK8550, PM8550, PM8550VS). They only come through Qualcomm allocation.
- Still blocked on the chipset request (section 5); add the PMIC part list to it.

**R4. Ethernet MAC.** Confirmed: none in sm8550.dtsi, so the NIC goes on PCIe as above.

**R5. PCIe set.** Confirmed: exactly 2 controllers, 2 lanes each, Gen3 + Gen4. Nothing spare beyond the switch.

**Cost and area added by these fixes** [G]:
| part | cost (q100) | area |
|---|---:|---:|
| PI7C9X2G404 (LQFP-128!) | ~$15 | big |
| I210 | ~$6 | |
| µPD720202 | ~$4 | |
| LT9611UXC | ~$5 | |
| PTN3222 | ~$0.5 | |
| **total** | **~$30** | **~250–300 mm²** |

kore becomes ≈ **$320 q100**. The switch's LQFP-128 is too big for 69.6 × 45, so look for a QFN/BGA switch, e.g. ASMedia ASM1184e or Diodes PI7C9X3G606 QFN (to check).

**Still open:** PMIC access, LT9611UXC sourcing, a smaller PCIe switch, thermal for the extra ~3 W [G], and I/O voltages (datasheet).

## 9. The remaining risks (2026-12-17)
**PCIe switch → Diodes PI7C9X3G606GP, FC-LFBGA-144 (~10 × 10 mm [G]).**
- Gen3, 6-port / 6-lane. 7,775 + 554 in stock.
- Gen3 matches pcie0, with ports to spare (e.g. a second NVMe or Wi-Fi later).
- Alternative: PI7C9X2G304 aQFN-136, 3 ports (4,386 in stock). It has only 2 downstream ports, so it would mean µPD720202 port 2 → RTL8153 for Ethernet in place of the I210.
- The ASM1184e isn't listed at CircuitHub.
- A bonus of the switch: the PCIe sideband for the AX210 (CLKREQ/PERST/WAKE) runs at the switch's 3.3 V I/O [G], not the SoC's 1.8 V. That clears nogn's 3.3 V-tolerance ask for PCIE1. PCIE0's sideband pins (179/180) go to the SoC and still need translation.

**LT9611UXC sourcing.**
- JLCPCB C2833766: ~$8.11 q1, ~$5.44 at 100+. Marked "unavailable for purchase, usable in assembly" [S, jlcpcb].
- So build kore at JLC with their stock, or buy from a Lontium agent.
- Risk: medium. Fallback: an active DP→HDMI bridge on DP0.

**I/O voltages.**
- Qualcomm pad groups are typically 1.8 V for control/peripheral I/O [S, docs.qualcomm.com pin-definition pages, part not confirmed]. Treat all TLMM pins as 1.8 V and not 3.3 V tolerant [G] until the datasheet arrives.
- On-module translation kore needs:
  - I2C1 + CAM_I2C: 2 × TCA9406/PCA9306-class translators, with the 2.2k pull-ups to 3.3 V on the module side.
  - PCIE0 sideband 179/180: open-drain translator (or FET), to tolerate 3.3 V.
  - POWER_EN (~3.0 V in): resistor divider or comparator into PMIC PON.
  - GPIOs 118–218, fan PWM, I2S: 1.8 V, which already matches nogn.

**Thermal.**
- SoC ~10–15 W [G], plus ~3 W for the switch, NIC, xHCI and bridge [G], so ≤ 18 W.
- nogn and skul are budgeted for a 40 W Orin (nogn session). OK.
- On kore: the SoC sits under nogn's plate, with no separate heatsink.

**PMIC chipset: still blocked, can't be resolved without Qualcomm.**
- Parts: PMK8550, PM8550, PM8550VS ×1–4, PM8550VE. All 0 at Western distributors.
- Next action: Cam sends the section 5 request, with this list added.

### Updated BOM delta (q100, [G])
| part | cost |
|---|---:|
| PI7C9X3G606 | $12 |
| I210 | $6 |
| µPD720202 | $4 |
| LT9611UXC | $5.4 [S] |
| PTN3222 | $0.5 |
| translators | $1.5 |
| **total** | **≈ $30** |

**kore ≈ $320 q100.**

### Risk table
| risk | status |
|---|---|
| second USB host | **solved** (µPD720202 on PCIe) |
| Ethernet | **solved** (I210 on PCIe) |
| PCIe count | **solved** (Gen3 switch, BGA-144) |
| HDMI | **solved on paper** (LT9611UXC; sourcing medium) |
| I/O voltage | **planned** (translators; confirm with datasheet) |
| thermal | **OK** |
| **PMICs + docs** | **blocked on Qualcomm** |

## 10. Way around the PMIC block: solder down a QCS8550 core module (2026-12-17)
The QCS8550 datasheet and the PMIC parts aren't public; nothing turned up online. But two vendors sell **solder-down QCS8550 cores that include the PMICs, LPDDR5X and UFS**:

| core | size | package | integrated | input | buy | label |
|---|---|---|---|---|---|---|
| **Radxa rCore-Q8550** | **36 × 32 mm** | **516-ball BGA** | SoC, ≤16 GB LPDDR5X, 128 GB UFS 3.1, 32 MB NOR (PMICs implied, not stated) | not stated | "Approved Partners only", contact sales; supported until Jul 2033 | [S, radxa product page + brief] |
| **Lantronix Open-Q 8550CS SOM** | 33 × 39 × 3.85 mm | LGA | SoC, 12 GB LPDDR5X, 256 GB UFS, **PMIC + charging on SOM** | **3.7 V nominal** | contact sales; CircuitHub shows the related QC8550-1AP-EO at 850 in stock | [S, Lantronix brief] |

Both carry the same SoC I/O, so section 8's PCIe switch, I210, µPD720202 and PTN3222 plan still holds:
- PCIe Gen4 x2 + Gen3 x2
- one USB 3.1/DP combo port plus eUSB2
- 2 × 4-lane DSI
- 6–8 CSI

**What this changes for kore:** kore becomes an SO-DIMM carrier around the core, still 69.6 × 45.
- 36 × 32 leaves ~33 × 45 mm [G] for the switch, NIC, xHCI, LT9611UXC, translators and the 5 V → core buck.
- No Qualcomm PMIC allocation needed. The core vendor covers the docs (pinout, footprint, layout guide).
- Layer count likely drops to 8 layers [G]: the core breaks the SoC's 0.35 mm pitch out to a coarser BGA/LGA.

**Cost:** the core is maybe $180–250 at q100 [G], versus ~$290 for chip-down. Kore total ≈ **$260–330**, much less risk, and still ours.

**Recommended:** kore v1 = **rCore-Q8550 + our carrier** (smallest, BGA). Fallback: the Lantronix 8550CS (3.7 V in, PMIC confirmed). Keep chip-down QCS8550 as kore v2 once there's volume and Qualcomm access.

**Next:** a sales inquiry to Radxa (price, MOQ, pinout/footprint docs, carrier reference). This is vendor contact, so it's Cam's call.

## 11. Cam: "we need to find something open" (2026-12-17)
**Open** means public datasheet, TRM, PMIC and reference schematics, with no NDA or allocation. That rules out the QCS8550, chip-down or core: Qualcomm docs are gated.

| option | NPU | CPU | open? | stock (CircuitHub) | price | label |
|---|---|---|---|---|---|---|
| **TI TDA4VH / AM69A** (J784S4, FCBGA1414) | **32 TOPS** | 8 × A72 | **yes**: public TRM, datasheet, TPS6594 PMIC (2k+ in stock), open EVM schematics | TDA4VH 8; AM69A 0 (18-wk lead at Digi-Key) | ~$452 (Octopart AM69A) | [S] |
| TI TDA4VM / AM68A (J721E/J721S2) | 8 TOPS | 2 × A72 | **yes**; BeagleBone AI-64 is fully open hardware | 489 / 230 | ~$100? | [S] stock, [G] price |
| Rockchip RK3588 + M.2 NPU (Hailo-8/DX-M1) | 6 + 13–25 | 4 × A76 + 4 × A55 | mostly: datasheet, TRM and RK806 docs circulate publicly; Rock 5B schematics public | LCSC ~40 | $66 + ~$150 card | [S] |

**The trade-off:**
- Only TI is truly open, and only the J784S4 (TDA4VH/AM69A) has a strong NPU. It's expensive (~$450 a chip) and thin on stock (8 now; 18-week lead time).
- In-stock TI (TDA4VM/AM68A) is open but has only 8 TOPS and a weak CPU.

## 12. RK3668 research → kore v1 target; kore v0 = RK3588 (Cam, 2026-12-17)
**RK3668**, per the Rockchip "RK3668 Application" REL02 deck (2026-10-09) as relayed by [CNX 2026-11-17](https://www.cnx-software.com/2026/11/17/rockchip-rk3668-switches-to-cortex-a725-and-cortex-a520-cores-engineering-samples-planned-for-q1-2027/), [LinuxGizmos](https://linuxgizmos.com/rockchip-rk3668-targets-edge-ai-with-44-tops-npu-and-pcie-5-0/) and [ArmSoM](https://www.armsom.org/post/rk3668-application-guide-44-tops-npu-all-9-slides-and-pdf-download). All three come from one deck; I didn't read the slides themselves.

| | RK3668 | RK3588 (kore v0) |
|---|---|---|
| node | 6 nm | 8 nm |
| CPU | 6 × A725 2.5 GHz + 2 × A520, ~214 kDMIPS (~2× RK3588) | 4 × A76 + 4 × A55, ~105 kDMIPS |
| GPU | Mali-G2 Pro MC4, ~1.2 TFLOPS | Mali-G610 MC4 |
| NPU | **44 TOPS INT8 sparse** (no dense figure; INT2–16, FP4–16) | 6 TOPS |
| memory | LPDDR5/5X-8533 x64 (68 GB/s) or LPDDR6 x96 (128 GB/s); addresses up to 64 GB | LPDDR4X/5 x64, ≤32 GB |
| PCIe | Gen5 (x4 + 2 × x2 + x1…) and Gen3 (x4…), shares combo PHYs | Gen3 x4 + Gen2 x1 ×3 |
| USB | USB 3.2 10G + Type-C/DP, 2 × USB 3.0, **USB 2 OTG + 2 × USB 2 host** | 2 × USB 3 + USB 2 ×2 |
| Ethernet | **2 × RGMII** + 10G XGMII | 2 × RGMII |
| display | **2 × HDMI 2.1**/eDP/DP combo, DSI, DP over C | HDMI 2.1, eDP, DP ×2, DSI ×2 |
| CSI | 4 × C/D-PHY (4-lane or 2 × 2-lane each) | 4-lane ×2 + 2-lane ×4 (D-PHY) |
| package | **0.65 pitch** (size and ball count TBD) | FCBGA1088, 0.65 mm |
| PMIC | not stated | RK806 + RK860 |
| dates | **ES Q1 2027**; mass production and price not announced | shipping |

**The key finding:** the RK3668 fits nogn **natively**, with no bridges:
- native HDMI TX for the panel
- native RGMII → module PHY for MDI
- 2 native USB 2 hosts
- PCIe Gen5/Gen3 x4 for NVMe

The RK3588 does too, the same way the RK1 does. So kore v0 (RK3588) and v1 (RK3668) share one architecture, and the QCS8550's PCIe-switch / I210 / xHCI / LT9611 stack goes away.

**Plan: kore v0 = RK3588, built as a dry run for v1 (RK3668).**
- **Same everything except the SoC:**
  - SO-DIMM 260 board, 69.6 × 45
  - edge pin map = Turing RK1 (nogn's contract)
  - stackup, power entry, PHY, eMMC/UFS, I2C pull-ups, level shifters
- Keep a **0.65 mm BGA fanout** strategy (both chips); no 0.4 mm HDI.
- Pick **LPDDR5** for v0. It's the RK3668's minimum memory type, so we learn the routing once.
- v0 parts:
  - RK3588 (LCSC ~$66)
  - RK806-1 + RK860-2/-3 (brain-board power tree, reused)
  - LPDDR5 x64 8–16 GB
  - eMMC 64 GB
  - RTL8211F PHY (as RK1)
  - 2.2k pull-ups to 3.3 V
  - level shifts per nogn
- Reference schematics:
  - Rockchip RK3588 EVB / Radxa ROCK 5B (public)
  - rose brain board (power, DDR)
  - RK1 device tree (pin functions)
- Expected q100 [G]:
  | item | cost |
  |---|---:|
  | SoC | $66 |
  | PMICs | $8 |
  | 16 GB LPDDR5 | $70 |
  | eMMC | $10 |
  | PHY + misc | $10 |
  | PCB 10L + assembly | $50 |
  | **total** | **≈ $215** (vs RK1 16 GB ~$300 [G]) |

**v1 watch:** RK3668 ES in Q1 2027. Track:
- package size/balls
- PMIC (likely a new RK8xx)
- price
- the BSP

Ask Radxa/ArmSoM for ES access only on Cam's go.
