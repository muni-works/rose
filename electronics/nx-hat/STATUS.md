# nx-hat status (2026-12-16)

**NOT ready for fab.** Schematic only: no layout, no DRC, open items in OPEN.md. Nothing ordered or quoted.

| check | result |
|---|---|
| `./build.sh` (head variant) | ERC **0 errors**, no exclusions (`kicad-cli sch erc --severity-error`); 333 warnings: 319 "library 'vcad' not in config" (vcad-export artifact), 13 bidirectional strap pins tied to rails (TPS25751 unused GPIO to GND per SLVSH93A, USB2514B port-disable straps), 1 footprint not in KiCad libs (J31 M.2) |
| `VARIANT=nerv ./build.sh` | ERC 0 errors |
| netcheck.py | 1248 pins on 272 loon nets, none merged, none missing, no single-pin nets; 178 unwired pins listed in `nc_pins.txt` (reviewed: SO-DIMM unused functions, NC pins, unused translator channels) |
| layout | **not started** (100 x 79 mm, 6 layers, M2.5 at x{0,92} y{0,58} still the target) |
| DRC | n/a |
| BOM | `bom.csv`: ≈ $71 q1 / ≈ $50 q100 (TI ICs page-priced 2026-12-16; rest est) |

Files: `nx_hat.loon` (source), `lib/` (symbols + SO-DIMM pin table), `build.sh`, `stuff.py`, `netcheck.py`,
`nx_hat.kicad_sch` / `.pdf` (generated), `DESIGN.md`, `OPEN.md`, `VARIANTS.md`, `variants.csv`, `bom.csv`.
