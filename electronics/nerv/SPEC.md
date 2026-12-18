# nerv: spinal cord (spec, locked 2026-12-17)

Replaces nerv v0.3 (`electronics/limb-controller/v03`, retired). Outline, holes and art: [../STANDARD.md](../STANDARD.md).
No compute module: the brain is [nogn](../nogn/SPEC.md), reached over 100BASE-T1 + CAN-FD through the neck chuk (Cam 2026-12-18; was PoE).

## Job
Power entry and distribution, safety (hardware stop, reflexes, limp/hold while nogn is away), the actuator CAN buses, and the head's fused 48 V feed.

## Outline
- **120 × 75 mm** (grown from 85 × 56, Cam 2026-12-17): the parts need ~10,000 mm² against 9,520 mm² on both sides of 85 × 56; see `viz/room_options.png`. M3 holes at the corners, r4. STANDARD.md (nogn) still says 85 × 56; nogn has been told.

## Edges
- **Top edge (faces the shell; within 5 mm of it), left → right, mm from the left edge of 120:** USB-C 8.7–19.3 · power/mode/pair 20–33 · status LEDs 34.5–48 · STOP 49.5–53.5 (recessed, red) · (top-right free: the RJ45 left with PoE, 2026-12-18). Buttons are right-angle side-actuated; LEDs are edge-emitting for short light pipes. *(Spine layout, Cam 2026-12-17: the RJ45 moved to the top-right so the 48 V spine runs up the centre; replaces the option-2 order used on 85 × 56.)*
- **Ports, spinal-cord layout (biomimetic; Cam 2026-12-17).** The bottom-edge wall as first written (4× XT30 + neck + XT90 = 98 mm) does not fit 85 mm. Limb ports branch off the sides, and pack and neck sit at the base:
  - left edge: left arm, left leg
  - right edge: right arm, right leg
  - bottom: XT90PW(2+2)-M.G.Y pack in (LCSC C3040694) at the centre (x 54), neck harness JST GH-10 beside it (x 74; head on the chuk, gryp owns the torso-side chuk board)
  - arms at y 43, legs at y 59.8 on both side edges (mirrored); every connector face flush with the board edge
  - all ports are XT30PW(2+2)-M, 5 actuator chains max
- **Back:** back-panel header (DNP; only for bodies where nerv is buried), aux I/O (UART, I²C, GPIO, 3V3), SWD pads, ELRS U.FL.

## Power
- Pack in: 12S hart (36–50.4 V) or **any third-party 48 V source with no CAN** (bench supply). Nothing may depend on the pack talking.
- Input: fuse → reverse-polarity / ideal-diode + eFuse with inrush limit (the XT90 has no anti-spark; size the timer for ~5 torcs' input caps) → INA228 (V, I, energy).
- TVS (SMBJ58A class; must not conduct in torc's 52.5–55 V brake band) + bulk. No brake on nerv: torc owns braking.
- Per-port eFuse + current monitor on all 5 ports; neck port limit lower. Second-path cut (safety MCU) for a port whose eFuse fails short.
- Always-on supply for the MCU (~1 mA asleep). USB-C powers the logic side alone (5 V), 48 V side off: bench, flashing, reading the black box from a dead robot.
- Head link (nogn 2026-12-18): neck GH-10 = 48V 48V GND GND CANH CANL EN ESTOP T1_P T1_N (mirrors nogn). 48 V via port 5 (10 mΩ shunt, 2.5 A trip, ~1 A/head). EN driven by nerv (default off). ESTOP pulled up on nerv, high = stop, open = stop. DP83TC812S-Q1 100BASE-T1, nerv = T1 leader. nerv terminates its end of the neck CAN; nogn fits its DNP terminator.

## Control and safety
- STM32H723: Ethernet MAC with PTP (RMII to the T1 PHY, to nogn), 5× CAN (4 limbs + neck; torc 1 Mbit/s classic CAN, 120 Ω at the board), hart CAN on the XT90 signal pins (250 kbit/s, Daly protocol, poll 0x93 / 0x98; optional).
- XT30 pins: 1 VBUS48 · 2 GND · 3 CAN_H · 4 CAN_L (signal pins 1 A). **Confirm physical H/L against the Amass drawing before layout.**
- STOP: momentary button into a hardware latch that cuts port power with no firmware in the path; reset by long press on power or from the app once safe. ELRS receiver on board (U.FL to a shell antenna) is the wireless stop. No wired stop jack, no separate mushroom.
- Power button: short = wake (nerv, then nogn via neck EN); ~2 s = safe sit + soft-off; 10 s = hard cut. Mode: stand/sit; double = damp. Pair: ELRS.
- Brain-swap hold: if the T1/CAN heartbeat from nogn drops, nerv holds a damped stand or sits safely; no fall.
- IMU near the board centre, axes in silk. Black-box flash, exposed as USB mass storage.
- Forwards torc firmware updates over CAN, so one USB-C or Ethernet connection updates the whole robot.
- First-power self-test of every port; the signed report is linked from the back QR code.

## Fab
Conformal coat (keep out of connectors/buttons). XT30PW(2+2) is consigned to CircuitHub (Cam handles it). No upload, quote or order without Cam's go.

## Open
- Amass XT30/XT90 (2+2) pin numbering (read the spec PDF).
- Fuse and per-port eFuse values; XT90 leg height (2.8 vs 3.3 mm).
- Hart wake behaviour (button vs CAN); nerv works either way.
