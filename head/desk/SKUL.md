# skul

> **DO NOT PRINT.** The committed STLs, 3MFs and zips are broken or unchecked: the shells and occipital caps are open meshes. See [fab/skul/README.md](fab/skul/README.md).
>
> **NO LIVE CELLS** in any head, mini or pro, until the way out for hot gas from a failed cell is settled: flow and area from a source or a test, a path to the outside, and a barrier between the cells. Fit tests with dummy cells are fine.

Canonical spec for Muni's head line. Matches the `torc` tiering (`mini` / `pro`). Supersedes legacy `v3`, `opt03`, `option-a`, `option-02`, `desk`, and `full-size` option labels.

Status: design stage, unbuilt. The STLs/3MFs generated on `mew` are **not** printable (see above). Branch: `claude/desk-head`.

## Lineup

| Spec | `skul mini` | `skul pro` |
| --- | --- | --- |
| Role | Head for the desk and for the mini body (`1.0×`); body neck joint not settled | Full-size Rose humanoid head (`1.45×`) |
| Shell envelope (W × D × H) | `127.2 × 106.0 × 123.9 mm` (flat base `z = 33.0`) | `184.5 × 153.8 × 182.5 mm` (flat base `z = 45.0`) |
| IPD | `44.0 mm` | `64.0 mm` |
| Camera bore (now) | `Ø9.4 mm` | `Ø11.0 mm` |
| Future glass-pill recess | `16.2 × 19.4 mm × 1.10 mm` deep | `23.6 × 28.0 mm × 1.60 mm` deep |
| Unified PA12 neck collar | `Ø64 → Ø59.6 → Ø64 mm` | `Ø78 → Ø72 → Ø78 mm` |
| Neck/head controller | `torc mini` (`$79`, 40 mm round) | `torc mini` (`$79`, 40 mm round) |
| Internal `45°` vault start | `z > 122 mm` (`85.9 cm²` self-supporting) | `z > 158 mm` (`259.8 cm²` self-supporting) |
| Spine top clearance | `z = 132.0 mm` (`u = 0.850`, `+5.3 mm` clear) | `z = 154.5 mm` (`3.5 mm` below vault start) |
| Exported shell tris (3MF welded) | `61,872` | `61,602` |
| Solid shell vol (at 100%) | `156.9 cm³` (print with 10–15% gyroid) | `674.2 cm³` (print with 10–15% gyroid) |

## Locked architecture (both sizes)

- **Structure:** two-piece internal spine + rear backplate (formerly "Option A") with occipital cap.
- **Face:** no nose, subtle brow shelf, curved-seat vertical pill recesses (bare cameras now; smoked-glass pills later), 9-hole smile mouth arc, halftone dot-gradient temple ears.
- **Audio:** single mouth speaker; 4 crown mic acoustic ports open through the shell (mount mic PCB on the spine top deck — no hanging ceiling standoffs).
- **Printability (flat-base pass):**
  - Flat bottom opening (`z = 33.0 mm` mini, `z = 45.0 mm` pro) sits dead flat on PEI — eliminates tilted rim support skirt.
  - `60°` teardrop gable tops on mouth & ear acoustic holes (crown mics remain circular).
  - Fixed outward right-handed winding on `speaker_cup_mesh` with a `46°` chin-ramp corbel underneath (eliminates false underside overhangs).
  - `49°` corbel gussets (`1.15` rise/run) clamped down to `Z_FLAT` and `49°` chin-hook pocket wedges (`wedge_chin`, verified outward winding).
  - Weld + T-junction healing + `cnt == 1` `stitch_hole_walls` cleanup around acoustic hole bands.
  - Hidden `45°` self-supporting internal oval crown vault (unchanged exterior egg dome).
- **Unified neck collar (`skul pro` / Rose seam):** `r(u) = 39.0 - 3.0·sin(πu)` over `z = -27..+34 mm` (`61 mm` span: `Ø78 → Ø72 → Ø78 mm`), `NECK_X = +4.0 mm`, `y = 0`, `CHEST_NECK_Z = 536.0 mm`, `Ø68.0 mm` backplate pass-through (`2.0 mm` min radial PA12 wall at waist). Rose interface: `CHUK_BORE_R = 30.0 mm` (`Ø60.0 mm` bore, `1.0 mm` radial clearance over `Ø58.0 mm` lower column) and `CHUK_RING_R = 39.8 mm` (`Ø79.6 mm` orange ring, `+0.8 mm` proud of collar).
- **Recommended Bambu Studio settings:** upright, single PLA filament (no dedicated support-interface filament), `10–15%` gyroid infill, `Support: Tree (auto)`, `On build plate only: ON`, `Support critical regions only: ON`, `Threshold angle: 25°`.

## Canonical files

- `skul-mini.zip` — `skul-mini-shell.stl`, `skul-mini-spine.stl`, `skul-mini-backplate.stl`, `skul-mini-occipital-cap.stl`, `skul-mini-shell.3mf`, `skul-mini-plate.3mf`
- `skul-pro.zip` — `skul-pro-shell.stl`, `skul-pro-spine.stl`, `skul-pro-backplate.stl`, `skul-pro-occipital-cap.stl`, `skul-pro-shell.3mf`

Current Rust CAD generators (still under legacy filenames pending optional rename): `head/desk/skul3_opt03_cad.rs` (`skul mini`) and `head/desk/skul3_full_cad.rs` (`skul pro`).
