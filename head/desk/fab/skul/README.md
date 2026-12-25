# DO NOT PRINT: skul mini / skul pro print files

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../../../electronics/BEFORE_FIRST_SESSION.md).

**The files in this folder are broken or unchecked. Don't slice, send or print any of them, including the copies inside `skul-mini.zip` and `skul-pro.zip`.**

Checked 2026-12-22 with [`kywy/tools/stlcheck.rs`](https://github.com/muni-works/rose/blob/mini-look-locked-2026-12-25/kywy/tools/stlcheck.rs):

| Part | Status | Open edges | Non-manifold | Flipped | Bodies | Volume |
| --- | --- | --- | --- | --- | --- | --- |
| `mini/skul-mini-shell.stl` | **bad** | 2,207 | 699 | 246 | 36 | 156.90 cm³ |
| `pro/skul-pro-shell.stl` | **bad** | 2,263 | 296 | 176 | 27 | 674.19 cm³ |
| `mini/skul-mini-occipital-cap.stl` | **bad**, no closed body | 374 | 131 | 0 | 0 | -9.19 cm³ |
| `pro/skul-pro-occipital-cap.stl` | **bad**, no closed body | 371 | 0 | 0 | 0 | -40.18 cm³ |
| `mini/skul-mini-spine.stl` | **bad**, wrong design (see below) | 16 | 14 | 0 | 46 | 47.79 cm³ |
| `pro/skul-pro-spine.stl` | **bad**, wrong design (see below) | 16 | 20 | 0 | 62 | 114.40 cm³ |
| `mini/skul-mini-backplate.stl` | unknown | 0 | 1 | 0 | 4 | 12.22 cm³ |
| `pro/skul-pro-backplate.stl` | unknown | 0 | 0 | 0 | 5 | 38.09 cm³ |
| `mini/skul-mini-shell.3mf`, `mini/skul-mini-plate.3mf`, `pro/skul-pro-shell.3mf` | not checked, treat as **bad** | | | | | |

- **Bad:** welding vertices at up to 0.05 mm doesn't close the gaps, so this isn't rounding.
- **Unknown:** these fail the check too, because each should be one closed body. The spines' open edges close when edges are paired by direction, so they may be touching parts rather than holes. Don't print them until that's settled.
- The volumes above come from broken meshes. Don't use them for mass or material estimates.

## Both spines: wrong design, do not print or order

These faults are in the design (`skul3_opt03_cad.rs`, `skul3_full_cad.rs`), so a clean mesh would not fix them. Found 2026-12-22 by comparing the source with `shared/robstride.loon` and `electronics/nogn/nogn.loon`. Nothing was test-fitted.

| Fault | Mini | Pro |
| --- | --- | --- |
| **Yaw motor (RS00) has nothing to bolt to** | The cap above it has only a Ø22 cable hole | Same, Ø24 |
| **nogn's mounting holes don't line up** | Bosses 81 × 49 mm apart, for M2.5. The board's holes are 78 × 49 mm apart, for M3 | Same |
| **nogn's standoffs are missing** | Bosses hold the board 0.3 mm from the spine wall, but it has connectors on its back | Same, 0.5 mm |
| **The yoke ring blocks the neck cable** | Ring starts at r 28.8, motor is r 28.5 | Ring starts at r 29.0 |

The motor takes 4x M3 on Ø38 at the back (4 mm deep) or 6x M3 on Ø50 at the front. The spines will be rebuilt in Loon with these fixed.

## Fixing

Don't repair these meshes by hand. They'll be re-exported from source once the cause is found and fixed, and this notice stays until every file passes the check.
