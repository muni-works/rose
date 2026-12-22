# Load box for the 60 V test

It catches the energy if the motor under test doesn't switch off at 60 V. **Paper only: nothing drawn, bought or built, audit hasn't read it. Part types are proposals, their sheets still have to be read.** Numbers from `loadbox.ts` (simple model).

**Without it the bus would go past 140 V within 10 ms** (RS00, 46 W on 50 uF). No person and no command is fast enough for that.

## What it does

| | Channel 1 | Channel 2 |
|---|---|---|
| Switches on at | **54 V,** for the test 64 V (63.5 to 64.5) | always 68 V (67.5 to 68.5) |
| Resistor | 2 x 20 ohm, 100 W each, in parallel | the same |
| Takes | 292 W at 54 V, 410 W at 64 V | 462 W |
| Worst motor returns | 162 W (RS06) | 162 W |
| Highest bus voltage | 64.6 V | **68.6 V, if channel 1 is dead** |

- **54 V is the resting state.** 64 V only comes with a signal, for 0.5 s at most, and then goes back by itself. A broken signal wire means 54 V.
- **Two channels that share nothing but the terminals and the metal plate:** each has its own divider, reference, comparator, switch, resistor and 12 V. A single failed part never leaves the bus without a load.
- **Each makes its 12 V from the bus itself.** No battery to forget: when the bus is up, the box works.
- **If either channel conducts during the 64 V window, a relay cuts the drive motor's supply and stays off** until someone resets it by hand. So the energy ends after a fraction of a second. **If the relay and all other limits fail:** the drive motor gives at most 221 W at the shaft, and a part of that stays in the winding. Counted in full, 3 s are 660 J: the plate gets less than 1 C warmer, each resistor sees about its rated 100 W. A minute would be about 15 C at the plate. **Whether the resistors take that isn't shown, their sheet hasn't been read** (audit). With one of the two resistors open, channel 1 takes only 205 W at 64 V; the bus then climbs to at most 68.6 V, where channel 2 helps.

## Parts, per channel

- Two 20 ohm 100 W resistors in a metal case, on a shared aluminium plate of about 1 kg. One second at 162 W warms it by about 0.2 C
- Transistor, 200 V, low side, with a fast 200 V diode across the resistors (they're wound, so they have inductance)
- Comparator LM393, reference TL431, divider from 0.1 % resistors, 1 V of hysteresis. Open output = transistor on
- 12 V from the bus: resistor and zener diode
- A light that shows the channel conducting, and a test point for the oscilloscope

Shared: the bus capacitor (50 or 150 uF, 100 V), one SMBJ64A across the bus (conducts from about 71 V, so above channel 2), the relay for the drive's supply.

## Rules for wiring it

1. **Nothing between the motor under test and the box: no fuse, no switch, no plug that can come off. Each channel has its own plus and minus lead** (audit), screwed, 0.3 m at most, joined as close to the motor's connector as possible. So that connector is the only joint both share. It's checked by hand and meter before every run, and under load in every run: the 64 V signal is only possible once the bus at the motor has settled at 54 V and the light is on.
2. The fuse and the diode sit in the supply's lead only.
3. The oscilloscope measures at the motor's terminals, not in the box.
4. Metal lid. Bus and resistors can't be touched. The capacitor is below 5 V within 10 s of switching off.

## What a failed part does

| Fails | Then | Noticed |
|---|---|---|
| Transistor shorted, or comparator output open | the box loads the supply, which goes to its 3 A limit | at once: the bus doesn't reach 48 V |
| Transistor, divider or comparator dead, channel 1 | channel 2 holds 68.6 V | box test before every run; and in the test, bus above 65 V |
| The same, channel 2 | nothing, channel 1 holds | **only by the box test** |
| One of two resistors open | still takes 146 W at 54 V, 205 at 64, 231 at 68. **At 54 V too little for the worst RS06 (162 W),** channel 2 then catches it | box test: current |
| Reference drifts | the wrong threshold | box test |
| One channel's lead open | the other channel holds | box test, light |
| The motor's connector open | **NOTHING HOLDS THE BUS.** The drive is probably destroyed, its capacitors can burst | check before every run, and at 54 V under load before every 64 V window. The cover has to hold it |

## Box test before every run, without the motor

1. Supply at 48 V: neither light on, current below 0.1 A.
2. Raise it slowly: channel 1 comes on between 53.6 and 54.4 V.
3. Hold the 64 V signal, raise further: channel 1 on between 63.5 and 64.5 V. After 0.5 s it goes back to 54 V by itself.
4. Channel 1 switched off by a jumper: channel 2 on between 67.5 and 68.5 V. **Take the jumper out, repeat step 2.**
5. The relay has dropped out in steps 3 and 4. Reset it.
6. Measure all four resistors: 20 ohm +-5 %.
7. All four leads to the motor: under 20 mohm, pull on each by hand.
8. **Supply's voltage limit back to 62 V, checked with a meter, before the motor is connected** (audit).

**This needs 70 V,** for example two supplies in series at 35 V each, limits and sum checked as in `BENCH.md`. Which supply Cam has is still open.

## Open

- audit agrees with the principle (2026-12-22), it isn't passed. Next: read the sheets, draw it in Loon, audit again
- **Switching on with a channel stuck on:** with a 3 A limit the bus could hang at about 15 V. The drawing has to show that both references and comparators already work there
- **While the jumper is in, the relay keeps the drive motor's supply off**
- Sheets for the resistors' short overload, the transistor and the clamp
- Whether the one-shot for the 64 V window can get stuck. It must have its own check in step 3
