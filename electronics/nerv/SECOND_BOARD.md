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
| **Cable from nerv** | 48 V and GND, about 150 mm (rose). Fuse `F4` 1.25 A and `R339` sit on nerv at the tap, so the whole cable is protected |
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

- **Highest voltage at `F4`'s tap (`VIN`):**

  | From | Height | How long |
  |---|---|---|
  | Full pack; a fault in the pack | 50.4 V; up to 58.1 V | lasting |
  | Braking, through the closed breaker | up to 57.6 V (brake, calculated) | up to seconds |
  | nerv's breaker opens a dead short, next version | up to 86 V, limit 90 (nerv's simulation) | about 10 us. **Plan for 95 V, 20 us** |
  | Plugging the pack in | under the clamps' 66 V, estimated | microseconds |
  | Brake board dead while braking | 64 to 94 V (`D3`) | until the fault reaction, **not covered by a converter for 75 V** |

- **Emptying after the pack is switched off, ports off:** 27 V almost at once, below 15 V after about 1 s, below 5 V after about 4 s (60 uF through 20k). With tolerances plan **10 s**. Stop and the power button don't empty `VIN`.
- **`F4` 0.5 A (Bel 0685F0500, breaks 50 A at 63 V DC) with `R339` 10 ohm** (audit): fits. Switch-on takes about 0.0003 A2s with 2.2 uF at 58 V, the fuse melts at 0.0015. A short is limited to 5.8 A.
  - **Open:** between 0.5 and 1 A the fuse may never open, and `R339` then gets 2.5 to 10 W. It has to be a type that opens by itself without a flame, with nothing sensitive beside it. No part chosen.
- **`BTN_PWR`:** goes straight to the processor's pin 77. Whether that pin takes 5.5 V isn't shown (ST's sheet is missing here), surely not with the 3.3 V dead. **Next version: 10k in series at the pin.** `U50` takes 5.5 V.
- **Two separate grounds on that board, joined only through `J5`'s cable:** no problem for nerv. audit decides.
- **Heat, 0.5 to 0.8 W:** only downstream of nerv in the air, never ahead of it. nerv has nothing to spare.
