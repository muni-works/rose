# Brake board (mini, 48 V side)

**Circuit on paper. DO NOT MAKE. No layout before nerv, audit and multisim have signed it.** Nothing is measured, and multisim hasn't run it yet. Numbers come from `calc.ts` and `chatter.ts`. Requirements: nerv, `electronics/nerv/VALUES.md` "Regen".

The board turns what the motors push back into heat. It decides by itself from the bus voltage, without firmware, without the pack and without nerv.

```
BRK_BUS --+-- resistor A --- choke --- switch AX --- switch AY --- shunt --- GND
          +-- resistor B --- choke --- switch BX --- switch BY --- shunt --- GND
```

**Each of the four switches has its own supply, divider, 5 V reference and comparator.** A resistor carries current only while both of its switches say "too high". One part stuck on can't hold a channel on, and one part stuck off costs one channel. U20 only tests and reports.

## Numbers

| | Typical | Worst case |
|---|---|---|
| Switches on | 53.3 V | 52.8 to 53.8 V |
| Switches off | 52.6 V | 52.1 to 53.1 V |
| Above the full pack (50.4 V) | 2.2 V | 1.7 V |
| Reaction from rest | | 15 us (limit 20) |
| 750 W, both channels: bus / motor ports | 54.6 / 55.4 V | |
| 1,000 W, one channel dead: bus / ports | 54.8 / 55.6 V | |
| Channel current | 23 A | 25.3 A |
| Own consumption at 50 V | 2.8 mA | |
| Lowest bus for full gate voltage while switching at 46 kHz | | 26 V |
| Capacitors from 50 to 10 V with everything off | 2 min with two, 4 min with four | |

**Peaks of a few microseconds.** nerv accepts at most 57 V at the ports. Highest of 50 random sets per run, up to three runs, at most 60 nH from the board to each capacitor. "Old" is end of life. At -10 C the resistance is 3.6 times the one at 20 C (Rubycon), old and cold 7.3 times.

| Ports, highest | Two capacitors | Four capacitors |
|---|---|---|
| new, 20 C | 55.2 V | |
| new, -10 C | 55.7 V | |
| old, -10 C | **56.7 V** | 55.6 V |
| one open, new, -10 C | **56.9 V** | |
| one open, old, -10 C | **58.7 V, over the limit** | 56.0 V |

**So the board takes four (J8 to J11).** That leaves 1.0 V in the worst row, two capacitors leave nothing. Two may stay off only if multisim shows clear room and nerv agrees. The model is simple, multisim has to confirm it.

Already used up: wires at most 60 instead of 100 nH, weaker extra hysteresis. Without gain: twice the ceramics (nothing), switching earlier (0.07 V, nerv's lower limit), no hold-off after switching off (0.9 V, but too hot for the switches at 100 kHz).

After each switching the threshold moves away by up to 3.7 V, fading with 29 us, so the deciders don't chatter. While braking the bus also swings down to about 48 V for microseconds. A quiet bus below 52.1 V never starts braking.

## Resistors

Per channel two **TT WDBR1/2-4R7KLW** in parallel: 2.35 ohm +-10 %, plates of 32 x 28 x 1 mm, screwed flat to rose's left rail with grease. Four in all. Stock and price aren't checked for this value.

| | Result |
|---|---|
| Fall of 170 J into one channel | 85 J and 500 W for 0.17 s each. TT's curve, read off the graph: about 180 J and 1.1 kW at 0.16 s |
| Steel plate in that fall | +26 K. The film itself gets hotter, roughly +180 to 200 K (estimate, for the bench) |
| 5 falls, 30 s apart | rail +8.5 K of the 10 K allowed (50 to 60 C), no cooling counted |
| Sitting down | at most 0.4 J comes back per sit after the losses, 2.6 J with half the winding loss and no gear loss (rose, simulated). **Worst case without any losses: 44 J.** Plate +7 K per sit, rail +10 K after 23 sits in a row without cooling |
| **Plate loose, no contact to the rail** | see "Heat around the plates" |

The film side is live at 50 V. For the mounting (rose):

- fixed cover that can't be pushed onto the plate, about 20 mm to the chest's skin
- **M2 screws must not stick out on the inside:** the rail is 3.2 mm thick, and the pack's plug sits about 1 mm behind it
- the rail is frame metal, so the insulation of the plate has to hold the bus. TT's sheet: 2.5 kV, and still 1 kV after an overload has burned the film open
- rose mills one flat spot for all four plates (TT: flat within 0.05 mm, finish below 6.3 um) and puts a countersunk screw through from the inside, nut outside
- TT names M2 and 0.6 Nm only as a typical figure. By rose's sum that is too much for an 8.8 screw. Open

## Heat around the plates

| Case | Plate | Film, for a moment | Rail |
|---|---|---|---|
| 5 falls in a row, plates tight | about rail temperature between falls | about +200 K | 58.5 C from 50 C |
| 5 falls in a row, one plate loose | **about 180 C** | **about 380 C** (TT's limit: 450) | no hotter than above: the loose plate keeps 425 J to itself, all of it would be +4 K |
| **`A_D` or `B_D` touches ground** | rises without end | up to the film's end | **+11 K per second: over 60 C after 0.9 s, +100 K after 9 s** |

- **Loose plate:** the rail and the pack behind it stay cool. Danger is only on the outside, where the plate can touch the cover, its wires or the chest's skin. Nothing there may be ordinary printed plastic. rose names the materials. **Open until then.**
- **The electronics notice it:** each plate has its own sensor on its steel edge, two per channel in parallel, so the hotter one decides. 30 s after a fall a tight plate is back at the rail's temperature, a loose one is still 11 to 22 K above it. U20 then reports the channel as failed. Above 120 C it reports "hot" at once. Contact with grease is assumed at 0.5 K/W, for the bench.
- **Locked screws and a hand check stay.**
- **`A_D` to ground is the worse case,** and nothing here ends it. nerv's ports share the 21 A, and each one's slow limit starts only at about 15 A. **U20 sees it:** drain low for more than 0.3 s, longer than any fall, or drain low without current in the shunt. It sends 8 % on `BRK_STAT`, and nerv has to take away the 48 V at once. **nerv has to agree.**

## Capacitors

**Four Rubycon 100ZLH470MEFC16X31.5** (470 uF, 100 V), 1,880 uF. Two lie end to end in rose's first place, **the second place is open, rose is asked.** Each is at most 16.5 mm thick and 33.5 mm long. The first place **fits on paper** at x -54 to 22, 76 x 19 x 17 mm, drawn by rose with tolerances: 4.0 mm left in height, 1.5 mm in length, if both battery cables lie flat side by side. Condition: capacitors clamped to the left rail, battery cable below clamped too.

- Both lead ends face each other in the middle and leave toward the board: 9 mm for the leads of both. To be checked in the drawing.
- Each has its own pair of wires. One open joint loses one capacitor, and the self-test finds it.
- **At most 60 nH from the board to each capacitor,** as a wide strip or tight pair. rose has about 30 mm of way: roughly 20 to 30 nH plus the capacitor's own (estimate).
- They carry about 11 A of ripple together for 0.2 s. Rubycon allows 2.4 A each for good.
- The board has four strings of 0.22 ohm and two ceramics against the ringing of these wires. The resistors belong there.

## Switches and short circuit

CSD19532Q5B, 100 V. While braking 5.5 W conduction plus up to 3.6 W switching at 30 kHz, 1.6 J in a fall. **Land: TI's own pattern,** drawn by nogn, checked against SLPS414B.

**Hard short of the resistor or its wires:** above about 43 A switch Y opens and stays open until the board is without voltage. That means until the pack is off, because nerv's precharge keeps the bus alive.

| Short | Current | Over after |
|---|---|---|
| at the pads, choke down to 0.33 uH | 234 A | 1.6 us |
| at the pads, choke at 0.7 uH | 158 A | 2.1 us |
| at the far end of 20 cm of wire | 111 A | 2.3 us |
| at the pads, without the choke | 1,400 A | |

- TI allows 400 A pulsed. What flows is about 0.02 A2s and warms neither copper nor wires noticeably. The choke then returns about 8 mJ through D35/D38.
- **The board depends on the choke, and it isn't chosen.** Without it 1,400 A flow, far over the switch's 400. No part before the maker's curve up to 240 A is in hand. It must keep 0.33 uH at 240 A and be at most 6 mm high. Coilcraft's sheet can't be downloaded automatically.
- **Normal switching doesn't trip it:** with a shunt of 5 nH 71 mV arrive behind the filter, it trips at 79 to 86. Distributors give 0.5 to 5 nH for the WSK series, Vishay's own sheet is missing. **To be measured on the bench before the first run.**
- The latch can only hold from about 6 V of supply up (D39), because TI promises the comparator's output from 3.3 V only.

## Self-test

nerv pulses `BRK_TEST` with the motors off, at most every 2 s. U20 can only pull a reference down through 3.3 nF, so every test pulse ends by itself after about 80 us, whatever U20 does. It costs 0.09 J at 50 V.

| Step | Must see | Otherwise |
|---|---|---|
| 1. At rest | drain at the bus, middle at 0 V | drain 8 % below the bus: resistor or wires open. Middle at the bus: X stuck on |
| 2. X alone | middle rises to about 9 V, no current | no rise: **X stuck off**. Current: Y stuck on |
| In step 4 too | the point between the two freewheel diodes near half the bus | at 0 V or at the bus: one diode shorted |
| 3. Y alone | drain stays at the bus, no current | X stuck on |
| 4. X and Y | current that fits 2.35 ohm at the bus voltage just read | none: **Y stuck off**. Half: **one of the two parallel resistors open** |
| 5. After step 4 | bus sags as it should | further than it should: a capacitor or its wire open. With four, one missing is a third more, and that is less than the spread of the parts: compare with the value stored at the first start |

**2.35 against 4.7 ohm is told apart with all tolerances added up,** +-10 %, resistor at -20 to +105 C: at least 0.68 mV per volt of bus against at most 0.52, both at 50 V and at 24 V. The converter's error is assumed (4 steps), because the firmware doesn't exist yet.

Any failed step marks that channel in `BRK_STAT`, and nerv doesn't arm.

| Signal | |
|---|---|
| `BRK_OK` | 10 kHz square, 0 to 2.85 V, while U20 runs. Goes on with one failed channel |
| `BRK_STAT` | 250 Hz, on-time: 20 % testing, 35 % both good, 50 % A failed, 65 % B failed, 80 % both failed or an open ground, 90 % resistor hot, **8 % resistor live with its switches off: take away the 48 V at once** |

## What one failure does

| Failure | Effect | Found by |
|---|---|---|
| A switch, comparator, reference or divider stuck **on** | the second switch still decides. Nothing burns. Without it: 1,081 W without end | self-test |
| The same stuck **off** | one channel dead, the other holds 1,000 W | self-test |
| One of two parallel resistors open | that channel holds 585 to 715 W at 55 V | self-test, step 4 |
| Resistor or its wires shorted | switch Y opens, see above | next test: channel dead |
| One freewheel diode shorted | the second one still blocks | self-test, step 4 |
| **An electrolytic capacitor shorted** | shorts the brake bus. The motors can't push the voltage up then. Every limb port that's on switches off within microseconds above 39 to 50 A, the robot falls into its support, the head stays on. **No fuses, accepted by nerv on 2026-12-22:** one that opens unnoticed can cost every motor | at once. Before arming the bus doesn't come up |
| One capacitor or its wire open | higher peaks, table above | self-test, step 5 |
| Ceramic shorted | the second one in series takes the bus | not found |
| 12 V regulator shorted | 15 V Zener holds, the block goes on | not found |
| Monitor or its supply dead | braking goes on, `BRK_OK` stops, nerv doesn't arm | `BRK_OK` |
| **U20 gone wild on every pin** | test lines: at most 27 W per channel. Shutdown nets: 1M lets it reach 0.2 V there, off is certain from 2.0 V only | `BRK_STAT` |
| **NTC wire touches the live film** | 100k and a diode into the clamped 2.85 V: 3.8 V at U20 at most, 1 mA. J7's contacts see 56 V and are rated 50 V. **Accepted by nerv for this one fault** if U20 notices it, the wire is insulated twice and audit agrees | **firmware rule:** a reading near full scale is a fault and never "cold". That channel counts as failed |
| **`A_D` or `B_D` touches ground** | goes past both switches: 21 A, 1.1 kW without end, rail +11 K per second. Distance and double insulation come first | U20, 8 % on `BRK_STAT`. nerv has to cut the 48 V |
| Test amplifiers' supply gone | both channels lose their test reading at once | self-test: both failed |
| Ground of J1 open | before arming 0.27 V across R16. While running, D2 and D3 carry the current through J2, **for one event.** S5BC: 100 A for 8.3 ms, 1.15 V at 5 A (Diodes DS16007) | U20, before arming |
| **Plus of J1 open while running** | the board lives on its capacitors, nothing brakes | **firmware rule:** bus and `BRK_S1`/`BRK_S2` more than 2 V apart for 50 ms while a port is on, then `BRK_OK` stops |

**Never plug J1 in while nerv is live.** nerv's J17 is live as soon as the pack is connected, even with every port off. So: pack unplugged **and** brake bus measured below 5 V. With the bus arriving at once, the deciders say "on" for about 1.5 ms with only 3.3 to 4.7 V on the gates (audit). The empty capacitors would also short nerv's bus. With nerv's precharge neither happens.

## For the layout

- `A_D`, `B_D`, their wires and the resistors: away from ground copper and from the capacitor wires, insulated twice.
- Minus of U35, U36, U55, U56: straight from the shunt, not from the plane.
- NTC insulated against the film.

## Open

1. multisim: peaks, chatter, hard short, bus arriving at once. My model is simple.
2. The choke's sheet, the WSK2512's inductance (bench), and the 4.7 uF 100 V ceramics (assumed 5 to 10 uF for all four strings together).
3. The short-circuit switch-off itself isn't covered by the self-test.
4. TLV1805's own hysteresis is 14 mV typical without limits. 0 to 28 mV is assumed.
5. rose: second place for two capacitors, materials near the plates, sensors on the plates.
   Drawn with tolerances (PR #192): the first capacitor place and the resistor plates fit. **The height of this board is open:** rose has 8.5 mm less tolerances at a pack of 124 mm. The board needs 8 mm
6. nerv: cutting the 48 V at 8 %. audit: J7 over its rating in one fault.
7. Firmware for U20 isn't written.

**Label on the capacitors and the board: dangerous voltage for 4 minutes after switching off, over 5 minutes until 5 V.** Distances: 0.3 mm under mask, 0.5 mm between bare pads. Coating doesn't replace them here: rose#213 allows that only for named parts, and none is on this board.

## Checks (on the vcad export of `brake.loon`)

| Check | Result |
|---|---|
| Polarity | 0 backwards, 11 diodes undecided |
| Supply parts | 0 wrong, 5 of 18 chips partly checked, 13 without a rule |
| Voltage (`brake.volts.json`) | **1 over: J7,** when the NTC wire touches the live film. 39 parts not checked, mostly without a rating in the shared list |
| Bridges (`brake.bridges.json`) | 32 of 32 answered by the designer. The tool doesn't ask about U20, D35/D38, J7, J8/J9: see the table of failures |

```
VCAD_KICAD_SYMBOLS=<KiCad symbols + lib> VCAD_KICAD_FOOTPRINTS=<KiCad footprints + lib> vcad export brake.loon brake.vcad --no-cache
node calc.ts; node chatter.ts 60 11
```
