# nx-hat v0.1 design notes

Spec: `../limb-controller/review/nx-hat.md` (+ "Head stuffing"), `review/decisions.md`, `review/v03_checks_2.md`,
skul pack: rose `39e88ff:battery/SKUL-PACK.md`.

## The two questions

- **VDD_IN.** Not verified against NVIDIA: DS-11105 / DS-10712 / DG-10931 are behind the NVIDIA developer login and
  were not read. Secondary sources: NVIDIA staff on forum t/380399 says Orin **Nano is 5 V only** and NX is 5–20 V
  (MODULE_ID tells them apart); the Antmicro open baseboard (rev 1.3.4, `som.kicad_sch`) annotates VDD_IN "5.0V to 20V".
  **Design takes the conservative case:** a dedicated 5 V / 12 A buck (U5, TPS56C215) feeds VDD_IN for both modules.
  NX at 5 V draws ~8 A at 40 W, so U5's 12 A part and L2 (XAL6030 1.5 µH) are sized for it.
- **DSI.** The 260-pin connector *has* DSI_D0/D1/CLK pins (70, 72, 76, 78, 82, 84 in the Antmicro symbol), but DSI
  support on Orin NX/Nano is unverified (believed unsupported; the devkit exposes DP only, Jetson Linux r36.4 documents
  DP and HDMI). **Design: DP1 → HDMI type A** (J34), DSI pins left unconnected. A DSI panel then needs an HDMI→DSI
  bridge; the bridge footprint is **not** on this board (TC358870-class is BGA and needs its own pinout source) — it
  is an open item, alternative is an HDMI-input panel.

## Power tree

```
USB-C ─ TPS25751D (PD sink ≤20 V 5 A) ─ VBUS_PD ─ LM74700 ┐
                                       V12 ─ LM74700 ┴ CHG_VIN ─ 10 mR ─ BQ25713 buck-boost ─ VSYS_CHG ─ LM74700 ─┐
XT30 ─ 10 A fuse ─ BAT_P ─ 10 mR ─ BATFET ┘   (BQ77915 low side: 1 mR shunt + 2 back-to-back N-FETs)          ├─ VSYS_OR
dock VBUS ≤54 V ─ TVS ─ Schottky ┐                                                                              │
hat VBAT ≤54 V  ─ TVS ─ Schottky ┴─ VWIDE ─ LM5145 (9–58 → 12 V, ~5 A) ─ V12 ─ LM74700 ────────────────────────┘
VSYS_OR ─ TPS56C215 → +5V_MOD (VDD_IN)   ─ TPS56C215 → +5V (hub, amps, fan, HDMI, mic)
        ─ TPS56C215 → +3V3_M2 (NVMe)     +5V ─ TPS629210 → +3V3 ─ TLV75801 → 2.09 V ─ TLV75801 → +1V8
```

### LM5145 (SNVSAI4B, 6–75 V operating, kept)
fsw 300 kHz: RRT = 10⁴/300 = 33.2 k (Eq 3). UVLO on 10 V/off 9 V: RUV1 = ΔV/10 µA = 100 k, RUV2 = 100k·1.2/(10−1.2)
= 13.7 k (Eq 1–2). VOUT = 0.8·(1 + 140k/10k) = 12.0 V. L = 15 µH → ΔIL = 12·(1−12/58)/(15 µ·300 k) = 2.1 A at 58 V.
ILIM (RDS(on) mode, Eq 6): (7 A − 1.06 A)·12.1 mΩ / 200 µA = 357 Ω; CILIM = 6 ns/357 Ω ≈ 18 pF. SS 47 nF → 3.8 ms.
tON at 58 V = 0.21/300 kHz = 690 ns ≫ 40 ns min. FETs CSD19537Q3 (100 V). Compensation is Type III, from Eq 15–16 / Table 9-4: 63.4k / 1.2n / 15p plus 5.23k + 270p across the
upper divider, with a 47 µF polymer (C27) on V12: fc ≈ 33 kHz, PM ≈ 62° (COMP.md). Below ~13 V in it is in dropout (V12 ≈ VWIDE).

### Others
- TPS56C215 ×3: VREF 0.6 V; 5 V = 73.2k/10k, 3.3 V = 45.3k/10k; MODE 82k/51k = DCM, ILIM, 800 kHz (Table 6-3);
  VIN max 17 V vs VSYS_OR ≤ 12.6 V.
- BQ25713 (SLUSD83C): RAC 10 mΩ, ILIM_HIZ 3.0 V → 5 A input cap; CELL_BATPRESZ 55 % VDDA = 3S; IADPT 137 k for 2.2 µH;
  COMP1/2 from the EVM (Fig 10-1, 2.2 µH): 40.2k/1800p/33p, 10k/680p/15p (COMP.md). Configured by the module
  over I2C1 (0x6B), not by the PD controller.
- TPS25751D: AlwaysEnableSink boot, patch from a 64 KB EEPROM on I2Cc (Table 8-6: ADCIN1 → LDO_3V3, ADCIN2 →
  LDO_1V5, I2C index #1, I2Ct address 0x20). Module talks to it on I2C1 (I2Ct) + PD_IRQ. PDOs and settings:
  TPS25751_CONFIG.md.

### Dock charging (Cam 2026-12-16: yes)
The charger input CHG_VIN is an ideal-diode OR of the PD sink (VBUS_PD, U17 + Q18) and the wide buck's 12 V
(V12, U18 + Q19), both LM74700 + CSD17578Q5A. The higher source wins: a 15 or 20 V PD contract charges from USB-C,
a 5 or 9 V contract loses to the 12 V dock. Reverse current is blocked both ways, so PD never back-feeds V12 and
the dock never back-drives VBUS. V12 also feeds VSYS_OR directly, so on dock the system load and the charger share
the LM5145's ~5 A; COMP.md has the budget (≈55 W worst-case system leaves little static charge headroom).

**Input-current limit.** The module writes BQ25713 IIN_HOST (0x0F, 50 mA LSB; COMP.md) from the source in use:
the PD contract current when VBUS_PD > V12 (read from the TPS25751 Active PDO), else 4.5 A minus the measured
system draw on V12 (start at 1.0 A). The ILIM_HIZ pin caps it at 5 A in hardware.

### I2C arbitration
One master, the module's I2C1 (PD_SCL / PD_SDA, 2.2k to +3V3, R60/R61), with two targets:
TPS25751 I2Ct at 0x20 and BQ25713 at 0x6B. No address clash (TPS25751 straps give 0x20–0x23). The TPS25751's
own controller port I2Cc is a separate bus that reaches only its patch EEPROM (24LC512 at 0x50); the BQ25713 is
not on it, and the EEPROM config must leave the PD controller's battery-charger application empty so it never
tries to drive one. So there is never a second master on either bus and no arbitration is needed. PD_IRQ and
the BQ25713 CHRG_OK / PROCHOT tell the module when to re-read.
- BQ77915 (SLUSCU0L): 3S (CCFG → VSS, VC5=VC4=VC3), CTRC/CTRD → VSS = enabled, RVDD 1 k, RTS_PU 10 k, RDSG/RCHG 4.53 k,
  RGS 1 M, RLD 470 k, RSNS 1 mΩ.

## Wake, hold, ship mode
- `POWER_EN` = CHRG_OK (charger attached) OR DOCK_PGOOD (LM5145 up: dock or nerv VBAT) OR PWR_HOLD (module GPIO04,
  via SN74AUP1T34 to 3.3 V), BAT54 diode-OR with 100 k pull-down.
- BQ77915 PRES (Fig 9-4) = VBUS_C OR V12 OR PWR_HOLD3 through 100k/100k/10k + BAT54s, 5.1 V zener clamp.
- Ship mode: software drops PWR_HOLD and shuts down; with no charger/dock, PRES floats and the BQ77915 hibernates
  after 4.5 s (FETs off, 2 µA). A charger or the dock brings it back (10 ms).
- On battery the board stays up only while the module holds PWR_HOLD; there is no button by design.

## Signals
- Mic mute: SW1 pole A → TPS22810 ON (XVF3800 5 V), no GPIO in the path; pole B → 1 k → GPIO03 (status only).
- E-stop: SN74AUP1T34, nerv 3.3 V → module 1.8 V, one direction only.
- Hat link: TXS0108E (UART, SPI, sync), GbE MDI0/1 through 100 nF, USB 2 FS via the hub, ID EEPROM owned by nerv.
- USB2514B: up = module USB1; DN1 XVF3800, DN2 hat, DN3 dock, DN4 disabled. Module USB0 → USB-C (recovery/device).
- M.2 M-key PCIe x4 on PCIE0, 220 nF on host TX. CSI0 → cam0, CSI2 → cam1 (2 lanes each).
