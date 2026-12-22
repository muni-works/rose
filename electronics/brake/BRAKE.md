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
| Capacitors from 50 to 10 V with everything off | 2 min | |

**Peaks of a few microseconds.** nerv accepts at most 57 V at the ports. Highest of 50 random sets per run (three runs for the third and fifth row), with at most 60 nH from the board to each capacitor:

| Capacitors | Bus | Ports | Each switch |
|---|---|---|---|
| new, 20 C | 54.5 V | 55.2 V | 8 kHz |
| new, -10 C (3.6 times the resistance, Rubycon) | 55.0 V | 55.7 V | 15 kHz |
| end of life and -10 C (7.3 times) | 56.0 V | **56.7 V** | 29 kHz |
| one open, 20 C | 55.0 V | 55.8 V | 12 kHz |
| one open and -10 C | 56.2 V | **56.9 V** | 33 kHz |
| new, wires of 60 to 100 nH | 56.0 V | 56.8 V | 8 kHz |

**Within the limit, but with only 0.1 to 0.3 V to spare in the worst rows, and from a simple model.** multisim has to confirm it. What would give more:

| Change | Gain in the worst row | Cost |
|---|---|---|
| Wires at most 60 instead of 100 nH | up to about 0.5 V | **done,** no space: rose has about 30 mm of way |
| Extra hysteresis 3.7 instead of 4.8 V | up to about 0.2 V | **done,** no space |
| Four capacitors instead of two | 1.2 V | a second place of 76 x 19 x 17 mm |
| Twice the ceramics on the board | none found | 8 more parts of 3.2 x 2.5 mm |
| Switching earlier | 0.07 V | nothing left: nerv allows "off" down to 52.0 V, the worst case is 52.07 V |
| No hold-off after switching off | about 0.9 V | up to 100 kHz, too hot for the switches |

After each switching the threshold moves away by up to 3.7 V, fading with 29 us, so the deciders don't chatter. While braking the bus also swings down to about 48 V for microseconds. A quiet bus below 52.1 V never starts braking.

## Resistors

Per channel two **TT WDBR1/2-4R7KLW** in parallel: 2.35 ohm +-10 %, plates of 32 x 28 x 1 mm, screwed flat to rose's left rail with grease. Four in all. Stock and price aren't checked for this value.

| | Result |
|---|---|
| Fall of 170 J into one channel | 85 J and 500 W for 0.17 s each. TT's curve, read off the graph: about 180 J and 1.1 kW at 0.16 s |
| Steel plate in that fall | +26 K. The film itself gets hotter, roughly +180 to 200 K (estimate, for the bench) |
| 5 falls, 30 s apart | rail +8.5 K of the 10 K allowed (50 to 60 C), no cooling counted |
| Sitting down | at most 0.4 J comes back per sit after the motors' losses (rose, on paper). **Worst case without any losses: 44 J.** Plate +7 K per sit, rail +10 K after 23 sits in a row without cooling |
| **Plate loose, no contact to the rail** | +26 K per fall, about +130 K after 5 falls in a row. With the film's own +200 K that's near 380 C from 50 C, below TT's 450 C. Beyond that the film opens, still insulated for 1 kV (TT). **Nothing on the board notices a loose plate:** the NTC sits on the rail. Hand check of the screws needed |

The film side is live at 50 V. For the mounting (rose):

- fixed cover that can't be pushed onto the plate, about 20 mm to the chest's skin
- **M2 screws must not stick out on the inside:** the rail is 3.2 mm thick, and the pack's plug sits about 1 mm behind it
- the rail is frame metal, so the insulation of the plate has to hold the bus. TT's sheet: 2.5 kV, and still 1 kV after an overload has burned the film open
- rose mills one flat spot for all four plates (TT: flat within 0.05 mm, finish below 6.3 um) and puts a countersunk screw through from the inside, nut outside
- TT names M2 and 0.6 Nm only as a typical figure. By rose's sum that is too much for an 8.8 screw. Open

## Capacitors

**Two Rubycon 100ZLH470MEFC16X31.5** (470 uF, 100 V) lying end to end, 940 uF, each at most 16.5 mm thick and 33.5 mm long. **rose: fits on paper** at x -54 to 22, 76 x 19 x 17 mm, not settled before it's in rose's drawing. Condition: capacitors clamped to the left rail, battery cable below clamped too.

- Both lead ends face each other in the middle and leave toward the board: 9 mm for the leads of both. To be checked in the drawing.
- Each has its own pair of wires. One open joint loses half the capacitance, and the self-test finds it.
- **At most 60 nH from the board to each capacitor,** as a wide strip or tight pair. rose has about 30 mm of way: roughly 20 to 30 nH plus the capacitor's own (estimate).
- They carry about 11 A of ripple together for 0.2 s. Rubycon allows 2.4 A each for good.
- The board has four strings of 0.22 ohm and two ceramics against the ringing of these wires. The resistors belong there.

## Switches and short circuit

CSD19532Q5B, 100 V. While braking 5.5 W conduction plus up to 3.6 W switching at 30 kHz, 1.6 J in a fall. **Land: TI's own pattern,** drawn by nogn, checked against SLPS414B.

**Hard short of the resistor or its wires:** above about 43 A switch Y opens and stays open until the board is without voltage. That means until the pack is off, because nerv's precharge keeps the bus alive.

| Short | Current | Over after |
|---|---|---|
| at the pads, choke down to 0.33 uH | 209 A | 1.4 us |
| at the pads, choke at 0.7 uH | 140 A | 1.9 us |
| at the far end of 20 cm of wire | 111 A | 2.3 us |
| at the pads, without the choke | 1,400 A | |

- TI allows 400 A pulsed. What flows is about 0.02 A2s and warms neither copper nor wires noticeably. The choke then returns about 8 mJ through D35/D38.
- **The choke is open.** It must keep 0.33 uH at 200 A and be at most 6 mm high. Coilcraft's sheet can't be downloaded automatically.
- **Normal switching doesn't trip it** with a shunt of up to 3 nH: 63 mV behind the filter, trips at 79 to 86. At 5 nH it would (91 mV). Vishay's figure for the WSK2512 is missing.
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
| 5. After step 4 | bus sags as it should | twice as far: a capacitor or its wire open |

**2.35 against 4.7 ohm is told apart with all tolerances added up,** +-10 %, resistor at -20 to +105 C: at least 0.68 mV per volt of bus against at most 0.52, both at 50 V and at 24 V. The converter's error is assumed (4 steps), because the firmware doesn't exist yet.

Any failed step marks that channel in `BRK_STAT`, and nerv doesn't arm.

| Signal | |
|---|---|
| `BRK_OK` | 10 kHz square, 0 to 2.85 V, while U20 runs. Goes on with one failed channel |
| `BRK_STAT` | 250 Hz, on-time: 20 % testing, 35 % both good, 50 % A failed, 65 % B failed, 80 % both failed or an open ground, 90 % resistor hot |

## What one failure does

| Failure | Effect | Found by |
|---|---|---|
| A switch, comparator, reference or divider stuck **on** | the second switch still decides. Nothing burns. Without it: 1,081 W without end | self-test |
| The same stuck **off** | one channel dead, the other holds 1,000 W | self-test |
| One of two parallel resistors open | that channel holds 585 to 715 W at 55 V | self-test, step 4 |
| Resistor or its wires shorted | switch Y opens, see above | next test: channel dead |
| One freewheel diode shorted | the second one still blocks | self-test, step 4 |
| **An electrolytic capacitor shorted** | **shorts the whole 48 V bus.** The motors can't push the voltage up then, but the robot has no power. No fuse: it would add a part that can fail open during a fall, and nerv's breaker acts first. **nerv has to accept this in writing** | at once, the bus is gone |
| One capacitor or its wire open | higher peaks, table above | self-test, step 5 |
| Ceramic shorted | the second one in series takes the bus | not found |
| 12 V regulator shorted | 15 V Zener holds, the block goes on | not found |
| Monitor or its supply dead | braking goes on, `BRK_OK` stops, nerv doesn't arm | `BRK_OK` |
| **U20 gone wild on every pin** | test lines: at most 27 W per channel. Shutdown nets: 1M lets it reach 0.2 V there, off is certain from 2.0 V only | `BRK_STAT` |
| **NTC wire touches the live film** | 100k and a diode into the clamped 2.85 V: 3.8 V at U20 at most, 1 mA. J7's contacts see 56 V and are rated 50 V | wrong temperature |
| **`A_D` or `B_D` touches ground** | goes past both switches: 21 A and about 1.1 kW without end, until the film opens. **Nothing cuts it.** Only distance and double insulation help | nerv, if at all |
| Test amplifiers' supply gone | both channels lose their test reading at once | self-test: both failed |
| Ground of J1 open | before arming 0.27 V across R16. While running, D2 and D3 carry the current through J2, **for one event.** S5BC: 100 A for 8.3 ms, 1.15 V at 5 A (Diodes DS16007) | U20, before arming |
| **Plus of J1 open while running** | the board lives on its capacitors, nothing brakes | **firmware rule:** bus and `BRK_S1`/`BRK_S2` more than 2 V apart for 50 ms while a port is on, then `BRK_OK` stops |

**Never plug J1 in while nerv is live.** With the bus arriving at once, the deciders say "on" for about 1.5 ms with only 3.3 to 4.7 V on the gates (audit). The empty capacitors would also short nerv's bus. With nerv's precharge neither happens.

## For the layout

- `A_D`, `B_D`, their wires and the resistors: away from ground copper and from the capacitor wires, insulated twice.
- Minus of U35, U36, U55, U56: straight from the shunt, not from the plane.
- NTC insulated against the film.

## Open

1. multisim: peaks, chatter, hard short, bus arriving at once. My model is simple.
2. The choke's sheet, the WSK2512's inductance, and the 4.7 uF 100 V ceramics (assumed 5 to 10 uF for all four strings together).
3. The short-circuit switch-off itself isn't covered by the self-test.
4. TLV1805's own hysteresis is 14 mV typical without limits. 0 to 28 mV is assumed.
5. rose: capacitors and resistors in the drawing with tolerances, screws, 0.4 J per sit confirmed.
6. nerv: a shorted capacitor takes the bus with it, and J7 over its rating in one fault.
7. Firmware for U20 isn't written.

**Label on the capacitors and the board: 50 V stays on them for 2 minutes after switching off, almost 3 minutes to 5 V.** Distances: 0.3 mm under mask, 0.5 mm between bare pads. Coating doesn't replace them here: rose#213 allows that only for named parts, and none is on this board.

## Checks (on the vcad export of `brake.loon`)

| Check | Result |
|---|---|
| Polarity | 0 backwards, 11 diodes undecided |
| Supply parts | 0 wrong, 5 of 18 chips partly checked, 13 without a rule |
| Voltage (`brake.volts.json`) | **1 over: J7,** when the NTC wire touches the live film. 37 parts not checked, mostly without a rating in the shared list |
| Bridges (`brake.bridges.json`) | 32 of 32 answered by the designer. The tool doesn't ask about U20, D35/D38, J7, J8/J9: see the table of failures |

```
VCAD_KICAD_SYMBOLS=<KiCad symbols + lib> VCAD_KICAD_FOOTPRINTS=<KiCad footprints + lib> vcad export brake.loon brake.vcad --no-cache
node calc.ts; node chatter.ts 60 11
```
