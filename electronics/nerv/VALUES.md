# nerv: values (locked 2026-12-17, Cam OK)

## Inputs these come from
- **torc A24:** chain rated 10 A continuous / 20 A short peaks through the board. Switched-bus capacitance about 107 µF per torc.
- **XT30PW(2+2):** 15 A rated, 30 A for 1 min.
- **XT90PW(2+2):** 30 A rated, 60 A for 1 min.
- **hart 12S:** 36 V BMS cutoff, sags to 28–32 V on 50 A peaks; regen capped at 5 A (pro) / 10 A (max).

## Pack input
| Item | Value | Why |
|---|---|---|
| Fuse | **OPEN, see "F1" below.** Fitted today: Littelfuse `0456040.DR`, 40 A, 72 V, very fast, 600 A at 60 V DC | Last-resort backup only; the hot-swap limits first. Slow-blow is not needed: inrush is about 1 A |
| Hot-swap limit (`U2`, TPS48111) | **30 A continuous circuit-breaker, 50 A trip after 0.5 s** | XT90 rating, and lets hart's 50 A peaks through |
| Inrush | **Pre-charge through `Q4` and `R10` (47 Ω), then `Q2`/`Q3` turn on with almost no voltage across them** | At most 48 V / 47 Ω ≈ 1 A. `Q2`/`Q3` must never start the bus linearly: at 48 V the IPT015N10N5 is only good for about 1 A for 10 ms (datasheet SOA, 25 °C case), so the old "1 A for 50 ms in the FET" is outside its limits. Ports start one by one behind their own eFuses |
| UV | **28.9 V on / 27.2 V off** (R11 470k, R12 20.0k). Worst case 27.9-30.0 V on, 26.4-28.2 V off (1 % parts, SLUSEE5E limits) | Below hart's 30.4 V trip |
| Logic start | **29.5 V on / 27.5 V off** (R20 100k, R21 5.36k). Worst case 28.0-31.0 V on, 26.0-28.8 V off (1 % parts, LM5164 limits) | Holds the logic off until the bus is nearly charged |
| OV | **None.** The TPS48111 has no OV pin | See "Regen" below: nothing on nerv holds the bus down |
| TVS | **SMBJ58A** (64.4 V min breakdown) | Doesn't conduct in the brake band. Check the clamp (93.6 V) against every 48 V part's abs max: TPS48111 100 V, INA228 85 V (**fails, needs a series R / zener on its VBUS pin**), LM5155 / TPS23881 TBD |

## Rev A3: input shunt RS1 = 1 mΩ (Cam OK 2026-12-22)
The 0.5 mΩ `WSK25120L500FEA` has no JLC stock, so RS1 is now Vishay **`WSK25121L000FEA`** (1 mΩ ±1 %, 2512 4-terminal, same land, LCSC C4248455). The hot-swap and INA228 values were re-derived for it.

| Item | Value | Working |
|---|---|---|
| TPS48111 IWRN (R4) | **37.4k** → 31.8 A | 11.9 × 100 / (0.001 × 32 A) = 37.2k (was 75k) |
| TPS48111 ISCP (R3) | **4.64k** → 79.6 A | SLUSEE5E Eq. 11: 80 A × 1 mΩ / 15.6 µA − 464 Ω = 4.66k (was 2.1k). I(ISCP) spans 13.7–17.6 µA, so the trip spreads about ±12 % |
| TPS48111 IMON (R5) | **2.49k** | Keeps 0.9 × RIMON / RSET × RSNS = 22.4 mV/A (was 4.99k, 22.5 mV/A) |
| INA228 ADCRANGE | **0** (±163.84 mV) | ADCRANGE = 1 is ±40.96 mV = ±41 A, which clips hart's 50 A peaks |
| INA228 CURRENT_LSB | **160 µA** | ≥ 80 A / 2¹⁹ = 153 µA, rounded up. CURRENT reads to ±83.9 A |
| INA228 SHUNT_CAL | **2097 (0x0831)** | 13107.2 × 10⁶ × 160 µA × 1 mΩ |

**Shunt dissipation (WSK2512, 1 W at 70 °C ambient, linear derating to 0 W at 170 °C):**
- **30 A continuous: 0.9 W.** In rating only up to about **80 °C** local ambient (1 W × (170 − T) / 100 ≥ 0.9 W). That's marginal, not comfortable. Keep the copper heavy around RS1, and the firmware breaker at 30 A.
- **50 A for 0.5 s: 2.5 W, 1.25 J.** **Not verified.** The WSK2512 datasheet (30108) gives no pulse curve for this value and points to Vishay's Joule Wizard. Run the Joule Wizard for 1.25 J / 0.5 s single pulse, or measure ΔR after a bench pulse, before relying on the 50 A peak.
- The 0.5 mΩ part dissipated half of this (0.45 W at 30 A). Doubling RSNS also doubles the sense-path drop (30 mV at 30 A) and the INA228 signal, which helps resolution.

## Ports (TPS48111 + back-to-back FETs + shunt)
Ports 1-4 (limbs) are identical. **Port 5 is the neck, and only port 5 can be:** a 30 A trip doesn't protect the neck's contacts or 20 AWG wire. Same circuit and land pattern, different values.

| Port | Continuous | Peak (blanked) | Hard trip | Inrush |
|---|---|---|---|---|
| 1-4 | **10 A** | 20 A for ≤ 200 ms | 30 A instant | ~110 µF at 0.5 A → ~11 ms |
| 5 (neck) | **3 A** | 3.7 A typ for ≥ 0.14 s | 8 A instant | nogn's own eFuse |

- The limb numbers match torc's chain rating.
- **Neck port, 3 A (2026-12-22):** `J15` is one 12-way latched Molex Nano-Fit (1053141112). **Not hot-pluggable: never connect or disconnect it with 48 V on.** Its hot current rating at 12 circuits isn't confirmed yet, and that blocks the order.
  - `RS15` 25 mΩ, `R702` (RIWRN) 13.0k: 3.7 A typical, 3.46-3.9 A. `R701` (RISCP) 12.4k: 8 A, 7.0-9.1 A. `R703` (RIMON) 2.0k: 0.45 V/A. Timer 15 µF, at least 0.14 s.
  - **Off by default, on only with the head seated.** Two contacts, SEAT1 4.7k and SEAT2 10k to the head's GND. `U33` holds the port off in hardware unless SEAT1 is 0.95-1.35 V and SEAT2 is 1.50-1.90 V. The MCU must ask as well, so a dead or blank MCU also means off.
  - Room for 250 mV of ground lift in the head: 1.23 V and 1.78 V.
  - `R101`/`R102` bleed the output below 10 V in about 100 ms and let the MCU check that it is really off before each enable.
- Shunt: 2 mΩ on ports 1-4 (0.2 W at 10 A), 25 mΩ on port 5 (0.23 W at 3 A).
- Sum: 4×10 + 3 = 43 A worst case, above the 30 A input limit. The firmware must budget, and the input breaker is the backstop.

## F1: 0456040.DR is not good enough (open)
- **Speed is fine.** The datasheet curve opens in 0.5 s at about 110 A and takes about 1000 s at 50 A, so 50 A for 0.5 s can repeat.
- **30 A continuous has no margin.** 40 A × 0.75 = 30 A at 25 °C, and about 28 A at 60 °C.
- **Interrupt rating is too low for `max`.** hart's estimates at 50.4 V, before nerv's cable: `pro` 320-610 A, one `max` 630-1,200 A, two `max` packs 1,270-2,400 A. The fuse is rated 600 A at 60 V DC. hart's short-circuit trip has no setting or measured time yet, and with a shorted FET hart's own BF1 is slower than F1, so F1 has to break the full current.
- A replacement needs ≥ 50 A, ≥ 60 V DC, and an interrupt rating above 1,200 A for one `max` or 2,400 A for two.

## FET heat above 30 A
- **Q2/Q3:** with the worst mismatch, 62 % of the current goes through one FET. At 40 A that is about 25 A and 1.6 W, roughly 125 °C at 60 °C ambient (limit 175 °C). Calculated with 40 K/W, not measured.
- **Q1 carries the whole input current alone** and would overheat at a steady 40 A. It is protected because the input breaker opens after about 0.48 s above about 32 A. Don't raise that trip without changing Q1.

## Regen: nothing on nerv catches it (OPEN, safety)
- **There is no brake on nerv**, in hardware or firmware.
- **Regen can't reach the pack either.** Q1 with the LM5050-1 is an ideal diode, so it blocks current from VIN back to VIN_F, whether or not hart's charge FETs are on. Any braking power the robot itself doesn't use raises VBUS48.
- What limits VBUS48 today: torc's own brake (needs its firmware) and `D3`, an SMBJ58A. D3 starts to conduct at 64.4-71.2 V and can clamp as high as 93.6 V. It is a 600 W, 1 ms pulse part, good for roughly 1 J, not for a braking leg.
- This needs a decision before the board is ordered: a hardware brake on VBUS48, or an input that lets current back into the pack, or both.

## PoE PSE
- **Budget:** boost to 54 V at ~95 W out (90 W PSE + margin), ~2 A. At 36 V in, that's ~2.8 A from the pack.
- **RJ45:** a 100 W 4-pair PoE MagJack. Candidates:
  - **Bel 0826-1X1T-HS-F** (1GBASE-T, 100 W)
  - **TE 2489084-1** (100 W)

  Both still need their datasheets checked for 802.3bt Type 4 and for a 100BASE-TX + 4-pair power mapping. Pick at layout.

## ELRS
- **RadioMaster RP1-class nano RX** (ESP8285 + SX1280, U.FL), soldered to castellated pads on the back on a UART.
  - Cheapest and proven, and firmware-updatable over WiFi.
  - The catch is it's a module, not a CircuitHub stock part, so it's hand-fitted or consigned like the XT30.
- The fallback is on-board SX1281 + ESP32-C3 (an ELRS "generic" target), but that's an RF layout job. Not for v1.

## Still Cam's call
- Whether 30 A continuous input is enough for 5 chains in normal use.
