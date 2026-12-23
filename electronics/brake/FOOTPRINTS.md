# Brake board: footprints compared with the makers' drawings

Only parts someone has compared who didn't draw them. Everything else is still open.

## RS1, RS2, RS3, RS5, RS7, RS8: Isabellenhuette BVR-I-R002-1.0

`Resistor_SMD:R_Shunt_Isabellenhuette_BVR4026`, KiCad's own, unchanged. Against the maker's sheet of 12 September 2024, page 2, seen from above. **Right. Checked by audit, 23 December 2026, at `7787267c`.**

| | Maker | Footprint |
|---|---:|---:|
| overall length l | 10.6 mm | 10.6 |
| gap between the ends c | 5.5 | 5.5 |
| overall width w | 7.3 | 7.3 |
| sense pad's width a | 0.9 | 0.9 |
| gap between sense and current pad b | 0.8 | 0.8 |

- Both sense pads on the same long side, as in the drawing. Pads 1 and 2 at one end, 3 and 4 at the other, the same in the symbol.
- Wiring of all six right: RS1, RS2, RS7, RS3 and RS5 have current and sense of the same end together, RS8 has them tied.
- **Turned by 180 degrees the part still fits, and nobody would notice** (audit). Then the sense legs sit on the current pads, the wide legs bridge current and sense pad, and the solder joints are in the reading. So:
  - a mark on the silkscreen for the side with the narrow legs,
  - a look at all six after soldering, before the first power,
  - the first calibration alone may not find it.
- **Total height: not in the sheet. Assumed 4 mm for the layout,** to be measured on a real part. Asking the maker goes through the coordinator.
