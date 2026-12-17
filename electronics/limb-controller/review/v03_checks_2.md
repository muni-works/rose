# v03 checks 2: Jetson power, charger, buck, protector, hot-swap

Research only. TI datasheets were pulled from `https://www.ti.com/lit/ds/symlink/<part>.pdf` and read as text. Prices come from the `tieredPriceList` JSON on `https://www.ti.com/product/<PART>` (read 2026-12-16, USD). A range such as "a–b" covers the orderable variants.
**analog.com, arrow.com and mouser timed out from this network. Every ADI (LTC) figure and the primary NVIDIA PDFs below are therefore UNVERIFIED.**

## 1. Jetson Orin Nano / Orin NX module (260-pin SO-DIMM)

| Item | Finding | Source | Status |
|---|---|---|---|
| Orin Nano VDD_IN | Nominal **5 V only**. MODULE_ID is pulled low on the Nano. Do not apply 12 V. | NVIDIA staff (hiwata), forums.developer.nvidia.com/t/380399 (Aug 2026) | secondary (NVIDIA staff). DS-11105 not read (arrow.com timeout) |
| Orin NX VDD_IN | **5–20 V** (MODULE_ID floating on the NX) | same thread; a forum post cites Design Guide DG-10931 v1.5 "5–20 V" | secondary. DS-10712 not read |
| Older/preliminary Orin datasheet copy | "Supported power input 5 V–20 V" for the Nano family | search snippet, connecttech.com/ftp/pdf/nvidia_jetson_orin_datasheet.pdf | superseded or conflicting, unverified |
| Display I/O | DP and HDMI are confirmed (Jetson Linux r36.4 dev guide, "HDMI Support" and "Configuring pinmux of I2C and DP1_AUX"). The devkit has DP only ("the only display output"). | docs.nvidia.com/jetson/archives/r36.4/DeveloperGuide/HR/JetsonModuleAdaptationAndBringUp/JetsonOrinNxNanoSeries.html ; docs.nvidia.com/jetson/orin-nano-devkit/user-guide/latest/hardware_layout.html | verified for DP/HDMI |
| MIPI DSI on the 260-pin module | No source read confirms DSI. Neither NVIDIA page read mentions DSI or eDP. I believe it is not exposed (DP/HDMI/eDP only), but this has not been checked. | DG-10931 display chapter (mouser.lt copy timed out) | **UNVERIFIED** |

**Recommendation:** treat VDD_IN as 5 V for the Nano. If one carrier must take both modules, run a 5 V rail or use MODULE_ID detection. Do not plan on DSI until DG-10931 confirms it.

## 2. Orin Nano devkit carrier P3768

| Item | Finding | Source | Status |
|---|---|---|---|
| DC jack | 5.5 × 2.5 mm barrel | hardware_layout.html (above) | verified |
| DC jack input range | **9–20 V**, per a forum quote of the Carrier Board Spec §1.2. DCJ_IN max is 4.2 A (Table 5-2). Other posts say 7–20 V. | forums.developer.nvidia.com (the search results above) | secondary, unverified against the spec PDF |
| Supplied adapter | **19 V**. "About 2.37 A" (45 W) is a user's report only. | forum posts | unverified |

## 3. TI BQ25713 (SLUSD83C, rev May 2023)

| Item | Value | Ref |
|---|---|---|
| Input operating voltage | **3.5–24 V**. USB-PD input supported. | p1 §1 Features |
| Abs max VBUS/ACP/ACN/VSYS/SRP/SRN | –0.3 to **30 V** | §8.1 Absolute Maximum Ratings |
| 20 V PD input | OK: 20 V < 24 V operating and < 30 V abs max | §1, §8.1 |
| Cell count | 1S–4S. **3S NVDC: yes** (narrow VDC buck-boost, BATFET/Vmin active protection) | §1; §9 MinSystemVoltage, p~50 |
| VSYS max regulation range | 1.024–19.2 V (VSYSMAX_RNG) | §8.5 Electrical Characteristics, "MAX SYSTEM VOLTAGE REGULATION" |
| VSYS min regulation range | 1.024–19.2 V. MinSystemVoltage register range 2.88–19.2 V (LSB 64 mV) | §8.5 ; register map 0D/0Ch |
| Price | $2.87–3.64 (1–99); $1.42–1.80 (1ku) | ti.com/product/BQ25713 |

**Recommendation:** BQ25713 fits a 20 V PD input with a 3S NVDC system.

## 4. Wide-input sync buck, 9–58 V in (60 V tolerant), 12 V at ≥4 A

| Part | Type | VIN operating | VIN abs max | Notes | Price 1–99 / 1ku | Ref |
|---|---|---|---|---|---|---|
| **TI LM5145** | sync buck controller, external FETs | 6–75 V | 105 V (VIN, as printed) | VOUT 0.8–60 V. 100 kHz–1 MHz. Current set by the FETs, so 4 A+ is easy. | $3.70–5.70 / $1.83–2.82 | SNVSAI4B (Nov 2020) p1 §1, §6.1, §6.3 (VIN 6–75 V) |
| TI LM5146 | sync buck controller | 5.5–100 V | 100 V | Functional-safety capable. 0.8–60 V out. | $3.86–4.43 / $1.91–2.20 | SNVSBV0A (Jun 2021) p1 §1, §6.1 |
| ADI LT8645S (alt.) | 65 V, 8 A monolithic Silent Switcher | 3.4–65 V | — | Single chip, no external FETs | — | **UNVERIFIED** (analog.com unreachable) |

**Recommendation: LM5145.** 75 V operating gives margin over a 60 V tolerance. Use 80–100 V-rated FETs.

## 5. 3S Li-ion protector/AFE with ship mode (FETs off until charger attach)

| Part | Cells | Ship mode | Exit | Ratings | Price 1–99 / 1ku | Ref |
|---|---|---|---|---|---|---|
| **TI BQ76905** | 2S–5S monitor + protector (I2C), low-side NFET drivers | SHUTDOWN (<1 µA typ): CHG/DSG off, all off. Entered by a SHUTDOWN() command sent twice, or on low VBAT/temperature. | **Rising edge on TS or VC0** (V_WAKEONTS 0.65–1.2 V). Charger detect must be wired to make this edge. | BAT abs max 40 V; VBAT 3–27.5 V operating | $2.02 / $0.90 | SLUSE97 (Nov 2023) §7.8.1 Fig 7-6, §7.8.5 p39; §6.1, §6.3 |
| TI BQ77915 | 3S–5S stand-alone protector (no MCU), low-side FETs | HIBERNATE (2 µA): PRES floating | **PRES driven high.** Fig 9-4 ties PRES to PACK+ through R2 so a system or charger brings it out. Exit deglitch 10 ms. | VDD abs max 36 V; operating 3–25 V | $1.97–2.36 / $0.88–1.05 | SLUSCU0L (Aug 2023) §9.3.5 Fig 9-4; §7.1, §7.3; tPRES_DEG_EXT |

**Recommendation:** use **BQ77915** for a host-free, true charger-attach wake. Use **BQ76905** if the MCU will drive the AFE; it needs a small circuit so charger attach produces a TS/VC0 edge.

## 6. Hot-swap / inrush + current limit, 7–60 V operating, ≥75 V abs max, 45 A with external FETs

| Part | Operating V | Abs max | Active current limit? | Notes | Price 1–99 / 1ku | Ref |
|---|---|---|---|---|---|---|
| TI LM5069 | **9**–80 V | 100 V | yes (power-limit/SOA + circuit breaker) | Fails the 7 V min | $3.41 / $1.86 | SNVS452G p1, §7.1 |
| TI LM5066I | **10**–80 V | 100 V | yes (26/50 mV ILIM, SOA, PMBus) | Fails the 7 V min | $7.69–9.23 / $4.18–5.02 | SNVS950C p1, §7.1, §7.3 |
| TI TPS1663 | 4.5–60 V | 67 V | yes (0.6–6 A integrated) | 6 A integrated FET; fails both the 45 A and 75 V requirements | $5.06–5.34 / $2.26–2.43 | SLVSET9G p1 |
| TI TPS1685 | **9**–80 V | 90 V (92 V at 25 °C) | yes, integrated 20 A stackable | 3 in parallel needed for 45 A; fails the 7 V min | — | SLVSHA1D p1, §6.1 |
| TI LM5060 | 5.5–65 V | 75 V | **no.** VDS circuit breaker only; inrush set by gate dv/dt | Meets 7 V and 75 V; trips instead of limiting | — | SNVS628H p1, §6.1 |
| TI LM74930-Q1 | 4–65 V | 70 V (A, C, VS, CS+, CS–, ISCP) | **no.** Overcurrent/short-circuit circuit breaker; back-to-back FETs (ideal diode + surge stopper) | Fails the 75 V abs max | — | SNOSDF6 (Oct 2023) p1, §6.1 |
| **TI TPS4811-Q1 (TPS48111Q1)** | **3.5–80 V** | **100 V** | breaker style: two-level IWRN/ISCP with TMR timer, 1.2 µs short-circuit trip, IMON. Inrush via a pre-charge switch driver (TPS48111). Not a linear constant-current limit. | 3.7 A/4 A gate drive for parallel FETs; good fit for 45 A | — | SLUSEE5E (Apr 2026) p1 §1 |
| ADI LTC4364 | 4–80 V (from memory) | ~100 V | yes (surge stopper + current limit with timer) | — | — | **UNVERIFIED** |
| ADI LTC4368 | 2.5–60 V (from memory) | 100 V / –40 V | breaker, no linear limit; back-to-back FETs | — | — | **UNVERIFIED** |
| ADI LTC4380 | 4–72 V (from memory) | ~80 V | yes (low-Iq surge stopper, current limit). Intended for low-current/integrated-FET use; poor fit for 45 A | — | — | **UNVERIFIED** |

**Recommendation:** **TPS48111Q1.** It meets 7–60 V operating with a 100 V abs max, and its pre-charge path plus breaker suits a 45 A bus with parallel FETs. If a true linear current limit is mandatory, check **LTC4364** first; its datasheet is unverified here. No TI linear-limit hot-swap controller found operates down to 7 V (LM5069/LM5066I start at 9–10 V).
