# Order notes for the next board

**Nothing here is ordered or approved for ordering,** see [DO_NOT_BUILD.md](DO_NOT_BUILD.md). These points have to be in the build instructions when it is.

## Coating is required

Coordinator, 2026-12-22, on the conditions of rose#213. Without it the board can't be ordered.

| Part | Pads | Why |
|---|---|---|
| `U32` | all ten leads, both rows | 48 V all the time across 0.20 mm |
| `U19`, `U48`, `U814`, `U24` | all round the edge | 31.5 to 33 V in a fault across 0.20 and 0.26 mm. **Open:** the gap under the chip can't be checked (`OPEN_SIGNATURES.md`) |

- **Coating not chosen yet.** It needs the maker's data sheet, has to suit 100 V and the temperature there, glow under UV, and keep at least 100 MΩ after the damp test.
- **Order of work:** clean, dry, coat, cure, check every named pad under UV. Everything measured by hand on those pads comes before. Compare voltages, currents and temperatures before and after.
- **Keep free (mask):** all plugs, `U1`'s socket and both M.2 sockets, `SW2`, test points `TP1` and up, screw holes `H1` to `H6`, every surface that gives off heat. Nothing may get through the heat vias to the other side.
- **A named person records it** before the board sees a pack or 48 V.

## Parts list

`node tools/fit_check.ts nogn.loon parts-list.csv` on the list that goes to the factory: `R1089` and `R1090` never both.
