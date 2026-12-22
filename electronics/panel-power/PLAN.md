# Panel power supply (on paper, 2026-12-22)

**Decided (coordinator): a finished module in a metal tray.** audit agrees, but only **with a small protection board next to it** in the tray. The coordinator agrees in principle, with about 20 parts instead of 45 to 50. This is the leaner proposal; the version audit had accepted is in the history (`ec8f045c`). **No source before the coordinator's and audit's answers.** Nothing is ordered, drawn or measured. Numbers are from makers' sheets or by hand. The plan for our own board, with heat model and audit's points, is in this file's history (`0388637f`).

## What it does

It makes 5 V for the front panel and its two blowers from the robot's 48 V. No signal runs over it.

**Module: Traco TMDC 06-4811.** Potted, screwed down, screw terminals, isolated, 53 x 34 x 26.5 mm, 49 g. EN/UL 62368-1, class A filter built in.

| | Needed | Module |
|---|---|---|
| **Input** | 30 to 58 V lasting; 95 V for 20 us (nerv) | 18 to 75 V; 100 V for 1 s |
| **Output** | 0.35 A running, 0.48 A with both blowers stuck, 0.69 A at the 5 V chip's top | 5.1 V, 1.2 A |
| **In still air** (maker's curve, by eye) | | 0.96 A at 85 °C, 0.72 at 90, 0.48 at 95 |
| **Waste heat** | | about 0.4 W running, 0.7 W at 0.66 A |

## Where the parts go

| Place | Parts |
|---|---|
| **nerv, at the tap** | `F4` 0.5 A for at least 100 V DC (part open), `R339` 10 ohm, flameproof and pulse-proof (part open) |
| **Tray: module** | with a one-time thermal fuse on its case |
| **Tray: protection board** | everything below, 24 parts, or 28 with a crowbar |
| **Panel's own board** | only a plug for the 5 V |

## Protection board, lean version (*proposed*)

**Rule (coordinator):** it survives any one fault, plus a protection part that had already failed unnoticed. What is tested at every start doesn't count as unnoticed.

| Block | Parts | Count |
|---|---|---:|
| **48 V limiter** | TI TPS2490, one transistor (150 V or more), 0.27 ohm. **Above 0.17 to 0.20 A it switches off within milliseconds and stays off** until the pack has been off. Replaces timer, thyristors and their supplies. Two resistors and a capacitor for its start (30 V, about 1 s delay), one capacitor each for timer and supply, two small resistors | 10 |
| **Clamp** | SMCJ58A ahead of it | 1 |
| **Heat link** | a one-time thermal fuse on the module's case, in the transistor's **gate wire,** plus one resistor. When it opens, the transistor switches off for good, whatever the chip does. It carries microamps at about 12 V, never the 48 V | 2 |
| **Module input** | 2.2 uF, two bleed resistors | 3 |
| **5 V side** | TI TPS259472L: holds the output at 5.0 to 6.1 V if the module gives more, limits at 0.51 to 0.69 A, stays off after overheating. Takes up to 23 V. One chip for cut-off and limiter, so the cable is behind it | 6 |
| **Between the two sides** | 1 Mohm, 1 nF | 2 |
| *Crowbar, if wanted* | shorts the module's output below 23 V | *+4* |

**24 parts,** with the thermal fuse, without the plugs and what sits on nerv. Size: roughly 30 x 25 mm with both sides used, estimated.

**Test at every start, without a wire or a part:** the limiter waits about 1 s before it turns the module on. **If the panel answers nerv earlier than that, the transistor is shorted,** and nerv doesn't arm. nerv has to agree.

### Against the rule

| Fault | Protection already dead, unnoticed | What ends it |
|---|---|---|
| Module, above 12 W | none | limiter, in milliseconds |
| Module, above 12 W | limiter never limits | heat link. Slow: 30 to 140 s at 50 W by hand, inside several hundred degrees |
| Module, above 12 W | heat link stuck | limiter |
| Module, up to 12 W | any | nothing needs to: **the tray carries it for good,** see below |
| Transistor shorts | found at the next start | fuse and tray until then |
| Clamp or a part ahead of the limiter | any | fuse, tray. **Between 0.5 and 1 A the fuse may stay closed:** 25 to 50 W in one of very few parts |
| Panel or cable, overload | none | 5 V chip, at most 0.69 A |
| **Panel or cable, overload** | **5 V chip shorted** | **nothing: up to about 8 W in the cable or on the panel for good** |
| **Module gives too much voltage** | **5 V chip shorted** | **nothing without a crowbar.** Panel destroyed, robot sits. What reaches nerv through `J5`: audit |

**So the rule costs the most on the 5 V side.** To meet it fully there: crowbar (4 parts) and a second limiter (3 parts), 31 in all. **My advice: the crowbar yes, the second limiter no.** Instead the two wires of the 5 V cable each get their own second sleeve, so a single worn spot isn't a short. An overload on the panel together with a shorted chip then stays open. The coordinator decides.

### The tray carries up to 12 W for good

Smallest tray for rose's first place (30 x 44 x 61 mm, 117 cm²), 3 mm of air to the plastic, by hand. "Post" is the heat path from the tray into the metal frame post, which is taken to be as warm as the air:

| Lasting fault | Air | Tray touches nothing | Post, 5 K/W | Post, 3 K/W |
|---|---|---|---|---|
| 5 W | 45 °C | plastic 68 °C | 55 | 52 |
| 5 W | 55 °C | **78** | 65 | 62 |
| 12 W | 45 °C | **92** | 67 | 61 |
| 12 W | 55 °C | **100** | 77 | 71 |

- **rose's limits:** ASA 70 °C for good and 80 for a minute, flame-retardant polycarbonate 90 °C for good.
- **5 W are harmless for good if the tray is screwed to the post** with 5 K/W or better. **12 W too, if the plastic near the tray is the polycarbonate.** Without the post neither holds with ASA.
- 45 °C is the chest with blowers running, 55 °C is rose's sum for a robot that sits within a minute when the blowers fail.
- The module's case gets hotter than the tray, and inside more so. The module is used up afterwards. The bench decides: no smoke, no flame.

### To check before the source

- **TPS2490:** the sheet names no largest sense resistor, but no example this small a current either. Rated to 85 °C of air and 80 V lasting. **Its gate sits up to 16 V above the input, 100 V is its limit:** with the clamp at about 81 V when hot that leaves 3 V. The narrowest point of this design.
- **Need against the limit:** 0.15 A at 30 V with the 5 V chip at its top, 0.17 A lowest limit. The module's start may draw more for a moment: simulate.
- **Heat link, candidate:** Microtemp G4, 128 °C, takes 113 °C for good (sheet read). It opens above audit's 110 ± 5. A type for lower temperatures wouldn't stand the module's permitted 105 °C. Whether its contact works at microamps isn't stated.
- **5 V chip while holding the voltage down:** the blowers may see up to 6.1 V until it overheats and switches off; they're specified to 5.5. In normal use the module's 5.1 V (5.25 at most) can just touch its lowest threshold. It then only drops a little, it doesn't switch off.
- **Not possible to read:** Analog Devices' sheets (LTC4368, LT4363), their site refuses automatic downloads.

## Metal tray

Closed, earthed the way nerv wants it, fixed, with a mineral sheet towards plastic (coordinator) and about 3 mm of air to it (audit). **The module is screwed to the tray, or its heat stays inside.** Cables with ferrules and strain relief right at the screw terminals, 0.2 Nm at most, checked at service: a loose 48 V screw is a heat source itself. rose looks for the place: beside or after nerv in the air stream, never ahead of it, not right above the battery plug. **First place (rose, box check only):** upright at the front of the chest, left of the middle, x 42 to 72, y 6 to 50, z 233 to 294. The skin would have to come out about 4 mm for the mineral sheet. **The protection board doesn't fit into that tray;** it needs a place of its own nearby, or another spot for both. Pass on the bench: plastic within rose's limits below, on its side facing the tray, no smoke, no flame.

**The 85 to 95 °C of chest air** come only if the robot keeps walking with dead blowers. With the sit within a minute rose gets about 55 °C by hand.

## Emptying

Two 220k side by side at the module's input: 10 uF from 58 V to under 5 V in about 3 s, about 6 s with one open. How much capacitance the module has inside isn't in its sheet: measure.

## If it dies

The stop chain doesn't use this 5 V (audit read it in nerv's Loon). Panel, lights and blowers go out. nerv counts the panel as lost after 2 s at most, the robot starts its controlled sit right then, and the head should say so (open, nogn). The stop button works throughout. **Bench, a condition:** cut the 5 V while walking in the support.

## Open

- [ ] coordinator: rule on the 5 V side, crowbar and second limiter
- [ ] audit: the lean protection board
- [ ] nerv: test at start by the panel's first answer
- [ ] nerv: fuse for 100 V DC, part for `R339`, how long 64 to 94 V last with the brake board dead
- [ ] rose: place for module and tray; plastic against the hot chest air
- [ ] Question for Traco, not sent, Cam decides: highest output if regulation fails (if it's low enough, the crowbar can go), power drawn when shorted
- [ ] Bench, in the real tray: 3, 5, 10 and 14 W for good or until the cut, 50 W for 0.3 s; the module's case at 85 °C of air and 0.48 A (the maker's curve is for free air); output shorted and half shorted for an hour; start at the lowest battery voltage
- [ ] After audit: source for the protection board. Then the row for `U63` in `CONVERTER_FAULTS.md`

Sources: Traco TMDC 06 (8 Oct 2026) and its curves (page 9); TI TPS2490 (SLVS503F), TPS25947 (SLVSFC9C); Microtemp catalog; nerv's `SECOND_BOARD.md` (`30621fa7`).
