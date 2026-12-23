# nerv: footprints compared with the maker's sheet

Only parts someone has compared who didn't draw them. Everything else is still open.

## RS1, RS20: Isabellenhuette BVR-M-R001-1.0. RS11 to RS14: BVR-I-R002-1.0

`Resistor_SMD:R_Shunt_Isabellenhuette_BVR4026`, KiCad's own, unchanged. Against the maker's sheet of 12 September 2024, page 2, seen from above. **Right. Compared by audit, 23 December 2026,** first for brake's board (table from brake's `FOOTPRINTS.md`, #222), then the wiring here at `c10420a1`. No signature for the circuit.

| | Maker | Footprint |
|---|---:|---:|
| overall length l | 10.6 mm | 10.6 |
| gap between the ends c | 5.5 | 5.5 |
| overall width w | 7.3 | 7.3 |
| sense pad's width a | 0.9 | 0.9 |
| gap between sense and current pad b | 0.8 | 0.8 |

- Same pads and same body for both types. Pads 1 and 2 at one end, 3 and 4 at the other, wiring of all six right.
- **Turned by 180 degrees the part still fits, and nobody would notice** (audit). Then the solder joints are in the reading. So:
  - a mark on the silkscreen for the side with the narrow legs (*not drawn yet*),
  - a look at all six after soldering, before the first power.
- **Height: not in the sheet, 4 mm assumed** (audit, brake), to be measured on a real part.

## Not compared with the maker's sheet yet (2026-12-23)
- **`LFPAK88`** (`Q11`-`Q14`, `Q17`, `Q100`): KiCad 10's own land, Nexperia `PSMN2R3-100SSE`. Pins as drawn: 1 gate, 2 to 4 source, tab drain. Somebody other than nerv compares it.
- **`TDSON-8-1` for ROHM `RS7P200BM`** (`Q15`, `Q16`): the same. ROHM's land may differ.
