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
| Bad part behind the 48 V limiter, drawing too much | **48 V limiter,** 0.15 to 0.19 A, stays off |
| Bad part drawing less than that, or a half short behind the module | **Heat switch** next to the module, turns the 48 V limiter off |
| Module puts out too much | **Crowbar** shorts the output at about 7 to 8 V, so the module goes into its permitted short. Behind it the cut-off at 5.30 to 5.48 V. No 12 V clamp: it would burn at 10 W for good (audit) |
| Short or overload on the panel side | **TPS2553-1**, 0.53 to 0.66 A. Off after 3 to 11 ms, stays off until its supply has been gone (audit confirmed) |
| 48 V minus broken | Module goes off, no way back through the panel, because the two minuses don't meet here |

- **The two minuses** (audit agreed) meet only through GND in the panel's signal cable. 1 Mohm and 1 nF, 100 V or more, join them here so the 5 V side doesn't float with that cable off. No copper under the module on any layer.
- **Start:** the cut-off chip raises the 5 V slowly, about 20 ms, so the panel's 100 uF and the blowers don't trip the panel limiter. Simulate, then bench, also with a low battery.
- **Restart after a short:** switch off, wait, switch on. How long: **asked nerv.** The panel's texts get that time.
- **How nerv switches the panel off and on is open:** `PNL_EN` stays behind on nerv, and no signal may run here.

### Why a 48 V limiter as well as the smaller fuse (*proposed*; audit hasn't read it yet)

The 0.5 A fuse opens for sure, within 5 s, only from 1 A. **Between 0.5 and 1 A, 25 to 50 W can stay for good** (audit).

- **TI LM5069-1** with one 100 V or higher transistor: works to 80 V, takes 100 V for a moment, stays off after a fault. 0.33 ohm gives 0.147 to 0.186 A. It starts at about 30 V, where this board needs at most 0.13 A.
- **What's left behind it:** at most about 11 W at 58 V. The heat switch ends that. After cooling down the board may start again.
- **What's left ahead of it:** only the SMBJ58A, a small capacitor, the bleed and the chip itself. For these the 25 to 50 W stay possible. So that capacitor is two in series or one with soft ends, and **no plastic close by: the board sits right above the battery plug.**
- **The input capacitor, 2.2 uF at most,** sits behind the limiter. Even without it, plugging in uses only about 22 % of what melts the fuse (audit).
- **Cost:** about 60 to 100 mm², estimated.
- **Open: here or on nerv at the tap** (rose's idea). audit and nerv decide:

| Limiter | For | Against |
|---|---|---|
| **On nerv, behind `F4`** (*kore prefers this if nerv has room*) | the cable and everything on this board get at most 0.19 A, so the 25 to 50 W are gone here | takes nerv's room, and leaves whatever sits ahead of it on nerv. The heat switch can't reach it without a signal, so it acts on the module's Remote pin and doesn't help if the module itself is bad: up to about 11 W stay |
| **On this board** | the heat switch can turn everything behind it off | 25 to 50 W stay possible in the few parts ahead of it |

### Short between module and panel limiter

- **Dead short:** Traco allows it for good. Its sheet gives no power or temperature for it, so **there's no number yet.**
- **Half short is worse** (audit): up to about 11 W for good at the module's own limit (180 % typical). At full 11 W the 48 V limiter should switch off, below that the heat switch.
- **So:** the cut-off chip sits right at the module's output, its limit set to about 1 A (0.85 to 1.15 A) instead of nerv's 2, with little copper and capacitance ahead of it.
- **Bench, before it goes into a robot:** 0 ohm and about 2.5 ohm at the module's output, an hour each, in place, blowers off, at 36 and 58 V, once with the 48 V limiter bridged. Record input power and temperature. **Pass: nothing above 105 °C (audit), the module's case below Traco's 100.** Where the heat switch is needed for that, it's tested too.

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
- **Plastic nearby, as drawn today (rose):** chest skin about 9 mm, blowers about 15, nerv's board edge about 3, this board's own plug and cable 0. **Not enough if 25 to 50 W can stay on.** Which distance or sheet is enough for 11 W: audit.
- **Limits: not further left than y 58, and not above z 231 with the plugs** (rose's coordinates), because the new shoulder spring starts there.
- **Heat, estimated:** 0.5 to 0.6 W running, about 0.8 W at the panel limiter's highest current, 0.1 W of it in the 48 V limiter. nerv checks it with the blowers stopped. The module's case may reach 100 °C.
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

- [ ] nerv: surges at the tap, time until the bus is empty, `F4` 0.5 A and `R339` 10 ohm, heat, panel off and on without `PNL_EN`, does `BTN_PWR` take 5.5 V
- [ ] rose: no plastic close to the board and the battery plug below it
- [ ] rose: measure the air at the place, blowers stopped (sensor planned in the chest's bench test)
- [ ] nerv: both blowers off when both don't turn
- [ ] Traco's filter for class B uses 4.7 uF capacitors at the input, more than the 2.2 uF planned. Only behind the 48 V limiter, if at all
- [ ] audit: 48 V limiter and heat switch, crowbar
- [ ] Question for Traco, not sent, Cam decides: what does the output do if regulation fails, and how much power does a shorted module draw?
- [ ] nogn: the head speaks when the panel is gone
- [ ] Not checked by audit yet: Traco's EMC note, module pinout and land, plugs, heat in place
- [ ] Does the module disturb the radio or the pack current meter? Input filter after Traco's advice
- [ ] Buzzer that sounds with the pack gone: not planned here, there may be room on the back
- [ ] After audit's yes: source in Loon in this folder, then the row for `U63` in `CONVERTER_FAULTS.md` changes

Sources: Traco TMR 6WI (8 Oct 2026), its characteristic curves (page 11) and EMC note, TEN 8WI; TI TPS2553, TPS25947 (SLVSFC9C), LM5069; nerv's `SECOND_BOARD.md`, `VALUES.md` and `nerv.loon` on `nerv-power-copper`; brake's `BRAKE.md` on `claude/brake-board`.
