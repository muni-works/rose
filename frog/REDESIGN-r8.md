# frog r8 — redesign on rose's current language

Status: draft direction, 2026-12-21. Nothing built, cut or measured. Numbers are rules and constants copied
from named rose sources, not frog model outputs. Revised after the `rose` worker's brief (2026-12-21) and a
read of `body/loon/mini/` on branch `claude/body-loon-port` in `/home/cam/code/workers/rose` (local-only,
HEAD `71614ab` per rose; 4 commits ahead of its origin).

## 0. Correction to the first draft

The first draft of this file leaned on `arm/DESIGN-LANGUAGE.md` and the lymb sleeve rules. The brief says
the canonical current source is the *body loon tree*, which is not on `origin/main` and has no language doc.
Frog is body-family, not arm-family, so the primary anchors are now `body/loon/mini/*.loon`. The lymb rules
(sleeve standoff, drum width, seam gap) stay as secondary precedent only where the body has no equivalent.

## 1. Sources, verified

| what | path | state |
|---|---|---|
| current body language (loon) | `body/loon/mini/{leg,leg_mech,torso,pelvis,waist,pelvis_mech,torso_mech,params,mech_helpers}.loon` | branch `claude/body-loon-port`, local, unpushed |
| folded chassis technique | `pelvis_mech.loon` (`pelvis-chassis-folded`, `pelvis-yaw-cap-folded`), `torso_mech.loon`, `leg_mech.loon` | same |
| fold/boolean helpers | `mech_helpers.loon` (`bx`, `qbend-x/y/z`, `cyl-x/y/z`, `cyl-x32`), `params.loon` | same |
| shell method (no Python) | `torso.loon`, `waist.loon`, `pelvis.loon`, `leg.loon` | same |
| accent clocking | `waist.loon` `waist-accent-ring`, +0.8 mm proud, one continuous ring | same |
| eval gates | `full_trunk.loon` 23 parts, `full_mech.loon` 70, `full_mech_kin.loon` 47, `vcad eval-json` zero bad | same |
| lymb arm half | `lymb/arm/lymb_v11_folded.loon`, `lymb_v11_fasteners.loon`, `lymb_mini_folded.loon` | separate checkout `/home/cam/code/workers/lymb` |
| HAT mechanical standard | `klik/electronics/badj/SPEC.md` L43-44; nerv `J7` in `nerv/electronics/nerv/STATUS.md` | other branches |
| frozen old language | `claude/rose-lymb-arms @ 862c475` (rose#7) | do not build on |

Not verified by me: the audit tables' own currency (`FASTENER_AND_METAL_AUDIT.md` numbers), and anything on
the nerv/klik branches beyond the two cited lines.

## 2. What frog takes from the body loon language

`body/loon/mini/leg.loon` is already a quadruped-shaped vocabulary: hip dome, circular hip reveal seam,
coaxial knee barrel inside a shin socket with a fixed wrap reveal, sculpted calf, ankle collar with a Muni
orange ring, sculpted foot. That maps onto frog directly and replaces the flat-plate look.

| frog r7 | r8 | anchor |
|---|---|---|
| exposed `thigh-inner`/`thigh-outer` plates | folded 5052 C-channel structure inside a shell loft; shell is the visible part | `leg_mech.loon`, `leg.loon` |
| exposed `shin` plate + pushrod | shell shin with coaxial knee barrel/socket reveal; four-bar stays inside | `leg.loon` knee barrel inside shin socket; `leg_mech.loon` heims + pushrods |
| `yoke-*` + ab/ad cans | hip dome + circular hip reveal seam | `leg.loon` |
| orange band, side vents, hub ports | no vents on visible faces; one orange ring per leg at the ankle collar precedent, one accent per part | `waist.loon`, `leg.loon` |
| printed shell with hand-placed bosses | lofted shell with bosses taken from `torso.loon` / `pelvis_mech.loon` bolt bores, not invented | rose brief §5 |
| `nerv-plate` aft-wall adapter | bolt the 85x56 HAT pattern directly: H1-H4 M3 Ø3.2 drill, Ø5.2 GND pad at (3.5,3.5), (81.5,3.5), (3.5,52.5), (81.5,52.5); 4 mm corner radius; 2.5 mm key slot top edge | `klik/electronics/badj/SPEC.md` L43-44 |
| control cluster on back | nerv + klik/badj stack via nerv `J7` (Samtec `ESW-104-12-x-D`, pin 1 at (73.50, 9.00)) | nerv `STATUS.md` item 6 |
| e-stop removed | unchanged | r7 |

Body volume: the mini body's big radii stay, `EDGE` 3 only on small features, as few lines as possible
(lymb §5.8 recommendation; body has no rule for a large non-rotating volume).

## 3. Hard numbers to reuse

- sheet `SHEET_T` 3.175, `R_IN` 3.175 (1t), `R_OUT` 6.350, `K` 0.44 — `mech_helpers.loon` L8-10
- densities: 5052-H32 2.68, 6061-T6 2.70, 7075-T6 2.81, steel 7.85 g/cm³
- coincident face guard ~0.05 mm on mating shell faces (rose commit `c6c6e76`)
- accent ring +0.8 mm proud — `waist.loon` L25
- vcad perf: superellipse `n <= 4.0`, 64 segments, `sqrt` not `pow` in ring loops; else boolean fallback and
  multi-minute stalls (rose brief §5). Exports that obey it run 4-9 s.
- eval gate to match: every assembly `vcad eval-json` zero bad, same part counts as the rose mini gates

## 4. Port path (no new Python)

All of r8 above is loon-native on rose's side. Frog's v2 CAD was not: `frog.py`, `legu.py`, `sizing.py`,
`linkage.py`, `fab/make.py`, `clash.py`, `bom.py`, `charts.py` were Python. They were deleted 2026-12-22; their
outputs under `frog/out/`, `frog/fab/<v>/` and `frog/BOM.csv` are frozen v2 artifacts (see FROG.md).

1. `frog/leg_r8.loon` and `frog/body_r8.loon`, built on `body/loon/mini/` helpers and params (copied
   constants, not the rose tree at runtime). Joint stations and drum radii come from the existing sizing
   outputs; the model does not re-derive them.
2. Shell lofts straight from the `torso.loon` / `leg.loon` pattern; no Python skin.
3. Fab exports (DXF nest, print split, mechanical CSV) from the same loon model, replacing the deleted
   `fab/make.py`.
4. Sizing, linkage and BOM analysis (was `sizing.py` / `linkage.py` / `bom.py`) is ported to Rust in `frog/sim`
   (`sizing`, `linkage`, `bom` bins; tested against the frozen v2 outputs). r8 analysis extends those modules.
5. lymb's `skin_v11.py` and `study/v11-silhouette/*.py` are still Python — do not copy the method in; if a
   lymb-style sleeve is ever wanted, re-express it as loon lofts like `torso.loon`.

## 5. Open decisions

1. Leg language: body loon (superellipse shell, barrel/socket reveal) — my recommendation — or lymb sleeves
   (circle + hidden slit)? Suggest body, since frog is a leg/body product and the reference part exists.
2. Accent: one orange ring per leg at the ankle collar, as `leg.loon` does, or none.
3. Body band: keep an orange band on frog's body or drop it with the old CMF.
4. Whether to adopt nerv+klik on this pass, or hold the mount at the HAT pattern and keep r7's cluster until
   klik is routed.

## 6. Not checked

- no shell/structure clearance, no drum/shell clash; four-bar range vs the shells is only the one
  pose in §7, not a sweep
- no mass or cost delta for folded channel + lofts vs plates + printed shell
- no print/DFM check on the lofted shells at frog's sizes
- knee torque not re-checked (mechanism unchanged, mass moves)
- body loon tree is unpushed; r8 needs it either copied into frog at a pinned commit or Cam pushing it

## 7. Four-bar built into `leg_r8.loon` — and the two things it forces

Parts added (all evaluate, 13/13): `knee_crank` 8.88 cm³, `shin_lobe` 11.37, `pushrod` 20.25,
`rod_ends` 7.99, `crank_pin` 1.15, `lobe_pin` 0.95. Constants from v2 `legu.py` (deleted; see git history): CR 38, CR2 45,
lobe 10° aft of the shin line, knee interior stops 40–138°, coupler 197.6 (stance closure with the
crank drawn parallel to the lobe: |K + (CR2−CR)·d| at th −38.7, kq 102.5). Positions are solved in
loon (circle-circle, no baked pin coordinates) at the mechanism's most extended knee, interior 138.

1. **The shells' pose is unreachable.** The covers are drawn with the shin in line with the thigh
   (interior 180). legu cannot reach that: there the lobe points 10° aft of vertical, |P2| = 155.9 and
   closure needs a coupler of at most 193.9 (dead centre) — the design rod is 3.7 mm too long to
   close. Shin-side shells need re-posing (42° at the 138 stop, 77.5° at stance) or the leg file is
   depicting a configuration the mechanism does not have.
2. **The lobe pin lands on the knee barrel wall, and both pitch motors want the hip axis.** Lobe pin
   is 45 from the knee with a 24 OD eye/12 boss, so it needs r≈57 clear; the barrel gives 46.5. Fit
   against the covers at that pose, leaked volume per part: crank 0.02 cm³ (0.2%), rod 1.55 (7.7%),
   lobe 1.30 (11%), rod end at the crank pin 0.49 (12%), rod end at the lobe pin 1.90 (48%) — 5.26
   of 50.6 cm³ out, all of it at the lobe pin and the rod's lower run. legu also puts the knee drive
   on the hip axis inboard of the hip motor, so the 72 mm hip drum is one can and this wants two
   coaxial ones (or the crank moved off the hip axis).
   Fix options: grow the shin-side knee housing to r≈58 locally, or shorten CR2 and re-derive the
   rod — not changed here, both move design numbers.
3. The rod clears the folded channels (thigh channel y ±13, rod tube y 13.5..25.5; zero intersection
   with either channel), and the y stack inboard→outboard is crank 4.0, rod eyes 14.5, tube 19.5,
   lobe 26.0.
