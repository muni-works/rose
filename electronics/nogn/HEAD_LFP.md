# Three LFP cells in the head: what changes on this board

Cam's decision, 2026-12-22: option B, three LFP cells in series, no capacitor buffer. The head keeps running when the neck's supply fails. **On paper, to be agreed with hart. Nothing is drawn, nothing is measured, and no cell is chosen.**

**[D]** maker's sheet, **[C]** calculated, **[E]** estimate.

## Short version

- **The converters fit. The start and the software limits don't.** As drawn, the head would hardly ever start from an LFP pack.
- **Must change on the board: two resistors at `U23`.** The rest are numbers in the latch chip's and the head's programs.
- **Full Orin load works only with a pack that holds 8.1 V or more at 8.6 A.** That's 2.7 V per cell under load, and nearly 8 times the capacity of a 1.1 Ah cell per hour. A type for high currents, and warm. hart has to confirm it.
- **The neck charges, USB-C doesn't** (my proposal). USB-C stays for data and service.
- **nerv still switches the head's 48 V off after a short break in the neck,** until a person comes. The head then has minutes instead of nothing.

## Voltages

| | Per cell | Pack |
|---|---|---|
| Highest while charging | 3.65 V | 10.95 V |
| Full, at rest | about 3.35 V [E] | 10.0 V |
| Most of the discharge, light load | 3.2 to 3.3 V [E] | 9.6 to 9.9 V |
| Lowest under load that I ask for | 2.7 V | 8.1 V |

Our 12 V rail always stands above that. **So the neck really feeds the head and the pack rests.** Today a full pack at 12.6 V carries the head down to 12 V first. That's gone.

## Every supply from full to empty

| Part | Needs | 10.95 to 8.1 V |
|---|---|---|
| `U24`, module supply | trips from 13.5 V up; no lower limit of its own | fits |
| Module (Orin NX) | 4.75 to 20 V, preliminary sheet, read by kore **[D]**. Our own target is 8.0 V | fits, about 0.1 V to spare over our target at the lowest point |
| `U6`, 5 V, and `U7`, 3.3 V | a little over their output | fit, also at 7 V |
| `U8`, amplifiers, microphones, fan, CAN | run from 5 V | don't notice |
| `U26`, `U27`, supplies of the latch chip | 3.3 V plus a little | fit |
| `Q15`, `U15` | U15 from 3.2 V | fit. `Q15` sees up to 4.5 V backwards now, takes 40 V |
| `D17`, 15 V clamp at the pack | stays quiet | fits, as loose as today |
| **`U23`, holds everything off at start** | **starts at 10.3 V (9.9 to 10.7)** | **doesn't fit.** A full LFP pack rests at about 10.0 V |
| Cameras `U814` | hang on `V12`, not on the pack | off without the neck, as today |

**New values for `U23` [C]:** `R853` 8.25 kΩ instead of 7.32, `R938` 243 kΩ instead of 147, `R852` stays 78.7 kΩ.

| | today | new |
|---|---|---|
| starts at | 10.3 V | **9.1 V** (about 8.8 to 9.5) |
| stops at, once 5 V is up | 7.15 V | **7.1 V** (about 6.8 to 7.4) |
| stops at before that | 9.8 V | 8.7 V |

9.5 V is 3.17 V per cell at rest, so a pack that's a bit used still starts. An empty LFP pack can recover past that. So hart's rule stays: after an empty cut the pack stays off until the button or a charger.

**The dip when the neck fails:** the rail falls from about 12 V to the pack's voltage, 2 to 4 V instead of almost nothing. `Q15`'s own diode carries it until `U15` has switched on, so for an instant about 0.7 V less than the pack: **about 7.8 V at 8.5 V under load,** over `U23`'s 7.4 V **[C, by hand]**. multisim should run that with the real capacitors.

## Load on the pack

| Head | At the pack | At 9.0 V | At 8.1 V |
|---|---|---|---|
| 40 W mode with a Wi-Fi peak | 70 W | 7.8 A | **8.6 A** |
| 40 W mode, everything on | 66.5 W | 7.4 A | 8.2 A |
| 40 W mode, speakers and microphones off | 58 W | 6.4 A | 7.2 A |
| 20 W mode with a Wi-Fi peak, the most while walking | 47 W | 5.2 A | 5.8 A |
| 20 W mode, speakers and microphones off | 36 W | 4.0 A | 4.4 A |

Loads **[E]**, currents **[C]**. **Switching the speakers off no longer gets under 7 A by itself,** the 20 W mode has to follow within the 3 s. hart's 8 A for 10 s and 10 A for 1 s still leave room for that.

**Run time:** about 11 Wh. 12 min at 47 W (hart). Finishing the step, standing and sitting takes about 10 s (rose, guess), 13 s in our older plan; with a clean shutdown I count 50 s, about 1 Wh at 70 W **[C]**.

**Cold:** LFP cells sag much more when cold. I have no figures for a real cell, so full load on the pack counts as "not allowed" below about 10 °C until hart has them.

## Charging

**From the neck.**

- The 12 V rail is over 10.95 V, and hart's charger can step up and down. Charging at 1 A takes about 11 W, so the 12 V converter has room for it outside the 40 W mode.
- At 11 Wh there's little to gain from USB-C, and with the head running it hardly charged before either.
- **What goes with USB-C charging:** 20 V on the board, `U12` with its memory, `D2`, `U17`, `D12`, the 15 V rule, and the "could USB-C reach the pack" cases. USB-C then needs its two resistors that say "device", and its data lines. An empty head is charged on the neck, as decided before.
- **What stays:** two switches in series, `U19` and `U48`. They still need another type, see `OPEN_SIGNATURES.md`.
- Nothing is taken off the board until hart agrees and the coordinator has decided.

| For hart | Was | Proposed |
|---|---|---|
| Charge voltage | 12.45 V | 10.95 V at most, 10.5 V is gentler and costs little charge [E] |
| Charge current | up to 2 A, 1.8 A at the input | by the cell's sheet. 2 A is 1.8 times 1.1 Ah |
| Backup against overcharging | 4.30 V per cell, fixed in the chip | another version of that chip, about 3.8 to 3.9 V |
| Cut when empty | 2.985 V per cell | **2.6 V or more under load.** Lower, and our `U23` lets go first |
| Charge left | voltage is enough | **has to count current.** LFP stays flat, voltage says almost nothing |

## Sized for the old cells, has to be done again

**In the head's programs, nothing written there yet:**
- **"When the pack runs low"** (`MODULE_FIT.md`): 3.085 V per cell plus current times resistance.
- **The cold rule** (`HEAD_POWER.md`): it wants 3.27 V at rest even for the 15 W mode. A full LFP cell rests at 3.35 V, so almost nothing would be allowed. New one from the count of charge, the temperature and the new cell's resistance.
- **"No pack, no walking"** stays. "Pack good" has to mean enough charge for a sit and a shutdown.
- `tools/low_battery_model.rs` uses the old cell's curve.

**In the latch chip, `tools/latch_rules.rs`, a model, not on hardware:**

| Value | Today | Why it fails | Proposed |
|---|---|---|---|
| `VSYS_MV`, the rail counts as there | 9.0 V | a loaded LFP pack is below that | 7.6 V |
| `FED`, `Q3` shorted feeds the pack into `V12` | `V12` still over 9.0 V | a pack at 8.5 V would hide a shorted `Q3` | a limit of its own, about 6 V |
| "`VSYS_OR` above 10.3 V" before a new start after an empty pack | 10.3 V | never reached | 9.5 V |

**In our own charge rules, `tools/charge_rules.rs`:** `CELL_MAX` 4.2 V would never stop an LFP cell in time, about 3.7 V. `CELL_LOW` 3.0 V and `RECOVERED` 3.1 V need the new cell's figures.

**On the board:** only `U23`'s two resistors for certain. `F1`, 4 A, is large for 1 to 2 A of charging and stays unless hart needs a smaller one.

**The 19 and 21 V limits at the pack contact stay.** They came from hart's board and our own parts, not from the cells.

## Sized for the capacitors

Nothing was drawn. The buffer in `HEAD_WITHOUT_PACK.md`, its charging limiter, the balancing and the shorter restart rules are dropped. "124 parts could go" is dropped too. The neck test stays, with other limits: `NECK_CONTACT_TEST.md`.

## Questions for hart

1. Which cell? I need its lowest voltage at 8.6 A for 3 s and at 5.8 A for a minute, new and aged, at 23, 10 and 0 °C.
2. Does the pack hold 8.1 V at our plug then, with your board and the lead? Can your cut stay at 2.6 V or more?
3. Neck only for charging, with 10.5 or 10.95 V, and how much current?
4. Can the pack's message carry the charge left, counted, and "enough for a sit"?
