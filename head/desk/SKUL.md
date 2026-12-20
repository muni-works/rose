# skul

Canonical spec for Muni's head line. Matches the `torc` tiering (`mini` / `pro`). Supersedes legacy `v3`, `opt03`, `option-a`, `option-02`, `desk`, and `full-size` option labels.

Status: design stage, unbuilt, print-ready STLs/3MFs generated on `mew`. Branch: `claude/desk-head`.

## Lineup

| Spec | `skul mini` | `skul pro` |
| --- | --- | --- |
| Role | Desk agent head (`1.0×`) | Full-size Rose humanoid head (`1.45×`) |
| Shell envelope (W × D × H) | `127.2 × 106.0 × 146.6 mm` | `184.5 × 153.8 × 212.6 mm` |
| IPD | `44.0 mm` | `64.0 mm` |
| Camera bore (now) | `Ø9.4 mm` | `Ø11.0 mm` |
| Future glass-pill recess | `16.2 × 19.4 mm × 1.10 mm` deep | `23.6 × 28.0 mm × 1.60 mm` deep |
| Unified PA12 neck collar | `Ø64 → Ø59.6 → Ø64 mm` | `Ø78 → Ø72 → Ø78 mm` |
| Neck/head controller | `torc mini` (`$79`, 40 mm round) | `torc mini` (`$79`, 40 mm round) |
| Internal `45°` vault start | `z > 122 mm` (`85.9 cm²` self-supporting) | `z > 158 mm` (`259.8 cm²` self-supporting) |
| Spine top clearance | `z = 132.0 mm` (`u = 0.850`, `+5.3 mm` clear) | `z = 154.5 mm` (`3.5 mm` below vault start) |
| Exported shell tris | `64,760` | `65,144` |
| Solid shell vol (at 100%) | `164.2 cm³` (print with 10–15% gyroid) | `700.9 cm³` (print with 10–15% gyroid) |

## Locked architecture (both sizes)

- **Structure:** two-piece internal spine + rear backplate (formerly "Option A") with occipital cap.
- **Face:** no nose, subtle brow shelf, curved-seat vertical pill recesses (bare cameras now; smoked-glass pills later), 9-hole smile mouth arc, halftone dot-gradient temple ears.
- **Audio:** single mouth speaker; 4 crown mic acoustic ports open through the shell (mount mic PCB on the spine top deck — no hanging ceiling standoffs).
- **Printability:**
  - Healed acoustic hole T-junctions, single-pass wall stitching, exact duplicate/sliver cleanup.
  - Hidden `45°` self-supporting internal oval crown vault (unchanged exterior egg dome).
  - Wall-conforming `45°` boss corbels clamped above the tilted jaw cut plane.
- **Recommended Bambu Studio settings:** upright, single PLA filament (no dedicated support-interface filament), `10–15%` gyroid infill, `Support: Tree (auto)`, `On build plate only: ON`, `Threshold angle: 25°`.

## Canonical files

- `skul-mini.zip` — `skul-mini-shell.stl`, `skul-mini-spine.stl`, `skul-mini-backplate.stl`, `skul-mini-occipital-cap.stl`, `skul-mini-shell.3mf`, `skul-mini-plate.3mf`
- `skul-pro.zip` — `skul-pro-shell.stl`, `skul-pro-spine.stl`, `skul-pro-backplate.stl`, `skul-pro-occipital-cap.stl`, `skul-pro-shell.3mf`

Current Rust CAD generators (still under legacy filenames pending optional rename): `head/desk/skul3_opt03_cad.rs` (`skul mini`) and `head/desk/skul3_full_cad.rs` (`skul pro`).
