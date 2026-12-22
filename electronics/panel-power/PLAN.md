# Panel power board (one page, on paper, 2026-12-22)

Nothing is drawn or ordered. **audit agreed to the Loon source (2026-12-22), not to a layout yet.** Numbers are from makers' sheets or calculated; nothing is measured.

## What it does

It makes 5 V for the front panel and its two blowers from the robot's 48 V. Nothing else hangs on it, and **no signal runs over it.**

| | |
|---|---|
| **In** | 48 V and GND from nerv, 2 pins, locking, about 150 mm of cable |
| **Out** | 5 V and GND to the panel, 2 pins, locking, a different plug from the input, about 200 mm |
| **Load** | about 0.35 A running, up to 0.48 A with both blower limiters at their limit |
| **Voltage the panel takes** | 4.5 to 5.5 V lasting, under 6 V for a moment in a fault |

## Highest voltage at the input

At `F4`'s tap, from nerv (`30621fa7`), by hand and simulation, not measured:

| From | Height | How long |
|---|---|---|
| Full pack | 50.4 V | lasting |
| Fault in the pack | up to 58.1 V | lasting |
| Braking | up to 57.6 V (brake) | up to seconds |
| nerv's breaker opening a dead short | up to 86 V. **Plan for 95 V, 20 us** | about 10 us |
| Plugging the pack in | under 66 V, estimated | microseconds |
| **Brake board dead while braking** | 64 to 94 V | until the fault reaction |

- **95 V for 20 us:** the module is rated for 100 V for 1 s, and this board's own clamp behind the 10 ohm lowers it further.
- **Brake board dead: the fuse should open.** By hand, at 94 V about 2 to 3 A flow through the 10 ohm into the clamp, five times the fuse's rating. The panel is then lost until service and the robot sits. **To check:** the clamp has to survive until the fuse opens, also at 65 to 75 V, where less flows and the fuse may stay closed.
- The proposed module takes 18 to 75 V lasting and 100 V for 1 s. **93.6 V is too close to that** (audit): it's the clamp's figure at 25 °C, and a hot one lets more through.
- **So this board gets its own SMBJ58A behind a 10 ohm resistor.** By audit's hand sum under 2 A flow in it then, and the module sees under about 80 V. If it fails short, the fuse opens. Parts on the 48 V side: rated 100 V.

## Proposal: buy the converter, build only the protection

**Traco TMR 6-4811WI**, a finished, isolated 5 V 1.2 A module, 21.8 x 9.1 x 11.2 mm. It replaces `U63`, `L5` and their small parts.

- **Why isolated:** with a plain step-down converter, one shorted switch puts 48 V on the 5 V side. Here a shorted input side ends at the fuse.
- **What it doesn't solve:** its sheet names no overvoltage protection at the output. If its regulation fails, the 5 V could rise. So a crowbar and a cut-off stay behind it.
- **Why not the TEN 8-4811WI,** which has its own output limit (6.2 V typical): 31.8 x 20.3 mm. With the rest that's about 950 mm² or more, too much for one side of 34 x 34. Its 100 V surge is also only allowed for 0.1 s.

Order of parts: fuse and 10 ohm on nerv → cable → bleed and SMBJ58A → 48 V limiter → input capacitor and second bleed → module → crowbar → cut-off → panel limiter → panel.

## Protection

| Fault | What handles it |
|---|---|
| Short on the 48 V cable or at this board's input | **`F4` 0.5 A** (Bel 0685F0500) instead of 1.25, **`R339` 10 ohm** instead of 1, flameproof, both on nerv (audit). About 5 A flow in a short |
| Bad part behind the 48 V limiter, drawing too much | **48 V limiter,** 0.485 to 0.615 A, stays off |
| Bad part drawing less than that, or a half short behind the module | **Heat switch** next to the module, turns the 48 V limiter off **until the 48 V have been gone** |
| Module puts out too much | **Crowbar** shorts the output at about 7 to 8 V, so the module goes into its permitted short. Behind it the cut-off at 5.30 to 5.48 V. The module may restart and the crowbar fire again, so capacitors ahead of the cut-off take 16 V or more. No 12 V clamp: it would burn at 10 W for good (audit) |
| Short or overload on the panel side | **TPS2553-1**, 0.53 to 0.66 A. Off after 3 to 11 ms, stays off until its supply has been gone (audit confirmed) |
| 48 V minus broken | Module goes off, no way back through the panel, because the two minuses don't meet here |

- **The two minuses** (audit agreed) meet only through GND in the panel's signal cable. 1 Mohm and 1 nF, 100 V or more, join them here so the 5 V side doesn't float with that cable off. No copper under the module on any layer.
- **Start:** the cut-off chip raises the 5 V slowly, about 20 ms, so the panel's 100 uF and the blowers don't trip the panel limiter. Simulate, then bench, also with a low battery.
- **Restart after a short or a heat trip:** pack off, **wait 10 s,** pack on (nerv: under 5 V after about 4 s, by hand). The stop button and the power button don't empty the 48 V. The panel's texts get that time.
- **nerv doesn't switch the panel off and on.** `PNL_EN` and `PNL_FLT` go (nerv).

### Why a 48 V limiter as well as the smaller fuse (audit agreed)

The 0.5 A fuse opens for sure, within 5 s, only from 1 A. **Between 0.5 and 1 A, 25 to 50 W could stay for good** (audit).

- **TI LM5069-1** with one 100 V or higher transistor: works to 80 V, takes 100 V for a moment, stays off after a fault.
- **0.1 ohm, not more:** TI's sheet allows no larger resistor. That gives 0.485 to 0.615 A. An earlier version of this page had 0.33 ohm; that was wrong.
- **So up to about 36 W at 58 V can stay behind it. Only the heat switch ends that.** It pulls the limiter's UVLO pin low, so it also works if the module itself is the bad part. On the module's Remote pin it wouldn't.
- **The heat switch latches** (audit): off until the 48 V have been gone. Otherwise a bad part heats up again and again with nobody told. UVLO alone would clear the limiter's own latch, so this needs a small latch of its own.
- **Trip point:** clearly above the warmest normal case, and before anything passes 105 °C. Needs the measured air temperature. The module's case may reach 100 °C at most in use.
- **It sits on this board, not on nerv** (rose had asked): on nerv the heat switch couldn't reach it without a signal over this board.
- **Ahead of it,** 25 to 50 W stay possible in very few parts: the SMBJ58A, a small capacitor, the bleed, the chip. A clamp that fails short opens the fuse. The capacitor is two in series or one with soft ends.
- **Hidden faults:** a shorted transistor or a dead chip in the limiter goes unnoticed, and then the heat switch does nothing either; the fuse remains. A crowbar that never fires is hidden too. **Test at build: limiter, heat switch, crowbar. At service: limiter and heat switch.**
- **Voltage at the chip** (audit, by hand): about 81 V for a moment with hot clamps, the gate about 94 of its 100 V. TI's lasting range ends at 80 V. nerv's surge figures can still change this.
- **Power limit:** about 3 W or more at 58 V, because TI wants at least 5 mV across the resistor. The transistor must take that for the whole timer.
- **Start, to simulate at the lowest battery voltage:** the 2.2 uF must be full before the module draws (1 to 3 ms against about 30, by hand). The module may then draw up to about 0.5 A at 27 V.
- **Looked for a lower limit:** TI's TPS2490 names no largest resistor, but it's only rated to 85 °C of air. Not enough here.
- **Cost:** about 60 to 100 mm², estimated, without the heat latch.

### Short between module and panel limiter

- **Dead short:** Traco allows it for good. Its sheet gives no power or temperature for it, so **there's no number yet.**
- **Half short is worse** (audit): up to about 11 W for good at the module's own limit (180 % typical). Only the heat switch ends that.
- **So:** the cut-off chip sits right at the module's output, its limit set to about 1 A (0.85 to 1.15 A) instead of nerv's 2, with little copper and capacitance ahead of it.
- **Bench, before it goes into a robot:** 0 ohm and about 2.5 ohm at the module's output, an hour each, in place, blowers off, at 36 and 58 V, once with the 48 V limiter bridged. Record input power and temperature. **Pass: nothing above 105 °C (audit), the module's case below Traco's 100.** Then 10, 20 and 35 W of heat at the module's place: the heat switch must act before anything passes 105 °C (audit).

## Empty within the 10 minutes

Two 220k resistors side by side across the 48 V input, 1206 or larger, and the same pair again behind the 48 V limiter, because that side is cut off when the limiter is off. Counted for each side with 10 uF, more than four times what is planned:

| | 58 V to under 5 V |
|---|---|
| both fitted | about 3 s |
| one open | about 6 s |

This holds with the cable off or `F4` open. With the cable on, nerv's bus decides (about 2 minutes by nerv's sum). About 15 mW each. The capacitance inside the module isn't in its sheet; measure it on the bench.

## If this board dies

The stop chain doesn't use this 5 V (audit read it in nerv's Loon). By nerv's plan:

1. Panel, its lights and the blowers go out.
2. After three missed answers, about 1.5 s (*proposed by nerv*), nerv tells the head and the robot **sits down in a controlled way.** No new arming.
3. The stop button works throughout: own cable, own 5 V on nerv. The power button too: 3.3 V on nerv.
4. **Lost:** the warning light and sound before the 60 s cut-off. The sit must be finished well before that. **The head should speak then** (coordinator): open for nogn.

**The sit starts after those 1.5 s and doesn't wait for heat** (audit): without blowers nerv's breaker warms up, and at 95 °C both latches stop and the robot drops.

**Bench, a condition (audit):** cut the 5 V while standing and while walking, in a support. The robot must sit, and the stop button must work during the sit.

## Size, place, heat

- **Size:** about 420 mm² of parts, 530 to 570 with the 48 V limiter, surge clamp and crowbar. nerv's estimate was 34 x 34 mm on one side for 520, so **it's tight;** small parts may have to go on the back. Settled only by the layout. **Rose's limit now: 34 mm high, up to about 37 wide.** 2 holes for M2.5.
- **Height: about 13 mm with the board,** 1 mm more than nerv estimated. **rose agrees** (box check, no tolerances counted). About 10 mm of air then stay to the chest's skin; they stay free, no cables over the module.
- **Place (rose):** upright, left of nerv, above the battery plug, both plugs on the top edge, 15 mm for plug and bend. The room is 38 mm wide and 53 high. Pushed to the top, 7 mm stay to the battery plug; there rose plans a steel plate of about 1 mm with 3 mm of air on both sides.
- **Plastic nearby, as drawn today (rose):** chest skin about 9 mm, blowers about 15, nerv's board edge about 3, this board's own plug and cable 0. **Not enough if 25 to 50 W can stay on.** Up to about 36 W can stay until the heat switch acts. Which distance or sheet is enough: open, audit.
- **Limits: not further left than y 58, and not above z 231 with the plugs** (rose's coordinates), because the new shoulder spring starts there.
- **Heat, estimated:** 0.5 to 0.6 W running, about 0.8 W at the panel limiter's highest current, 0.1 W of it in the 48 V limiter. **nerv: only all right after nerv in the air stream, never ahead of it.** The module's case may reach 100 °C.
- **Air at the place with both blowers dead: plan with 85 °C** (rose, a guess; up to about 95 right under the shoulder motor if nerv's load steps don't work). No moving air is counted on.

What the module may give in still air (0.1 m/s), read by eye from Traco's curve for this model: full load up to about 68 °C, then falling in a straight line to nothing at 100 °C. The sheet's 84 °C holds only with moving air.

| Panel | Load | Air up to about |
|---|---|---|
| Both blowers switched off, lights and chips only | about 0.07 A | 98 °C |
| Normal, both running | 0.35 A | 90 °C |
| Both blowers stuck, at their limiters | 0.48 A | 87 °C |
| At the panel limiter's highest current | 0.66 A | 82 °C |

**So 85 °C is enough on paper, with little margin while both blowers are stuck. At 95 °C the blowers must be off.** *Proposed to nerv:* a blower that doesn't turn after its three tries stays off. The panel with its warning light and sound then keeps working up to about 98 °C. The heat switch must sit above all of this, or it takes the warning away in a hot chest.

## Open

- [ ] nerv: a part for `R339` that opens by itself without a flame (2.5 to 10 W may stay in it). `BTN_PWR` at 5.5 V isn't shown to be safe; nerv plans 10k in series
- [ ] rose: does the air reach nerv first and this board after it?
- [ ] audit: clamp and fuse with the brake board dead, 64 to 94 V
- [ ] rose: no plastic close to the board and the battery plug below it
- [ ] rose: measure the air at the place, blowers stopped (sensor planned in the chest's bench test)
- [ ] nerv: both blowers off when both don't turn
- [ ] Traco's filter for class B uses 4.7 uF capacitors at the input, more than the 2.2 uF planned. Only behind the 48 V limiter, if at all
- [ ] audit: distance or metal sheet to the plastic nearby
- [ ] No layout before `R339` has a part and the air temperature is known. `F4` and the surges: nerv has answered
- [ ] Question for Traco, not sent, Cam decides: what does the output do if regulation fails, and how much power does a shorted module draw?
- [ ] nogn: the head speaks when the panel is gone
- [ ] Not checked by audit yet: Traco's EMC note, module pinout and land, plugs, heat in place
- [ ] Does the module disturb the radio or the pack current meter? Input filter after Traco's advice
- [ ] Buzzer that sounds with the pack gone: not planned here, there may be room on the back
- [ ] Source in Loon in this folder (next), then audit checks pinout, land and plugs from it, then the row for `U63` in `CONVERTER_FAULTS.md` changes

Sources: Traco TMR 6WI (8 Oct 2026), its characteristic curves (page 11) and EMC note, TEN 8WI; TI TPS2553, TPS25947 (SLVSFC9C), LM5069; nerv's `SECOND_BOARD.md`, `VALUES.md` and `nerv.loon` on `nerv-power-copper`; brake's `BRAKE.md` on `claude/brake-board`.
