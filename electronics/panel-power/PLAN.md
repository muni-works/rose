# Panel power supply (on paper, 2026-12-22)

**Decided (coordinator): a finished module in a metal tray, no second board of our own.** Nothing is ordered, drawn or measured. Numbers are from makers' sheets or by hand. The plan for our own board, with heat model and audit's points, is in this file's history (`0388637f`).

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
| **Metal tray** | the module, two thermal switches on its case, the trip parts, clamp SMCJ58A, 2.2 uF, two bleed resistors. Clamp and bleed go to nerv only if nerv has room |
| **Panel's own board** | plug for the 5 V, over-voltage cut-off, limiter: about 12 parts |

## Heat cut (*proposed*, audit judges)

The 0.5 A fuse may stay closed up to 1 A. A fault inside the module could then make 25 to 50 W for good.

- **A thermal switch on the module's case closes at about 110 °C and fires a small thyristor.** That shorts the 48 V behind the 10 ohm, and `F4` opens. The robot loses the panel and sits. The fuse has to be changed.
- **The switch carries only a few mA at about 12 V,** from a small capacitor charged from the 48 V. No chip, no separate supply.
- **Two complete channels:** switch, capacitor, gate resistor, thyristor (ST TS420-600B), 4.7 ohm in series. One dead part leaves the other. They share only the plug, `F4`, `R339` and the 2.2 uF. Together about 14 parts.
- **Switch, candidate:** Sensata/Airpax 6700 series, closing type, 110 °C, with gold contacts for small currents, screwed on. **I only know it from search excerpts, its sheet still has to be read.** That it's available as 110 °C closing type isn't confirmed.
- **Tested at build and at service:** warm each switch, with the supply limited to about 20 mA, so no fuse is lost.

**How long it takes,** by hand, for the whole potted block (49 J/K, assumed). The maker names 3.1 K/W to the air, its derating curve looks more like 17, so both:

| Lasting fault | Air 20 °C | Air 85 °C |
|---|---|---|
| 50 W | 100 to 140 s | about 30 s |
| 25 W | 206 s, or never (case then stays at about 98 °C) | 57 to 68 s |
| 14 W | 413 s, or never (about 63 °C) | 104 to 157 s |

**What this doesn't show: the spot inside gets much hotter than the case,** by hand several hundred degrees at 50 W. Potting and case are self-extinguishing (UL 94 V-0), but that doesn't replace the tray.

**My advice: add audit's current timer as well,** a comparator at about 0.22 A for 0.3 s right behind the plug. Everything above about 14 W is then over after 0.3 s instead of half a minute or more. About 10 more parts in the tray. **audit decides.**

**False trips while walking:** a thermal switch closing by mistake; a voltage step on the 48 V if the 2.2 uF is missing or broken (ST: 5 V/us with 220 ohm at the gate; plugging in gives about 2.6). Then the panel is dark and the robot sits, it doesn't fall.

## Metal tray

Closed, earthed the way nerv wants it, with a mineral sheet towards plastic (coordinator). rose looks for the place: beside or after nerv in the air stream, never ahead of it, not right above the battery plug. Pass on the bench: plastic at most 70 °C for good and 80 °C for a minute, on its side facing the tray (rose), no smoke, no flame.

**Open, and not this supply's fault:** with both blowers dead rose guesses 85 to 95 °C of chest air. That alone is above the plastic's limit.

## Panel's own board

- **Over-voltage cut-off** (TI TPS25947 family). **nerv's window of 5.30 to 5.48 V is too close now:** the module gives 5.1 V within 2 %, plus regulation and ripple up to about 5.3 V, more for a moment when a blower stops. The blowers take 5.5 V. To calculate again, probably with a short filter.
- **Limiter TPS2553-1,** 0.53 to 0.66 A, stays off after a short until the pack has been off for 10 s.
- **Size:** about 60 to 80 mm² of parts plus the plug, estimated, on a board planned as 60 x 30 mm. There's no placement yet that shows it fits. **Heat:** under 0.1 W.
- **The cable is ahead of the limiter.** The module limits at about 1.8 A, so a half short in the cable could get about 9 W. *Proposed:* a small fuse in the 5 V lead at the tray.
- **If the module's regulation fails:** its sheet doesn't say how high the 5 V can go. The cut-off takes up to 23 V. Whether a crowbar is needed as well: audit.
- **The two minuses** meet only on the panel's board. In the tray 1 Mohm and 1 nF join them.

## Emptying

Two 220k side by side: 10 uF from 58 V to under 5 V in about 3 s, about 6 s with one open. How much capacitance the module has inside isn't in its sheet: measure.

## If it dies

The stop chain doesn't use this 5 V (audit read it in nerv's Loon). Panel, lights and blowers go out. nerv counts the panel as lost after 2 s at most, the robot starts its controlled sit right then, and the head should say so (open, nogn). The stop button works throughout. **Bench, a condition:** cut the 5 V while walking in the support.

## Open

- [ ] audit: heat cut with two thermal switches, timer yes or no, crowbar, fuse in the 5 V lead
- [ ] nerv: fuse for 100 V DC, part for `R339`, room for clamp and bleed, how long 64 to 94 V last with the brake board dead
- [ ] rose: place for module and tray; plastic against the hot chest air
- [ ] kore: sheet of the thermal switch; window of the cut-off
- [ ] Question for Traco, not sent, Cam decides: highest output if regulation fails, power drawn when shorted
- [ ] Bench: 3, 10, 14, 25 and 50 W inside the tray until the cut; output shorted and half shorted for an hour; start at the lowest battery voltage
- [ ] After audit: source only for the panel's part. Then the row for `U63` in `CONVERTER_FAULTS.md`

Sources: Traco TMDC 06 (8 Oct 2026) and its curves (page 9); TI TPS2553, TPS25947; ST TS420; nerv's `SECOND_BOARD.md` (`30621fa7`).
