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
USB-C ─ TPS25751D (PD sink ≤20 V 5 A) ─ VBUS_PD ─ 10 mR ─ BQ25713 4-FET buck-boost ─ VSYS_CHG ─ LM74700 ─┐
XT30 ─ 10 A fuse ─ BAT_P ─ 10 mR ─ BATFET ┘   (BQ77915 low side: 1 mR shunt + 2 back-to-back N-FETs)    ├─ VSYS_OR
dock VBUS ≤54 V ─ TVS ─ Schottky ┐                                                                       │
hat VBAT ≤54 V  ─ TVS ─ Schottky ┴─ VWIDE ─ LM5145 (9–58 → 12 V, ~5 A) ─ V12 ─ LM74700 ─────────────────┘
VSYS_OR ─ TPS56C215 → +5V_MOD (VDD_IN)   ─ TPS56C215 → +5V (hub, amps, fan, HDMI, mic)
        ─ TPS56C215 → +3V3_M2 (NVMe)     +5V ─ TPS629210 → +3V3 ─ AP2112 → +1V8
```

### LM5145 (SNVSAI4B, 6–75 V operating, kept)
fsw 300 kHz: RRT = 10⁴/300 = 33.2 k (Eq 3). UVLO on 10 V/off 9 V: RUV1 = ΔV/10 µA = 100 k, RUV2 = 100k·1.2/(10−1.2)
= 13.7 k (Eq 1–2). VOUT = 0.8·(1 + 140k/10k) = 12.0 V. L = 15 µH → ΔIL = 12·(1−12/58)/(15 µ·300 k) = 2.1 A at 58 V.
ILIM (RDS(on) mode, Eq 6): (7 A − 1.06 A)·12.1 mΩ / 200 µA = 357 Ω; CILIM = 6 ns/357 Ω ≈ 18 pF. SS 47 nF → 3.8 ms.
tON at 58 V = 0.21/300 kHz = 690 ns ≫ 40 ns min. FETs CSD19537Q3 (100 V). Comp network (10 k / 22 n / 100 p) is a
placeholder **[est]**: run the LM5145 quickstart calculator. Below ~13 V in it is in dropout (V12 ≈ VWIDE).

### Others
- TPS56C215 ×3: VREF 0.6 V; 5 V = 73.2k/10k, 3.3 V = 45.3k/10k; MODE 82k/51k = DCM, ILIM, 800 kHz (Table 6-3);
  VIN max 17 V vs VSYS_OR ≤ 12.6 V.
- BQ25713 (SLUSD83C): RAC 10 mΩ, ILIM_HIZ 3.0 V → 5 A input cap; CELL_BATPRESZ 55 % VDDA = 3S; IADPT 137 k for 2.2 µH;
  COMP1/2 **[est]**. Configured by the TPS25751 over I2Cc (TPS25751 lists BQ25713 as supported).
- TPS25751D: SafeMode boot, patch from a 64 KB EEPROM on I2Cc (Table 8-6: ADCIN1 → LDO_3V3, ADCIN2 → GND).
  Module talks to it on I2C1 (I2Ct) + PD_IRQ.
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
- Mic mute: SW1 pole A → TPS22918 ON (XVF3800 5 V), no GPIO in the path; pole B → 1 k → GPIO03 (status only).
- E-stop: SN74AUP1T34, nerv 3.3 V → module 1.8 V, one direction only.
- Hat link: TXS0108E (UART, SPI, sync), GbE MDI0/1 through 100 nF, USB 2 FS via the hub, ID EEPROM owned by nerv.
- USB2514B: up = module USB1; DN1 XVF3800, DN2 hat, DN3 dock, DN4 disabled. Module USB0 → USB-C (recovery/device).
- M.2 M-key PCIe x4 on PCIE0, 220 nF on host TX. CSI0 → cam0, CSI2 → cam1 (2 lanes each).
