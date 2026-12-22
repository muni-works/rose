# Brake board (mini, 48 V side)

**Circuit on paper. DO NOT MAKE. No layout before nerv, audit and multisim have signed it.** Nothing is measured, and multisim hasn't run it yet. Numbers come from `calc.ts` and `chatter.ts`. Requirements: nerv, `electronics/nerv/VALUES.md` "Regen".

The board turns what the motors push back into heat. It decides by itself from the bus voltage, without firmware, without the pack and without nerv.

```
BRK_BUS --+-- resistor A --- switch AX --- switch AY --- shunt --- GND
          +-- resistor B --- switch BX --- switch BY --- shunt --- GND
```

**Each of the four switches has its own supply, divider, 5 V reference and comparator.** A resistor carries current only while both of its switches say "too high". One part stuck on can't hold a channel on, and one part stuck off costs one channel. U20 only tests and reports.

## Numbers

| | Typical | Worst case |
|---|---|---|
| Switches on | 53.3 V | 52.8 to 53.8 V |
| Switches off | 52.6 V | 52.1 to 53.1 V |
| Above the full pack (50.4 V) | 2.2 V | 1.7 V |
| Reaction from rest | | 15 us (limit 20) |
| 750 W, both channels: bus / motor ports | 54.7 / 55.4 V | |
| 1,000 W, one channel dead: bus / ports | 54.8 / 55.6 V | |
| Switching peaks of a few microseconds, capacitor wires up to 100 nH: bus / ports | | 56.2 / 57.0 V, below 60 V. With aged capacitors 57.5 / 58.3 V |
| Switching rate | 10 kHz | 24 kHz, 46 kHz with aged capacitors |
| Channel current | 23 A | 25.3 A |
| Own consumption at 50 V | 2.7 mA | |
| Capacitors from 50 to 10 V with everything off | 2 min | |

- **nerv's aim of 55 V at the ports is missed by up to 0.6 V** in a normal fall, more in the short peaks. nerv accepts 55.6 V with peaks up to 57 V, and no more.
- **With aged or cold capacitors the peaks reach 58.3 V at the ports, over what nerv accepted.** The limb cable adds up to 0.7 V (nerv), so about 59 V at the motor against its limit of 60 V. Open, multisim has to confirm the peaks with real wire lengths.
- While braking, the bus also swings down to about 49 V for microseconds. A quiet bus below 52.1 V never starts braking.
- **Right after a switch opens, its threshold is up to 4.8 V higher, fading with 22 us.** Without that, 36 of 180 random sets chattered at up to 490 kHz. With it none did as designed, and 1 of 180 with aged capacitors reached 46 kHz.

## Resistors

Per channel two **TT WDBR1/2-4R7KLW** in parallel: 2.35 ohm +-10 %, plates of 32 x 28 x 1 mm, screwed flat to rose's left rail with grease. Four in all. Stock and price aren't checked for this value.

| | Result |
|---|---|
| Fall of 170 J into one channel | 85 J and 500 W for 0.17 s each. TT's curve, read off the graph: about 180 J and 1.1 kW at 0.16 s |
| Steel plate in that fall | +26 K. The film itself gets hotter, roughly +180 to 200 K (estimate, for the bench) |
| 5 falls, 30 s apart | rail +8.5 K of the 10 K allowed (50 to 60 C), no cooling counted |
| Sitting down | at most 0.4 J comes back per sit after the motors' losses (rose, 2026-12-22; the 44 J from before were without losses). Warms nothing |

The film side is live at 50 V. For the mounting (rose):

- fixed cover that can't be pushed onto the plate, about 20 mm to the chest's skin
- **M2 screws must not stick out on the inside:** the rail is 3.2 mm thick, and the pack's plug sits about 1 mm behind it
- the rail is frame metal, so the insulation of the plate has to hold the bus. TT's sheet: 2.5 kV, and still 1 kV after an overload has burned the film open
- TT asks for a surface flat within 0.05 mm, finish below 6.3 um, and M2 at 0.6 Nm. Open for rose: whether the sheet metal is that flat, and whether a thread in 3.2 mm of 5052 takes 0.6 Nm

## Capacitors

**Two Rubycon 100ZLH470MEFC16X31.5** (470 uF, 100 V) lying end to end, 940 uF, each at most 16.5 mm thick and 33.5 mm long. **rose: fits on paper** at x -54 to 22, 76 x 19 x 17 mm, not settled before it's in rose's drawing. Condition: capacitors clamped to the left rail, battery cable below clamped too.

- Both lead ends face each other in the middle and leave toward the board: 9 mm for the leads of both. To be checked in the drawing.
- Each has its own pair of wires. One open joint loses half the capacitance, and the self-test finds it.
- **At most 100 nH from the board to each capacitor.** rose has about 30 mm of way, as a wide strip or tight pair: roughly 20 to 30 nH plus the capacitor's own (estimate). Between 100 and 150 nH the bus reached 62 V in one of about 340 sets.
- They carry about 11 A of ripple together for 0.2 s. Rubycon allows 2.4 A each for good.
- The board has four strings of 0.22 ohm and two ceramics against the ringing of these wires. The resistors belong there.

## Switches

CSD19532Q5B, 100 V. While braking 5.5 W conduction plus up to 3.6 W switching at 30 kHz, 1.6 J in a fall.

## Self-test

nerv pulses `BRK_TEST` with the motors off, at most every 2 s. U20 can only pull a reference down through 3.3 nF, so every test pulse ends by itself after about 80 us, whatever U20 does. It costs 0.09 J at 50 V.

| Step | Must see | Otherwise |
|---|---|---|
| 1. At rest | drain at the bus, middle at 0 V | drain low: resistor or wires open. Middle at the bus: X stuck on |
| 2. X alone | middle rises to about 9 V, no current | no rise: **X stuck off**. Current: Y stuck on |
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
| Resistor or its wires shorted | above about 43 A switch Y opens and stays open until the board is without voltage | next test: channel dead |
| One capacitor or its wire open | up to 38 kHz, bus peaks 56.6 V | self-test, step 5 |
| Ceramic shorted | the second one in series takes the bus | not found |
| 12 V regulator shorted | 15 V Zener holds, the block goes on | not found |
| Monitor or its supply dead | braking goes on, `BRK_OK` stops, nerv doesn't arm | `BRK_OK` |
| U20 gone wild on all test lines | at most 27 W per channel | `BRK_STAT` |
| Ground of J1 open | before arming 0.27 V across R16. While running, D2 and D3 carry the current through J2, **for one event** | U20, before arming |
| J1 open or not plugged in | no braking | **nerv must see that `BRK_OK` is missing** |

## Open

1. **Resistor wires shorted hard:** 940 uF discharge through both switches until Y opens after about 1 us. Up to about 1 kA (estimate), the switch is rated 400 A pulsed. Weakest point. For multisim, then the bench.
2. The short-circuit switch-off itself isn't covered by the self-test.
3. S5BC (D2, D3) surge current, BZT52C15 and WSK2512 values are from memory: the makers' sheets couldn't be downloaded. Also the 4.7 uF 100 V ceramics, assumed to keep 5 to 10 uF for all four strings together.
4. The TLV1805 and TPS7A4001 symbols are our own. Someone else has to compare their pins with TI's sheets.
5. TLV1805's own hysteresis is 14 mV typical without limits. 0 to 28 mV is assumed.
6. rose: capacitors and resistors in the drawing. All gaps are 1 to 1.5 mm without tolerances.
7. Firmware for U20 isn't written.

**Label on the capacitors and the board: 50 V stays on them for 2 minutes after switching off, over 3 minutes to 5 V.** Distances: 0.3 mm under mask, 0.5 mm between bare pads. Coating doesn't replace them here: rose#213 allows that only for named parts, and none is on this board.

## Checks (on the vcad export of `brake.loon`)

| Check | Result |
|---|---|
| Polarity | 0 backwards, 5 undecided: D1, D35, D36, D55, D56 |
| Supply parts | 0 wrong, 5 of 18 chips partly checked, 13 without a rule |
| Voltage (`brake.volts.json`) | 0 over, 33 parts not checked, mostly without a rating in the shared list |
| Bridges (`brake.bridges.json`) | 30 of 30 answered, by the designer. Needs a second reader |

```
VCAD_KICAD_SYMBOLS=<KiCad symbols + lib> VCAD_KICAD_FOOTPRINTS=<KiCad footprints + lib> vcad export brake.loon brake.vcad --no-cache
node calc.ts; node chatter.ts 60 11
```
