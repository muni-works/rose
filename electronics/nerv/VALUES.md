# nerv: values (locked 2026-12-17, Cam OK)

> **Out of date.** This describes an older board with five ports. The board has four (`J11` to `J14`), the neck shares `J13` with the right arm. `nerv.loon` and `STATUS.md` count.

## Inputs these come from
- **torc A24:** chain rated 10 A continuous / 20 A short peaks through the board. Switched-bus capacitance about 107 µF per torc.
- **XT30PW(2+2):** 15 A rated, 30 A for 1 min.
- **XT90PW(2+2):** 30 A rated, 60 A for 1 min.
- **hart 12S:** 36 V BMS cutoff, sags to 28–32 V on 50 A peaks; regen capped at 5 A (pro) / 10 A (max).

## Pack input
| Item | Value | Why |
|---|---|---|
| Fuse | **40 A, ≥ 60 V DC, slow-blow** (Littelfuse 456 NANO2 class, SMD) | Last-resort backup only; the hot-swap limits first |
| Hot-swap limit (LM5069) | **30 A continuous circuit-breaker, 50 A trip after 0.5 s** | XT90 rating, and lets hart's 50 A peaks through |
| Inrush | **dv/dt start into ≤ 1 mF at ~1 A: ~50 ms, ~1.3 J in the FET** | nerv bulk + PoE input. Ports start one by one behind their own eFuses, so 5 torcs (~0.55 mF) never land on the main FET at once |
| UV / OV | **UV 30 V on / 27 V off; OV 60 V** | Rides through hart's 28–32 V sag near empty; OV is above the 55 V brake band |
| TVS | **SMBJ58A** (64.4 V min breakdown) | Doesn't conduct in the brake band. Check the clamp (93.6 V) against every 48 V part's abs max: LM5069 100 V, TPS48111 100 V, INA228 85 V (**fails, needs a series R / zener on its VBUS pin**), LM5155 / TPS23881 TBD |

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
**All five ports are identical**, with one land pattern and one set of values. Any port can be the neck.

| Port | Continuous | Peak (blanked) | Hard trip | Inrush |
|---|---|---|---|---|
| ×5 | **10 A** | 20 A for ≤ 200 ms | 30 A instant | ~110 µF at 0.5 A → ~11 ms |

- The limb numbers match torc's chain rating.
- **Neck: 5 A continuous / 10 A peak, enforced in firmware** from that port's IMON. The 30 A hardware trip is the backstop, as on every port.
- Shunt: 2 mΩ on every port (0.2 W at 10 A).
- Sum: 4×10 + 5 = 45 A worst case, above the 30 A input limit. The firmware must budget, and the input breaker is the backstop.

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
