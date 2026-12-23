# Panel power supply (on paper, 2026-12-22)

**PARKED, 2026-12-23 (coordinator). Not in the first robot, don't build on it.** Panel and one blower run on nerv's own 5 V instead, see [`../panel/SIMPLER.md`](../panel/SIMPLER.md). This page and both schematics are kept in case two blowers are needed. Open before any layout:
- the heat of a half-shorted `Q4` and `Q101`
- **never simulated:** start through `D6` and `Q101`, stability without an output capacitor, the 95 V surge. multisim stopped before its model ran once. Its estimate by hand, unchecked: near a full battery the 1.5 W limit takes about 11 ms to charge 10 uF, so more capacitance may run into the start timer

**Hangs on `VIN_F`, the pack side of nerv, see [`../BUS_VOLTAGE.md`](../BUS_VOLTAGE.md):** 50.4 V full, 58.1 V lasting in a pack fault, 95 V for 20 us. Its parts are built for those three. **Not for 94 V that last:** those only get here with two faults, brake board dead and nerv's `Q1` shorted.

**Decided (coordinator): a finished module in a metal tray.** Next to it a small protection board with crowbar and second limiter. **Its 48 V side is version C** (coordinator, 2026-12-22; nerv agreed the same day), with the switch-off by heat and the 5 V cut-off: 55 parts here and a diode on nerv, and `panel_power.loon` shows it. **What follows about a voltage holder is the way there, no longer the design.** The larger version audit had accepted before is in the history (`ec8f045c`). **Source after audit's yes, layout only once rose has fixed the place.**

## What it does

It makes 5 V for the front panel and its two blowers from the robot's 48 V. No signal runs over it.

**Module: Traco THR 10-4811WI, 5.0 V** (decided by audit, 2026-12-22, with the cut-off at 5.29 to 5.49 V). Potted, copper case, 50.8 x 25.4 x 11 mm, 40.5 g, reinforced isolation 3000 V AC, EN/UL 62368-1. **It has pins for a circuit board, no screws.** Before: TMDC 06-4811, 5.1 V, see "Why another module".

| | Needed | Module |
|---|---|---|
| **Input** | 30 to 58 V lasting; 95 V for 20 us; **brake board dead: 64 to 94 V, no end guaranteed** (nerv, `4daafe95`) | 18 to 75 V; 100 V for 0.1 s |
| **Output** | 0.35 A running, 0.48 A with both blowers stuck, 0.69 A at the 5 V chip's top | 5.0 V, 2 A |
| **In still air** | | up to 90 °C with less load. The curve is still to be read, the maker's site refused it for now |
| **Waste heat** | | about 0.7 W without any load (15 mA at 48 V), estimated 1 to 1.2 W running. The old module: 0.4 W |

## Where the parts go

| Place | Parts |
|---|---|
| **nerv, at the tap** | `F4` Schurter 0.25 A, 125 V DC, `3403.0160.24`, one diode, `R339` 4.7 ohm, 5 W, flameproof (*proposed by nerv,* instead of 10 ohm) |
| **Tray: module** | with a one-time thermal fuse on its case |
| **Tray: protection board** | version C with the switch-off by heat and the 5 V cut-off, 55 parts. Source: `panel_power.loon` |
| **Panel's own board** | only a plug for the 5 V |

**Before each session with a robot:** [`../SERVICE_CHECKS.md`](../SERVICE_CHECKS.md).

## Protection board (version C with the switch-off by heat; right on paper by audit's check of `00ce9480`, not signed yet; the 5 V cut-off below is newer and audit hasn't checked it)

**Rule (coordinator):** it survives any one fault, plus a protection part that had already failed unnoticed. What is tested at every start doesn't count as unnoticed.

| Block | Parts | Count |
|---|---|---:|
| **48 V limiter** | TI TPS2490, one transistor (200 V), 0.27 ohm. **Above 0.17 to 0.20 A it switches off within about 30 ms and stays off** until the pack has been off. A resistor and a capacitor for its start delay, one capacitor each for timer and supply, one gate resistor, two for the transistor's power limit (about 1.5 W, *provisional*) | 10 |
| **Clamp and gate protection** | SMCJ58A; 7.5 V zener diode at the limiter's transistor | 2 |
| **Module input** | 2.2 uF, two bleed resistors | 3 |
| **Between the two sides** | 1 Mohm, 1 nF | 2 |
| **Two 5 V chips in series** | TI TPS259470L: **each cuts off by itself above 5.29 to 5.49 V,** limits at 0.51 to 0.69 A, stays off after overheating. Takes up to 23 V. If one is shorted, the other still cuts off and limits | 16 |
| **Test of the cut-offs** | two resistors, and a plug for a test lead with two buttons | 2 |
| **Stay off** | one transistor, two resistors, a capacitor: after a cut-off the 5 V stay away until the pack was off | 4 |
| **Crowbar** | shorts the module's output somewhere between 8 and 20 V, before the 5 V chips' 23 V. The module may stay shorted for good | 4 |
| **Switch-off by heat** | in each tray: two thermal fuses, two transistors, a zener diode, five resistors | 20 |
| **Brake bus kept out** | one diode in the 48 V output, `D6` | 1 |
| **On this board and in the trays** | without plugs | **64** |
| **On nerv** | the diode at the tap | 1 |
| **In all** | | **65** |

### Why a status panel's supply has 65 parts

It also feeds the two blowers that cool the chest, from a battery bus of up to 58 V. Each step answers a fault that somebody found:

| Step | Change | Total | What it bought |
|---|---:|---:|---|
| Own converter board | | 45 to 50 | dropped: a finished module does the conversion |
| Module with a lean protection board | | **24** | limits current on both sides, stops surges, switches off when the module gets hot |
| Crowbar | +4 | 28 | a module that gives too much voltage, with the 5 V chip already dead |
| Second 5 V chip | +4 | **32** | an overloaded cable or panel, with the first chip already shorted |
| Start delay from the chip's own reference | -1 | **31** | nothing given up: the delay no longer depends on the battery voltage |
| Voltage holder | +4 | **35** | up to 94 V on the bus when the brake board is dead |
| Zener diode at its gate (audit), second resistor for the power limit | +2 | **37** | the holder's gate stays within its rating; the power limit can be set |
| Version C: tap behind nerv's `Q1` | -4, +1 on nerv | **34** | the 94 V no longer get here, so the holder goes. Price: the panel goes dark at once if the pack fails |
| Switch-off by heat, first circuit | +7, -2 | **39** | a half-shorted part that draws too little for the fuse: neither tray stays above 95 °C. The old thermal fuse and its resistor go |
| Switch-off by heat, second circuit (audit) | +5 | **44** | no thermal fuse at 58 V in normal use, a wire on ground shows itself, the gate is protected in a surge |
| 5 V cut-off that stays off (nerv, audit, 2026-12-22) | +10 | **54** | a module that gives 5.6 to 6.2 V for good. The old chips passed that on without getting hot, and **nerv can't end it:** the 48 V come from ahead of its breaker, and it can't switch the pack off |
| Test for both cut-offs and the stay-off (audit, coordinator, 2026-12-22) | +2 | **56** | none of the three can die unnoticed |
| Module with 5.0 instead of 5.1 V (coordinator, 2026-12-22) | 0 | **56** | the cut-off fits between a healthy module and the blowers' 5.5 V |

Size: not worked out again since 37 parts (35 x 25 mm, both sides used).

**KiCad 10.0.9's circuit check: no errors.** Its first run by audit found one, a missing supply flag behind `Q4`; that's fixed. The 54 warnings left are about library paths in the copy that was checked.

**audit signs once these are there:** SCHOTT's drawing of the SM092A, multisim's run of the module start and the 95 V surge, and the makers' sheets for TS420-600B, the zener diodes, the Nano-Fit plugs and Schurter's fuse. Also the standard KiCad lands against the makers' drawings.

**Test at every start, without a wire or a part:** the limiter waits before it turns the module on. **If the panel answers within 0.6 s of nerv's processor start, or is already talking then, the transistor is shorted,** and nerv doesn't arm. nerv agrees. The bench has to show that nerv's processor starts within 0.4 s of the 48 V, otherwise the two times overlap.

- **Delay, by hand:** 470k and 10 uF from the chip's own 4 V reference: 1.9 s typical, **1.0 to 2.6 s** with all tolerances and only 10 s off before. It was 330k and 0.7 s at the earliest; nerv only starts listening about 0.3 s after the 48 V (its estimate) and counts its 0.6 s from there, so a healthy panel could have looked shorted. With a shorted transistor the panel should answer after about 0.3 s, estimated.
- Fed from the battery voltage, as planned first, the delay would have varied from about 1.5 to 6 s.
- After a mere restart of nerv's processor the panel is already on: no test then.

**Why not a TPS2553-1 as the second limiter** (that would be one part fewer): it takes 7 V at most. With the first chip shorted, the crowbar would have to trip exactly between 5.5 and 7 V. With the same chip twice, anything between 8 and 20 V will do.

### Against the rule

*Written for version B. "Heat link" is now the switch-off by heat, and the brake board row no longer applies.*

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

**The rule is met on paper, except for that last case above 23 V and the few parts ahead of the limiter.** The 5 V wires each get a second sleeve as well (coordinator). The 5 V minus must not touch the tray anywhere, or the grounds have a second joint. The one joint is on nerv, see "Where the grounds meet" in [`../panel/PLAN.md`](../panel/PLAN.md).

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

### How the module is held

The THR 10-4811WI has pins and no screw holes. **audit accepts it on paper** (2026-12-22, from a description, not a drawing), with five points, worked in here. By hand, nothing built:

```
  lid, 1.5 mm aluminium
  about 12 mm free: wires, thermal fuse plug
  carrier board 56 x 39 x 1.6 mm, on four aluminium posts, 12.5 mm
  module, pins up, base flat against the carrier, soldered
  soft heat pad 25 x 25 mm, thickness chosen per module
  tray floor, 2 mm aluminium, screw heads countersunk from below
  insulating sheet, up to 1 mm, fixed to the tray
```

- **Solder isn't what holds it.** The module sits between carrier and floor and can only move as far as the pad gives. The posts stand about 1 mm beside its long sides.
- **Lengthwise the pins hold it, even with every joint broken and the pad gone.** The module can then drop by at most 2.25 mm. Its pins are at least 5.25 mm long, so they still go right through the 1.6 mm carrier and stick out 1.4 mm. To leave the holes the carrier would have to lift at least 3 mm.
- **The pad's push goes into the carrier, not into the joints:** the module's body is pressed flat against the carrier while it is soldered, and checked with a feeler gauge afterwards. No copper at all lies under it.
- **Eight screws,** four from below into the posts, four through the carrier. All with thread lock, and a paint mark on the four that can be seen. The four from below go in before the insulating sheet and are covered by it. **With any one missing** the other three posts still hold the carrier. The pad sits in the middle, so its push lies on the line between two of them. By hand; the shake test shows it.
- **Pad: Bergquist GAP PAD HC 3.0** (today sold as Henkel TGP HC3000; [sheet](https://www.farnell.com/datasheets/4788148.pdf)). 3.0 W/mK, V-0, −60 to 200 °C, breakdown above 5,000 V AC at its thinnest, glass fibre inside against tearing, 0.5 to 3.2 mm thick.
- **Its thickness is chosen after measuring the module.** The height is 11 ± 0.75 mm, so the gap is anywhere from 0.75 to 2.25 mm. Rule: squeezed by 10 to 40 %, which 1.0, 1.5, 2.0, 2.5 and 3.2 mm cover without a hole. Example: 1.5 mm gap, 2 mm pad, 25 %.
- **Force: about 7 to 28 N** at 10 to 40 %, from the sheet's stiffness (110 kPa, measured at 10 % after 5 minutes). It gets stiffer the more it is squeezed, so the top end is too low by an unknown amount. Measure it: pad on kitchen scales, pressed by 40 %, the most the rule allows (thickest piece at hand, gap at the small end for that thickness). Read it right after pressing, that's when it's highest (audit). **Pass: at most 75 N,** 7.6 kg on the scales. The module's own weight at 50 g is 20 N. Not Laird HD300: about 160 N at 40 %, and its sheet gives no breakdown voltage.
- **Heat: 0.5 to 1.3 K/W through the pad,** from the sheet's values for 1 mm (0.59, 0.51 and 0.45 K/W on this area at 10, 20 and 30 %), thicker ones scaled by hand. At 12 W the case is 6 to 16 K above the floor. That comes on top of the tray figures below.
- **No steel:** posts aluminium, screws M2.5 brass or aluminium with thread lock. Not stainless, it can be slightly magnetic.
- **Distances:** 48 V copper at least 3 mm from posts, walls and 5 V copper. 5 V copper at least 2 mm from posts and walls: pin 4 is the closest. With pads of 2.9 mm it's only 2.1 mm to a post right beside it. **So the posts' middles sit at least 5 mm further along than the pin rows,** that makes it about 3.9 mm (post taken as 5 mm thick). Pin 1 has 4.6 even beside a post, all pads 3.7 to the carrier's end. No copper under the module (maker's sheet), except the six pins' own rings, and those stay under the solder mask on the module's side. Pins 3 and 6 get a pad and nothing else.
- **Wires** are soldered to the carrier's far side and held there twice: at the joint, and again a few mm further along. A wire that breaks off at its joint can't reach the tray or the other side. 48 V wires leave at one short end, 5 V wires at the other. Edges they pass get a grommet. The thermal fuses' plug is reachable with the lid off.
- **Arm for the panel cables:** a small aluminium arm on the tray's front left corner (x -25, y 28), holding the cable bundle near x -20, z 244 to 248, see `../panel/PLAN.md`. brake agreed on conditions (2026-12-23), audit and rose still have to. Not drawn.
- **Height:** about 18.5 mm from the outside of the sheet to the top of the carrier, 30 mm available.
- **Module and brake's coils:** the module has ferrite cores, which to a coil are magnetic material like steel. brake's estimate, nothing measured: the coils end at z 240, 8 to 10 mm below the module (6 with tolerance), which changes them by well under 1 %. Their field at the module is 2 to 3 mT at 25 A. **The stack stays this way up.** The other direction matters more: brake keeps its measuring resistors and their wires at least 15 mm from the module and hears it if the module moves lower or further over the brake board. Planned: x -60 to -34, y -28 to 23, long side along y
- **Turning the stack over wouldn't cool the underside much:** the tray's walls conduct at about 0.5 K/W from top to bottom, so at 12 W it's 3 to 6 K
- **Check at assembly:** module can't be moved by hand, pad squeeze worked out from the measured gap, no contact between any pin and the tray (more than 10 megohm, before the wires go on).
- **Shake test, before a tray goes into a robot** (audit). Module running on a bench supply, 5 V on the oscilloscope set to catch dips, lid closed. Shake it by hand and knock it on wood in all six directions. Then the same with one carrier screw taken out, on the first tray only. **Pass:** 5 V never leaves 4.75 to 5.25 V, nothing rattles, the module can't be moved, paint marks unmoved. Needs: supply for 48 V, load of about 1 A, oscilloscope.
- **Coil test, with the first tray** (audit; doesn't hold up the layout). Brake's coils in their real place under the tray, module at full panel load.
  1. Module off, coils at the highest current brake allows, until the module's case stops getting warmer. Note how much the coils alone warm it.
  2. Module on, coils off: 5 V on the oscilloscope, case temperature once steady.
  3. Module on, coils on, same current as in step 1: the same again.
  - **Pass:** 5 V stays within 4.75 to 5.25 V, and the case is at most 5 K warmer than in step 2, after taking off what step 1 showed.
  - Needs brake's coils, a supply for their current, and brake's word on how long they may carry it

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

**Both trays at once** (asked by rose):

| Case | Module's tray | Protection board's tray |
|---|---|---|
| Normal | under 1 W | under 0.5 W |
| Module faulty | up to 12 W for good | under 1 W |
| Brake board dead | about 1 W | 2.4 W, 3.5 W with the panel overloaded |
| **Both faults at once** | **about 11 W** | **about 9 W** |

**So the two trays don't share a tab** (rose): the board's tray goes to other metal, more likely the right side rail. Wires between the trays: up to 150 mm by my judgement, not calculated. The thermal fuse's two wires decide that, they carry only microamps and pick up noise. *Since 2026-12-23 those two wires are gone, see "Wires between the trays".*

**No tab is fixed yet:** hart still has to answer, because the head's battery is near. The last-but-one column is the one to plan with (rose). No ASA may lie on the neck plate.

**Polycarbonate (90 °C) holds with 8 K to spare in the worst case, ASA doesn't.** The tray itself reaches up to 98 °C there, so no plastic may touch it. With the metal at 65 instead of 55 °C the worst case is 84 °C. **Open until rose's heated-box test:** the 55 °C are a guess. The polycarbonate there must not carry anything (coordinator).

- **rose's limits:** ASA 70 °C for good and 80 for a minute, flame-retardant polycarbonate 90 °C for good.
- **Fixed conditions (coordinator): the tray is screwed to the frame, and the plastic next to it is the flame-retardant polycarbonate.** The front post is too thin for that (about 14 K/W, rose), so an aluminium tab goes to the neck plate instead. Without the post neither holds with ASA.
- 45 °C is the chest with blowers running, 55 °C is rose's sum for a robot that sits within a minute when the blowers fail.
- The module's case gets hotter than the tray, and inside more so. The module is used up afterwards. The bench decides: no smoke, no flame.

### Brake board dead: up to 94 V without an end

nerv: nothing in hardware ends it. **The coordinator's mark:** the panel may go dark, but nothing burns, and no single failed part puts more than its limit on the chip or the panel. All by hand.

**Order: `F4`, `R339`, voltage holder, clamp, limiter, module.**

| At 94 V for good | What happens | Chip (limit 100 V, made for 80) | Its gate (limit 100 V) |
|---|---|---:|---:|
| Everything healthy | the voltage holder takes the difference: 2 to 2.5 W with the real load, 9 W just below the limiter's cut. **The panel stays on** | 59 V | 68 V |
| Clamp open | the same, the clamp has nothing to do | 59 V | 68 V |
| Clamp shorted | about 19 A, `F4` opens, panel dark. The holder's transistor keeps some volts across it, fine for milliseconds only | 0 | 0 |
| Voltage holder's transistor shorted, or its zener diode open | the clamp takes 2 to 5 A until `F4` opens. Panel dark | 85 V | **93 V** |
| Its transistor shorted from drain to gate | its 56 V zener diode gets several amps and dies. Open: as in the row above. Shorted: `F4` opens | 85 V | **93 V** |
| Its zener diode shorted, or its resistor open | the holder doesn't switch on, panel dark | about 0 | about 0 |

- **Three parts do the voltage: transistor, zener diode, resistor. The fourth,** the zener diode from gate to source, is for the shorted clamp: without it the holder's gate would break, and a half-conducting transistor could heat without `F4` opening.
- **Between about 64 and 85 V with the holder shorted** the clamp may draw too little to open `F4` and heat up with 100 W or more. It then normally fails short and `F4` opens. If it fails open instead, that's a second failed protection part: up to about 84 V the chip's gate still stays within 100 V, above that nothing holds it.
- **93 of 100 V is the tightest number on this board** and only counts with the holder shorted. Accepted by the coordinator as a hand sum; **multisim runs exactly this case, and above 100 V the coordinator hears it before any layout.** Worst case means: clamp at the top of its tolerance and at 175 °C inside, `R339` 5 % low, bus at 95 V, zener diode at its top. Without the zener diode it would be 101 V. In TI's sheet a 7.5 V one is the example; audit proposed 10 V (96 V). multisim simulates this case once the parts are chosen.
- **Depends on `F4`:** it has to break 20 A at 94 V DC, and it must be quick at 2 A: a hot clamp draws no more than that, and then heats with about 180 W. nerv's slow candidate needs checking for that.
- **The protection board's tray has to be screwed to metal too.** Loose, 2.2 W would already bring its plastic to about 80 °C and 8 W to about 130 °C. With 5 K/W to metal at 55 °C it's 61 and 75 °C. The transistor needs more than the plastic does: 2.5 K/W, see below.
- **Rejected: three parts that only switch the limiter off above 65 V.** The chip would then see the full 94 V for good, and the clamp would have to go, because it conducts from 64 V on.
- **Transistor: onsemi FQD12N20L** (200 V, DPAK, gate threshold 1 to 2 V; stock not checked), for the holder and for the limiter. Its DC curve allows 1.4 A at 40 V with the case at 25 °C. Hot, by hand, with metal at 55 °C, 2.5 K/W from there to the tray and 3 K/W from the tray to the transistor's pad:

| At 94 V for good | Heat | Case | Inside (audit: 125 °C at most) | Allowed at 43 V |
|---|---|---|---|---|
| Both blowers starting, for good | 2.4 W | 68 °C | 73 | 0.84 A |
| Panel overloaded, 0.69 A | 3.5 W | 74 | 82 | 0.78 |
| Just below the limiter's cut, 0.206 A | 8.9 W | 102 | 122 | 0.49 |

- **Where the heat goes:** pad, board, tray, aluminium tab, neck plate. **Hard conditions: at most 3 K/W from pad to tray and 2.5 K/W from tray to metal,** in `LAYOUT_NOTES.md` with what happens if a board misses them. With 5 K/W to the metal the last row would be at about 140 °C.
- **The last row needs a second fault,** a module that draws up to 11 W at the same time. That's about 20 W in all, so the two trays must not share their metal path. **That's why there is no time limit:** with only the brake board dead it's 2.4 to 3.5 W, and 9 W needs a second, independent fault. If the bench doesn't confirm the heat path, the time limit comes back. The sheet's curve doesn't say whether it was measured or calculated from heat alone: bench.

### Voltage holder shorted, bus at 64 to 85 V: the plastic does not hold on paper

Asked by the coordinator and audit. By hand, nothing measured. Closed tray, 55 °C air and metal, 2.5 K/W from tray to metal, clamp to tray 15 to 30 K/W (assumed), `R339` 4.7 ohm. Ranges run over the clamp's tolerance.

**1. As long as the clamp stays whole, it limits itself.** Its voltage rises by 0.1 % per °C, so its current falls as it heats up:

| Bus | At first | `F4` | After half an hour | Tray |
|---|---|---|---|---|
| 66 V | 0 | never opens | 0 | 55 °C |
| 70 V | 0 to 0.6 A, 0 to 38 W | never opens | 0 to 3 W, clamp up to 110 °C | up to 62 |
| 75 V | 0.2 to 1.4 A, 18 to 95 W | not certain to open | 1 to 7 W, clamp up to **185** | up to 72 |
| 80 V | 1.1 to 2.2 A, 79 to 154 W | not certain to open | 3 to 12 W, clamp up to **260** | up to 81 |
| 85 V | 1.9 to 3 A, 143 to 214 W | not certain to open | clamp dies after about 1 s (up to 140 J), or 5 to 9 W at 210 °C | up to 76 |

**So there is no voltage in this range from which `F4` is certain to open.** The current drops below 1 A too soon, and only from 1 A on do we know a limit for the 0.5 A Schurter fuse: 120 s, read by nerv. From about 75 V the clamp is above its permitted 150 °C, so it may fail.

**2. If it then fails half shorted, it's a heater, and `F4` may carry the current for good:**

| `F4` | Current | 58 V | 70 V | 85 V |
|---|---|---|---|---|
| 0.5 A (Schurter; Littelfuse's curve not read) | 0.5 A, for good | 28 W, plastic 95 °C | 34 W, **103** | 41 W, **114** |
| | 1 A, up to 120 s or longer | 53 W, **131** | 65 W, **148** | 80 W, **170** |
| 0.315 A (no sheet read) | 0.315 A, for good | 18 W, 80 °C | 22 W, 86 | 26 W, **93** |
| | 0.63 A, time unknown | 35 W, **105** | 42 W, **115** | 52 W, **129** |

Temperatures are the final ones; the tray gets there within a few minutes, so 120 s saves little. The polycarbonate's 90 °C are reached at **25 W** with 2.5 K/W to the metal, at 13 W with 5 K/W. **It doesn't hold, with either fuse. The circuit has to change (audit's rule).**

**B is chosen (coordinator, 2026-12-22), on two conditions. Not in the source: first the comparison below has to be answered.**

| | What | Parts | Closes |
|---|---|---:|---|
| **A** | a second voltage holder in series, with its own zener diodes and resistor; the clamp goes | 40 | the case above: one shorted holder no longer matters, and nothing conducts at 64 to 94 V. The chip's gate also stays at about 68 V instead of 93 |
| **B** | A, plus a resistor ahead of each holder's gate, and a second thermal fuse on this tray that switches both holders off through a small transistor each | 47 | also **every other half-shorted part behind the holders,** the limiter chip for one. That gap exists on a healthy bus too: up to about 30 W at 58 V with the 0.5 A fuse, more above |

- **The voltage drop stays at about 2.5 V** if both gates hang on the bus ahead of the first holder.
- **Heat stays the same in total,** but each holder has to be able to carry the 9 W alone.
- **Cost:** a third power transistor, so roughly 40 x 25 mm instead of 35 x 25.
- Without the clamp, multisim has to show that the holders catch the 95 V, 20 us surge.

**How B avoids the unknown insulation (coordinator's condition).** The thermal fuse no longer sits in the gate wire. It holds two small transistors off. When it opens, they switch on and pull the holders' gates to ground.
- **Needed:** 50 kohm or more across the opened fuse at 28 V, 24 at 58 V, 15 at 94 V (1 Mohm feeding each transistor, half of it to spare).
- **Stated:** SCHOTT's SEFUSE catalog (August 2026) uses 0.2 Mohm from lead to lead as the limit for "open", after 10 minutes at the fuse's highest temperature. That's at least 4 times what's needed. The catalog's sentence is worded the wrong way round ("less than"), so SCHOTT's drawing has to confirm it.
- **Candidate: SM092A,** opens at 89 to 95 °C, up to 200 °C afterwards, body at most 72 °C in lasting use, rated for 50 V DC (UL, VDE). It would only see about 0.6 V. With the tray at 95 °C the plastic is at about 80 °C. In the double fault with 9 W the tray reaches 75 °C, slightly over the 72.
- A broken wire or a loose fuse switches the panel off, so that fault shows itself.
- **Can a test at start notice a stuck thermal fuse? No.** It only shows whether it opens by opening once. A test could check the transistors behind it, for about 3 parts and a signal wire that this board doesn't have today.
- **Instead, one more part: two thermal fuses in series.** Either one opening switches the holders off, so one stuck fuse no longer matters. It stays hidden, but it takes two of them. Not counted in the 47.
- **The same circuit would fix the first thermal fuse on the module,** for one more part (48 in all).

**What B closes and what it doesn't. 47 parts are not "everything covered":**

| Case | B |
|---|---|
| **HIDDEN: second thermal fuse stuck, then the limiter chip fails half shorted** | **not closed, and nothing notices the stuck fuse.** Up to about 30 W at 58 V with the 0.5 A fuse, plastic up to 95 °C or more |
| One holder shorted, bus up to 94 V for good | closed |
| Limiter chip, its transistor or a capacitor behind the holders fails half shorted | closed, the second thermal fuse ends it |
| Both holders shorted and the brake board dead | not closed, accepted as a risk by the coordinator |
| Half short ahead of the holders: plug, cable, a holder's own path to ground | not closed. Only `F4` and the tray |
| Module above 23 V with a dead crowbar | not closed, accepted by audit |
| Any of this in the real tray | not shown until the bench |

### What if the panel simply went dark when the brake board dies? (coordinator)

**Lost:**
- **the "Sitting soon" beeps and the yellow light, for exactly this sit.** The head's speaker isn't built, so nobody nearby would get any warning except that the robot stops walking;
- code 4 on the spot. It could show after the next start, if nerv finds the fault again. Until then the label's "no light at all" sends people to the panel's cable instead of the brake board. It does say to unplug the battery first;
- the blowers, for the sit. rose's 55 °C already counts on that.

**Not lost:** the sit itself, the stop button, holding the power button for 3 s, nerv's own record. **So the panel doesn't have to stay lit for the robot to stop safely.** **But it's the only warning a person near the robot gets before it sits** (coordinator: that's an argument for the lit panel, apart from any part count). It isn't what makes the board big.

**What the board would shrink to:**

| | Parts | Size, estimated | Heat at 94 V |
|---|---:|---|---|
| B, panel stays lit | 47 | about 40 x 25 mm | 2.4 to 3.5 W, 9 with a second fault |
| Goes dark: this board switches itself off above about 65 V | about the same or more | the same | almost none |
| Goes dark: this board blows `F4` on purpose | about 41, without B's second thermal fuse | about 35 x 25 | none. Every such event needs a technician and a new fuse |
| **94 V never get here,** because nerv or the brake board ends them | **33** | about 30 x 25 | none |

**Going dark hardly saves parts.** The parts are there so that 94 V without an end can't burn anything after one more fault, and a switch needs as many as a holder. It only saves the heat path: no 3 K/W and no 2.5 K/W to rose's metal.

**What saves parts is ending the 94 V at the source.** nerv has the same problem: its fuses `F1` (72 V) and `F3` (63 V) aren't rated for it either (`SECOND_BOARD.md`). One cut-off there could serve all of them. It has to survive a fault itself or be tested at every start, or the case is back here. Its parts would be added there, not counted here. The half-shorted limiter chip then stays open: with 0.315 A about 18 W, plastic about 80 °C, for a current the fuse carries for good; more between 0.315 and 0.63 A.

**Draw nothing until brake and nerv have answered (coordinator).** If they can't end it, B stays, and the panel stays lit at no extra cost in parts.

### Version C: take the 48 V from the pack's side of nerv's ideal diode (chosen by the coordinator, nerv agrees)

`F4` hangs on `VIN` today, where the 94 V appear. `VIN_F` is the pack's side of nerv's `Q1`. In nerv's circuit `Q1` passes current from `VIN_F` to `VIN` and blocks the way back (checked by audit, and by me in nerv's source). The head's port already hangs there. **So the lasting 94 V don't get here, and the panel stays lit with its warning.**

| | C | B |
|---|---|---|
| Parts | **34:** today's 37, minus the voltage holder's 4, plus a diode of 100 V or more against a reversed pack. nerv offers to put the diode beside `F4`, then it's 33 here and 1 there | 47 |
| Size, estimated | about 30 x 25 mm | about 40 x 25 |
| Lasting heat in a transistor, 3 K/W from pad to tray | gone | needed |
| `F4` | has to break pack voltage, up to 58 V in a pack fault | 94 V DC |
| Voltage lost ahead of the module | about 0.8 V | about 2.5 V |

- **The new diode sits ahead of the clamp,** or the clamp would conduct with a reversed pack.
- **The clamp and the 7.5 V zener diode stay** for the 95 V, 20 us surge. By hand the clamp then takes up to 4 A and 6 mJ, and the chip's gate sees up to 88 V.
- **94 V come back with two faults: brake board dead and `Q1` shorted** (corrected by brake). The pack doesn't count as protection, because it may open its charge switches by itself, for instance when braking into a full pack. A shorted `Q1` isn't noticed today. **So the coordinator requires a test of `Q1` at every start (nerv, not drawn yet), and until then a measurement by hand before every test with power.** That doesn't bring version B back.
  - **With both faults the panel may be lost, and this board counts as damaged afterwards.** Accepted by audit **only as long as the robot refuses to start with a shorted `Q1`,** or `Q1` has been measured by hand.
  - By audit's hand sum: at a lasting 94 V the clamp takes 4 to 5 A and may die within milliseconds. Then `F4` opens, or the clamp fails open and the limiter's gate pin reaches about 101 V, limit 100. A lasting fire isn't expected, because the switch-off by heat ends the slow case.
- **THE PRICE: if the pack itself is the fault, the panel goes dark at once, with no beep and no light.** That covers the pack's breaker opening, a dead pack, a loose or pulled plug. On `VIN` it would have stayed on for about a second longer. It goes dark with the rest of the robot. **So the panel can't be the one that warns when the pack is gone.** That needs something with its own supply, already a separate open item ("Room for a buzzer" in nerv's `SECOND_BOARD.md`).
- **Conditions (coordinator):** nerv agrees explicitly and says what else hangs on `VIN_F` and whether this load changes anything there. The fuse's own sheet, not a catalog, states its opening time at 1.25 times and at twice its rating. If there is no such part, back to the coordinator before B. 3 K/W to rose's metal stays. **Drawing starts once nerv agrees.**

**Worst real load in C,** with up to 0.9 V for the new diode, 4.7 ohm in `R339` and 1.5 ohm for the fuse (both guessed high until the parts are chosen). Lowest limit 0.165 A:

| Panel | 45 V | 33 V | 30 V | 27.8 V |
|---|---|---|---|---|
| Both blowers starting or stuck, 0.48 A | 0.07 A | 0.10 | 0.11 | 0.12 |
| The same with lights and chips at 0.12 A | 0.08 | 0.11 | 0.13 | **0.14** |
| 5 V chip at its top, 0.69 A | 0.11 | 0.15 | 0.16 | **0.18** |

So the worst real load keeps about 18 % at 27.8 V: 0.135 A, against 0.138 with the voltage holder. That's hardly better, because this table also counts `R339` and the fuse, about 0.8 V together, which the earlier one left out. A faulty panel that draws 0.69 A for good can trip the limiter below about 30 V, as in the other versions.

**Half-shorted part in C,** by hand, 2.5 K/W to the metal, metal and air at 55 °C. A real tray of 1 to 1.5 mm aluminium with its board stores about 15 to 25 J/K, not 80. The plastic warms more slowly than the tray, that helps:

| Fuse | Current | Heat at 50.4 / 58.1 V | Plastic after 120 s | Plastic for good |
|---|---|---|---|---|
| 0.315 A | 0.315 A | 15 / 18 W | 64 to 67 °C | **77 / 81 °C** |
| 0.315 A | 0.63 A | 30 / 35 W | **72 to 78** | 98 / 105, if it never opened |
| 0.5 A | 0.5 A | 24 / 28 W | 69 to 74 | 89 / **95** |

- **With 0.315 A it holds on paper,** if the fuse's sheet promises to open within about 3 minutes at twice its rating. With 0.5 A it doesn't.
- **What the fuse does between 1 and 2 times its rating isn't known yet.** At 1.25 times, for good, it would be 82 / 87 °C.
- **The tray still needs its metal:** about 3 K/W or better. With 5 K/W it doesn't hold.
- The tray itself reaches 115 to 132 °C after 120 s at 0.63 A.
- The thermal fuse on the module and the short pulse of the surge stay to be tested as before.

### Switch-off by heat, so the plastic doesn't hang on the fuse or on rose's metal (*in the source as proposed:* yes from the coordinator, audit still has to judge it)

**THE ONE CONDITION EVERYTHING HERE RESTS ON: at most 55 °C of air around both trays.** That's rose's guess until the heated-box test. If it's wrong, the chain breaks in this order, by hand:
- **above about 62 °C** the thermal fuses sit above the 72 °C their maker recommends for good. They age and may open for nothing, and then the panel is dark for good;
- **above about 80 °C** they can open in normal use at once;
- **above about 82 °C** the plastic passes its 90 °C in a fault, even though the switch-off works.

**No fuse alone gives real reserve.** Each has a range without any promise, and a half-shorted part can sit exactly there. By hand, at 50.4 / 58.1 V:

| Fuse, stated by its sheet (read by nerv) | Worst heat that may last |
|---|---|
| Bel 0685F0375: holds 0.375 A for 4 h, opens within 5 s at 0.75 A | just under 0.75 A: 35 / 40 W |
| Schurter UMT 250 3403.0161.24, 0.315 A: opens within 120 s at 0.63 A | just under 0.63 A: 29 / 34 W |
| **Schurter UMT 250 3403.0160.24, 0.25 A:** opens within 120 s at 0.5 A | just under 0.5 A: 24 / 28 W |

**Larger tray: doesn't get there.** For 80 °C at the plastic with 5 K/W to metal it needs about 190 cm² for 15 W and about 540 cm² for 29 W. Today it's 37 cm².

**Switch-off by heat: 43 parts here and the diode on nerv, 44 in all.** That's 10 more than C. Half of it answers audit's points.
- One P-channel transistor (Diodes DMP10H400SK3, 100 V, DPAK, gate threshold 1 to 3 V; stock not checked) ahead of everything on this board.
- **Two thermal fuses in series in each tray hold a small second transistor off** (until 2026-12-23 all four in one string). If one opens, that transistor shorts the first one's gate, and everything behind it is off for good.
- **Why not simply in the gate's path to ground:** the open fuse would then see up to 58 V and is rated 50 V DC (audit). Here it sees about 0.6 V, unless something else has failed first, see below. A zener diode in that path was audit's other way: by hand it works too, with 41 parts, but the transistor would then be held off with only about 0.2 V to spare when hot, and it adds about 0.3 W in the tray.
- **When could a thermal fuse still see the full 58 V? Only if it opens after something else has already failed:**

| First fault | Then a fuse opens | Matters? |
|---|---|---|
| None | about 0.6 V | the normal case |
| Small transistor `Q5` or its resistor `R19` open (hidden, service check) | up to 58 V, at most 0.02 mA through `R18` | the switch-off is already dead then. The fuse protects nothing any more. Accepted by audit |
| The string's far end touches ground | up to 58 V, at most 6 mA through `R17` | everything behind `Q4` is already off and stays off, whether the fuse breaks this or not. Accepted by audit. **After such a fault all four thermal fuses are replaced** |

  A 15 V zener diode across the string would cover the first row only as long as `R19` is good, so it isn't in.
- **A wire touching ground also switches off,** so that fault shows itself. Before, it would have stayed hidden.
- A zener diode holds the gate at 15 V in a surge, 20 are allowed.
- **Thermal fuse: SCHOTT SM092A,** opens at 89 to 95 °C. The one planned on the module so far (128 °C, in the limiter's gate wire) and its resistor go.
- **Result: neither tray stays above 95 °C, so the plastic stays at about 80 °C, limit 90.** That no longer depends on the fuse, on K/W to the metal or on rose's 55 °C, only on the air (taken as 55 °C). 
- **Overshoot, by hand:** the tray heats on until the thermal fuse has caught up. With 28 W in this tray:

| Thermal fuse lags by (guessed) | Tray, peak | Plastic, peak |
|---|---|---|
| 5 s | 100 to 104 °C | 75 °C |
| 15 s | 110 to 118 | 79 |
| 30 s | 121 to 133 | 85 |

  The module's tray with 12 W only goes 1 to 2 °C over. So the thermal fuses have to sit close to the parts, bench decides.
- **Can that trip them in normal use? No.** The overshoot only comes after a fault has already heated the tray to 89 °C. In normal use both trays stay at about 67 °C or less in 55 °C air, 22 °C below the lowest opening temperature.
- **Insulation needed once open:** 0.1 Mohm at the lowest battery, 0.05 at 57 V, by hand with a gain of 100. The catalog's 0.2 Mohm would do, but its wording is unclear. **SCHOTT's drawing first, then build on it** (no. 60 on Cam's download list).
- **Hottest healthy tray against the fuse's lasting limit** (55 °C air, blowers failed): this tray about 64 °C, the module's 62 to 65, limit 72. That's 7 °C to spare.
- A broken wire or a loose thermal fuse switches off.

### Wires between the trays, and a heat switch in each tray (2026-12-23, drawn, audit passed the circuit on paper at `1119bffd`)
**Why:** the module sits at the back (tray 1), this board at the front (tray 2), the brake board in between. If the two thermal fuse wires rub through against each other, the fuses are bridged and nobody notices (audit). brake wouldn't have them over its board either: a break there ends the supply for good, and its switches could reach them.

**So those two wires go away** (audit agrees). `TF3` and `TF4` get their own switch in the module's tray: `Q101`, `Q102`, `D101`, `R101` to `R105` on the module's carrier, drawn in [`module_tray.loon`](module_tray.loon), a copy of `Q4`'s circuit. `TF1` and `TF2` keep theirs here. **8 parts more, and `D6` below.** Each tray then switches off what heats it; the one here also cuts off the module.
- Each pair of fuses has its own plug, right at the fuses. The service check pulls one after the other.
- **`Q101` half shorted: its own fuses can't end that.** But the limiter lets at most 0.206 A into the tray. **So module and switch together stay under 12.0 W at 58.1 V (a pack fault), 10.4 W at 50.4 V,** minus what leaves as 5 V, whatever the switch does. That's the case "module faulty, 12 W for good" in the table above. **Condition (audit): the module's tray stays screwed to metal.**
- **`D6` keeps the brake bus out** (audit): a 400 V diode in this board's 48 V output. It costs up to 1 V, by hand: the worst real load takes 0.141 A instead of 0.135 at 27.8 V, so 15 % are left to the limiter's 0.165 A instead of 18. The module runs down to about 16 V.
- **audit accepts both figures:** the 12.0 W, because that takes a faulty tray and a pack fault at once, and the 15 %, on paper. Bench: at 27.8 V, cold too, both blowers stuck.
- **Lands of `Q4`, `Q101` and `D6` against the makers' drawings (kore; checked independently by audit, 2026-12-23: right):** KiCad's TO-252-2 and D_SMA fit. Diodes DS35932 Rev. 5: pitch 4.572 against 4.56 mm, overall 10.7 against 10.6, tab 5.63 against 5.8 wide. DS16003 Rev. 24: pitch 4.00, pads 2.5 x 1.7 against 2.5 x 1.8.
- **The switch's parts don't fit on the carrier** (audit's question, 2026-12-23). Nothing but the six pins may have copper under the module, on either side; a trace leaves a pad only straight outward (audit). Beside the module 6.8 mm are left to the carrier's edge, 4.3 once 48 V copper keeps 3 mm to the wall, less at the posts. `Q101` alone needs 7.
  - ***Proposed:* its own small board above the carrier,** on the same four posts with 5 mm spacers, parts facing down, with a cut-out for wires and plug. By hand: 3.4 mm from it to the lid, 2.6 between `Q101` and the carrier, so tight in height. Two more wires, to pins 1 and 2. The carrier then holds only the module and wires. **On hold, not drawn** (coordinator; audit too, 2026-12-23): without a separate supply, or without a brake board between the trays, it isn't needed.
  - **If it does come, audit's conditions:** copper above the module is allowed with the carrier in between. The carrier is fixed on its own, threaded spacers as its screws, thread lock and paint marks; the switch board gets its own screws on top. "Any one missing" counts for both levels. Shake test with the switch board fitted.
  - **OPEN, `Q101` half shorted makes about 8 W** (audit), and in the air its board would burn. Its heat has to reach the tray: about 20 x 20 mm of copper on the upper side, vias to the tab, insulating heat pad to the lid, about 2.5 K/W for 3 mm, so roughly 20 K (audit, by hand). The pad's force on the posts still has to be added.
  - **OPEN, the same for `Q4` in the other tray:** no way for its heat is planned so far. The tray's temperatures in this file don't cover the board under `Q4`. It needs the same kind of copper and pad.
- **Open:** the module's land, drawn (`Traco_THR10-48xxWI_THT`), positions checked by audit. Holes 1.7 instead of 1.5 and pads 2.9 instead of 2.6 (audit: ± 0.25 in position has to fit), audit's record lies beside it; the module's start through `D6` and `Q101` (multisim).

**Two pairs are left, not over the sheet's strip but higher, straight from tray to tray:** x -25 to 45, y 18 to 28, z 252 to 257, about 70 mm. By box check 6.5 mm to the shoulder motor, 8 to the neck cable, 11.5 to the brake board's box, 9 to the sheet, 3.5 to the panel's cables. In brake's strip they don't fit: 16 to 18 mm side by side, 14 are there. **brake agrees to the higher way (2026-12-23), as long as the tubes can't sag onto the panel's cables.** Its parts below stay within 8 mm. rose: the space is free, also for gryp's lock and the way to its bolt.
- **Each pair in its own closed, stiff tube,** 600 V, 130 °C, flame-rated, held at both trays, so it can't sag. **Fixed at one, sliding at the other, 2 mm each way:** the trays can move against each other (rose). Tubes and trays come out together. The sheet lies under them as the second barrier; on the right it only reaches 5 mm past them. **audit: enough if** a tube with one end loose still can't get past the sheet's edge or down to the brake board, checked by hand on the real parts. Otherwise an upright edge on the sheet or a third holder.
- Pack voltage pair twisted, about 4 mm with its tube. 5 V pair for 3 A for good, about 5 mm.
- **Fuse ahead of the crossing: `F4` on nerv,** Schurter 0.25 A, breaks 100 A at 125 V DC by its sheet (read by nerv). In front of it only nerv's tap. The limiter in tray 2 is ahead as well: off after 11 to 27 ms above 0.165 to 0.206 A.

| Fault on a pair | What this supply does | Panel, nerv |
|---|---|---|
| Any one of the four wires broken | module or panel without supply | dark, "panel lost", robot sits |
| 48 V wire on its own minus | limiter off for good, `F4` behind it | the same |
| 5 V wire on its own minus | module or limiter limits | the same |
| 48 V wire on a 5 V wire (both tubes gone) | on plus: crowbar and limiter end it. On minus: the current goes back through nerv's ground joint until the limiter is off | dark, robot sits. *The peak at the panel isn't worked out for this case* |
| The two minus wires on each other | a second ground joint. **Hidden** | works on. Service check: megohms between the grounds, both ends unplugged |
| 48 V wire on brake's ground | limiter off for good, `F4` behind it | dark, robot sits |
| 48 V minus on brake's ground | shares a little of the brake board's ground current. **Hidden** | works on. The same service check |
| 48 V wire on the brake bus | `D6` blocks it from this board. **`D6` shorted (hidden, service check):** the bus feeds back through `Q2` and `Q4` into clamp `D3`, no fuse in that path, wires or parts burn. nerv's diode at `F4` keeps it off the tap. The module gets the bus in any case | dark. The module may die; whether its insulation holds then isn't known |
| 5 V plus on the brake bus | crowbar fires, then burns. Can reach the panel | stop table in [`../panel/PLAN.md`](../panel/PLAN.md) |
| 5 V minus on the brake bus | lifts the panel's ground, back through nerv's plug | the same table |

**In normal use the module's tray needs no metal for its heat, but it stays screwed to metal** (audit, 2026-12-23): a half shorted `Q101` can put up to 12 W into it, and its own fuses can't end that. Touching nothing, it's at 62 to 65 °C in 55 °C air in normal use; its thermal fuse may see 72 for good. With only one thermal fuse it would have needed 10 K/W to metal in case that one sticks, and rose's post gives about 14. The second one costs one part and ends that. So the module can sit away from the neck plate, and the plate's own cut-off isn't needed. Both trays need their screws to the frame anyway, so nerv notices 48 V on them.

**What it doesn't close:**

| Case | |
|---|---|
| **HIDDEN: a tray's heat switch dead: `Q4` shorted, `Q5` dead, `R18` or `R19` open in this one; `Q101` shorted, `Q102` dead, `R104` or `R105` open in the module's; or the two wires to that tray's fuses touching each other,** then a half-shorted part | only the fuse is left, up to 24 to 28 W. Nothing notices it in use. **Service check "heat switch"** in [`../SERVICE_CHECKS.md`](../SERVICE_CHECKS.md), step by step. Enough for audit, because it takes a second fault to heat anything |
| **HIDDEN, and the service check doesn't find it: `D1` open** | `Q4`'s gate has no limit in the 95 V surge then. It only matters in those 20 us; `Q4` may be damaged, and if it shorts, the check finds that |
| One thermal fuse stuck closed | not noticed, but covered: each tray has two |
| Half short ahead of the transistor: plug, cable | only the fuse |

**Fuse: Schurter UMT 250, 0.25 A, `3403.0160.24`** (nerv's choice, `420afb4a`; audit has the last word). From its sheet, read by nerv: breaks 100 A at 125 V DC, carries 0.31 A for at least 60 min, opens within 120 s at 0.5 A and within 10 to 100 ms at 2.5 A.
- **Not enough by itself:** between 0.31 and 0.5 A it promises nothing. 0.31 A for good is 15 to 17 W: 80 to 84 °C at the plastic with 3 K/W, 95 to 101 with 5. Just under 0.5 A it's 24 to 28 W: 95 to 101 °C and 117 to 128. **So the switch-off by heat is needed with this fuse too.**
- **Not too small:** highest normal current about 0.09 A at 27.8 V (0.35 A on the 5 V side, by hand). With both blowers starting or stuck and all lights on 0.14 A, and that's the one counted: 0.14 / 0.25 = 56 % of its rating. **In warm air it keeps about 84 % at 60 °C and 79 % at 70 °C** (read by eye from Schurter's curve by nerv), so 0.21 and 0.197 A. **It fits, with 29 % to spare at 70 °C.** The limiter's 0.206 A wouldn't be allowed for good at 70 °C. 0.206 A only flow in a fault, or for milliseconds at the start.
- At most 0.8 V drop at 0.25 A, so about 0.4 V at 0.14 A. The worst load at 27.8 V stays at 0.14 A.

**Why a Schurter and not the Bel:** it's rated 125 V DC, so the 95 V spike is within its rating, Bel's 63 V aren't. And it's tougher. Share of the melting value, by hand:

| Event | A²s | Bel, 0.0007 | Schurter, 0.2 |
|---|---:|---:|---:|
| Plugging in, 100 nF ahead of the limiter | 0.00003 | 4 % | none |
| nerv opens a short, 86 V for 10 us, through the clamp | 0.00008 | 11 % | none |
| Planned worst, 95 V for 20 us | 0.0003 | **47 %** | 0.2 % |

"Quickly at 2 A" was for the voltage holder and is no longer needed.

### Cut-off at the neck plate, 65 °C (required by the coordinator and hart, via rose, *not in the source*)

The module's supply switches off before the plate reaches 65 °C, in hardware, without the main computer.

- **Circuit, proposed:** a temperature switch on a tiny board, clamped under the screw that joins the aluminium tab to the plate. TI TMP390, set to 60 °C, trips between 57.5 and 62.5 °C (sheet), back on about 5 °C lower. It runs from the limiter chip's 4 V reference and releases that chip's enable pin. About 5 parts more. Off comes up to a few seconds late because of the start capacitor, that doesn't matter here.
- **Fails to off:** supply or signal wire broken, plug out. **A broken ground wire might not,** so it gets two. **A sensor that lifts off the plate but stays connected can't be noticed electrically.** That's why it sits under the tab's own screw.
- **Bench:** warm the sensor with the panel running: the panel has to go dark by 62.5 °C at the plate. Each wire pulled once.
- **THE PRICE: the shoulder motors heat the same plate.** If they alone bring it to about 58 °C, the panel goes dark and the robot sits, without a beep. In normal use the limit is 55 °C, so there are only 2.5 °C in between.

**The module's heat with that cut-off,** by hand, tab 3 K/W, plate at its end of 65 °C:

| Module gives off | Air | Tray | Plastic |
|---|---|---|---|
| 5 W | 45 °C | 70 °C | 61 °C |
| 5 W | 55 °C | 73 | 66 |
| 12 W | 45 °C | 85 | 70 |
| 12 W | 55 °C | 87 | **75** |

After that it cools down. 12 W can only last where the plate stays below the cut-off by itself, and then nothing gets hotter than in this table.

**In normal use the module gives off 0.5 to 0.7 W** (0.42 to 0.53 A at 5.1 V, 80 % efficiency), up to 1.2 W if the efficiency is only 70 % in the cold.

### Second tray without 2.5 K/W (rose can't confirm the right side rail)

**In version C nothing in this tray heats for good in normal use,** under 0.5 W. The 9 W belonged to the voltage holder. What's left is a half-shorted part, limited only by `F4`. Tray and plastic for good, 50.4 V, metal and air at 55 °C:

| `F4` | Heat | 3 K/W | 4 K/W | 5 K/W |
|---|---|---|---|---|
| 0.25 A | 12 W | 88 / 76 °C | 98 / 82 | 107 / **88** |
| 0.315 A | 15 W | 97 / 81 | 109 / **89** | 120 / **96** |
| 0.5 A (nerv's choice so far) | 24 W | 120 / 96 | 139 / 107 | 157 / 119 |

- **4 K/W works with 0.315 A, 5 K/W with 0.25 A, both without real reserve.** A fuse that carries 1.25 times its rating for good takes that away again.
- The rail itself has a limit of 60 °C (rose). Whether it takes 12 to 15 W for good besides the cells' heat isn't calculated.
- **nerv has found no 0.315 A fuse with a stated time yet.** The 0.5 A Schurter guarantees only 120 s at 1 A.

### To check before the source

- **TPS2490:** the sheet names no largest sense resistor, but no example this small a current either. Rated to 85 °C of air and 80 V lasting. **Its gate sits up to 16 V above the input, 100 V is its limit:** with the voltage holder and the 7.5 V zener diode that's about 68 V. With the holder shorted it's up to 93 V, see "Brake board dead".
- **Need against the limit:** 0.13 A at 30 V with the worst real load, 0.165 A lowest limit. The module's start may draw more for a moment: simulate.
- **Heat link, open (audit): how well does it insulate once open and still hot?** The maker's catalog gives no figure, it only warns that too much heat afterwards can make it conduct again. With 1 Mohm at the gate, less than about 30 Mohm could keep the transistor half on. The chip's power limit then switches it off. Measure at 130 to 200 °C before anything relies on the link.
- **The latch only opens when the supply falls below about 8 V:** the enable pin hangs on the chip's own reference. A short battery dip to 28 V doesn't give a new attempt.
- **The 5 V chips' small pins take 6.5 V at most,** the module may give up to 23 V: 470k into `EN`; the cut-off pin sees 5.0 V then, 6.2 V when held off. `AUXOFF` and `FLT` unused.
- **5 V too high: this board ends it** (nerv, audit, coordinator, 2026-12-22). By hand from the sheets, nothing measured. **Each chip cuts off at 5.29 to 5.49 V,** all tolerances in:

  | Room on both sides | THR 10-4811WI, now | TMDC 06-4811, before |
  |---|---|---|
  | module, lasting, any load, up to 85 °C air | 4.86 to **5.15 V** | 4.89 to 5.31 V |
  | the same when one blower goes off (0.14 A) | 5.22 V | 5.43 V |
  | when both go off at once (0.28 A) | 5.29 V | 5.55 V |
  | the sheet's own test step in full | 5.40 V (0.5 A) | 5.57 V (0.3 A) |
  | **what the cut-off sees of these peaks, after the 22 nF** | 5.18 / 5.21 / 5.27 V | 5.38 / 5.45 / 5.46 V |
  | **the cut-off** | **5.29 to 5.49 V** | 5.49 to 5.70 V |
  | room below it, lasting / highest peak of this panel | **0.14 / 0.08 V** | 0.18 / 0.03 V |
  | room up to the blowers' 5.5 V | **always kept** | up to 0.2 V over |

  - **Peaks:** both sheets allow 5 %, for 0.5 and for 0.3 A. Smaller steps are taken in proportion, falling evenly over the sheet's time (0.3 and 0.5 ms). **Even without the proportion,** with the full 5 %, the THR stays 0.02 V below the cut-off. No step of the panel is that big: 0.41 A with both blowers stuck.
  - **The filter isn't needed for normal use:** even bare, one blower going off leaves 0.07 V. It helps with both at once.
  - **How high the panel gets in a fault, with that filter:** a step to 6 V passes for about 0.16 ms, to 7 V reaches 5.6 V, to 23 V 4.9 V. **Worst anywhere 6.2 V,** for a step to 6.2 V, under 0.2 ms. Below audit's 6.5 V. With the panel's capacitors at 60 of their 99 uF and the chip's highest limit, 0.69 A.
  - **Enough at the low end?** At least 4.86 V from the module, minus about 0.15 V over both chips, blower limiter and cable at 0.48 A: 4.7 V at the blowers, about 4.56 V for a moment when both start at once. They need 4.5 V. The 3.3 V regulator works from 4.5 V on.
  - **Then it stays off.** With the module on and the panel dark for 0.27 to 0.86 s, a transistor holds the first chip off until the module falls below about 4.2 V. A normal start leaves the panel dark for under 0.1 s. **The pack has to stay off about 10 s.** A short in the panel now ends the same way.
  - **Both chips have a cut-off, not only the first.** With the old chip in second place and the first one shorted, 6.2 V would reach the panel for good.
  - **First chip shorted and module too high:** the second cuts off, but nothing holds it off. It comes back if the module does, never above 5.5 V for good. Accepted by audit.
  - **Test, "5 V cut-off" in [`../SERVICE_CHECKS.md`](../SERVICE_CHECKS.md):** a button puts a resistor beside the divider, so the chip has to cut off at 4.7 V or less, that is at the module's normal 5 V. It finds a dead chip input, an open or shorted divider, and a dead stay-off. It doesn't measure the exact voltage; that's done once on the bench, each chip alone.

  **The other way, keeping the TMDC with a slower filter** (audit passed it on paper at `d5fd042a`, with 220 nF instead of 10): the peak is then filtered out well. **But a fault gets too high at the panel.** By hand, slowest filter, capacitors at 60 uF:

  | Module jumps to | TMDC, 220 nF | THR, 22 nF |
  |---|---|---|
  | 6 V | 6.0 V for 2.5 ms | 6.0 V for 0.15 ms |
  | 7 V | **7.0 V** for 0.9 ms | 5.6 V |
  | 8 V | **8.0 V** for 0.6 ms | 5.3 V |
  | 23 V | 5.8 V | 4.9 V |
  | worst of all | **about 9 V** | 6.2 V |

  The flip-flop and the reset chip take 6.5 V, the blower limiters 7 V. With the TMDC, 22 nF would keep the worst at 6.4 V but leave only 0.03 V between both blowers stopping and a cut-off. **So the smaller filter needs the 5.0 V module.** audit agreed and withdrew the 220 nF, and with it the blower test at 5.8 V.

  **Why another module, and why this one.** The TMDC squeezed the cut-off from both sides. From Traco's sheets, 5.0 V, 18 to 75 V in:

  | | Lasting highest | Why not |
  |---|---|---|
  | **THR 10-4811WI** | **5.15 V** | chosen: ±1 %, peak stated, copper case, trim pin as a reserve |
  | TMR 8-4811WI | 5.20 V | weaker regulation, only 0.09 V to the cut-off |
  | TMR 4-4811WI | not worked out | 0.8 A is close to the chips' 0.69 A, and its peak belongs to a 0.2 A step |
  | TEN 8-4811WI, TMR 6-4811WI, THM 10-4811WI | 5.15 V | their sheets don't say how high the peak is |

  **What the swap costs, open:**
  - **No screws.** It needs a small carrier or wires on its pins, and its case has to be pressed onto the tray. Body and pins are 17 mm high, the old one was 26.5.
  - **More heat in normal use,** by estimate 1 to 1.2 W instead of 0.4.
  - **It can deliver about 3 A into a short** (150 % typical), the old one 1.8. The crowbar then heats its tray with about 4 to 5 W instead of 2 to 3, and the 48 V limiter may not notice. **Accepted by audit on two conditions:** the bench test below, and "a dark panel means battery off" stays on the label. The robot sits, a person switches the battery off, and until then nothing may get above its rating, whether the thermal fuses open or not.
  - **For less radiated noise its maker asks for an outside filter;** the closed metal tray may do. The old one had it built in.
  - multisim has to run the module's start with this one.
- **Checked for 6.2 V, still true:** fan limiter 7 V, sounder works to 7 V, 3.3 V regulator 30 V. Capacitors have to be 10 V types.
- **Heat link, candidate:** Microtemp G4, 128 °C, takes 113 °C for good (sheet read). It opens above audit's 110 ± 5. A type for lower temperatures wouldn't stand the module's permitted 105 °C. Whether its contact works at microamps isn't stated.
- **Two 5 V chips in series** lose a little more voltage: to be added up against the 4.5 V the blowers need.
- **The old chip (TPS259472L)** held the voltage at up to 6.2 V instead of cutting off. It's no longer on the board.
- **Not possible to read:** Analog Devices' sheets (LTC4368, LT4363), their site refuses automatic downloads.

## Metal tray

Closed, fixed, **screwed metal to metal to the robot frame and joined to nothing else:** not to the pack's minus, the 5 V minus or the module's pins. nerv watches the frame and notices 48 V on the tray (*nerv's proposal,* audit has to agree). With a mineral sheet towards plastic (coordinator) and about 3 mm of air to it (audit). **The module is screwed to the tray, or its heat stays inside.** Cables with ferrules and strain relief right at the screw terminals, 0.2 Nm at most, checked at service: a loose 48 V screw is a heat source itself. rose looks for the place: beside or after nerv in the air stream, never ahead of it, not right above the battery plug. **First place (rose, box check only):** upright at the front of the chest, left of the middle, x 42 to 72, y 6 to 50, z 233 to 294. The skin would have to come out about 4 mm for the mineral sheet. **The protection board doesn't fit into that tray;** it needs a place of its own nearby, or another spot for both. Pass on the bench: plastic within rose's limits below, on its side facing the tray, no smoke, no flame.

**The 85 to 95 °C of chest air** come only if the robot keeps walking with dead blowers. With the sit within a minute rose gets about 55 °C by hand.

## Emptying

Two 220k side by side at the module's input: 10 uF from 58 V to under 5 V in about 3 s, about 6 s with one open. How much capacitance the module has inside isn't in its sheet: measure.

## If it dies

The stop chain doesn't use this 5 V (audit read it in nerv's Loon). Panel, lights and blowers go out. nerv counts the panel as lost after 0.5 s (*proposed,* 2 s at most), the robot starts its controlled sit right then, and the head should say so (open, nogn). The stop button works throughout. **Bench, a condition:** cut the 5 V while walking in the support.

## Open

- [x] audit: the protection board, version B, on paper
- [ ] nerv: fuse for 100 V DC; time from 48 V to listening
- [x] audit: `R339` 4.7 ohm, both trays on the frame, the voltage holder on paper
- [ ] multisim: chip's gate at 94 V with the holder shorted; module start at 0.165 A and 1.5 W in the cold, lowest battery
- [ ] multisim: 95 V for 20 us through the holder, its drain-gate capacitance lifts the gate (audit)
- [ ] Bench, closed tray, holder bridged: 66, 70, 75 and 85 V, each until `F4` opens or the temperature stands still. No flame, no smoke outside, plastic within its limit (audit). **Until then "nothing burns" is not shown**
- [ ] Bench, first board: 0.21 A at 40 V, case temperature of the holder's transistor
- [ ] Service list: check "heat switch", see `LAYOUT_NOTES.md`
- [ ] Bench, closed tray: 30 and 40 W in each possible place, plastic measured (audit)
- [ ] Bench: limiter bridged, 50 W until the heat link opens. No flame, no smoke outside, plastic within one minute's limit (audit)
- [ ] Bench: the chip's reference with the enable pin low
- [ ] rose: place for module and tray; plastic against the hot chest air
- [ ] Question for Traco, not sent, Cam decides: highest output if regulation fails (if it's low enough, the crowbar can go), power drawn when shorted
- [ ] Bench, in the real tray: 3, 5, 10 and 14 W for good or until the cut, 50 W for 0.3 s; the module's case at 85 °C of air and 0.48 A (the maker's curve is for free air); output shorted and half shorted for an hour; start at the lowest battery voltage
- [x] Source for the protection board, schematic only
- [ ] Bench: the module's own peak when 0.14, 0.2 and 0.28 A go off, and when it starts (its sheet doesn't name an overshoot), cold and warm. By hand up to 5.22, 5.25 and 5.29 V
- [ ] **Before layout (audit):** derating curve of the THR 10-4811WI, from another source or Cam's download list; multisim's start of this module against the 48 V limiter
- [ ] **Bench (audit): crowbar fired, module on, hottest chest air, 2 hours.** No part, wire or plastic above its rating
- [ ] audit: the 5 V cut-off, its stay-off and its test, new on 2026-12-22
- [ ] Bench: steps to 6, 7 and 23 V at the module's wires, highest voltage at the panel under 6.5 V (audit)
- [ ] Bench, **at room temperature and at 85 °C** (audit: `Q6` leaks when hot, 10 to 25 mV by hand): cut-off voltage of each chip alone, stay-off, start with the slowest module without a false stay-off
- [ ] audit: pins, values and lands from the source. Then the row for `U63` in `CONVERTER_FAULTS.md`

Sources: Traco TMDC 06 (8 Oct 2026) and its curves (page 9); TI TPS2490 (SLVS503F), TPS25947 (SLVSFC9C); Microtemp catalog; nerv's `SECOND_BOARD.md` (`30621fa7`).
