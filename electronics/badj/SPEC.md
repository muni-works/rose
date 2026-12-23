# badj v0.1 specification — recessed matte E-Ink badge (no exterior controls)

Status: Option A locked by Cam & `nerv` (2026-12-20, `nerv` PR #11 frozen). Board renamed to `badj`; `.loon` schematic capture and routing complete (v0.1, 4-layer).

## Design

- **Exterior (world-facing):** recessed ~1.2 mm bare-matte `2.13"` BWR E-Ink panel (`GDEY0213Z98`) inside a chamfered shell pocket — no glossy outer cover glass, no buttons, no LEDs, no speaker grilles, no lanyards. Add a thin matte PET scratch film + perimeter gasket if exposed to rain.
- **Polarity:** firmware-selectable `dark-on-dark` (matte graphite shell, white text + thin white QR quiet zone + small red status pill) or `light-on-light` (matte bone/off-white shell, black text + red status pill).
- **Hidden service-bay controls (internal only, behind locked `hart`/service hatch):**
  - `JP_STOP`: 2-pin `2.54 mm` shunt / recessed slide NC switch wired directly on `STOP_NC` (default closed on bench; open trips `nerv` latch).
  - `SW_PWR`: internal momentary tactile switch on `BTN_PWR` to GND (cold-boot / recovery without opening `nerv`).
- **Wireless e-stop (spec-sheet item — recommended on `nerv`, not `badj`):**
  - Belongs in series with `STOP_NC` as close to `nerv`'s `U4` `SN74AUP1G74` latch as possible (continuous heartbeat watchdog: RF loss > 100–250 ms opens `STOP_NC`). Kept decoupled from the E-Ink badge so a cracked/unplugged panel never affects wireless safety.

## Dropped from v0.1

- Magnetic pull-stop puck, lanyard, and dual `MDSM-DTR` reed switches
- `ST25DV04KC` NFC dynamic tag and 13.56 MHz PCB coil
- `WS2812B-2020` RGB halo ring and `SN74AHCT1G125DBVR` buffer
- `CMT-5023S-SMT-TR` magnetic buzzer, `2N7002` driver, and exterior slots
- Exterior `PWR` and `LOCKOUT` buttons and LEDs

## Open architectural choice: merge into `nerv` vs. keep `badj` separate

- **Keep `badj` separate (current HAT baseline):** preserves protective black top shield over `nerv`'s 48 V stage, works regardless of `nerv` mounting depth, and stays a clean 4-wire I2C display node (`0x3C`) that can be replaced independently.
- **Merge into `nerv`:** deletes `STM32G031K8T6`, `AP2112K-3.3`, `J1`, `J2`, and ESD arrays — leaving only the 24-pin FPC socket + SSD1680 boost passives on `nerv`. Only viable if `nerv` sits directly behind the rear shell cutout (panel FPC tail is ~14 mm).

## 8-pin interface (signed off by `nerv`, 2026-12-20)

| Pin | Signal | Direction | Voltage | Notes |
|---|---|---|---|---|
| 1 | `GND` | Power return | 0 V | Adjacent to Pin 2 for bench shunt |
| 2 | `STOP_NC` | badj → nerv | 3.3 V (`R90` 100k on nerv) | Hardware-direct NC loop (`JP_STOP` service-bay shunt/switch; future wireless e-stop relay in series on `nerv`) |
| 3 | `BTN_PWR` | badj → nerv | 3.3 V (`R65` 10k on nerv) | Hardware-direct momentary active-low (`SW_PWR` inside service bay) |
| 4 | `+5V` | nerv → badj | ~4.6–4.8 V (after OR-diode) | LM5164 via `D4` PMEG3020EJ or USB_VBUS via `D5`; total draw ≤ 150 mA (E-Ink refresh ~15–20 mA peak) |
| 5 | `I2C_SDA` | bidir | 3.3 V (`R30` 2.2k on nerv) | Leave pull-up **DNP** on `badj`. MCU target addr `0x3C` (avoids `0x40` INA228 and `0x50–0x57` 24AA02E48T) |
| 6 | `I2C_SCL` | nerv → badj | 3.3 V (`R29` 2.2k on nerv) | Leave pull-up **DNP** on `badj` |
| 7 | `PANEL_INT` | badj → nerv | 3.3 V OD (`R66` 10k on nerv) | Optional/unused while exterior buttons are removed |
| 8 | `ARM_STAT` | nerv → badj | 3.3 V (`R68` 330 Ω on nerv) | Optional hardware-direct telemetry line |

## Mechanical datums (if kept separate)

- Outline: 85.0 × 56.0 mm, 2.0 mm corner radius, no key slot on v0.1.
- Stackup: 4 layers (`F.Cu`, `In1.Cu`, `In2.Cu`, `B.Cu`), 1.6 mm FR-4, 1 oz copper, matte black solder mask, orange silkscreen, ENIG; min trace/clearance 0.15 mm, via 0.45/0.25 mm (`fab/FAB_README.md`).
- `H1–H4`: M3, Ø3.2 mm drill, Ø5.2 mm GND pad at `(3.5, 3.5)`, `(81.5, 3.5)`, `(3.5, 52.5)`, `(81.5, 52.5)`.
- E-Ink panel (`GDEY0213Z98`, 59.2 × 29.2 mm, `F.Cu`): top-left corner at `(1.0, 13.6)`, set by `epd-x`/`epd-y` in `badj.loon`. The display is 11.9 mm left of centre so its 14.3 mm tail can fold around the left edge into `J3`. Leave at least 3 mm of clearance outside the left edge from `y = 20` to `36` for the fold.
- Standoffs: 15.0 mm M3 (14.0 mm fallback).
- **B.Cu keepout:** keep clear of tall parts over `nerv` `J1` XT90 (~12 mm), `C7` (10.5 mm), and `J11` RJ45 magjack (~13–14 mm along top edge).
- `J2` (`TSW-104-07-x-D`, B.Cu) exact pad coordinates (aligned to `H1–H4`, mates with `nerv` `J7`):
  - Pin 1 (`GND`): `(73.50, 9.00)`
  - Pin 2 (`STOP_NC`): `(73.50, 11.54)`
  - Pin 3 (`BTN_PWR`): `(76.04, 9.00)`
  - Pin 4 (`+5V`): `(76.04, 11.54)`
  - Pin 5 (`I2C_SDA`): `(78.58, 9.00)`
  - Pin 6 (`I2C_SCL`): `(78.58, 11.54)`
  - Pin 7 (`PANEL_INT`): `(81.12, 9.00)`
  - Pin 8 (`ARM_STAT`): `(81.12, 11.54)`
