# nogn: the module's height, supply and shutdown

2026-12-22. Paper study. **[D]** datasheet or design guide, **[C]** calculated, **[E]** estimate, **[S]** search result. The guide is NVIDIA's DG-10931-001 v1.4.

## Socket height

| Socket | TE part | Gap under the module **[C]** | Height saved | Stock **[S]** |
|---|---|---|---|---|
| 9.2 mm, NVIDIA's reference | 2309413-1 | 6.57 mm **[D]** | 0 | not checked |
| **8.0 mm** | 2309411-1 | 5.37 mm | 1.2 mm | thousands, about $2 |
| 5.2 mm | 2309409-1 | 2.57 mm | 4.0 mm | thousands, about $1.70 |
| 4.0 mm | 2309407-1 | 1.37 mm | 5.2 mm | listed |

- **NVIDIA allows other heights** and says to change the standoffs to match **[D]**. It gives no minimum.
- **Not known:** how far parts stick out under the module. That decides the lowest usable socket.
- **Land pattern:** ours is KiCad's for the 4.0 and 5.2 mm sockets, so 2309409-1 matches it. TE's drawings for the 8.0 mm part still have to be compared with it.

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

## Decided: the module runs straight from `VSYS_OR`

The coordinator agreed on 2026-12-22, on conditions. It is a drawing choice until NVIDIA's data sheets confirm the input range, absolute maximum, ripple, rise time and sequence for the Orin NX and Orin Nano.

- **It removes** `U5`, `L2`, `C35`, `C36`, `C37` and about 1.4 W at 34 W. **It drops** 5 V-only modules, including the RK1.
- The module accepts 5 to 20 V, and its 40 W mode needs at least 8 V **[D, design guide]**.

### Keeping a 12 V fault away from the module

In order: a clamp diode on `V12`, a fast switch, a small choke, then capacitors and a second clamp at the module.

- **Switch: TI TPS25983.** 26 V in, 30 V absolute maximum, 18 A, 4.5 mΩ at most, adjustable over-voltage cut-off **[D]**. It only blocks reverse current with an extra FET, which we leave out, because NVIDIA doesn't want it blocked.
- **`U800`'s family is too slow:** 8.5 to 14 µs **[D]**. The TPS25983 takes 2.6 µs typical. **TI gives no maximum.**
- **Second clamp: TI TVS1400,** 19.3 V at most at 35 A and 125 °C **[D]**. Its standoff is 14 V, so the rail must stay below that.
- **Main clamp:** a 3 kW diode, 16 V type. Its figures are the usual limits for that type, with the breakdown voltage raised about 10 % for heat **[E]**. They aren't from a maker's sheet yet.

Highest voltage at the module **[C]**. 36 to 60 V in, `L1` saturating, capacitors at their limits, switch set to trip at 15.6 V at most, 44 µF at the module:

| Choke | Switch takes 2.6 µs (typical) | 5.2 µs | 7.8 µs |
|---|---|---|---|
| none | 19.8 V | 21.2 V | 21.2 V |
| 1.0 µH | 15.9 V | 20.5 V | 20.9 V |
| **2.2 µH** | **15.3 V** | **18.7 V** | **20.0 V** |

- **With 2.2 µH the module stays below 20 V up to twice the typical time.** At three times it reaches 20.0 V, and the second clamp takes 51 A, more than its rating. So this needs a maximum time from TI, or a bench test.
- **The switch isn't enough by itself.** It needs the choke and the second clamp.
- **The rail itself peaks at 25.7 V,** because `L1` saturates and its current reaches about 140 A. The main clamp takes up to 72 A and about 11 mJ. With eight 10 µF capacitors instead of twelve, the rail reaches 26.6 V.

**Parts on that rail against 25.7 V:**

| Part | Absolute maximum | Result |
|---|---|---|
| `U6`, `U7`, `U814`, `U706` today | below the peak | fail: replace as already agreed |
| LM61495, planned for `U6` and `U7` | rated for 36 V in | passes |
| `U19`, and the TPS259474 planned for `U814` | 28 V **[D]** | passes, 2.3 V spare |
| TPS70930, planned for `U706` | 30 V in | passes |
| TPS25983 | 30 V **[D]** | passes |
| Capacitors rated 25 V, including `C851`, `C794` and `C821` | 25 V | fail: 35 V or more |

### Lowest voltage at the module

Whole-head load, steady voltage after a step **[C]**. The resistance covers the cells, the pack's board, the lead and ours:

| Pack at rest | 40 W mode, 150 mΩ | 200 mΩ | 300 mΩ |
|---|---|---|---|
| 9.0 V | **7.9 V** | **7.4 V** | **6.2 V** |
| 9.6 V | 8.6 V | 8.2 V | **7.2 V** |
| 10.2 V | 9.3 V | 8.9 V | 8.0 V |
| 10.8 V | 9.9 V | 9.6 V | 8.8 V |

- **An empty, cold, aged pack can't run 40 W.** Bold values are under the 8 V limit. hart hasn't given the cold, aged resistance yet, so the columns are a range, not a result.
- **Proposed rule:** no 40 W mode with the pack below 10.8 V at rest, even on 48 V, because 48 V can disappear at any moment.
- At 34 W, 9.0 V and 300 mΩ the rail falls to 6.7 V. That is below `U23`'s 7.1 V cut-off, so the head would switch off.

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

- A temperature switch that doesn't need the module, near the heatsink's hottest point. It has two levels.
- **Level 1** warns the module, which asks nerv for a controlled stop, then shuts down.
- **Level 2** latches the module and all converters off, with no software. The latch clears only when power is removed.
- **This is enough on its own.** Both the 48 V feed and the pack come through this board. What stays live after the cut is well under 1 W, apart from the pack's charging path, which is off.
- **The neck motors drop too:** with the module unpowered, ESTOP goes high, and nerv is adding a hardware cut on that signal.
- **ESTOP is to stay at "run" only while the module toggles a signal.** A stuck level, high or low, reads as stop within 100 ms (nerv's proposal). The wire to nerv doesn't change.
- **The same software task sends the CAN heartbeat:** every 10 ms, with a session number and a counter. nerv cuts the neck motors after 100 ms without a new count.
- **A hardware fan detector** cuts the head if the fan's speed signal stops. The mini has about a minute.
- **Time to stop:** nerv asks for at least 5 s between the request and power off. Level 2 follows temperature, so the gap between the levels has to be wide enough to give that.
