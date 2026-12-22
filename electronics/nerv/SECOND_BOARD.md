# Second board for panel and blower power (on paper, 2026-12-22)

**Decided (coordinator):** the panel's 5 V leaves nerv, onto its own board of at most 38 x 38 mm, separate from the brake board: the brake mustn't depend on a blower converter. The final place comes from rose's space plan for the chest. No drawing, nothing ordered.

**No signal runs over this board** (audit): 48 V goes in, 5 V comes out. So a fault on it can't put 48 V on nerv's bus, `ARM_STAT` or the power button. `J5` stays on nerv; its 5 V pin stays empty.

## What the board needs

| | |
|---|---|
| **Parts** | `U63`, `L5`, `U64`, `U56` and what belongs to them: 381 mm² |
| **Plugs** | 48 V in: 2 pins, locking (Nano-Fit, 88 mm²). 5 V out to the panel: small, locking (about 54) |
| **Size, estimated** | about 520 mm² of parts. One side of 34 x 34 mm is enough, with 2 holes for M2.5 |
| **Height, estimated** | 12 mm with the board: 4.5 mm coil, plugs up to about 8 |
| **Cable from nerv** | 48 V and GND, about 150 mm (rose). Fuse `F4`, a diode and `R339` sit on nerv at the tap, so the whole cable is protected |
| **Cable to the panel** | 5 V and GND, about 200 mm (rose) |
| **Air** | the converter gives up to 5 V x 0.66 A; its loss isn't calculated for the new place |

## If it fails or a cable comes off

1. Blowers and panel lights go out. The panel doesn't answer on the bus; nerv reads it at least every 0.5 s.
2. After three missed answers (*proposed*, about 1.5 s) nerv tells the head and sits down in a controlled way. No new arming.
3. The stop button works as before: `J4`, both contacts, its own cable straight to nerv.
4. The power button runs through `J5`, not through this board.
5. **The warning light and sound before the 60 s cut-off are gone.** The sit has to be finished well before that.

## USB-C and klik

- **USB-C socket: moves too,** but not onto this board. rose proposes a small socket on a cable inside the planned rear hatch, 250 to 300 mm from nerv. nerv gets a GH-6 plug for it. Flashing and debugging still work without it: `J6` (SWD) stays on nerv, powered from the pack. If the cable comes off, the robot runs on.
- **Decided since then: klik comes off the mini (Cam 2026-12-22), so `J7` goes.** Before that: **klik header `J7` stays on nerv.** Its lines can't run over a board with 48 V. audit sees nothing that gets less safe without its stop contact, if no klik board has a button that looks like a stop. Leaving klik out completely would save 101 mm² with `Q51`, `R178`, `R179`; not planned.
- **Ethernet stays.** No safety function uses it (nogn). Leaving it out would be Cam's decision.

## Room for a buzzer (coordinator, nogn; not designed)

It must still sound with the pack or its lead gone. It needs its own capacitor or small battery. The parts take one side of about 34 x 34 mm out of 38 x 38, so there's little room on that side and the rest is on the back. The 12 mm height is the likely limit.

Place (rose): upright, left of nerv, above the battery plug. **Both plugs on the top edge,** 15 mm for plug and bend.

## Open

- Which parts get too hot without blowers, and how fast (kore, skul, rose).
- **nerv doesn't switch the panel's 5 V any more** (*proposed*): `PNL_EN` and `PNL_FLT` go. A limiter that stays off after a short (TPS2553-1, kore) comes back only when the pack is switched off and on.

## nerv's side for kore's plan (rose#231, 2026-12-22, by hand, *not drawn*)

**Decided (coordinator, audit's idea, nerv agrees): the panel's tap moves from `VIN` to `VIN_F`,** the pack's side of `Q1`. Where this page says otherwise below, this counts.
- **Order on nerv: `F4`, a 100 V diode against a reversed pack, `R339` 4.7 ohm.**
- **Voltage there:** the pack's, 58.1 V at most in a fault. About 56 V for a few ms after a sudden drop in current. 95 V for 20 us. -2.6 V for 0.1 ms. Pack reversed: -58 V lasting. The bus gets there only if `Q1` is shorted **and** the pack doesn't hold it.
- **Also on `VIN_F`:** `F1`, `Q1`, `U1` with `D81`, `D111`, clamps (4 today, 14 in the next version), `C1` (twice in the next version), `F2` with port 5, `D50` (brake precharge), `R140` (pack too high). 0.2 A changes nothing for them. The surge at plug-in through 4.7 ohm is at most about 12 A for some microseconds.
- **After unplugging the pack `VIN_F` falls faster than `VIN`:** `Q1` blocks, only `C1` hangs there. The emptying times below are for `VIN`.
- **`F4`: Schurter UMT 250, 0.25 A, 3403.0160.24** (kore's last choice; audit was told 0.315 A, `3403.0161.24`, and has the last word). Derating curve, read by eye: about 84 % at 60 °C, 79 % at 70 °C, so 0.21 and 0.197 A. kore's 0.14 A fit with 29 % to spare at 70 °C; the limiter's 0.206 A doesn't fit for good at 70 °C. From Schurter's sheet: 125 V DC, breaks 100 A at 125 V DC, carries 1.25 times its rating for at least 60 min, opens within 120 s at 2 times and within 10 to 100 ms at 10 times. Drop at most 0.8 V at 0.25 A. Melts at 0.2 A2s (typical). Between 1.25 and 2 times there's no upper time, so kore plans a switch-off by heat.
  - Looked at too: Bel `0685F0250` opens within 5 s at 0.5 A and 0.2 s at 0.75 A, but only 63 V, and Bel advises at most 80 % of its rating, less than kore's 0.206 A.
- **The 48 V reach the processor's own supply at the same moment as the panel.** For kore's start test the processor has to run within 0.4 s of it. *Bench.*

- **Highest voltage on `VIN` (`F4`'s old tap, `F3` stays there):**

  | From | Height | How long |
  |---|---|---|
  | Full pack; a fault in the pack | 50.4 V; up to 58.1 V | lasting |
  | Braking, through the closed breaker | up to 57.6 V (brake, calculated) | up to seconds |
  | nerv's breaker opens a dead short, next version | up to 86 V, limit 90 (nerv's simulation) | about 10 us. **Plan for 95 V, 20 us** |
  | Plugging the pack in | under the clamps' 66 V, estimated | microseconds |
  | Brake board dead while braking | 64 to 94 V (`D3`) | **no guaranteed end**, see below |

- **Emptying after the pack is switched off, ports off:** 27 V almost at once, below 15 V after about 1 s, below 5 V after about 4 s (60 uF through 20k). With tolerances plan **10 s**. Stop and the power button don't empty `VIN`.
- **How long 64 to 94 V last with the brake board dead: no upper limit is guaranteed.** No hardware cuts it. It lasts as long as the motors return more than nerv itself uses on `VIN` (1.5 W at the lowest, estimated; **the head doesn't count,** brake 2026-12-22): single pushes or a fall, less than a second each by guess, again and again until the robot sits. If the drives really switch off at 60 V it's only a short spike, not tested. **Opening the input breaker doesn't help:** the body diodes of `Q2`/`Q3` still lead from the bus to `VIN`. **Plan `VIN` as lasting, up to 94 V.** Joint answer with brake: `BRAKE.md`, "Can the 94 V be ended at the source?".
- **Fuse for the old tap on `VIN`, now only for `F3`:** it needs at least 100 V DC. Looked at:
  - Schurter UMF 250, 3405.0163.24: 0.5 A, 125 V DC, breaks 100 A or more, 0.042 A2s, 10.1 x 3 mm. **Chosen on paper** (audit). By its curve, typical: 3 s at 1 A, about 50 ms at 2 A, 15 ms at 3 A, 3 ms at 5 A. **Guaranteed only: 120 s at 1 A and 10 ms at 5 A.** So opening quickly at 2 A isn't guaranteed. There's no 0.315 A in this series.
  - Littelfuse 0451.500: 0.5 A, 125 V DC, 50 A. Melting 0.08 A2s by distributors. **Sheet not read** (Littelfuse refuses automated fetches), so the 5 s at 1 A aren't shown.
  - **`F3` has the same fault** and gets the same Schurter, 0.5 A (*proposed*): the 5 V converter takes about 0.2 A at 28 V, switch-on about 0.007 A2s. The 1.25 A type would let 1 A2s through, over 40 times the Bel, too much for `R200`.
  - **`F1` and `F2` are fine:** they sit ahead of `Q1` and see at most the pack's 58 V (audit).
- **`R339`: no part opens at 2.5 to 10 W.** Bourns FW (fusible, coating UL 94V-0): the 2 W type needs about 37 W to open within 60 s. **4.7 ohm instead of 10, Bourns FW50A, 5 W, 18 x 7.5 mm** (audit agrees), lifted off the board. Between 0.5 and 1 A it then gets 1.2 to 4.7 W, inside its rating up to 70 C of air. A short is limited to about 12 A at 58 V, 20 A at 94. Its body gets about 250 C hotter at full load: nothing beside it.
- **Panel's start test** (kore): its 5 V come about 1 s after the 48 V. **An answer within 0.6 s of the processor's own start = limiter's transistor shorted, no arming** (kore: shorted about 0.3 s, healthy 0.7 s at the earliest plus the panel's start). nerv listens within about 0.3 s of the 48 V, by estimate, *bench*. Works only after a real power-up: the processor knows from its reset cause. After a watchdog or program restart the panel is already on, no test then. The time from 48 V to the processor's start has to be measured. The robot must have been off for 10 s.
- **Metal tray:** screwed metal to metal to the robot frame, and joined to nothing else: not to pack minus, 5 V minus or the module's pins. nerv watches the frame (`FRAME_X`), so a 48 V wire touching the tray is noticed and blocks arming. Pack minus on the frame is noticed too (reads near 0 V). audit agrees: two screws, paint removed, under 0.1 ohm.
- **`BTN_PWR`:** goes straight to the processor's pin 77. Whether that pin takes 5.5 V isn't shown (ST's sheet is missing here), surely not with the 3.3 V dead. **Next version: 10k in series at the pin.** `U50` takes 5.5 V.
- **Two separate grounds on that board, joined only through `J5`'s cable:** no problem for nerv. audit decides.
- **Heat, 0.5 to 0.8 W:** only downstream of nerv in the air, never ahead of it. nerv has nothing to spare.
