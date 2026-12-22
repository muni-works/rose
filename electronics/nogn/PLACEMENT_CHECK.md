# nogn: capacitor, crystal and converter distances

2026-12-22. DRC never checks these. Distances are straight lines between pad centres, on either side of the board. The copper path is longer.

| | Source layout, `nogn.loon` at `1f8bd31` | Older board file, `board/nogn_routed.kicad_pcb` |
|---|---|---|
| Supply pins measured | 115 | 111 |
| Within 2 mm of a capacitor | 36 | 32 |
| 2 to 5 mm | 26 | 15 |
| **Over 5 mm** | **53** | **64** |
| Of those, over 10 mm | 25 | 35 |

**Neither layout passes.** In the source layout, 47 of 115 capacitors to ground are over 5 mm from every chip, FET or connector pin on their net (the module's pins not counted).

**Crystals to their capacitors**

| Crystal | Distance to its capacitors | Distance to the chip |
|---|---|---|
| `Y850`, Ethernet | **13.0 and 17.3 mm** | 11.9 and 15.1 mm |
| `Y810`, camera receiver | **10.0 and 12.2 mm** | 9.7 and 11.3 mm |
| `Y851`, neck Ethernet | 7.4 and 3.9 mm | 2.1 (through `R878`) and 3.9 mm |
| `Y30`, USB hub | 5.1 and 4.5 mm | 4.8 mm |

**Converter inputs, nearest capacitor:** distance to the input pin, then to ground

| Converter | Source layout | Older board file |
|---|---|---|
| 12 V, `Q1` and `Q2` | 3.7 and 3.7 mm | **27.6 and 32.0 mm** |
| Module 5 V, `U5` (going away) | 2.4 and 5.1 mm | 21.7 and 20.3 mm |
| 5 V, `U6` | 2.3 and 2.2 mm | 8.0 and 4.5 mm |
| M.2 3.3 V, `U7` | 1.0 and 2.9 mm, other side | 10.0 and 13.0 mm |
| 3.3 V, `U8` | **8.8 and 9.8 mm** | 4.3 and 5.3 mm |

**Worst parts in the source layout:** `U12` (USB-C controller, all its supply capacitors 15 to 24 mm away), `U21` and `U22` (speaker amplifiers, 7 to 11 mm), `U850` (Ethernet, up to 9.7 mm), `U800` (15 mm), and the internal supply capacitors of `U3`, `U5`, `U6` and `U7` (6 to 9 mm).

**Limits of this check:** some listed pins only sense a voltage or don't need their own capacitor, such as `U11`, `U4`, `U15`, `U17` and `U18`. One capacitor can be counted for several pins. The module, FETs and connectors aren't in the first table.

**Limits proposed for the next layout:** 2 mm for small bypass and internal supply capacitors, 3 mm for crystals to their capacitors and chip, and 3 mm for each leg of a converter's input loop. Any exception gets a written reason.

## Rules for the new placement

Agreed with the coordinator on 2026-12-22. The circuits and their pin checks come first.

1. **Placed first, because they can't bend:** the 260-pin socket, the camera and SSD pairs, and the converter input loops.
2. **Reserved from the start:** the fan and its supply, and the temperature sensor's corner with its slot.
3. **The limits above are pass rules.** If something doesn't fit, report what would have to be dropped. Don't stretch a limit.
4. **To show before the real board changes:** a picture, these distances, and every fast signal pair whose length or layer changed.

**48 V switch FET:** at least 12 mm from `Q1`'s edge, better 15 mm, to keep it under 100 °C. Temperature test point beside it. See `MODULE_FIT.md`.

**For the fab drawing:** the nine 0.2 mm vias under `U24` sit under solder paste, so they must be filled, plugged or tented (TI). `H1` and `H2` take 5.5 mm heads, no washers.
