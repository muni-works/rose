# Panel power supply (on paper, 2026-12-22)

**Decided (coordinator): a finished module in a metal tray.** Next to it a small protection board, **version B: with crowbar and second limiter** (coordinator, 2026-12-22). The larger version audit had accepted before is in the history (`ec8f045c`). **Source after audit's yes, layout only once rose has fixed the place.**

## What it does

It makes 5 V for the front panel and its two blowers from the robot's 48 V. No signal runs over it.

**Module: Traco TMDC 06-4811.** Potted, screwed down, screw terminals, isolated, 53 x 34 x 26.5 mm, 49 g. EN/UL 62368-1, class A filter built in.

| | Needed | Module |
|---|---|---|
| **Input** | 30 to 58 V lasting; 95 V for 20 us; **brake board dead: 64 to 94 V, no end guaranteed** (nerv, `4daafe95`) | 18 to 75 V; 100 V for 1 s |
| **Output** | 0.35 A running, 0.48 A with both blowers stuck, 0.69 A at the 5 V chip's top | 5.1 V, 1.2 A |
| **In still air** (maker's curve, by eye) | | 0.96 A at 85 °C, 0.72 at 90, 0.48 at 95 |
| **Waste heat** | | about 0.4 W running, 0.7 W at 0.66 A |

## Where the parts go

| Place | Parts |
|---|---|
| **nerv, at the tap** | `F4` 0.5 A for at least 100 V DC (part open: the two candidates are slower than audit wants, or their sheet isn't read), `R339` 4.7 ohm, 5 W, flameproof (*proposed by nerv,* instead of 10 ohm) |
| **Tray: module** | with a one-time thermal fuse on its case |
| **Tray: protection board** | everything below, 35 parts |
| **Panel's own board** | only a plug for the 5 V |

## Protection board (decided: version B; audit still has to agree)

**Rule (coordinator):** it survives any one fault, plus a protection part that had already failed unnoticed. What is tested at every start doesn't count as unnoticed.

| Block | Parts | Count |
|---|---|---:|
| **48 V limiter** | TI TPS2490, one transistor (150 V or more), 0.27 ohm. **Above 0.17 to 0.20 A it switches off within milliseconds and stays off** until the pack has been off. Replaces timer, thyristors and their supplies. A resistor and a capacitor for its start delay, one capacitor each for timer and supply, two small resistors | 9 |
| **Voltage holder,** new | a second transistor (200 V, low gate voltage) ahead of clamp and limiter, its gate held at 56 V by a zener diode and a resistor. **Whatever the bus does, at most about 59 V come out.** A second zener diode from gate to source | 4 |
| **Clamp** | SMCJ58A, between the voltage holder and the limiter | 1 |
| **Heat link** | a one-time thermal fuse on the module's case, in the transistor's **gate wire,** plus one resistor. When it opens, the transistor switches off for good, whatever the chip does. It carries microamps at about 12 V, never the 48 V | 2 |
| **Module input** | 2.2 uF, two bleed resistors | 3 |
| **5 V side** | TI TPS259472L: holds the output at 5.0 to 6.1 V if the module gives more, limits at 0.51 to 0.69 A, stays off after overheating. Takes up to 23 V. One chip for cut-off and limiter, so the cable is behind it | 6 |
| **Second 5 V chip** | the same again, in series. If one is shorted, the other still limits voltage and current | 4 |
| **Between the two sides** | 1 Mohm, 1 nF | 2 |
| **Crowbar** | shorts the module's output somewhere between 8 and 20 V, before the 5 V chips' 23 V. The module may stay shorted for good | 4 |

**35 parts,** with the thermal fuse, without the plugs and what sits on nerv. Size: 30 x 25 mm with both sides used was the estimate for 31; the four new ones include a second power transistor, so more likely 35 x 25.

**Test at every start, without a wire or a part:** the limiter waits before it turns the module on. **If the panel answers nerv within 0.6 s of the 48 V coming on, the transistor is shorted,** and nerv doesn't arm. nerv agrees to the test; the 0.6 s are my proposal, and nerv still has to measure how soon after the 48 V it's listening.

- **Delay, by hand:** 330k and 10 uF from the chip's own 4 V reference: 1.4 s typical, **0.7 to 1.8 s** with all tolerances and only 10 s off before. With a shorted transistor the panel should answer after about 0.3 s, estimated.
- Fed from the battery voltage, as planned first, the delay would have varied from about 1.5 to 6 s.
- After a mere restart of nerv's processor the panel is already on: no test then.

**Why not a TPS2553-1 as the second limiter** (that would be one part fewer): it takes 7 V at most. With the first chip shorted, the crowbar would have to trip exactly between 5.5 and 7 V. With the same chip twice, anything between 8 and 20 V will do.

### Against the rule

| Fault | Protection already dead, unnoticed | What ends it |
|---|---|---|
| Module, above 12 W | none | limiter, in milliseconds |
| Module, above 12 W | limiter never limits | heat link. Slow: 30 to 140 s at 50 W by hand, inside several hundred degrees |
| Module, above 12 W | heat link stuck | limiter |
| Module, up to 12 W | any | nothing needs to: **the tray carries it for good,** see below |
| Transistor shorts | found at the next start | fuse and tray until then |
| Clamp or a part ahead of the limiter | any | fuse, tray. **Between 0.5 and 1 A the fuse may stay closed:** 25 to 50 W in one of very few parts |
| Brake board dead, up to 94 V for good | clamp open or shorted, or voltage holder shorted | see "Brake board dead" below |
| Panel or cable, overload | none | 5 V chip, at most 0.69 A |
| Panel or cable, overload | one 5 V chip shorted | the other one, at most 0.69 A |
| Module gives too much voltage | one 5 V chip shorted | the other one, crowbar above 8 V |
| Module gives too much voltage | crowbar dead | both 5 V chips, up to 23 V. **Above that nothing;** nobody states how high the module can go |

**The rule is met on paper, except for that last case above 23 V and the few parts ahead of the limiter.** The 5 V wires each get a second sleeve as well (coordinator). The 5 V minus must not touch the tray anywhere, or the two sides are no longer apart.

### Does 0.17 A cover the worst real load? (asked by the coordinator)

Current from the 48 V side, by hand, with 5.25 V, 80 % efficiency and 1 mA for the chip. **The lowest limit is 0.165 A.**

The voltage holder costs up to about 2.5 V, that's included.

| Panel | 45 V | 33 V, nearly empty | 30 V | 27.8 V |
|---|---|---|---|---|
| **Both blowers starting or stuck at once,** 0.48 A | 0.08 A | **0.10** | 0.12 | 0.13 |
| The same with lights and chips at 0.12 instead of 0.07 A | 0.08 A | 0.12 | 0.13 | 0.14 |
| 5 V chip at its top, 0.69 A | 0.11 A | 0.15 | **0.17** | **0.18** |

- **Yes for the real load,** down to 27.8 V. With both blowers starting on a nearly empty battery about a third stays free.
- **No for the last row below about 30 V:** a panel that draws 0.69 A for good is faulty, and there the 48 V limiter may switch off before the 5 V chip does. Either way the panel is lost.
- **Cold doesn't change that:** each blower has its own limiter on the panel, 0.20 A at most, however stiff it is. The second one also starts about 1 s after the first.
- **The 99 uF on the panel** are charged slowly, about 0.03 A over 20 ms.
- **Not covered by this sum: the module's own start.** It may briefly draw more than 0.17 A. The limiter then holds the current for a few milliseconds before it switches off. The chip no longer waits for 30 V; the module itself starts at about 16 V. Time and transistor have to be simulated, at the lowest battery voltage and in the cold, then measured.
- Efficiency at -10 °C isn't in the maker's curves.

### The tray carries up to 12 W for good

Smallest tray for rose's first place (30 x 44 x 61 mm, 117 cm²), 3 mm of air to the plastic, by hand. "Post" is the heat path from the tray into the metal frame post, which is taken to be as warm as the air:

| Lasting fault | Air | Tray touches nothing | Post, 5 K/W | Post, 3 K/W |
|---|---|---|---|---|
| 5 W | 45 °C | plastic 68 °C | 55 | 52 |
| 5 W | 55 °C | **78** | 65 | 62 |
| 12 W | 45 °C | **92** | 67 | 61 |
| 12 W | 55 °C | **100** | 77 | 71 |

**With rose's numbers: metal at 55 °C, aluminium tab with 3 K/W to the neck plate.** Chest air in a 30 °C room: 45 °C with the blowers, 55 °C when they've failed.

| Lasting fault | Air | Plastic, plate stays at 55 °C | Plastic, plate warms up by itself (4.5 K/W) | Plate then |
|---|---|---|---|---|
| 5 W | 45 °C | 56 °C | 60 | 64 |
| 5 W | 55 °C | 62 | 67 | 67 |
| 12 W | 45 °C | 65 | 75 | 78 |
| 12 W | 55 °C | 71 | **82** | **81** |

**Polycarbonate (90 °C) holds with 8 K to spare in the worst case, ASA doesn't.** The tray itself reaches up to 98 °C there, so no plastic may touch it. With the metal at 65 instead of 55 °C the worst case is 84 °C.

- **rose's limits:** ASA 70 °C for good and 80 for a minute, flame-retardant polycarbonate 90 °C for good.
- **Fixed conditions (coordinator): the tray is screwed to the frame, and the plastic next to it is the flame-retardant polycarbonate.** The front post is too thin for that (about 14 K/W, rose), so an aluminium tab goes to the neck plate instead. Without the post neither holds with ASA.
- 45 °C is the chest with blowers running, 55 °C is rose's sum for a robot that sits within a minute when the blowers fail.
- The module's case gets hotter than the tray, and inside more so. The module is used up afterwards. The bench decides: no smoke, no flame.

### Brake board dead: up to 94 V without an end

nerv: nothing in hardware ends it. **The coordinator's mark:** the panel may go dark, but nothing burns, and no single failed part puts more than its limit on the chip or the panel. All by hand.

**Order: `F4`, `R339`, voltage holder, clamp, limiter, module.**

| At 94 V for good | What happens | Chip (limit 100 V, made for 80) | Its gate (limit 100 V) |
|---|---|---:|---:|
| Everything healthy | the voltage holder takes the difference: 2 to 2.5 W with the real load, 8 W just below the limiter's cut. **The panel stays on** | 59 V | 75 V |
| Clamp open | the same, the clamp has nothing to do | 59 V | 75 V |
| Clamp shorted | 20 A, `F4` opens, panel dark | 0 | 0 |
| Voltage holder's transistor shorted, or its zener diode open | the clamp takes 3 to 5 A, `F4` should open within milliseconds. Panel dark | 81 V | 97 V |
| Its zener diode shorted, or its resistor open | the holder doesn't switch on, panel dark | about 0 | about 0 |

- **Three parts do the voltage: transistor, zener diode, resistor. The fourth,** the zener diode from gate to source, is for the shorted clamp: without it the holder's gate would break, and a half-conducting transistor could heat without `F4` opening.
- **Between about 64 and 85 V with the holder shorted** the clamp may draw too little to open `F4` and heat up with 100 W or more. It then normally fails short and `F4` opens. If it fails open instead, that's a second failed protection part: up to about 84 V the chip's gate still stays within 100 V, above that nothing holds it.
- **Depends on `F4`:** it has to break 20 A at 94 V DC, and it must be quick at 3 A. nerv's slow candidate needs checking for that.
- **The protection board's tray has to be screwed to metal too.** Loose, 2.2 W would already bring its plastic to about 80 °C and 8 W to about 130 °C. With 5 K/W to metal at 55 °C it's 61 and 75 °C.
- **Rejected: three parts that only switch the limiter off above 65 V.** The chip would then see the full 94 V for good, and the clamp would have to go, because it conducts from 64 V on.
- **Open:** the transistor has to carry 0.2 A at 40 V for good (many can't, the sheet's DC curve decides). No type chosen.

### To check before the source

- **TPS2490:** the sheet names no largest sense resistor, but no example this small a current either. Rated to 85 °C of air and 80 V lasting. **Its gate sits up to 16 V above the input, 100 V is its limit:** with the voltage holder that's about 75 V. Only with the holder shorted does it get to about 97 V again.
- **Need against the limit:** 0.13 A at 30 V with the worst real load, 0.165 A lowest limit. The module's start may draw more for a moment: simulate.
- **Heat link, candidate:** Microtemp G4, 128 °C, takes 113 °C for good (sheet read). It opens above audit's 110 ± 5. A type for lower temperatures wouldn't stand the module's permitted 105 °C. Whether its contact works at microamps isn't stated.
- **Two 5 V chips in series** lose a little more voltage: to be added up against the 4.5 V the blowers need.
- **5 V chip while holding the voltage down:** the blowers may see up to 6.1 V until it overheats and switches off; they're specified to 5.5. In normal use the module's 5.1 V (5.25 at most) can just touch its lowest threshold. It then only drops a little, it doesn't switch off.
- **Not possible to read:** Analog Devices' sheets (LTC4368, LT4363), their site refuses automatic downloads.

## Metal tray

Closed, fixed, **screwed metal to metal to the robot frame and joined to nothing else:** not to the pack's minus, the 5 V minus or the module's pins. nerv watches the frame and notices 48 V on the tray (*nerv's proposal,* audit has to agree). With a mineral sheet towards plastic (coordinator) and about 3 mm of air to it (audit). **The module is screwed to the tray, or its heat stays inside.** Cables with ferrules and strain relief right at the screw terminals, 0.2 Nm at most, checked at service: a loose 48 V screw is a heat source itself. rose looks for the place: beside or after nerv in the air stream, never ahead of it, not right above the battery plug. **First place (rose, box check only):** upright at the front of the chest, left of the middle, x 42 to 72, y 6 to 50, z 233 to 294. The skin would have to come out about 4 mm for the mineral sheet. **The protection board doesn't fit into that tray;** it needs a place of its own nearby, or another spot for both. Pass on the bench: plastic within rose's limits below, on its side facing the tray, no smoke, no flame.

**The 85 to 95 °C of chest air** come only if the robot keeps walking with dead blowers. With the sit within a minute rose gets about 55 °C by hand.

## Emptying

Two 220k side by side at the module's input: 10 uF from 58 V to under 5 V in about 3 s, about 6 s with one open. How much capacitance the module has inside isn't in its sheet: measure.

## If it dies

The stop chain doesn't use this 5 V (audit read it in nerv's Loon). Panel, lights and blowers go out. nerv counts the panel as lost after 2 s at most, the robot starts its controlled sit right then, and the head should say so (open, nogn). The stop button works throughout. **Bench, a condition:** cut the 5 V while walking in the support.

## Open

- [ ] audit: the protection board, version B
- [ ] nerv: fuse for 100 V DC; time from 48 V to listening
- [ ] audit: `R339` 4.7 ohm, tray on the frame, the voltage holder for up to 94 V
- [ ] Transistor for the voltage holder: 200 V, 0.2 A at 40 V for good
- [ ] rose: place for module and tray; plastic against the hot chest air
- [ ] Question for Traco, not sent, Cam decides: highest output if regulation fails (if it's low enough, the crowbar can go), power drawn when shorted
- [ ] Bench, in the real tray: 3, 5, 10 and 14 W for good or until the cut, 50 W for 0.3 s; the module's case at 85 °C of air and 0.48 A (the maker's curve is for free air); output shorted and half shorted for an hour; start at the lowest battery voltage
- [ ] After audit: source for the protection board. Then the row for `U63` in `CONVERTER_FAULTS.md`

Sources: Traco TMDC 06 (8 Oct 2026) and its curves (page 9); TI TPS2490 (SLVS503F), TPS25947 (SLVSFC9C); Microtemp catalog; nerv's `SECOND_BOARD.md` (`30621fa7`).
