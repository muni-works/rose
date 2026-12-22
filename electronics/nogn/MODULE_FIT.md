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

## The Orin NX doesn't need a 5 V converter

- It accepts **5 to 20 V** on its supply pins **[D]**. Pin 217 tells the board which kind of module is fitted.
- **Its 40 W mode needs at least 8 V [D].** Today's 5 V feed doesn't meet that.
- **So `VSYS_OR` (9 to 12.6 V) could feed it directly,** through a protection switch. That removes `U5`, `L2` and three tall capacitors, and about 1.4 W of heat at 34 W.
- **The switch:** NVIDIA says it must not block reverse current **[D]**. That rules out the TPS25947. The TPS2663 family, already used as `U800`, can be fitted without blocking. It also gives a hardware current limit, a shut-off input and overvoltage cut-off.
- **To check:** the module's absolute maximum against the 24 V fault peak, and its supply tolerance.
- **It costs** support for 5 V-only modules, including the RK1.

## Two faults in the power control

1. **`SHUTDOWN_REQ*` (pin 233) isn't connected.** The board must drop `POWER_EN` as soon as the module pulls it low **[D]**. The module uses it for software shutdown and for overheating. Today the board would ignore both.
2. **`SYS_RESET*` (pin 239) isn't connected.** NVIDIA wants the board's own supplies off until it releases, and off again within 1.5 ms (3.3 V) or 4 ms (1.8 V) when it goes low **[D]**. Ours stay on, so they can feed current back into an unpowered module.

`POWER_EN` must also wait until the module's supply is stable **[D]**. Today it rises together with it.

**Simply tying `SHUTDOWN_REQ*` to `POWER_EN` would make a restart loop.** The module holds the request in a latch that clears when `POWER_EN` goes low **[D]**. Our wake signal stays high while there is power, so the module would start again at once, even after overheating.

**Plan, not in the netlist yet:**

- One latch on the board holds the module and the converters off. `SHUTDOWN_REQ*` sets it, and so does level 2 of the temperature cut.
- `U6` and `U7` start from `SYS_RESET*`, not together with the module's supply. Both need fast discharge to meet 1.5 ms. The 1.8 V supply needs 4 ms.
- **To decide:** what starts the head again after a clean shutdown. Proposed: 48 V arriving again, or the pack being switched on again. After an overheating cut, only once it has cooled as well.

## Hardware temperature cut

Not designed. The plan:

- A temperature switch that doesn't need the module, near the heatsink's hottest point. It has two levels.
- **Level 1** warns the module, which asks nerv for a controlled stop, then shuts down.
- **Level 2** latches the module and all converters off, with no software. The latch clears only when power is removed.
- **This is enough on its own.** Both the 48 V feed and the pack come through this board. What stays live after the cut is well under 1 W, apart from the pack's charging path, which is off.
- **The neck motors drop too:** with the module unpowered, ESTOP goes high, and nerv is adding a hardware cut on that signal.
- **A hung module is the gap before level 2:** ESTOP could stay at "run". A signal that must keep toggling would fix that.
- A missing fan-speed signal counts as a stopped fan. In software at first; a hardware detector needs a few more parts.
