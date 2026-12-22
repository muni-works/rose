# Panel power board (one page, on paper, 2026-12-22)

Nothing is drawn or ordered. audit reads this page before anything is drawn. Numbers are from makers' sheets or calculated; nothing is measured.

## What it does

It makes 5 V for the front panel and its two blowers from the robot's 48 V. Nothing else hangs on it, and **no signal runs over it.**

| | |
|---|---|
| **In** | 48 V and GND from nerv, 2 pins, locking, about 150 mm of cable |
| **Out** | 5 V and GND to the panel, 2 pins, locking, a different plug from the input, about 200 mm |
| **Load** | about 0.35 A running, up to 0.48 A with both blower limiters at their limit |
| **Voltage the panel takes** | 4.5 to 5.5 V lasting, under 6 V for a moment in a fault |

## Highest voltage at the input

- **Lasting:** 57.6 V by brake's sum at nerv's limb ports, 56.5 V with brake's planned changes.
- **Surges:** nerv's bus clamp (SMBJ58A) starts at 64.4 V and can let up to 93.6 V through. Height and duration at this board's tap: **open, asked nerv.**
- The proposed module takes 18 to 75 V lasting and 100 V for 1 s. Parts on the 48 V side: rated 100 V.

## Proposal: buy the converter, build only the protection

**Traco TMR 6-4811WI**, a finished, isolated 5 V 1.2 A module, 21.8 x 9.1 x 11.2 mm. It replaces `U63`, `L5` and their small parts.

- **Why isolated:** with a plain step-down converter, one shorted switch puts 48 V on the 5 V side. Here a shorted input side ends at the fuse.
- **What it doesn't solve:** its sheet names no overvoltage protection at the output. If its regulation fails, the 5 V could rise. So a cut-off stays behind it.
- **Fallback:** Traco TEN 8-4811WI, which has its own output limit of 6.2 V typical, but is much larger.

Order of parts: fuse on nerv → cable → bleed → 48 V limiter → input capacitor and second bleed → module → clamp → overvoltage cut-off → limiter → panel.

## Protection

| Fault | What handles it |
|---|---|
| Short on the 48 V cable or in the module's input | `F4` (1.25 A, 63 V DC) with `R339` (1 ohm), both on nerv at the tap, so the cable is covered too |
| A bad part on this board that draws too much, but too little for a fuse | **Limiter on the 48 V side that stays off, plus a heat switch,** see below |
| Module puts out too much | A cut-off at 5.30 to 5.48 V as on nerv now (TPS25947 family), with a 12 V clamp ahead of it |
| Short or overload on the panel side | **TPS2553-1**, 0.53 to 0.66 A. Switches off after 3 to 11 ms and **stays off until its supply has been gone.** The module can give more than that, so its voltage holds and the limiter can't reset itself |
| Short on this board between module and limiter | The module limits and keeps retrying. **It does not stay off.** Only all right if it stays cool forever (coordinator). **Traco's sheet gives no input power or temperature for this state, so there is no number yet.** See below |
| 48 V minus broken | Module goes off. No return current through the panel, if the 5 V minus isn't joined to the 48 V minus here. *Proposed:* they meet only through GND in the panel's signal cable. audit decides |

- **Why not one chip for cut-off and limiter:** the TPS25947 "L" types also stay off after overheating, but by TI's fault table a plain short to GND isn't latched. The TPS2553-1 is.
- **Start:** the cut-off chip raises the 5 V slowly, about 20 ms. Otherwise the panel's 100 uF plus the blowers could trip the limiter at every start. Check in simulation, then on the bench.
- **Restart after a short:** switch off, wait, switch on. How long depends on how fast nerv's bus empties: **asked nerv.** The panel's texts get that time.

### Limiter on the 48 V side (*proposed*, coordinator asked for it)

**A fuse alone can't do it.** This board draws at most about 0.12 A at 33 V, 0.22 A at 18 V. Even a 0.5 A fuse carries 0.5 A for good, about 25 W at 50 V.

- **TI LM5069-1** with one 100 V or higher transistor: works to 80 V, takes 100 V for a moment, stays off after a fault. With 0.24 ohm it limits at 0.20 to 0.26 A. **A part drawing 1 A is switched off within milliseconds** instead of making 50 W.
- **What's left:** a bad part drawing just under the limit still makes up to about 15 W, too much for this board. So a **heat switch** next to the module turns the limiter off when it gets too hot. After cooling down it may switch on again; heat stays bounded.
- **`F4` can then be smaller.** The limiter also slows the charging of the input capacitor, so start-up no longer sets the fuse size. Value with nerv, 0.5 A as a starting point.
- **Cost:** about 60 to 100 mm² more, estimated, and the only part of the circuit we'd build on 48 V.
- **Its transistor failing shorted** leaves `F4` and the module's own limit, as without it.

### Short between module and limiter

- **Kept small:** only the cut-off chip, its clamp and a few capacitors sit there.
- **Bounded, not proven cool:** above 0.20 to 0.26 A at the input the 48 V limiter switches off for good, below that the heat switch acts.
- **Bench, before anything is built into a robot:** short the module's output at 36 V and at 58 V, blowers off, in the warmest air expected in the chest, until the temperature stops rising. Record input power and case temperature. **Pass: case stays under 85 °C** (*proposed*; Traco's limit is 100). Otherwise this short has to switch off for good too.

## Empty within the 10 minutes

Two 220k resistors side by side across the 48 V input, 1206 or larger, and the same pair again behind the 48 V limiter, because that side is cut off when the limiter is off. Counted for each side with 10 uF, twice what is planned:

| | 58 V to under 5 V |
|---|---|
| both fitted | about 3 s |
| one open | about 6 s |

This holds with the cable off or `F4` open. With the cable on, nerv's bus decides (about 2 minutes by nerv's sum). About 15 mW each. The capacitance inside the module isn't in its sheet; measure it on the bench. Input capacitors stay at about 5 uF or less, until the 48 V limiter is decided, so that plugging in doesn't open `F4`.

## If this board dies

The stop chain doesn't use this 5 V. By nerv's plan:

1. Panel, its lights and the blowers go out.
2. After three missed answers, about 1.5 s (*proposed by nerv*), nerv tells the head and the robot **sits down in a controlled way.** No new arming.
3. The stop button works throughout: own cable, own 5 V on nerv. The power button too: 3.3 V on nerv.
4. **Lost:** the warning light and sound before the 60 s cut-off. The sit must be finished well before that. **The head should speak then** (coordinator): open for nogn.

**Bench:** cut the 5 V while standing and while walking, in a support. The robot must sit, and the stop button must work during the sit.

## Size, place, heat

- **Size:** about 420 mm² of parts, 480 to 520 with the 48 V limiter: one side of 34 x 34 mm by nerv's estimate for 520, 2 holes for M2.5. The limit is 38 x 38 mm.
- **Height: about 13 mm with the board,** 1 mm more than nerv estimated. **rose agrees** (box check, no tolerances counted). About 10 mm of air then stay to the chest's skin; they stay free, no cables over the module.
- **Place (rose):** upright, left of nerv, above the battery plug, both plugs on the top edge, 15 mm for plug and bend. The room is 38 mm wide and 53 high, 4 mm to spare each way. **Limit: not further left than y 58, and not above z 231 with the plugs** (rose's coordinates), because the new shoulder spring starts there.
- **Heat, estimated:** 0.4 to 0.5 W running, about 0.7 W at the limiter's highest current. nerv checks it with the blowers stopped. The module's case may reach 100 °C. **It sits right under the shoulder motor, and how warm the air gets there isn't known.** It has to stay cool enough with the blowers stopped, so no moving air is counted on. Traco rates it for natural convection, about 0.1 m/s.

## Open

- [ ] nerv: surges at the tap, time until the bus is empty, fuse size, heat
- [ ] rose, nerv: highest air temperature at the place, blowers stopped
- [ ] audit: cut-off and clamp behind an isolated module, where the two minuses meet, the 48 V limiter and heat switch, the short between module and limiter
- [ ] nogn: the head speaks when the panel is gone
- [ ] Does the module disturb the radio or the pack current meter? Input filter after Traco's advice
- [ ] Buzzer that sounds with the pack gone: not planned here, there may be room on the back
- [ ] After audit's yes: source in Loon in this folder, then the row for `U63` in `CONVERTER_FAULTS.md` changes

Sources: Traco TMR 6WI (8 Oct 2026), TEN 8WI; TI TPS2553, TPS25947 (SLVSFC9C), LM5069; nerv's `SECOND_BOARD.md`, `VALUES.md` and `nerv.loon` on `nerv-power-copper`; brake's `BRAKE.md` on `claude/brake-board`.
