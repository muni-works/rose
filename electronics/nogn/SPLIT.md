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
| `U851` | 0.2 W [E] | 0.23 W **[D]** |
| Two CAN transceivers | 0.05 W [E] | 0.2 W [E], bus half busy |
| `U37` and the rest | 0.03 W [E] | 0.05 W [E] |
| **Total** | **about 0.4 W** | **about 0.6 W** |

skul accepts that at the front spot.

## Cable: 26 contacts

**Flat flex cable, 0.5 mm pitch, 13.5 mm wide, 0.3 mm thick, about 65 to 75 mm long** (length from skul). Smallest bend radius: not from a sheet yet. I assume 3 mm for a fixed bend [E]; skul's bends are 5 and 11 mm.

**The loop:** contacts 1 and **25** are joined on the second board, 26 is ground. The main board feeds 25 through a resistor and pulls 1 low. **1 high means "second board there".** Low blocks RUN in hardware, so the 5 V, 3.3 V and 1.8 V on this cable don't exist without a straight, complete cable. **Mirrored cable:** 1 then meets 26 and 25 meets 2, both ground, so 1 stays low. With the loop on 1 and 26 it would have closed (audit). The connector also gets contacts on one side only.

| No. | Net | Driven by | Rests at, resistor on | Open | Shorted to a neighbour | Shifted by one |
|---|---|---|---|---|---|---|
| 1 | loop in | second board's bridge | low, main | no start | to 2: low, no start | no start |
| 2 | GND | | | others carry it | see 1, 3 | no start |
| 3 | `CHUK_EN` | neck | low, main | 48 V switch off | GND on both sides: off | no start |
| 4 | GND | | | others carry it | see 3, 5 | no start |
| 5 | `ESTOP_TOG` | module | low, second | no edges: stop | GND on both sides: stop | no start |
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
| 18 | 1.8 V | main | | `U25` and level shifters dead: stop | to GND: module's 1.8 V parts lost, **needs a limiter** | no start |
| 19 | GND | | | others carry it | see 18, 20 | no start |
| 20 | 5 V | main | | CAN dead: nerv sees silence | to GND: `U6` in current limit, **contact carries up to 7.5 A: needs a limiter** | no start |
| 21 | GND | | | others carry it | see 20, 22 | no start |
| 22, 23 | 3.3 V | main | | one open: harmless. Both: heartbeat dead, stop | to GND: **needs a limiter,** `U8` can probably push more than one contact takes | no start |
| 24 | GND | | | others carry it | see 23, 25 | no start |
| 25 | loop out | main, through a resistor | | no start | GND on both sides: no start | no start |
| 26 | GND | | | others carry it | see 25 | no start |

**Still missing in this table:**

- "Shifted" is only true if the loop really blocks RUN in hardware and the shifted loop can't close over another contact. **1 can land on nothing or on 2 (GND), 25 on 24 or 26 (both GND),** so it stays low both ways.
- **The loop is tested at every start** (audit): drive off, the reading must go low, or the head doesn't start. In hardware it can only add "off".
- **A contact's rating** isn't from a sheet yet. The three limiters depend on it.
- **`SEAT2`** isn't on this cable. It stays on the power lead to the main board, with its resistor there. `SEAT1` is on the signal plug of the second board.
- **Half in:** the loop sits at both ends, so a cable pulled out at either corner opens it. A cable pulled back evenly loses all contacts at nearly the same time.

## Pulled out while running

1. **The loop opens and drops RUN.** Module, 5 V and 3.3 V go off. `RUN_OK` alone takes 0.12 to 0.3 s, so **all supplies count as live while the cable is being pulled** (audit).
2. **If ground leaves first,** the second board's ground rises toward 5 V for as long as the supplies hold. Ground has ten contacts and the supplies four, spread between them.
3. **ESTOP:** the signal plug carries no ground. `Q59` and `Q800` pull ESTOP toward the second board's ground. If that ground is lifted they can't pull the line low, and without supply they're open. **Both read "stop" at nerv.** nerv's pull-up is 33 kΩ to 3.3 V. The other way round, up to 5 V can reach nerv's ESTOP input through the body diodes of `Q59` and `Q800` and `R837`. It still reads "stop"; nerv has to say whether the input takes it.
4. **`SEAT1`** goes to the lifted ground through 4.7 kΩ: nerv reads a wrong level and switches ports 5 and 6 off.
5. **CAN:** the transceivers stand 70 V on the bus side **[D]**. With a lifted ground they may disturb the bus until their supply is gone, a few ms [E].
6. **Ethernet** is separated by capacitors.
7. **Module lines into a board without supply:** contacts 5, 7 and 13 are driven by the module, 8 by the second board. `U25`, `U802`, `U803` and `U38` are specified for that by TI (Ioff), and the CAN transceivers for being unpowered **[D]**. `U37`'s inputs are still to be read.

## No cable, no start, and a light says why

- The latch chip `U36` reads the loop and drives a light on the main board from its own 3 V supply. That works without the module, without the second board, on the pack or on the neck.
- The same light shows "off after three retries" with another blink pattern.
- **Not designed yet:** a free pin on `U36`, the light's place, and whether it can be seen from outside (skul).

**Holder (skul):** two plastic rails on the long edges, z 97 and z 127, 40 mm each. 2 mm free of parts and copper on both sides there, and 5 mm along the middle of the y 22 edge for a clip. Cable connector on the y -18 edge. Signal plug near y -15, about 5 mm above the lower edge, facing the face, 3.4 mm high at most.

## Bridge results

- **Main board:** circuits unchanged, reasons stay.
- **To be read again:** `R968`, `U801`, `U40` and everything that leans on the heartbeat chip's ground.
- Shorts between contacts aren't covered by the 73 results. The table above replaces them.

## Ground and metal

- Second board's fixing points are insulated, no ring on GND.
- GND joins the two boards only through the flat cable. **Nothing metal may join them a second time.**
- **CAN and Ethernet lose their short way to the main ground.** To be checked with gryp and nerv.

## Next

- The audit reads the contact table.
- A routed trial of the densest area before the whole board is drawn (coordinator).
