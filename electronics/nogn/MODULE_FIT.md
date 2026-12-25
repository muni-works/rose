# nogn: the module's height, supply and shutdown

2026-12-22. Paper study. **[D]** datasheet or design guide, **[C]** calculated, **[E]** estimate, **[S]** search result. The guide is NVIDIA's DG-10931-001 v1.4.

## Socket height

| Socket | TE part | Gap under the module **[C]** | Height saved | Stock **[S]** |
|---|---|---|---|---|
| 9.2 mm, NVIDIA's reference | 2309413-1 | 6.57 mm **[D]** | 0 | not checked |
| **8.0 mm** | 2309411-1 | 5.37 mm | 1.2 mm | thousands, about $2 |
| 5.2 mm | 2309409-1 | 2.57 mm | 4.0 mm | thousands, about $1.70 |
| 4.0 mm | 2309407-1 | 1.37 mm | 5.2 mm | listed |

**Chosen 2026-12-22, not stock-checked live:**
- **`U1`: TE 2309411-1,** 260 pins, standard type, 8.0 mm (TE's page). skul's mini has room for it, not for 9.2 mm. **Its land isn't confirmed:** TE's customer drawing 2309411, revision 5, still has to be compared. `L1` as drawn, about 7 mm, doesn't fit under the module.
- **`J31`: TE 1-2199230-6,** M.2 key M, 4.2 mm (TE's page). The land was drawn for it, not compared yet.
- **`J701`: TE 2199230-4,** M.2 key E, same family and height (TE's page). The land was made from the key M one, not compared yet.
- TE's pages say "Active" and also "not currently available", and show no stock. A distributor's live stock decides before any order.

- **NVIDIA allows other heights** and says to change the standoffs to match **[D]**. It gives no minimum.
- **Not known:** how far parts stick out under the module. That decides the lowest usable socket.
- **Land pattern: not confirmed for 8.0 mm. Don't place it yet** (audit). TE's drawing for the 9.2 mm part matches our pins, key gap and peg holes, but not the two hold-down pads. TE's are 2.0 x 3.5 mm, 75.5 mm apart, and not level with each other. Ours are 3.5 x 4.6 mm, 67.6 mm apart. The 8.0 mm part could follow either, so keep the space for both free, out to 38.75 mm from the centre.
- **A 9.2 mm socket would not solder down on today's land.** The 5.2 mm part isn't checked either.
- **skul's mini fits the 8.0 mm socket** with 1.0 mm left after worst-case tolerances.

**5.2 mm doesn't work with this board as it is.** 21 front parts under the module are taller than 1.6 mm, about 416 mm²: `L1`, `L3`, thirteen 1210 capacitors, three 1206, `D17`, `U801` and `L851`. Eleven more are 1.1 to 1.6 mm. The back is full of the two M.2 cards and the connectors.

**8.0 mm looks workable.** A flat inductor is 3.37 mm at most **[D]**. With 0.1 mm for the standoff and 0.1 mm for solder, 1.8 mm is left for the module's own underside parts. `L1` has to change. The other front parts fit if those underside parts stay under 1.8 mm.

## A flatter `L1`

| | XAL7070-103, today | XAL7030-682 | XAL7030-472 |
|---|---|---|---|
| Height, maximum | about 7 mm | 3.37 mm **[D]** | 3.37 mm **[D]** |
| Resistance, typical | 17.5 mΩ **[D]** | 45 mΩ **[D]** | 26 mΩ **[D]** |
| Saturation, 30 % drop | 7.5 A **[D]** | 8.7 A **[D]** | 10.1 A **[D]** |
| Copper loss at 5.5 A, cold | 0.5 W | 1.4 W | 0.8 W |
| Needs | today's converter | 300 kHz | about 400 kHz, option D only |

**Use the XAL7030-472 at about 400 kHz with option D.** Peak current is about 8 A **[C]**. The top FET loses about 0.25 W more than at 300 kHz **[E]**.

## kore and Orin on one board: 5 V for every module (Cam and coordinator, 2026-12-23)

**This board carries kore as well as Orin modules.** Every module gets 5 V. That replaces the 12 V decision of 2026-12-22, and the Orin's 40 W mode is given up. Drawn in `nogn.loon`, not placed, not routed, nothing measured.

- **Chain:** `VSYS_OR` → `U5` (LMR51450, 5 A) → `M5_OUT` → `U24` (TPS25983, now behind the converter) → `VMOD` → module.
- **`U5`:** same circuit, coil and capacitors as `U6`. 4.90 to 5.10 V **[C]**.
- **`U24`:** opens at 5.30 to 6.03 V and at about 5.35 to 6.9 A **[C]**. With `U5` shorted `VMOD` peaks near 6.6 V before it opens **[C, U24's typical 2.6 µs]**. kore's own input clamps at 5.74 V.
- **`D21`** is now a 5 V type, 9.5 V at most **[D]**.
- **Dividers changed for 5 V:** `R3`, `R1021`, `R4` (`POWER_EN`), `R950`, `R954`, `R969`. `R962` is fitted, because kore leaves pin 233 open.
- **The lock against wrong modules is gone** (`R1087`, `D60`, `R1083` to `R1085`, `Q70`, `D61`, `TX1`): no module can get more than 5 V now.
- **Telling kore from an Orin:** 10 kΩ, 1 %, from pin 217 to ground on kore. Open means Orin NX, hard ground means a 5 V-only Jetson **[D, preliminary]**. Agreed with kore on 2026-12-23, only to recognise the module, never to choose a voltage. Not read by the audit, not drawn. Until then this board can't tell them apart.
- **No kore gets 5 V from this board until kore has its own cut-off under 6.0 V (kore, 2026-12-23).** `U24` may open as late as 6.03 V, and a fault just under that lasts without a time limit. kore's converters stand 6.0 V at most, its input chip clamps at up to 6.12 V.

**Before any order:**
1. NVIDIA's real Orin NX sheet has to give 5 V. So far only the preliminary one does, 4.75 to 20 V.
2. The limit per socket contact has to be looked up. 20 W are 4 A over 10 contacts, 0.4 A each. 25 W would leave no room.
3. Copper from `U5` to the socket for the highest module current, with room.
4. `POWER_EN` is 3.6 V **[C]** without the leakage of `D50`, a 4.7 V Zener with a soft knee. Its sheet has to say how much that takes off.
5. The heartbeat program needs the new `HB_VMOD` level: 1.92 V at 5 V.

**kore follows this board (2026-12-23).** Its new pin table is `electronics/kore/v0/PINS_NOGN.md` (rose#274), compared with this netlist, with the audit. `R1184` and `R1185`, 1 kΩ, sit in pins 127 and 118, so a wrong program on a module can't fight this board.

**What differed from kore's old table,** made from `74ce4c8`, before the battery part and the lock came out:

| Pins | This board now | kore's table |
|---|---|---|
| 251 to 260 | module supply | the same pins, 5 V |
| 3, 5, 15, 17 | left camera's data | open. kore has it on 4, 6, 16, 18, which are open here |
| 97, 99, 101, 203, 205, 228, 233 | trip test, pack's data out and in, heartbeat counter, latch chip's messages, camera trigger, shutdown request | open |
| 114, 120 | cameras' run lines | open |
| 217 | `MODULE_ID` | open |
| 87 | `ESTOP_TOG`, has to keep moving | `ESTOP_RUN_1V8`, a steady level |
| 118 | reads the camera light | output for the camera's trigger. **Both could drive this pin** |
| 127 | `DOCK_OFF`, reads "48 V missing" | `PWR_HOLD`, an output. **Both could drive this pin** |
| 218 | cameras on | the old camera chip's power-down |
| 126, 128 | open | old signals |
| 213, 215, 236, 238 | same job, other name | |

## Decided: the module runs straight from `VSYS_OR`

**Superseded on 2026-12-23 by "kore and Orin on one board" above. Kept for the reasons.**

The coordinator agreed on 2026-12-22, on conditions. It is a drawing choice until NVIDIA's data sheets confirm the input range, absolute maximum, ripple, rise time and sequence for the Orin NX.

**Orin NX only (coordinator, 2026-12-22).** This board gives the module 9 to 12.6 V. An older NVIDIA sheet and NVIDIA's forum say the Orin Nano takes 5 V only, other sources 5 to 20 V. Its own sheet, DS-11105-001, is on Cam's list. A preliminary copy, v0.1, gives 4.75 to 5.25 V with `MODULE_ID` low and 4.75 to 20 V with it high (kore, table 22). It names no absolute maximum, so "Orin NX only" stays.

**Three things keep a wrong module out. Drawn, not placed, not tested:**

1. **Silkscreen `TX1`:** "ORIN NX ONLY, NO ORIN NANO". It has to be readable with the socket empty and with the module in.
2. **Assembly step, before the module goes in:** read its label. It has to say Orin NX. Then power on before the head is closed: `D61` has to stay dark. **The fan and sensor plug must be connected for that,** otherwise the head stays off because the open sensor reads as hot. On the pack alone, off the neck, a minute at most, nothing touching the board.
3. **Lock without software:** `MODULE_ID`, pin 217, is open on modules for 5 to 20 V and tied to ground on 5 V ones (DS-10712-001 v0.4, tables 21 and 26, preliminary) **[D]**. `D60` then holds `U24`'s enable at 0.75 V or less **[C]**, it needs 1.18 V **[D]**. The 9 to 12.6 V never reach the module.
   - **Not signed by the audit** until somebody measures a real 5 V module or NVIDIA says it.
   - **ASSUMED: tied with 47 kΩ or less.** The sheet doesn't say how strongly. From about 100 kΩ on the lock is no longer certain.
   - **An open contact at pin 217 looks like an NX.** An open `D60` isn't noticed either. A shorted `U24` passes the voltage on in spite of the lock.
   - The board's 3.3 and 1.8 V are still there with a wrong module in, as on any start before the module runs.
- **What the user sees:** `D61`, red, beside the text on the board. It can only be seen with the board out or the shell open. nerv shows "head doesn't start". The heartbeat chip still talks and says "module supply not good" (state, bit 4), so nerv can add the reason: "module has no power, wrong module or fault". Asked.

- **It removes** `U5`, `L2`, `C35`, `C36`, `C37` and about 1.4 W at 34 W. **It drops** 5 V-only modules, including the RK1.
- The module accepts 5 to 20 V, and its 40 W mode needs at least 8 V **[D, design guide]**.

### Keeping a 12 V fault away from the module

In order: a clamp diode on `V12`, a fast switch, a small choke, then capacitors and a second clamp at the module.

- **Switch: TI TPS25983.** 26 V in, 30 V absolute maximum, 18 A, 4.5 mΩ at most, adjustable over-voltage cut-off **[D]**. It only blocks reverse current with an extra FET, which we leave out, because NVIDIA doesn't want it blocked.
- **`U800`'s family is too slow:** 8.5 to 14 µs **[D]**. The TPS25983 takes 2.6 µs typical. **TI gives no maximum.**
- **Choke:** 3.3 µH, about 12 A saturation, such as Coilcraft XAL7030-332 (3.37 mm at most).
- **At the module:** 44 µF of ceramics and a 100 µF, 25 V polymer capacitor.
- **Second clamp: TI TVS1400,** 19.3 V at most at 35 A and 125 °C **[D]**. Its standoff is 14 V, so the rail must stay below that.
- **Main clamp:** a 3 kW diode, 16 V type. Its figures are the usual limits for that type, with the breakdown voltage raised about 10 % for heat **[E]**. They aren't from a maker's sheet yet.

**The choke and capacitors are sized for a switch three times slower than typical,** because TI gives no maximum. The target is 18 V. Highest voltage at the module **[C]**: 36 to 60 V in, `L1` saturating, choke and capacitors 20 % low, switch set to trip at 15.6 V at most:

| Choke, extra capacitor | Typical, 2.6 µs | Three times, 7.8 µs | Second clamp at 7.8 µs |
|---|---|---|---|
| 2.2 µH, none | 15.4 V | 20.3 V | 67 A, too much |
| 2.2 µH, 100 µF | 13.5 V | 17.9 V | 29 A, 1.5 mJ |
| **3.3 µH, 100 µF** | **13.4 V** | **16.4 V** | **4 A, 0.1 mJ** |
| 4.7 µH, 100 µF | 13.3 V | 15.6 V | none |

- **The clamp survives with room to spare.** TI tests it with 5,000 pulses of 35 A at 125 °C **[D]**.
- **Still to do:** a rerun by multisim, the switch's soft start into 144 µF, and stability of the choke with the module's constant-power load. The polymer capacitor's resistance should damp it. The bench test confirms the result.
- **The rail itself peaks at 25.7 V,** because `L1` saturates and its current reaches about 140 A. The main clamp takes up to 72 A and about 11 mJ. With eight 10 µF capacitors instead of twelve, the rail reaches 26.6 V.

**Parts on that rail against 25.7 V:**

| Part | Absolute maximum | Result |
|---|---|---|
| `U6`, `U7`, `U814`, `U706` today | below the peak | fail: replace as already agreed |
| LM61495, planned for `U6` and `U7` | rated for 36 V in | passes |
| `U19`, and the TPS259474 now drawn for `U814` | 28 V **[D]** | fine at 21.5 V, the clamps' worst case since 2026-12-22 |
| TPS26600, for both | 62 V **[D]** | passes |
| TPS70930, planned for `U706` | 30 V in | passes |
| TPS25983 | 30 V **[D]** | passes |
| Capacitors rated 25 V, including `C851`, `C794` and `C821` | 25 V | fail: 35 V or more |

**TPS26600 instead of the 28 V eFuses:** 4.2 to 60 V, blocks reverse current by itself, limit 2.11 to 2.35 A at its highest setting **[D]**. hart's charger takes 1.8 A. The cost is heat: 150 mΩ typical and 250 mΩ at most, so 0.5 to 0.8 W while charging. It needs a new footprint.

### Lowest voltage at the module

Whole-head load, steady voltage after a step **[C]**. The resistance covers the cells, the pack's board, the lead and ours:

| Pack at rest | 40 W mode, 150 mΩ | 200 mΩ | 300 mΩ |
|---|---|---|---|
| 9.0 V | **7.9 V** | **7.4 V** | **6.2 V** |
| 9.6 V | 8.6 V | 8.2 V | **7.2 V** |
| 10.2 V | 9.3 V | 8.9 V | 8.0 V |
| 10.8 V | 9.9 V | 9.6 V | 8.8 V |

- **An empty, cold, aged pack can't run 40 W.** Bold values are under the 8 V limit. hart's figures for the whole P28A pack: 117 mΩ new, 162 mΩ aged and warm, about 390 mΩ aged at 0 °C in the first minutes. The aged figures are a guess.
- **40 W only above 10.8 V at rest, and only as a short burst** (coordinator).

**34 W on the same pack:**

| Pack at rest 9.0 V | 150 mΩ | 200 mΩ | 300 mΩ |
|---|---|---|---|
| 34 W mode | 8.0 V, 6.3 A | 7.7 V, 6.6 A | **6.7 V, 7.6 A** |
| 15 W mode | 8.5 V, 3.5 A | 8.3 V, 3.6 A | 7.9 V, 3.8 A |

- **At 300 mΩ the head reboots in a loop.** `U23` switches off at 7.15 V and the pack recovers to 9 V. Since 2026-12-22 it needs 10.3 V to start again, so that case no longer repeats. The latch chip also blocks it.
- **The current also exceeds the pack's 5 A** (hart's notes) in every 34 W case above.

### Can a cold, aged pack start the head?

**Yes, once it rests above the start level, 9.9 to 10.7 V [C].** The danger is a drop back under the switch-off level in the first milliseconds. The worst inrush is `U6` and `U7` charging 126 and 138 µF in 2.2 ms, then `U8`; `U24` adds 70 mA. All capacitors 20 % high, 80 % efficiency, 0.5 A already on +5 V, 1.7 ms ramp:

| Pack resistance | Sag, peak about 1 A | Hard case, 1.2 ms ramp |
|---|---|---|
| 270 mΩ, 0 °C (hart) | 0.3 V | 0.4 V |
| 390 mΩ, 0 °C, first minutes (older figure) | 0.4 V | 0.5 V |
| 570 mΩ, −20 °C (hart) | 0.6 V | 0.8 V |

The sag comes from +5 V rising, and the same +5 V lowers the switch-off level by 0.54 V per volt, so the level falls faster than the pack does. The distance never gets smaller than at the start: 0.5 V typical, 0.3 V in the hard case. Not covered: the module's own load after about 27 ms, when the level is 7.15 V, and a pack whose voltage sinks over seconds. Bench row 41.

### When the pack runs low

**The rule, for each cell, from the pack's HDQ frame:** start the clean shutdown when

`cell voltage < 3.085 V + (5.25 A − pack current) × resistance`

- 3.085 V is hart's cut (2.985 V in any cell for 1 s) plus 0.1 V per cell in reserve. 5.25 A is a 47 W step, the worst case for the mini (skul). That is just over the pack's 5 A continuous, so the head must not stay there on the pack. If the current is already higher, the second part is zero. **Without the 20 W mode read back, or above 5.25 A: 7.8 A instead of 5.25 A** (hart, 2026-12-22, `HEAD_POWER.md`). The condition has to hold for three frames in a row, about 0.3 s.
- **Resistance** is the highest of: the pack's own measurement, the aged-cell figure for the reported temperature (45 mΩ at 23 °C, 90 mΩ at 0 °C, 190 mΩ at −20 °C), and below 5 °C a third more, because the first minutes are worse. So a reading that is too low can't bring the limit under the aged-cell case.
- **Anything missing, invalid or not measured enough: 98 mΩ.** That is 3.6 V per cell at rest, **10.8 V for the pack**. Below 5 °C the cold figure applies if it's higher.
- Valid means: checksum right, reading 10 to 249 mΩ, temperature present, **first byte 0xA7, 0xA8, 0xA9 or 0xAA, and at least 8 measurements** (coordinator). `0xAA` is hart's newest and also valid (rose#179, on main since 2026-12-22): as 0xA9, with a count in bits 4 to 7 of byte 26, so mask those bits when reading the state. 0xA9 has 30 bytes: byte 26 bit 3 "can take over the head now" (says nothing about the charge), byte 28 coldest cell, byte 29 checksum, the rest as before (rose#165, merged as `a71a9e6c`). 0xA8 has 29 bytes; 0xA7 has no state and no count of shorts. Neither is tested on a real pack yet. 0xA6 is older: use it for everything except resistance. Any other first byte is no valid frame. The count goes back to 0 when the pack restarts or its cells change by 10 °C (hart).
- **Load step for measuring,** at start-up, neck and body off, not while charging: 1 s steady, 15 to 20 W more for 2 s, 2 s pause, four times, about 17 s. Each step gives two readings, one up and one down. The current has to stay within 0.3 A while it holds. Fewer than 8 readings: repeat, or stay on the table.
- hart's cut at 2.985 V stays the last line and doesn't depend on any of this.

What it gives **[C]**, from `tools/low_battery_model.rs` (over 25 cases). The charge left uses a typical discharge curve, a guess:

| Pack | Stops at, per cell at rest | Charge left |
|---|---|---|
| Aged, warm | 3.32 V (10.0 V pack) | about 12 % |
| One weak cell, 90 mΩ, warm | 3.56 V | about 31 % |
| Nothing known | 3.60 V (10.8 V pack), or a little lower if the pack is better than assumed | 25 to 37 % |
| Aged, 0 °C, first minutes | 3.71 V | about 51 % |
| Aged, −10 °C | 4.07 V | about 87 % |

Each run ends with a 47 W step, 80 s at 30 W and a second step. The lowest cell stays at 3.02 V or more. That's with the 20 W mode read back; without it see `HEAD_POWER.md`.

**It fails in two cases:** a weak pack that reports a low resistance with a high count, and temperature and resistance both reading wrong at 0 °C. Then the pack cuts off without a clean shutdown, and the head reports "stopped without a clean shutdown" at the next start. The software marks a clean shutdown on disk as its last step; no mark means it wasn't clean. hart agrees to the rule (2026-12-22).

**"Dead cell, replace the pack":** stop code 7 in the frame, `0x87` while active, and fault bit 13. Permanent; the button doesn't clear it. The head shows it and doesn't try to charge.

**"The pack can't switch its output off any more, remove and replace the pack":** stop code 12, `0x8C` while active, with fault bit 13 (hart, 2026-12-22, rose#199, draft, simulation only). The discharge FET is shorted and only the fuse protects. The pack looks for it at every start and after every stop, and reports it too if more than 0.1 A flows with both FETs off.
- **On the pack alone: shut down at once,** cleanly, message first.
- **On 48 V:** the pack carries nothing then, so finish in order: end walking, sit, then shut down. A sudden shutdown would drop a standing robot. hart agrees. **If the 48 V goes meanwhile: shut down at once.** The current then runs through the charge FET's body diode, about 3 W at 4.7 A.
- **Then the pack has to come out.** It can't disconnect the head any more, so the head's rest current keeps emptying it, below its lowest voltage too. The message says so.
- No charging: 0x80 blocks that already.

**"The pack's protection chip is dead, remove and replace the pack":** stop code 13, `0x8D` while active, with fault bit 13 (hart, 2026-12-22, rose#206). The pack's processor has opened the FETs itself, so on the pack alone the head has no power.
- **On 48 V:** the same message as for code 12. Nothing urgent and no shutdown. It counts as "no pack", so no walking.
- **No frames at all is the same: no working pack, no charging.** `U36` already stops charging without fresh data.
- The pack's button gives it one more try. If it comes back, code 13 stays in the frame for 10 minutes without `0x80`.
- **Take it out soon:** it can't switch itself off and is empty after about 5 days (hart).

**Codes 8 (short on the output) and 9 (overcurrent)** stay in the frame for 10 minutes after the restart, without bit 0x80 (hart, draft rose#131). The head shows and logs them in plain words: "the pack switched off because of a short circuit", "the pack switched off because of too much current". A start without precharge usually shows up as 8. **A code the software doesn't know is logged as a number and the rest of the frame is used:** only the first byte, the length and the checksum decide whether a frame is valid.

**Restart: 0.3 V above whatever limit applied.** The latch can't calculate that, so it has a fixed 10.3 V, 0.3 V above the lowest limit. The software checks the rest at start, before neck and body are enabled: under its own limit plus 0.3 V it reports and shuts down cleanly, and the latch then stays off until a supply returns. So it can't flip on and off.

**Modes allowed on the pack alone [C],** within hart's 5 A:

| Mode | P28A, aged, warm | P28A, aged, cold |
|---|---|---|
| 34 and 40 W | pro only, with its own cell | pro only, with its own cell |
| 25 W, not used on the mini | from 9.1 V at rest | from 10.2 V |
| 15 W | from 9.0 V | from 9.5 V |

These limits come from the 8 V rail and 5 A alone. The shutdown rule above is stricter and wins.

- **Below 10 °C at the cells: 15 W only,** until hart has measured their cold resistance.
- skul finds 25 W too hot for the mini in a 35 °C room, so that row is about the pack only.
- If 48 V disappears during a 40 W burst, the pack carries about 6 A until the module drops back. hart's trip is 10 A for 1 s.

**Plan:**

1. **The mode follows the pack before the load does.** Software knows the pack's resting voltage and measures its resistance. It allows a mode only if the rail would stay above 8.0 V and the current within hart's limit. At 300 mΩ, 34 W would need 9.9 V at rest for the voltage alone.
2. **A comparator on the rail, at about 8.6 V,** interrupts the module, which drops to 15 W at once. It catches what the estimate misses. The design guide shows no hardware throttle pin, so this last step is software.
3. **No restart loop:** after a low-voltage switch-off the head must need a clearly higher voltage to start again: 0.3 V above the limit, see "When the pack runs low", or 48 V. `U23` now starts at 10.3 V and stops at 7.15 V, and the latch chip holds the rule.

### Heat without `U5`

No plate, moving air on both sides (20 W/m²K), 35 °C room, air 10 °C warmer inside **[E]**. `Q1` is the hottest part:

| Mode | `Q1` rise | `Q1` |
|---|---|---|
| 15 W | 45 °C | 90 °C |
| 34 W | 70 °C | 115 °C |
| 40 W, if held | 81 °C | **126 °C** |

40 W is only for short bursts. `U6` and `U7` still use today's losses. The LM61495's losses, the switch and the choke aren't in yet, so this table isn't final.

**Still on 5 V:** `U8` (the board's 3.3 V), the microphones, both speaker amplifiers, the fan and the CAN transceiver.

### Is a socket below 8.0 mm possible now?

No. 18 parts under the module are still over 1.6 mm, including `L1` and `L3`. The next height down in the table above is 5.2 mm.

## Moving `J12` and `J800`

**Battery and charge leads are soldered to the board (coordinator, 2026-12-22).** Drawn as `J14`, 6 × 20 AWG and 2 × 24 AWG, in place of `J12` and `J13`. The conditions:

- a strain relief that holds without any load on the solder joint, and wires supported close to it so they don't flex there
- plus and minus unmistakable, on the board and by wire colour
- the loose pack plug keyed, so it can't go in backwards. Its board half has no live bare contacts when the pack is unplugged
- "plugged in" is made in the loose plug, by a contact to ground

**Way out on the mini (skul, checked against the shell):**

- One row of holes at y 6 to 28, 22 mm. At y 0 to 6 the shell is too low.
- **skul's route was the module side, over the top edge. That doesn't fit:** the socket's body and arms reach x 82.5 there once the module has moved. **Proposed instead: soldered flat on the back.** That corner is empty. Nothing bends at the joint, the wires take about 1.6 mm of the 3.4 mm, and the only bend is outside the edge, towards the clip. skul agrees (2026-12-22): it fits the mini, and the clip holds all eight wires.
- **Loose plug, hart's proposal, not final:** 2 × 4. Top: plus, minus, data, charge ground. Bottom: plus, minus, plugged in, charge. The pack has the shrouded half. If charge touches "plugged in", the pack's own ground on that contact makes it a short, and `U19` and `F1` cut the charging. If that ground is open too, the contact reads "not plugged in" and charging stops; `R915` and `D31` hold off the voltage.
- **Board screw `H4` moves to x 81.5, y 47.5** (skul agrees). At y 52.5 its head would hit the module's standoff.
- **Module, socket and standoffs move 0.5 mm towards y 56, and `H2` from y 3.5 to y 3.0** (skul, 2026-12-22; 1 mm would be too tight on the mini). `H4` to the standoff is then 5.98 mm centre to centre, against 5.9 mm for the two copper rings. `H2` needs a smaller ring, 5.4 mm instead of 6.4: the usual one would reach 0.2 mm past the board's edge.
- **48 V at the lower edge:** the coil's joints get a coating, and skul puts a plastic sheet under it.
- At most 5 mm above the edge (1.0 mm to the shell). With 20 AWG, 1.27 mm thick, that leaves an inside radius of up to 3.7 mm, about 3 times the wire. 18 AWG at 1.5 mm inside would be once its thickness. Usual harness practice is 10 times, so no wire gets there: they are bent once, clipped, and never moved again.
- **Clip** on the spine's top edge, 6 mm behind the board, at y 6 to 26. skul adds it. No second row of holes.
- **120 mm per wire** to the loose plug, at z 92.
- Not checked on the pro.

**Service steps:** 1. switch the pack off and unplug it at the loose plug. 2. Unplug the neck. 3. Only then touch the board. Swapping the board needs a soldering iron.

**Replaced by a new plan:** small latching Molex Pico-Lock plugs on the board, with short leads to sturdy plugs elsewhere in the head. The board plugs are opened only to replace the board. The comparison below is kept for its reasons.

| Board plug | Contacts | Goes to |
|---|---|---|
| Neck power, 2.00 mm, 8-way, **rating unconfirmed** | in order: 48 V, 48 V, empty, empty, empty, GND, GND, SEAT2 | 12-way Micro-Fit, 43020-1201 preferred |
| Neck signals, 1.50 mm, 12-way or smaller | CANH, CANL, `CHUK_EN`, ESTOP, SEAT1, T1_P, T1_N | the same Micro-Fit |
| Battery, 2.00 mm, 10-way | 4 × VBAT, 4 × GND, HDQ, "plugged in" | pack plug, hart is choosing (Molex Ultra-Fit is the candidate) |
| Charge, 2.00 mm, 4-way | 3 × charge, 1 × GND | the same pack plug |

- **Place of the neck plug on the mini (skul, from the drawing, not built):** upright beside the yaw motor on the −y side, 19.5 × 10 mm, mated pair 35 mm long at z 57 to 92. The head's half is held on the spine, gryp's half is pushed on from below. 1.3 mm is spare in thickness and 1.0 mm in width. Molex's drawing has to show how far the latch sticks out.
- **One place works for both heads (skul): the neck wires leave over the y 56 edge at x 69 to 78.** On the mini the battery leads leave over the top end, x 85, at y 0 to 28; the pro's aren't fixed. hart ends the pack box 5 mm earlier, so 67 mm² is free there (skul). Ordinary wire needs about 95 mm², so **the mini needs thin-wall wire**, see the next point. gryp modelled the path under the yaw motor and out through the neck hole with a 20 mm bend: it fits, not tested.
- **12 wires, one for each contact of the neck plug.** An earlier count of 17 had three wires each way for power and three extra grounds, which would need splices. Two wires each way are enough: 1.5 A each, 3 A if one fails, against 5 A for the Micro-Fit. The board plug's hot rating is still open.
- **Neck wire: SAE AS22759/32, 5 × 20 AWG (48 V, GND, SEAT2) and 7 × 24 AWG.** Diameters 1.27 ± 0.05 and 0.94 ± 0.05 mm (maker's sheet). At the largest size that needs about 27 mm² on skul's basis [C].
  - **22 AWG of this type is too thin for the board plug:** it is 1.09 mm, and the 2.00 mm Pico-Lock contact 205342 takes 1.20 to 1.50 mm insulation. 20 AWG is inside that range, but Molex's hand-tool sheet recommends 1.40 to 1.50 mm for the best crimps. So a crimp pull test comes first. A 1.5 mm wire would also fit.
  - The 1.50 mm contact 504052-0098 takes 24 to 28 AWG and 0.8 to 1.1 mm. The Micro-Fit contact 43030-0001 takes 20 to 24 AWG and up to 1.85 mm. Both from sellers' listings.
  - **Heat [C]:** 3 A shared by two wires each way gives about 4 °C in the bundle. All 3 A in one wire each way gives about 8 °C. Still air assumed; the wire is rated 150 °C. The contacts' hot rating is still open.
- **The fan is fixed in the shell on both heads,** so it needs a small plug that can be reached while the shell goes on. Its speed wire may see at most 6 V and 5 mA (Sunon's general catalogue); ours is pulled up to 1.8 V.
- **SEAT2 runs through the power plug to `R839`, 10 kΩ to GND.** nerv's hardware accepts 1.50 to 1.90 V, and 10 kΩ gives 1.65 V. A loose plug or broken wire reads 3.3 V and a short to GND reads 0 V. Either one switches off ports 5 and 6 without firmware. Agreed with nerv; calculated, not bench tested.
- **"48 V good" in the heartbeat: 1 = good, 0 = gone.** nerv also treats 100 ms without a valid heartbeat as gone. On this board, module pin 127 is the other way round: low = good, high = gone.
- **nerv's port 5:** 51.6 V steady; design for 60 V. Short peak not calculated: assume up to 100 V for a few µs. See the next section.
- **Charging: wake, then ask, with retries.** A sleeping pack wakes only on a rising edge on its charge contact, after that line was under 0.5 V for about 0.5 s (hart). So it can't reply first, and holding the voltage on doesn't wake it a second time:
  **Data line:** if the pack's GND contact opens, the head's ground rises by up to the pack voltage. `R929`, 1 kΩ, and `D33` keep that current, about 13 mA, away from the module. hart adds 1 kΩ in the pack too.
  **Contact getting worse (hart, provisional):** each load step gives the resistance of the whole path. Minus the three cells, about 27 mΩ should be left. Kept per pack; at +10 mΩ warn and lower the load, at +20 mΩ stop using the pack, and an upper limit for the first reading. **No measuring chip needed [C]:** the pack sends its cell voltages and current, and the latch chip already measures VBAT at the board and can send it on its serial line. The difference is everything between cells and board, contacts included. `tools/contact_model.rs`, with the converter at TI's limit of ±2 counts: one start is good to 2 mΩ typically but up to 11 mΩ at worst, the mean of 8 starts to 0.8 and 4.4 mΩ. So warn and stop on the mean of 8 starts, and use one start only for a jump of more than 30 mΩ. What counts is the change since the pack was new, because hart's fuse and FETs, about 10 mΩ, are in the result too. Leave out starts with the charger connected, and compare only after the current has been steady for 0.5 s; the first second after a start doesn't count until hart's #132 is merged. Copper and FETs add about 1 mΩ per 9 °C; the software corrects that with the pack's temperature. A measuring chip would have the same error there.
  **The pro's pack is limited to 5 A too** (hart), so its 34 W mode can't run on a low pack.
  **Link (agreed with hart 2026-12-22):** serial, 9600 baud, 8N1, idle high, one way from pack to head. One 29-byte frame every 100 ms, the first within 1 s of a wake: state in byte 26, count of shorts in byte 27, checksum in byte 28. "Reply" below means a valid frame. **The head sends one thing only, "battery swap":** `0x5C`, `0x01` (or `0x00` to cancel), counter, CRC-8 over the first three, 5 to 30 ms after the end of a valid frame, repeated until the pack's state bit 2 is set. Sent through `D48` from the module's `UART0_TXD`. Two matching ones within 1 s count (hart). Sequence: [SWAP.md](SWAP.md).
  **The pack looks for a head on this line (hart, not drawn yet):** it pulls the line down through 47 kΩ for under 1 ms, at least 5 ms from a frame. The line then drops to about 1.9 V, 1.85 V at worst. `Q790` stays off until the line is near 1.3 V, so the module sees no start bit **[C]**.
  **Capacitance a pack sees when plugged in:** 67 µF nominal. 23 µF at the lowest (12.6 V, tolerance, temperature, estimate), 81 µF at the highest (nominal plus 20 %, empty).
  1. The 10-way's "plugged in" contact is low (tied to GND in the lead, pulled up on the board). Then the wake current is allowed: 1 kΩ from the 12 to 20 V charge supply, 20 mA at most. 5 V isn't enough through 1 kΩ, so there is no charging from 5 V.
  2. **Any valid frame means the pack is awake. Full charge after three good ones in a row that ask for it (state bit 0).** An empty pack goes dark after 10 s otherwise.
  3. No valid frame within 2 s: off. Valid frames without bit 0: keep listening, no new try. Off means a 10 kΩ bleed empties the line, 0.8 to 1.0 s with the pack's 21.6 µF (hart). 0.6 s after it is under 0.5 V the next try starts, so 1.5 s of pause in all.
  4. **Three tries without a reply: stop and report** "pack doesn't answer". Unplugging or cycling the source starts again. A pack under 2.0 V per cell refuses charge, so then the message is "replace the pack".
  5. Replies stop during charging: off at once, then the same tries. The 10-way pulled: off, nothing.

  The wake current is therefore limited in time and can't run on for good. Replies have to stay fresh the whole time it charges.

  **The contact:** an open contact reads as missing, and the charge switch stays off while the board's logic has no supply or is in reset. The pull-up is 100 kΩ or more with a series resistor and a clamp, so pack voltage on the contact can't lift the supply.

  `tools/charge_model.rs` tests this with empty, sleeping and missing packs. Only the rule above charges in all four cases. Battery voltage first, reply first and holding the wake current all fail. The pack's behaviour is hart's own description, not a measurement.

  **Drawn, pin check still to come.** `U34`, the same toggle detector as ESTOP's, is on only while the 10-way is in and the module toggles pin 130 at least every 20 ms. That alone gives the wake current through `R914`. With pin 228 high as well, `U35` turns on the full charge. Pulling the 10-way clears `U34` at once. Module off, hung or in reset: no charging, within 0.1 s. The software counts the tries and the voltage; the hardware only makes sure that nothing charges by accident.

  **Charging stays off for now:** the two links `R847` (full) and `R913` (wake) aren't fitted until hart's firmware has been tested on a real pack. Charging from USB-C with the module off is no longer possible, because nothing would check the pack.
- **With only the 4-way in,** the board must not charge. Its charge contact can be live if a FET in the pack has shorted, so the charge switch has to block reverse current. With only the 10-way in, the loose end carries pack voltage behind a 10 A fuse and needs a covered housing.
- Not settled: Molex's hot ratings at 4, 8 and 10 circuits, the fit in the head, and the Micro-Fit's mated length.

skul's two round battery legs run along both long edges of the back. Tall parts there have to stay between y 4.9 and 51.1 mm. Both connectors break that where they are now.

- **Module side:** no room. The module leaves about 7.5 mm at each end, and `J800` is about 14 mm deep.
- **Turned onto a short edge, on the back: possible.** `J800` takes about 23 mm and `J12` 16.5 mm, 39.5 of the 46 mm free. It has to be the bottom end, because the battery box limits the top end to 6.4 mm.

| Bottom end | Parts in the way | For | Against |
|---|---|---|---|
| Right, x 71 to 85 | 9: `J20`, `J701`, `U30`, `Y30`, `Y810` and four resistors | fewest moves | 48 V has to cross the board, and the temperature sensor lands at the converters' end |
| Left, x 0 to 14 | 20, including both USB-C and SSD connectors | next to the converters, and the sensor is far from them | needs the SSD moved, and it takes the space for the pro's cooling plate |

Counts are by pad outline on the back only. Neither has been placed yet.

## The spike on the 48 V input

Assumed: 100 V at the plug for a few µs, on top of 51.6 V. nerv will send the real height and duration. Simulated here with an ideal 100 V source and 0.3 µH of lead, worst-case clamp voltages; nothing measured.

| At the switch input | 3 µs | 6 µs | 10 µs |
|---|---|---|---|
| Before: SMAJ51A, 0.1 µF | 124 V | 124 V | 124 V |
| Larger clamp only, SMCJ51A | 100 V | 100 V | 100 V |
| Two SMCJ54A, 10 µH that saturates at 15 A | 72 V | 81 V | 92 V |
| The same with one of the two open | 77 V | 86 V | 97 V |

**97 V is too close to the 100 V limit, so the parts are larger now (coordinator: this board has to survive without nerv's clamp).**

**Drawn: two 5.0SMDJ54A, 5 kW in the same SMC size, and Coilcraft XAL1010-153MED, 15 µH.** At 100 V and 10 µs, with one clamp open **[C]**:

| | At the switch |
|---|---|
| Coil 20 % low, 25 °C | 82 V |
| Coil 20 % low, clamp 75 °C hotter | 84 V |
| The same, and the coil saturates 20 % early | **87 V** |

- From sellers' listings **[S]**, not from the makers' sheets: the clamp's 87.1 V at 57.5 A ([Digi-Key](https://www.digikey.co.uk/en/products/detail/littelfuse-inc/5-0SMDJ54A/2024340)), the coil's 15.5 A saturation ([Farnell](https://uk.farnell.com/coilcraft/xal1010-153med/inductor-15uh-13-8a-20-9mhz-reel/dp/2298060)).
- The coil is about 10 × 11 × 10 mm, so it can't sit under the module. **Its place comes before anything else in the placement (coordinator): the lower end, x 0, module side, with the module about 3.5 mm nearer x 85** (skul, from the drawings). There are 10 mm of height there on both heads, 14 mm on the mini between y 8 and 48. The coil is up to 10 mm tall, so the pro has no spare height yet. Heatsink and fan have to move with the module; skul hasn't checked that. On the back the mini has 3.4 mm at most. A flatter Bourns SRP1265A-150M (13.5 × 12.5 × 6.2 mm, 12.5 A, sellers' listings) gives 85 to 89 V in the same simulation.
- **Coming back after a trip:** nerv drops `CHUK_EN` and raises it again, twice at most. It has to stay low for 100 ms or more: `U32`'s timer needs up to 35 ms to empty.
- **`R912`, 4.7 Ω across the coil, is needed.** Without it a 15 to 76 W load step at 37 V rings up to 6.3 A and trips the switch. With it: 3.1 A, against 3.6 A for the breaker.
- With the switch on, `VWIDE`'s capacitors hold the voltage down, so the controller's gate pin stays at 74 V or less (limit 100 V).

**A spike like that also trips the switch, for good.** About 10 V of fast rise at the plug, or more than 0.26 V/µs for longer, charges `VWIDE` hard enough to pass 3.6 A. The head then runs on its pack until nerv drops `CHUK_EN` and raises it again. Without a pack it goes off.

**The old eFuse `U800` (TPS26631) is replaced.** It is rated 67 V, or 75 V for 10 ms at 25 °C only. No option above keeps it under 67 V at 6 µs.

**Drawn, pin check still to come: LM5069-1 controller `U32` with an external 100 V FET, `Q44`.** It works from 9 to 80 V and is rated 100 V absolute maximum (TI). It still needs the SMC clamp and about 10 µH. **No large capacitors in front of the switch:** the coil and the clamps alone are enough, see the table **[C]**. Another 4 µF would only save 4 to 7 V, and would push about 1,000 A through the FET in a short on the board. Only 0.1 µF stays there.

Agreed by the coordinator. The coil and clamp sizes stay open until nerv sends the real spike; reserve area for the larger set.

### What the new switch loses, and what replaces it

| Function of `U800` today | LM5069-1 |
|---|---|
| Reverse polarity and reverse current | **nothing lost:** `U800` only blocks them with an extra FET, and none is fitted. `D808` conducts if the plug is reversed (it was drawn backwards until 2026-12-22). The keyed plug is the protection |
| Overheating shutdown | **lost.** Replaced by the power limit, the fault timer and a FET that survives a short |
| Restart after a fault | latches off instead |
| `CHUK_EN` turns it off, open wire = off | needs two small FETs on the under-voltage pin |
| Slow start by voltage slope | start-up at limited power, about 3 ms, 7 ms slowest **[C]** |
| Over- and under-voltage cut | same, by resistors |
| Fault and current outputs | lost. The fault output isn't connected to the module today and the current output is a test point |
| Power-good | kept, and it must now also hold the 12 V converter off. That starts at about 10 V, so otherwise it would load the switch during start-up |

**Reset after a fault:** the LM5069-1 stays off until its under-voltage pin is pulled low or its supply goes away. So a 48 V cycle, re-seating the head (`CHUK_EN`) or a permitted latch restart clears it. The latch must not pulse that pin at any other time. With the pack in, the head keeps running on the pack and 48 V stays off.

### Current limit

**22 mΩ, so 2.2 to 2.8 A.** The 1.5 A limit of the old switch is too low now that a fault latches off: 63 W at 40 V already needs 1.6 A, and 76 W at 37 V needs 2.1 A. nerv's port trips slowly from 3.45 A, above this.

Load steps of the 12 V converter, 15 W to 76 W at 37 to 50 V **[C]**: the current rings up to 3.1 A, but stays over 2.2 A for 0.04 ms at most. The fault timer needs at least 0.31 ms, and the fast breaker acts at 3.6 A or more. That leaves 14 % to the breaker in the worst case, so it needs a bench test.

### A short at 60 V, FET hot

A capacitor on the gate (10 nF in these figures; 4.7 nF since `Q78` is drawn: about twice the current in half the time) limits start-up to 17 to 37 mA over 27 to 60 ms. The fault timer (10 nF) runs 0.31 to 0.82 ms.

TI gives the power limit only at 25 mV across the sense resistor: ±6 mV. I set 8 mV and take the whole ±6 mV as error.

| | Low end | High end |
|---|---|---|
| Power limit | 5.5 W | 38 W |
| Start-up at 60 V | 91 mA allowed, 37 mA at most needed: the limit is never touched | the same |
| Short, CSD19532Q5B at 90 / 100 / 110 °C | easier | 1.9 × / 1.6 × / 1.3 × |

TI asks for at least 1.3 ×. FET limits are read off the chart by eye and rounded down. PSMN4R8-100YSE stays the preferred part if its chart is better.

**Turn-off with the gate capacitor fitted:** TI's circuit (LM5069 figure 27) feeds the capacitor through a diode and empties it to ground through a small PNP transistor with a 1 kΩ base resistor. So it isn't on the turn-off path. Worst case about 3.3 µs: 1.2 µs to react, 1.6 µs to empty the FET's gate at TI's lowest 45 mA, and about 0.5 µs for the transistor's base current **[E]**. Connected directly, the capacitor would add about 1.8 µs. The diode, transistor and capacitor need 100 V ratings.

**Without large capacitors at the input** it still starts cleanly **[C]**: a hard plug-in at 60 V with 2 m of cable (2 µH, a guess) peaks at 69 V at the switch, or 72 V with one clamp open. A 15 to 76 W step at 38 V dips to 36.0 V behind it. The under-voltage cut therefore has to sit below 35 V.

**Clamp: two 5.0SMDJ54A in parallel,** each with its cathode (band, pad 1) on 48 V, drawn with a one-way symbol. The 51 V type would sit just under the port's steady 51.6 V. Each can take the spike alone, so one that fails open costs nothing. If only one fits, the build test must check it, and an open clamp later stays unnoticed.

### Where the FET goes

**At least 12 mm from `Q1`'s edge, better 15 mm.** The heat model with `Q1` at 126 °C (40 W, no plate) gives 94 °C at worst at 12 mm and 88 °C at 15 mm; at 10 mm it is 103 °C. The FET itself adds almost nothing. It gets a temperature test point beside it.

### Reversed supply

The keyed plug is the only protection. No series FET is added, to save area and heat. **Bench rule: power the board only through the keyed lead, never with loose wires on a bench supply.** Reversed, the clamp diode conducts and has to carry whatever the supply gives.

Still to do before it is drawn:

- a second reading of the FET chart
- damping for the coil and capacitor against the 12 V converter, and what they do when the port switches on
- board area for the coil, clamp, capacitors and FET

## Two faults in the power control

1. **`SHUTDOWN_REQ*` (pin 233) isn't connected.** The board must drop `POWER_EN` as soon as the module pulls it low **[D]**. The module uses it for software shutdown and for overheating. Today the board would ignore both.
2. **`SYS_RESET*` (pin 239) isn't connected.** NVIDIA wants the board's own supplies off until it releases, and off again within 1.5 ms (3.3 V) or 4 ms (1.8 V) when it goes low **[D]**. Ours stay on, so they can feed current back into an unpowered module.

`POWER_EN` must also wait until the module's supply is stable **[D]**. Today it rises together with it.

**Simply tying `SHUTDOWN_REQ*` to `POWER_EN` would make a restart loop.** The module holds the request in a latch that clears when `POWER_EN` goes low **[D]**. Our wake signal stays high while there is power, so the module would start again at once, even after overheating.

**Plan, not in the netlist yet:**

- One latch on the board holds the module and the converters off. `SHUTDOWN_REQ*` sets it, and so does level 2 of the temperature cut.
- **It ignores the request until the module's supply is good.** The request line is pulled up to that supply **[D]**, so it reads low when the module is off. `U23` must mask it before the supply falls, or a power dip would look like a shutdown.
- It starts in "run", from its own small supply that is up before the converters.
- `U6` and `U7` start from `SYS_RESET*`, not together with the module's supply. Both need fast discharge to meet 1.5 ms. The 1.8 V supply needs 4 ms.

**What starts the head again (coordinator, 2026-12-22):**

- **After a clean shutdown:** 48 V arriving again after at least 1 s without it, or the pack being switched on.
- **After an overheating cut:** the same, but only below a lower temperature. Hardware checks that at every power-up, so a hot board never starts, even after a total power loss.
- **After the second overheating restart in a row:** the module boots only far enough to report it, and waits for a person.
- **nerv may cycle 48 V** to restart the head, twice at most, with the neck motors off. It never does so just because the head went quiet.
- **Otherwise a shut-down head stays off.**

## Hardware temperature cut

Not designed. The plan:

- A temperature sensor that doesn't need the module, in a corner of the board's top end on the module side, with a slot around it (skul). It has two levels: **57 and 60 °C to start with,** set by resistors.
- **It has to be good to about 1 °C,** because the air there can reach 55 °C in normal use. TI's TMP390 switch is only good to 1.5 °C and sets in 2 °C steps **[D]**, so it doesn't fit. Use a precision thermistor and comparators.
- **Level 1** warns the module, which asks nerv for a controlled stop, then shuts down.
- **Level 2** latches the module and all converters off, with no software. The latch clears only when power is removed.
- **This is enough on its own.** Both the 48 V feed and the pack come through this board. What stays live after the cut is well under 1 W, apart from the pack's charging path, which is off.
- **The neck motors drop too:** with the module unpowered, ESTOP goes high, and nerv is adding a hardware cut on that signal.
- **ESTOP is to stay at "run" only while the module toggles a signal.** A stuck level, high or low, reads as stop within 100 ms (nerv's proposal). The wire to nerv doesn't change.
- **The CAN heartbeat, being changed:** nerv wants to act after 50 ms of silence, because the robot only sits down safely if that starts within 0.1 s. Software on the module can't guarantee that. So a small microcontroller on this board is to send it every 10 ms, with the time since the module last reported (coordinator: not held up by the main load). Drawn, see `SAFETY_LATCH.md`. NVIDIA's guide for the Orin's own small processor (SPE, r36.4) doesn't list CAN as supported. **`ESTOP_TOG` and `CHG_TOG` have the same weakness:** a gap in the module's software longer than about 50 ms sets ESTOP to stop.
- **Fan, software first (skul):** no speed signal for 2 s means lowest mode and one restart try. If that fails, a clean shutdown starts 5 s later, with the controlled stop sent to nerv first.
- **Fan, hardware backup:** a detector cuts the head after about 20 s without a speed signal. That covers a hung module, and leaves time for the software steps. The mini has about a minute. The 20 s is a proposal.
- **Fan supply:** skul's pick for the mini, not approved yet, needs an adjustable supply and no PWM. From our 5 V a small linear regulator can give about 3.5 to 4.8 V.
- **Time to stop:** nerv asks for at least 5 s between the request and power off. Level 2 follows temperature, so the gap between the levels has to be wide enough to give that.
