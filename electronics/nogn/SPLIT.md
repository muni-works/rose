# Second board: monitoring, CAN and Ethernet

2026-12-22, proposal for the coordinator, skul and the audit. **Nothing is drawn.** Figures are calculated or estimated, nothing is measured.

The first plan, 48 V and the 12 V converter on the second board, is out for the mini: the converter makes about 3 to 5 W, and the only free spot takes 0.7 W (skul).

## What moves

- **Latch chip `U36`,** its pack supply `U27`, the temperature comparator `U28` with `U33`, and the fan timer `U29`, `U31`
- **Heartbeat chip `U37`,** both CAN transceivers `U801`, `U40`, and both ESTOP switches `Q59`, `Q800` with `U25`
- **Neck Ethernet** `U850`, `U851`
- **The neck's signal plug.** CAN, ESTOP, `SEAT1` and the Ethernet pair then never touch the main board

**The USB hub `U30` goes completely.** It only serves the microphones and Ethernet. The module has a third USB 2.0 port that isn't used here (NVIDIA: ports 0, 1 and 2). To be checked against NVIDIA's pin table before drawing.

**What stays on the main board:** everything with 48 V, all converters, pack switch, charging, the module, and **all switches that really cut the power** (`Q40`, `Q41`, `Q42`, `Q52`, `Q54` to `Q58`, `Q53`, `U24`, `Q44`), with the detector for the latch's square wave.

**Why the cut lies there:** the second board only says "run". The main board needs a live square wave and `TEMP_OK` to stay on, so a dead, missing or unplugged second board means off.

**This isn't the cut the coordinator first asked for** (clamp, latch and 48 V switch together). The clamp, the 12 V latch (`Q60`, `Q61`) and the 48 V switch do stay together, on the main board. The latch chip moves away from them.

## Does it fit?

Room check without a single track, so a good result is necessary, not sufficient. See [PLACEMENT_CHECK.md](PLACEMENT_CHECK.md).

- **Main board, 85 × 56 mm:** with USB-C charging still in, two starts gave 0 overlaps and 5 to 6 of 99 capacitors too far away. Parts take about 55 % of the free area, 50 % without USB-C charging.
- **Second board, 45 × 30 mm:** 0 overlaps and 0 of 58 capacitors too far, with nothing over 3.4 mm on either side. In 45 × 26 mm, which leaves 2 mm free along two edges, 0 overlaps and 1 of 58.

- **Not exact yet:** `Q41`, `Q42` and about ten small resistors were still counted on the second board. Moving them back costs the main board roughly 40 mm² [E], under 1 %. `L1` was counted as the planned flat 3.4 mm part; the netlist still has the 7 mm one.
- **48 V stays near the module:** the switch, clamps and converter are on the main board, partly under the module, as before.
- **Pictures:** [main board](board/room/monitoring_moved_main.png), [second board](board/room/monitoring_moved_second.png).

## Heat on the second board

| Part | Normal | Worst |
|---|---|---|
| `U850`, USB 2 at 100 Mbit | 0.11 W **[D]** | 0.15 W [E] |
| `U851` | 0.2 W [E] | 0.23 W **[D]** |
| Two CAN transceivers | 0.05 W [E] | 0.2 W [E], bus half busy |
| `U36`, `U37`, timer, comparators | 0.05 W [E] | 0.05 W [E] |
| **Total** | **about 0.4 W** | **about 0.6 W** |

Under skul's 0.7 W limit, a little over the 0.5 W they'd prefer at worst.

## Cable

**About 40 contacts: a flat flex cable, 0.5 mm pitch, about 21 mm wide and 0.3 mm thick.** Round wires won't work with this many. No contact carries much: at most about 0.25 A on 3.3 V, spread over two.

| Group | Nets | About |
|---|---|---|
| Supplies | 3.3 V twice, 5 V, 1.8 V, pack, 3.6 V from the 48 V side | 6 |
| Ground | between the critical wires and beside USB | 8 |
| Run and stop | `RUN_WAVE`, `TEMP_OK`, `LATCH_EN2`, `FAN_CUT`, `TEST_HOT1`, `TEST_HOT2` | 6 |
| Sensors | two temperature sensors, fan speed, voltages of 48 V, `VSYS_OR`, module and switch | 7 |
| Module | `ESTOP_TOG`, loop counter, latch report, `SHUTDOWN_REQ`, `DOCK_OFF`, CAN send and receive, USB pair | 9 |
| Neck | `CHUK_EN` through to the 48 V switch | 1 |
| Loop | "second board present" | 1 |

**Before drawing, every contact gets its own row for the audit:** open, shorted to each neighbour, cable half in, cable missing. The rules for that:

1. **Open means off** on every line. `RUN_WAVE` has to be a live wave. Every other line gets its rest resistor on the side that must read "off".
2. **`RUN_WAVE` sits between two grounds,** so no neighbour can feed it a wave.
3. **`TEST_HOT1` and `TEST_HOT2` can only pull toward "hot".**
4. **The two sensor lines aren't next to each other,** and a short to ground or supply must read as "stop", as today.
5. **3.3 V, 5 V and pack aren't next to logic lines.** A ground lies between.

## Cable missing or half in

- **No start,** because wave and `TEMP_OK` are missing.
- **A light on the main board says why.** It runs from the pack side of the main board, without the second board and without the module. The loop contact switches it. Not designed.

## Temperature cut

- Both sensors stay in the fan's air on their own cable to the main board and go through the flat cable to the comparator.
- **With the flat cable out, the module can't start,** so the cut isn't lost. It's off.
- The second board sits in still air beside the cells, so it runs hotter than the main board. **The comparator's drift there has to be checked.**

## Bridge results

- **Main board's 48 V and 12 V parts:** circuits unchanged, reasons stay.
- **To be read again:** every result that leans on `U36`, `U37`, `TEMP_OK`, `RUN_OK` or ground, because that path now runs through the cable.
- New parts and shorts between neighbouring contacts aren't covered by the 73 results.

## Ground and metal

- Second board's fixing points are insulated, no ring on GND.
- GND joins the two boards only through the flat cable. The neck plug's power half with its ground stays on the main board, so **the signal plug carries no ground of its own.**
- **Ethernet and CAN lose their short way to the main ground.** To be checked with gryp and nerv.

## Open

- skul: 21 mm wide flat cable, its route, and whether it can stay plugged when the pack is changed. Such connectors only take a few dozen openings [E].
- The audit: is a monitoring chip on the far side of a cable acceptable at all?
- A routed trial of the densest area before the whole board is drawn (coordinator).
