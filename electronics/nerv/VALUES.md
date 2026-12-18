# nerv: proposed values (draft 2026-12-17, needs Cam's OK)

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

## Ports (TPS48111 + back-to-back FETs + shunt)
| Port | Continuous | Peak (blanked) | Hard trip | Inrush |
|---|---|---|---|---|
| Limb ×4 | **10 A** | 20 A for ≤ 200 ms | 30 A instant | ~110 µF at 0.5 A → ~11 ms |
| Neck | **5 A** | 10 A for ≤ 200 ms | 15 A instant | same |

- The limb numbers match torc's chain rating, so nerv is never the weak link before the cable or torc.
- Neck is half (1–2 small joints), per the spec's "neck port limit lower".
- Shunts: 2 mΩ for limbs (0.2 W at 10 A), 4 mΩ for neck.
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
- The neck load, if it's more than 1–2 small joints.
- Whether 30 A continuous input is enough for 5 chains in normal use.
