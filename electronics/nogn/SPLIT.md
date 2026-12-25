# Second board: heartbeat, CAN and Ethernet

2026-12-22, proposal for the coordinator, skul and the audit. **Nothing is drawn.** Figures are calculated or estimated, nothing is measured.

**Decided (coordinator):** monitoring, CAN and Ethernet may move. **The latch chip stays on the main board if everything still fits.** This page describes that version. An earlier one, with the latch chip on the second board and about 40 contacts, is in `8da63f4c`.

## What moves

- **Heartbeat chip `U37`** with `U38`, `U39`, both CAN transceivers `U801`, `U40` with `U802`, `U803`, and the whole ESTOP output `Q59`, `Q800`, `U25`
- **Neck Ethernet** `U850`, `U851`
- **The neck's signal plug:** CAN, ESTOP, `SEAT1` and the Ethernet pair never touch the main board

**The USB hub `U30` goes completely.** It only serves the microphones and Ethernet, and the module has a third USB 2.0 port (NVIDIA: ports 0, 1 and 2). To be checked against NVIDIA's pin table before drawing.

**What stays on the main board:** everything with 48 V, all converters, pack switch, charging, module, **latch chip, temperature cut and fan timer, with every switch that cuts power.**

**Why the cut lies there:** no power cut-off runs through the cable. The only safety output on the second board is ESTOP, and it rests at "stop".

## Does it fit?

**Yes in the room check, but with less space than the earlier version.** No track or via is placed. The cable's connector is fixed at the lower edge, x 49 to 67, module side.

| Main board 85 × 56 mm | USB-C charging | Parts' area | Overlapping | Capacitors too far |
|---|---|---|---|---|
| **latch chip stays** | in | 61 % | 0 in one of three starts, `Q15` slightly over in the other two | 13 of 122 in the good one |
| **latch chip stays** | out | 56 % | 0 | 7 of 107 |
| earlier version, latch chip moves | in | 55 % | 0 | 3 of 99 |

- **By the 40 to 50 % free rule, 61 % is just too full and 56 % just fits.** The routed trial has to show it.
- **Picture:** [main board, USB-C charging in](board/room/latch_stays_main.png).
- **Second board:** the earlier version with more parts fit 45 × 30 mm, up to 3.4 mm per side. This one has 102 parts. By area it also fits **40 × 30 mm**, 45 × 26, 40 × 26 and 36 × 30, with no overlap and every capacitor within its limit. Tracks, mounting holes, the light and the 5 V limiter aren't in that check. Plan: 40 × 30, because skul's cable needs the room at the -y edge.

## Heat on the second board

| Part | Normal | Worst |
|---|---|---|
| `U850`, USB 2 at 100 Mbit | 0.11 W **[D]** | 0.15 W [E] |
| `U851` | 0.2 W [E] | 0.28 W **[D]** |
| Two CAN transceivers | 0.05 W [E] | 0.2 W [E], bus half busy |
| `U37` and the rest | 0.03 W [E] | 0.05 W [E] |
| **Total** | **about 0.4 W** | **about 0.6 W** |

skul accepts that at the front spot.

## Cable: 30 contacts

**Flat flex cable, 0.5 mm pitch, 15.5 mm wide, 0.3 mm thick, about 65 to 75 mm long** (length from skul). Smallest bend radius: not from a sheet yet. I assume 3 mm for a fixed bend [E]; skul's bends are 5 and 11 mm.

**The loop, drawn:** the latch chip's RUN wave (500 Hz) goes out on contact **29**, is joined to **1** on the second board, and comes back into the charge pump that makes `RUN_OK`. No wave, no `RUN_OK`: module, 5 V, 3.3 V and the 48 V switch stay off, in hardware.

- **Missing, crooked, shifted or half-plugged cable:** the way is open or grounded. **Mirrored:** 1 meets 30, which is ground, and 29 meets 2, which is empty. With the loop on 1 and 30 it would have closed (audit). The connector also gets contacts on one side only.
- **No stuck receiver can fake it,** because a steady level isn't a wave. So the test at every start that the audit asked for is built in.

**Limiters, drawn:** `U43` for 5 V and `U44` for 3.3 V, 0.425 to 0.575 A **[D]**, and `R1017`, 15 Ω, for 1.8 V, 0.12 A into a short. Everything on the second board hangs on its own nets behind them (`+5V_S2`, `+3V3_S2`, `+1V8_S2`). **`J60` is a Hirose FH12S-30S-0.5SH(55),** contacts at the bottom, stronger lever, same footprint (kore, from Hirose's drawing). 2.4 mm high with the lever closed. The open lever isn't in the catalog, so **the cable goes in before the boards are joined.** One contact takes 0.5 A, 0.35 A when all carry current (Hirose's catalog, read by kore). So 3.3 V has three contacts and 5 V two, since 2026-12-22. **With one 5 V contact open an overload just under `U43`'s limit puts up to 0.575 A on the other,** two faults.

**They also open on over-voltage** (2026-12-22): TPS259474L, 28 V, instead of TPS2553, 7 V. If `U6` fails, up to 12.6 V reaches the main board's 5 V. `U43` opens at 5.84 to 6.24 V, `U44` at 3.50 to 3.72 V **[C]**, in about 1.2 µs **[D]**. So the two CAN chips and the heartbeat chip don't see it and can't block the neck bus for the motors. ESTOP then goes to stop and nerv sees silence. After a short or an over-voltage they may stay off until the supply is cycled. **The main board's own 5 V now has the same cut in front** (`U45`, `SAFETY_LATCH.md`). **`R1052`, 0.22 Ω, sits behind `U44`** (multisim): with `U8` shorted the second board's 3.3 V stays at 3.73 V or less even if `U44` needs 5 µs, 4.09 V without it; `U37` takes 4.0 V. **For the main board's own +3V3** `U47` does the same since 2026-12-22 (`SAFETY_LATCH.md`).

| No. | Net | Driven by | Rests at, resistor on | Open | Shorted to a neighbour | Shifted by one |
|---|---|---|---|---|---|---|
| 1 | loop in | second board's bridge | low, main (`R1013`) | no start | no neighbour | no start |
| 2 | empty, so 48 V on `CHUK_EN` keeps its distance | | | | | no start |
| 3 | `CHUK_EN` | neck | low, main | 48 V switch off | no neighbour | no start |
| 4 | empty | | | | | no start |
| 5 | `ESTOP_TOG` | module | low, second | no edges: stop | to 6: stop | no start |
| 6 | GND | | | others carry it | see 5, 7 | no start |
| 7 | CAN send | module | high, second (**new resistor**) | module silent | to 6: held low, transceiver's own time limit frees the bus. To 8: each dominant bit holds the whole bus for 1.2 to 3.8 ms, over and over. nerv hears silence: stop (audit) | no start |
| 8 | CAN receive | second | high, main (**new resistor**) | module hears nothing | to 9: the same | no start |
| 9 | GND | | | others carry it | see 8, 10 | no start |
| 10, 11 | USB pair | both | | Ethernet gone | Ethernet gone | no start |
| 12 | GND | | | others carry it | see 11, 13 | no start |
| 13 | loop counter | module | high, second | heartbeat sees no counting: stop | to 12: the same. To 14: garbled, counts as no counting | no start |
| 14 | latch report | latch chip | high, both | report missing, nerv is told so | to 15: garbled or missing | no start |
| 15 | "48 V gone" | main | high, second (**new resistor**) | reads "gone" | to 14: may read "good" for moments only. To 16: both read wrong. Harmless for the stop, both are only reported to nerv (audit) | no start |
| 16 | module supply, divided | main | low, second | reads "no supply" | to 17: the same | no start |
| 17 | GND | | | others carry it | see 16, 18 | no start |
| 18 | 1.8 V | main | | `U25` and level shifters dead: stop | to GND: `R1017` limits, main board's 1.8 V holds | no start |
| 19 | GND | | | others carry it | see 18, 20 | no start |
| 20, 21 | 5 V | main | | one open: harmless. Both: CAN dead, nerv sees silence | to GND: `U43` limits, main board's 5 V holds | no start |
| 22 | GND | | | others carry it | see 21, 23 | no start |
| 23 to 25 | 3.3 V | main | | one open: harmless. All: heartbeat dead, stop | to GND: `U44` limits, main board's 3.3 V holds | no start |
| 26 | GND | | | others carry it | see 25 | no start |
| 27 | empty, kept for the gas wire | | | | | no start |
| 28 | GND | | | others carry it | see 29 | no start |
| 29 | loop out | main, `U36`'s wave through `R1012` | | no start | GND on both sides: no start | no start |
| 30 | GND | | | others carry it | see 29 | no start |

**Still missing in this table:**

- "Shifted" is only true if the loop really blocks RUN in hardware and the shifted loop can't close over another contact. **1 can land on nothing or on 2 (empty), 29 on 28 or 30 (both GND),** so it stays low both ways.
- **`SEAT2`** isn't on this cable. It stays on the power lead to the main board, with its resistor there. `SEAT1` is on the signal plug of the second board.
- **Half in:** the loop sits at both ends, so a cable pulled out at either corner opens it. A cable pulled back evenly loses all contacts at nearly the same time.

## Pulled out while running

1. **The loop opens and drops RUN.** Module, 5 V and 3.3 V go off. `RUN_OK` alone takes 0.12 to 0.3 s, so **all supplies count as live while the cable is being pulled** (audit).
2. **If ground leaves first,** the second board's ground rises toward 5 V for as long as the supplies hold. Ground has nine contacts and the supplies six, spread between them.
3. **ESTOP:** the signal plug carries no ground. `Q59` and `Q800` pull ESTOP toward the second board's ground. If that ground is lifted they can't pull the line low, and without supply they're open. **Both read "stop" at nerv.** nerv's pull-up is 33 kΩ to 3.3 V. The other way round, up to 5 V can reach nerv's ESTOP input through the body diodes of `Q59` and `Q800` and `R837`. It still reads "stop"; nerv's input takes that easily: 10 kΩ and a clamp, about 0.14 mA.
4. **`SEAT1`** goes to the lifted ground through 4.7 kΩ: nerv reads a wrong level and switches ports 5 and 6 off.
5. **CAN:** the transceivers stand 70 V on the bus side **[D]**. With a lifted ground they may disturb the bus until their supply is gone, a few ms [E].
6. **Ethernet** is separated by capacitors.
7. **Module lines into a board without supply:** contacts 5, 7 and 13 are driven by the module, 8 by the second board. `U25`, `U802`, `U803` and `U38` are specified for that by TI (Ioff), and the CAN transceivers for being unpowered **[D]**. `U37`'s inputs are still to be read.

## No cable, no start, and a light says why

- **Drawn:** `D49`, a red LED with `R1014`, driven by the latch chip `U36` from its own supply. It works without the module, without the second board, on the pack or on the neck. 1 mA, off while both supplies are gone.
- **How `U36` knows:** it makes the wave and both switches are told to conduct, but `SYS_PU` stays dead although it isn't hot. That means cable or run path. No pin reads the loop itself.
- `U36` had no free pin. The LED shares the programming clock (`TP2`): the program takes the pin over, a reset gives it back for programming.
- **Blink patterns:** steady blinking for "cable missing", two short for "off after three tries" or "48 V but no 12 V", three short for a stored over-voltage.
- **Place (skul):** back side, x 1 to 3, near y_n 28, shining down, visible with the base off. With the base on, nerv reports "head doesn't start, look at the light inside".

**Holder (skul):** two plastic rails on the long edges, z 96 and z 126, 40 mm each. 2 mm free of parts and copper on both sides there, and 5 mm along the middle of the y 22 edge for a clip. Cable connector on the y -18 edge. Signal plug near y -15, about 5 mm above the lower edge, facing the face, 3.4 mm high at most.

**Mini, since 2026-12-22 (skul):** main board 1 mm lower, x_n = z − 46.5. Second board z 94.5 to 124.5, x 12 to 21, y −18 to 22. Both cable connectors have their middle at z 104.5, x_n 58.0. Rails: the lower one z 91.5 to 94.5, the upper one to 126.5. Nothing of the plug or its wires below z 94.5. **Cable connector: on the +x face if its type and contacts allow it** (skul: the latch can then be reached with the battery in). The signal plug then has to move along the lower edge, clear of the connector. On the battery side the latch can only be reached with the battery out. skul keeps the rail open there on both sides. The full-size head has x_n = z − 68.

## Bridge results

- **Main board:** circuits unchanged, reasons stay.
- **To be read again:** `R968`, `U801`, `U40` and everything that leans on the heartbeat chip's ground.
- Shorts between contacts aren't covered by the 73 results. The table above replaces them.

## Ground and metal

- Second board's fixing points are insulated, no ring on GND.
- GND joins the two boards only through the flat cable. **Nothing metal may join them a second time.**
- **CAN and Ethernet lose their short way to the main ground.** To be checked with gryp and nerv.

**The neck motors' switch comes onto this board** (skul), so 48 × 25 or better 56 × 25 mm. It hangs on port 6, motor side: 0.64 mm of bare distance from everything else, also from the 48 V of port 5. The nod motor's circuit doesn't fit here, see [NOD_SUPPLY.md](NOD_SUPPLY.md).

## Next

- The audit reads the contact table.
- A routed trial of the densest area before the whole board is drawn (coordinator).
