# Small brake channel on nerv

**Cam, 2026-12-23: "Small brake on nerv. Retire brake board".** This is the circuit for nerv to draw. **By hand (`channel.ts`). Not drawn, not simulated, nothing measured, nothing to order.** brake owns it until multisim and audit have passed it. Only for the first robot in its support.

It burns what the motors push back, in one resistor on the frame. It switches by itself from the voltage on `BRK_BUS`, without a program. Why it's enough: [`FIRST-ROBOT.md`](FIRST-ROBOT.md).

```
BRK_BUS --+-- F_B --+-- plug 1 --- resistor 6.8 ohm --- plug 2 --+-- Q_B --- GND
          |         |                                            |
     capacitors     +--------------|<|-----|<|-------------------+
          |                       D_B1    D_B2
         GND
```

## Numbers

| | Low / middle / high |
|---|---|
| Switches on | 53.0 / 53.3 / 53.7 V |
| Switches off | 52.3 / 52.8 / 53.2 V (0.2 above the 52.6 asked for, less swing) |
| Takes | 418 W at 53.3 V, 7.8 A |
| Has to take | 336 W (no losses), 141 W by rose's simulation |
| Highest voltage at a motor's connector | **56.8 V, limit 57.0.** Every power from 20 to 400 W, everything below at its limit, one ceramic open. **Cable inductance isn't in it, multisim has to show it** |
| Draws at rest | about 1.4 mA (nerv's precharge: 2.7 at most) |
| Switches at up to | about 120 kHz |

**What the 56.8 V need:**

| | Limit | Known? |
|---|---|---|
| Ceramics, real value at 57 V, warm and old, with one open | 8 uF | nerv's estimate, 0.9 uF each. **Curve not read.** If it's less, fit more of them |
| Threshold to `Q_B` fully on: comparator and gate, without the filter | 1.1 us | TI: 0.5 us typical into 4 nF, no maximum. **Measured on every board** |
| Filter on the divider | 0.5 us | by its values |
| Resistor with its wires | 10 uH | **not read** |
| The two cans | 6 ohm together, or even more | **hardly matters.** Without any cans it's 56.5 V at 2 uH. They're there to damp and to slow down waking up |

**So nerv's cans don't have to be measured cold for this.** With 10 uH the current in the resistor is only at 90 % after about 5 us, not 2. By this sum the voltage still holds. Audit has set 2 us including the resistor, so **audit decides whether the limits above may replace that.**

## With hart's battery

**The first robot runs on hart's battery** (Cam, 2026-12-23). The lab supply is only for the bench. **430 W and both thresholds hold,** by hand, against hart's figures (`battery/BMS.md`):

| | Battery | Room below the lowest switch-off, 52.3 V |
|---|---|---|
| Charged full, 4.20 V a cell | 50.4 V | **1.9 V** |
| hart stops charging, 4.25 V | 51.0 V | 1.3 V |
| hart's backup, 4.30 V | 51.6 V | 0.7 V |

- **So it never burns a full battery's charge at rest,** and after braking it always lets go again. nerv's port diode adds a little more room. hart's own tolerances aren't in it, hart has to add them.
- **A fault that puts 58.1 V on the battery** ([`BUS_VOLTAGE.md`](../BUS_VOLTAGE.md)) switches it on for good. After at most 1.2 s and 600 J the timer opens nerv's breaker. The battery then only feeds the brake bus through nerv's precharge, a few mA.
- **Battery full, cold or hot, so it takes no charge:** changes nothing. Every sum here counts what the battery takes as 0.
- **Battery switches off in the middle of a movement:** the bus sinks until the motors push back, then rises. The channel lives from that bus, and its supply works from 15 V up. It still takes the full 430 W. The motors may go limp. What nerv's own supply does then, and with it the timer: nerv.
- **Stuck on with the timer dead, hart doesn't notice:** 8 A look like normal walking. Only the fuse is left. **That's why no fuse gets chosen without its sheet.**
- **The resistor is a heat source near a battery now.** Its place on the frame goes to rose and hart. hart's limits: pack case 80 C for 5 minutes at most.
- **hart's rule stays: no battery on nerv with power** before a version has passed in simulation and been measured. So the first powered runs are on the bench supply.

## Parts

Nets in capitals exist at nerv, `B_...` are new. "Read": sheet read for the old brake board. Resistors 1 % unless stated.

| Part | Value and type | Package | Nets |
|---|---|---|---|
| `F_B` | fuse, 100 V DC or more. **Type open, see below** | open | `BRK_BUS` - `B_F` |
| plug | 2 poles, 100 V, 10 A or more. Type: nerv. Must not fit any other 48 V plug | open | `B_F`, `B_D` |
| `Q_B` | TI CSD19532Q5B, 100 V, 4 mohm (read) | SON 5 x 6 | gate `B_G`, source `GND`, drain `B_D` |
| `D_B1`, `D_B2` | ultrafast **silicon,** 200 V, 3 A, for example ES3D (not read). No Schottky: it leaks when hot and hides an open resistor | SMC | in series, `B_D` to `B_F` |
| `C_B1..10` | 2.2 uF 100 V X7S, nerv's type | 1210 | `BRK_BUS` - `GND` |
| `C_B11`, `C_B12` | 47 uF 100 V, nerv's type | 10 x 10.2 | `BRK_BUS` - `GND` |
| `C_B13` | 100 nF 100 V X7R | 0805 | `B_F` - `GND` |
| **Own supply** | | | |
| `R_B1`, `R_B2` | 510, 1 W, in series | 2512 | `BRK_BUS` - `B_P1` - `B_P` |
| `Q_B1` | BSS123, 100 V (read) | SOT-23 | drain `B_P`, gate `B_PG`, source `B_12` |
| `R_B3`, `R_B4` | 49.9k, in series | 0805 | `BRK_BUS` - `B_PG` |
| `D_B3` | BZT52C15, 15 V (read) | SOD-123 | `B_PG` - `GND` |
| `D_B4` | Zener 15 V 1 W: `Q_B1` shorted | SMA | `B_12` - `GND` |
| `C_B14` | 220 nF 50 V X7R | 0603 | `B_12` - `GND` |
| **Decider** | | | |
| `R_B5`, `R_B6` | 100k 0.1 % 10 ppm, in series | 0805 | `BRK_BUS` - `B_S1` - `B_S` |
| `R_B7` + `R_B8` | 20.5k 0.1 % 10 ppm + 280 | 0603 | `B_S` - `B_S2` - `B_T` |
| `C_B15` | 22 pF C0G | 0402 | `B_S` - `GND` |
| `R_B9` | 4.53M (hysteresis) | 0603 | `B_O` - `B_S` |
| `U_B1` | TI LM4050AIM3-5.0, 0.1 % (as on the old board) | SOT-23 | `B_REF` - `GND` |
| `R_B10` | 49.9k | 0402 | `B_12` - `B_REF` |
| `U_B2` | TI TLV1805DBVR (read). **Pin 3 is -, pin 4 is +** | SOT-23-6 | 4 `B_S`, 3 `B_REF`, 1 `B_O`, 6 `B_12`, 2 and 5 `GND` |
| `C_B16` | 100 nF 25 V | 0402 | `B_12` - `GND`, at `U_B2` |
| `R_B11` | 10 | 0603 | `B_O` - `B_G` |
| `R_B12` | 100k: off without supply | 0402 | `B_G` - `GND` |
| **Start test** | | | |
| `R_B13` | 14.0k | 0603 | `B_T` - `GND` |
| `C_B20` | 4.7 nF C0G 5 % | 0603 | `B_T` - `GND` |
| `Q_B2` | 2N7002, normally on, bridges `R_B13` | SOT-23 | drain `B_T`, gate `B_TG`, source `GND` |
| `R_B14` | 10k | 0402 | `B_12` - `B_TG` |
| `Q_B3` | NX3008NBKW | SOT-323 | drain `B_TG`, gate `B_TC`, source `GND` |
| `C_B17`, `R_B15` | 3.3 nF C0G, 100k: the test ends by itself | 0603, 0402 | `BRK_TEST` pin - `B_TC`, `B_TC` - `GND` |
| **Watching the switch** | | | |
| `R_B16`, `R_B17` | 49.9k, in series: pulls `B_D` to 0 when the resistor is open | 0805 | `B_D` - `GND` |
| `R_B18`, `R_B19` + `R_B20` | 499k, 499k + 68.1k | 0805, 0603 | `B_D` - `BRK_OK` pin - `GND` |
| **Timer,** on nerv's `+3V3`, not on the brake bus | | | |
| `R_B21`, `R_B22` + `R_B23` | 499k, 499k + 68.1k | 0805, 0603 | `B_D` - `B_W` - `GND` |
| `R_B24`, `C_B18` | 820k, 1 uF 25 V X7R 10 % | 0603, 0805 | `B_W` - `B_WC` - `GND` |
| `R_B25` + `R_B26` | 174k + 100k: 1.20 V | 0402 | `+3V3` - `B_WR` - `GND` |
| `U_B3` | TI TLV7031DBVR (as on the old board) | SOT-23-5 | + `B_WR`, - `B_WC`, out `B_WO`, supply `+3V3` |
| `C_B19` | 100 nF | 0402 | `+3V3` - `GND` |
| `Q_B4` | 2N7002 | SOT-23 | gate `B_WO`, drain `STOP_BOTH`, source `GND` |
| `Q_B5`, `R_B27` | 2N7002 + 100k: timer test | SOT-23, 0402 | gate `BRK_STAT` pin, drain `B_W`, source `GND` |

About 65 parts with the ten ceramics, not the 25 to 30 I guessed. **nerv has to count the area again.**

## How it's watched

**At rest `B_D` is at bus voltage,** so the `BRK_OK` pin reads about 3.2 V at 50.4 V, 2.7 at 42 and 2.3 at 36. **nerv: does 2.3 V still count as high?** If not, a larger lower resistor. It falls to 0 if the resistor, its wire or the fuse is open, or `Q_B` is stuck on. It also falls during every normal pulse, so only a lasting 0 counts.

**The timer looks at the same point, not at the comparator.** After 0.4 to 1.2 s at 0 it pulls `STOP_BOTH` low. At most about 400 J by then with a full battery, 600 J at 58.1 V (fault in the pack). Three things come with that:
- It works with the brake bus down, because its supply comes from `+3V3`. nerv has to confirm that `+3V3` stays up after a STOP.
- **Its own supply missing has to end in "no arming"** (audit). With `+3V3` gone the processor is gone too. If only its connection to `U_B3` is broken, the timer test before every start fails.
- **An open resistor or fuse stops the robot too, after about 1 s.** It hangs limp in its strap then. **Audit has to say whether that's wanted.** The other way is a message and a slow sit without a brake.
- While `BRK_BUS` comes up at power-on, it holds `STOP_BOTH` low. nerv resets its latches after that.

**Hard braking for a long time trips it as well:** above about 280 W for a few seconds. In the support nothing comes near that.

## Start test

Before every arming, motors off, in this order:

1. **Stuck on?** Only nerv's precharge feeds the bus. With `Q_B` stuck on it never comes up.
2. **Resistor, wire, fuse?** The `BRK_OK` pin is high.
3. **Does the comparator switch at the right voltage?** Limb ports on. `BRK_TEST` goes high once. `Q_B2` opens, and `C_B20` lets the threshold sink slowly from 53.3 V towards 34. **When it passes the bus voltage, the switch comes on. nerv measures how long that takes** and compares it with the bus voltage it reads:

   | `BRK_BUS` | Healthy | Threshold about 56 V |
   |---|---|---|
   | 36 V | 101 to 132 us | from 192 |
   | 40 V | 49 to 60 | from 70 |
   | 44 V | 26 to 32 | from 38 |
   | 47.5 V | 13 to 17 | from 22 |
   | 50 V | 6 to 9 | from 14 |

   - Too early, too late or never: no arming. nerv's time has to be good to about 1 us, so a timer input, not a loop. nerv's reading error isn't in the table yet.
   - This lifts the comparator's input, so divider, reference, comparator, switch, fuse, wire and resistor all have to work.
   - The capacitor ends it after 0.4 to 0.6 ms, whatever the program does. At most about 0.2 J from the battery.
   - It works with an empty and a full battery and with a 48 V supply.
4. **Timer:** `BRK_STAT` high for up to 1.5 s. Pass: both STOP latches set. Then low, reset, and `STOP_BOTH` is free again.

`Q_B2` stuck open brakes at 34 V already, so all the time, and the timer stops the robot. Stuck closed, test 3 fails.

## One failure at a time

| Fails | What happens | Noticed |
|---|---|---|
| `Q_B` or comparator stuck on | up to 430 W, STOP after about 1 s | at once |
| `Q_B` or comparator stuck off, reference open or too high, own supply dead | **no brake** | next start test |
| Resistor, wire or fuse open | **no brake,** STOP after about 1 s | at once |
| Resistor shorted | short through `Q_B` at the next pulse, the fuse has to open. **`Q_B` may die, not calculated** | start test |
| One diode shorted | the other one holds | **never.** The next one shorts the bus through `F_B` |
| One diode open | `Q_B` takes the wire's energy, up to 0.3 mJ each time | **never** |
| One ceramic open | 56.8 V instead of 56.6 or so | never |
| One ceramic shorted | brake bus shorted, nothing in between. **As with nerv's other 48 V ceramics: nerv's rule applies** | at once |
| `Q_B1` shorted | `D_B4` holds 15 V, `R_B1` and `R_B2` get about 0.6 W each | never |
| Timer dead | nothing, until the switch sticks on as well. Then only the fuse is left | start test |

"No brake" ends at 60 V, with motors that switch off by themselves. **That's why no motor type runs in the robot before it has passed the [60 V test](BENCH.md#test-2-what-does-the-drive-do-at-60-v).**

## Fuse and resistor: what they have to do

| | |
|---|---|
| **Fuse carries** | 59 J at once: 7.9 A for 0.14 s in all, about 9 A2s. And short pulses of 7.9 A for years |
| **Fuse opens** | at 5.3 to 7.8 A lasting (36 to 50.4 V, stuck on, timer dead), before the resistor or its wire gets dangerous. First guess: 3 A, slow, 100 V DC or more |
| **Resistor** | 6.8 ohm 5 %, closed aluminium housing, 50 W, screwed to the frame, insulated for 100 V at least, 10 uH at most with its wires |
| **Resistor survives** | 600 J in 1.2 s, and up to 390 W until the fuse opens |

**Neither is chosen, no sheet read.** If no fuse does both, audit has agreed to look at 12 ohm, but only with every motor type passed at 60 V and a speed limit of 2 rad/s.

## For the layout

- **The fast loop:** ceramics - `F_B` - `B_F` - diodes - `B_D` - `Q_B` - ground - ceramics. Everything in it side by side, ground straight below. `C_B13` right beside the diodes and `Q_B`.
- The plug sits at the edge, next to `F_B` and `Q_B`. The diodes sit **on the board,** between the plug's two poles.
- `U_B2` close to `Q_B`, its gate track short. `B_S` and `B_REF` small and away from `B_D`. The divider's top goes to the ceramics, its bottom to their ground, not to `Q_B`'s.
- Cable to the resistor: two wires twisted or side by side, up to about 1 m (roughly 1 uH), 1.5 mm2, 105 C or more. What counts is the 10 uH with the resistor.
- 48 V distances: 0.3 mm outer under mask, bare pads 0.5, bare outer copper 0.64, inner at least 0.1.

**Heat, by hand:**

| | At rest | Stuck on, 1 s |
|---|---|---|
| Resistor | 0 | up to 393 W with a full battery, 523 W at 58.1 V: up to 600 J |
| `Q_B` | 0 | about 0.5 W |
| `F_B` | 0 | open, by its sheet |
| `Q_B1` | about 0.02 W | the same |
| `R_B3`, `R_B4` | 6 mW each | the same |
| `R_B16`, `R_B17` | 12 mW each | 0 |

While it's switching at full power `Q_B` gets 3 to 5 W (guess) for some 0.1 s, the diodes about 1 to 2 W together.

## Still to show

| | Who |
|---|---|
| Cable inductance, limit 57.0 V at the motor's connector. Waking up from 0 V with the motors turning. A STOP in the middle of a movement | multisim, once it's drawn |
| Waking up: from 15 V always in time. From 0 V at 336 W with both cans in place its supply is there at 34 V, by hand. TI says 45 us more until the comparator is right | multisim |
| Curve of the ceramics, sheets of diodes, fuse, resistor, `D_B4` | brake |
| Whether `U_B3` stands 6 V at its input for a moment (bus at 94 V, no brake) | brake |
| Whether nerv's pins take 3.6 V behind 64k (bus at 57 V) and 6 V (at 94) | nerv |
| Limits above instead of 2 us, and whether an open resistor should stop the robot | audit |

## Bench, on every board (not approved, procedure to be written)

1. Threshold to current in the resistor: time at room temperature, on the first board also cold and hot.
2. Switch-on and switch-off voltage against a good meter.
3. The timer: `Q_B` held on, time until both latches are set.

```bash
node channel.ts
```
