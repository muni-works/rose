# Panel power supply (on paper, 2026-12-22)

**Decided (coordinator): a finished module in a metal tray.** audit agrees, but only **with a small protection board next to it** in the tray. So there is a board of our own again; the coordinator still has to agree to that. Nothing is ordered, drawn or measured. Numbers are from makers' sheets or by hand. The plan for our own board, with heat model and audit's points, is in this file's history (`0388637f`).

## What it does

It makes 5 V for the front panel and its two blowers from the robot's 48 V. No signal runs over it.

**Module: Traco TMDC 06-4811.** Potted, screwed down, screw terminals, isolated, 53 x 34 x 26.5 mm, 49 g. EN/UL 62368-1, class A filter built in.

| | Needed | Module |
|---|---|---|
| **Input** | 30 to 58 V lasting; 95 V for 20 us (nerv) | 18 to 75 V; 100 V for 1 s |
| **Output** | 0.35 A running, 0.48 A with both blowers stuck, 0.66 A at the panel limiter's top | 5.1 V, 1.2 A |
| **In still air** (maker's curve, by eye) | | 0.96 A at 85 °C, 0.72 at 90, 0.48 at 95 |
| **Waste heat** | | about 0.4 W running, 0.7 W at 0.66 A |

## Where the parts go

| Place | Parts |
|---|---|
| **nerv, at the tap** | `F4` 0.5 A for at least 100 V DC (part open), `R339` 10 ohm, flameproof and pulse-proof (part open) |
| **Tray: module** | with two heat sensors on its case |
| **Tray: protection board** | everything below, about 45 to 50 small parts, estimated |
| **Panel's own board** | only a plug for the 5 V |

## Protection board (plan for audit, no source yet)

In this order, 48 V side: plug → timer → clamp, 2.2 uF, bleed, two thyristors → module. 5 V side: module → crowbar → cut-off → limiter → plug to the panel.

| Block | What it does | Parts, estimated |
|---|---|---|
| **Timer,** right behind the plug | above 0.22 A within 10 % for 0.3 s it fires thyristor A. Comparator with reference. Shunt of 1 ohm or less, *proposed* in the minus line, so the comparator works at a few volts. Own supply from the 48 V. Takes 5 A when plugging in | 10 to 12 |
| **Input** | clamp SMCJ58A, 2.2 uF with soft ends right at the thyristors, two 220k bleed resistors | 4 |
| **Heat channels A and B** | see below. Thyristor ST TS420-600B, 220 ohm from gate to cathode, 4.7 ohm pulse-proof in series | 2 x 9 |
| **Crowbar** | shorts the module's output at about 7 to 8 V; the module may stay shorted for good | 4 |
| **Cut-off** | TI TPS25947 family, right at the module's output, limit about 1 A | 8 |
| **Limiter** | TPS2553-1, 0.53 to 0.66 A, stays off until the pack has been off for 10 s. Here and not on the panel, so the cable gets at most 0.66 A, about 3 W (audit) | 4 |

- **Isolation:** 48 V side and 5 V side apart on the board, joined only by 1 Mohm and 1 nF. The two minuses meet on the panel's board.
- **Cut-off window:** nerv's 5.30 to 5.48 V is too close, because the module gives 5.1 V within 2 % and up to about 5.3 with regulation and ripple. By hand about 5.32 to 5.52 V. Whether a blower switching off trips it: simulate, then bench.
- **Need against the timer:** at most 0.14 A at 30 V, lowest trip 0.198 A (audit). Enough.
- **Size:** about 450 mm² of parts plus plugs, so roughly 35 x 35 mm with both sides used. **Not placed.**

### Heat channels

- **A sensor on the module's case in a small loop at about 12 V keeps the thyristor off. If the loop opens, the thyristor fires and `F4` opens** (audit). So a cut wire trips too. The sensor never switches 48 V.
- **Two channels,** sensors at different places on the case, each with its own supply and thyristor. They share only the plug, the shunt, `F4`, `R339` and the 2.2 uF.
- **Trip point 110 °C within 5.** The case may reach 105 (Traco).
- **Sensor, two candidates, neither sheet read yet:** a thermal switch that opens when hot (Sensata/Airpax 6700 series, 110 °C), or a PTC sensor for motor windings (DIN 44081, audit's idea). **I prefer the switch:** it screws on and needs no threshold.
- **A sensor stuck closed stays hidden.** The second channel covers it until the next test: warm each sensor at build and at service, supply limited to about 20 mA.
- **A loose contact while walking could trip it.** A filter of about 0.3 s against short breaks. A real break: panel dark, robot sits, it doesn't fall. Same for a missing or broken 2.2 uF (ST: 5 V/us, plugging in gives about 2.6).

**How fast,** by hand:

| Lasting fault in the module | Ends after |
|---|---|
| 50 W | 0.3 s, timer |
| 14 W, just under the timer | about 3 minutes at 85 °C of air, 10 or more at 20 °C (audit) |
| 5 W in cool air | **maybe never,** case near 100 °C for good. The tray has to keep the plastic cool then too |

## Metal tray

Closed, earthed the way nerv wants it, fixed, with a mineral sheet towards plastic (coordinator) and about 3 mm of air to it (audit). **The module is screwed to the tray, or its heat stays inside.** Cables with ferrules and strain relief right at the screw terminals, 0.2 Nm at most, checked at service: a loose 48 V screw is a heat source itself. rose looks for the place: beside or after nerv in the air stream, never ahead of it, not right above the battery plug. Pass on the bench: plastic at most 70 °C for good and 80 °C for a minute, on its side facing the tray (rose), no smoke, no flame.

**Open, and not this supply's fault:** with both blowers dead rose guesses 85 to 95 °C of chest air. That alone is above the plastic's limit.

## Emptying

Two 220k side by side: 10 uF from 58 V to under 5 V in about 3 s, about 6 s with one open. How much capacitance the module has inside isn't in its sheet: measure.

## If it dies

The stop chain doesn't use this 5 V (audit read it in nerv's Loon). Panel, lights and blowers go out. nerv counts the panel as lost after 2 s at most, the robot starts its controlled sit right then, and the head should say so (open, nogn). The stop button works throughout. **Bench, a condition:** cut the 5 V while walking in the support.

## Open

- [ ] coordinator: protection board in the tray, yes or no
- [ ] audit: the protection board's plan
- [ ] nerv: fuse for 100 V DC, part for `R339`, how long 64 to 94 V last with the brake board dead
- [ ] rose: place for module and tray; plastic against the hot chest air
- [ ] kore: sheets of the heat sensors; window of the cut-off
- [ ] Question for Traco, not sent, Cam decides: highest output if regulation fails (if it's low enough, the crowbar can go), power drawn when shorted
- [ ] Bench, in the real tray: 3, 5, 10 and 14 W for good or until the cut, 50 W for 0.3 s; the module's case at 85 °C of air and 0.48 A (the maker's curve is for free air); output shorted and half shorted for an hour; start at the lowest battery voltage
- [ ] After audit: source for the protection board. Then the row for `U63` in `CONVERTER_FAULTS.md`

Sources: Traco TMDC 06 (8 Oct 2026) and its curves (page 9); TI TPS2553, TPS25947; ST TS420; nerv's `SECOND_BOARD.md` (`30621fa7`).
