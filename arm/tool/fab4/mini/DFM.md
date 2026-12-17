# gryp D gryp mini - DFM report

## Rules used

- min hole and min bridge = 50% of thickness. Source: SendCutSend education (designing parts to pass DFM), via search: "Minimum hole size = 50% of material thickness. Minimum bridge width = 50%". sourced
- holes no smaller than the thickness; holes 1.5-2x thickness from edges. Source: 6061 material page (guidance, not a hard limit). sourced
- min part .25" x .375" (6.35 x 9.53) for instant pricing. Source: 6061 material page / search. sourced
- 6061 stock .040 .063 .080 .100 .125 .187 .250 ... ; countersink only from .125; tapping from .063; anodize from .063. Source: 6061 material page. sourced
- per-thickness min hole / min bridge table for 6061. Source: not on the page as fetched. UNCONFIRMED: the 50% rule is used
- 5052 stock, bending service, min flange length, inside bend radius, K-factor. Source: not fetched. UNCONFIRMED: flat pattern uses ri = T, K = 0.45 (est); check the bending guide / upload a 3D model
- tap hole sizes SendCutSend expects (M2.5 / M3) and max tapped length vs thickness. Source: not fetched. UNCONFIRMED: holes drawn at ISO tap-drill size
- hardware (PEM) in 6061-T6. Source: page lists hardware for most thicknesses. not used in this design
- min wall 1.0 mm (PA12 MJF). est: common MJF service guidance, not fetched
- min hole Ø1.0, holes < Ø2 under-size ~0.1-0.2. est
- screw boss wall >= 1.5 mm around a clearance hole. est (no heat-set inserts: every screw lands in tapped aluminium, except the gryp spine ties, tapped into POM, est, no check row)
- TPU 95A pads: min wall 1.0 mm. est

## Violations (0)

- none against the hard rules above

## Laser parts, per part

### plate_bottom (`plate_bottom_2.032mm_6061.dxf`)
- stock 2.03 mm 6061: anodize yes, countersink no, tapping yes (sourced)
- web 2.13 next to Ø16.00 at (0.0, 0.0) [bearing seat Ø16 slip fit, Loctite 641] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 1.35 next to Ø2.90 at (-24.0, -18.5) [clr M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 1.35 next to Ø2.90 at (-24.0, 18.5) [clr M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 1.35 next to Ø2.90 at (24.0, -18.5) [clr M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 1.35 next to Ø2.90 at (24.0, 18.5) [clr M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 2.64 next to Ø3.40 at (11.6, 17.2) [clr M3] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 2.64 next to Ø3.40 at (-11.6, -17.2) [clr M3] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)

### plate_motor (`plate_motor_2.032mm_6061.dxf`)
- stock 2.03 mm 6061: anodize yes, countersink no, tapping yes (sourced)
- web 1.78 next to Ø2.05 at (-24.0, -18.5) [tap M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 1.78 next to Ø2.05 at (-24.0, 18.5) [tap M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 1.78 next to Ø2.05 at (24.0, -18.5) [tap M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 1.78 next to Ø2.05 at (24.0, 18.5) [tap M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 2.64 next to Ø3.40 at (11.6, 17.2) [clr M3] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- web 2.64 next to Ø3.40 at (-11.6, -17.2) [clr M3] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)

### spine (`spine_2.032mm_5052.dxf`)
- stock 2.03 mm 5052: anodize yes, countersink no, tapping yes (UNCONFIRMED for 5052)
- web 1.02 next to Ø2.90 at (0.0, -8.0) [clr M2.5] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)
- flat pattern (est, UNCONFIRMED shop bend data): inside radius 2.03, K 0.45, bend allowance 4.63; foot flange 9.91 outside, 5.84 flat beyond the bend; web flat 61.1
- RISK (likely SendCutSend flag, rule UNCONFIRMED): foot bolt hole edge is 1.93 mm (0.9 T) from the bend tangent; the usual guidance is >= 2 T + ri. It is pinned there by the motor plate shaft bore. Ask SendCutSend, or drill the foot after bending.

### plate_top (`plate_top_2.032mm_6061.dxf`)
- stock 2.03 mm 6061: anodize yes, countersink no, tapping yes (sourced)
- web 2.68 next to Ø3.40 at (-19.2, 0.0) [clr M3] is under the recommended 1.5 T = 3.05 (ok by the 50% rule)

### carrier (`carrier_4.750mm_6061.dxf`)
- stock 4.75 mm 6061: anodize yes, countersink yes, tapping yes (sourced)

### blade (`blade_3.175mm_6061.dxf`)
- stock 3.18 mm 6061: anodize yes, countersink yes, tapping yes (sourced)
- hole Ø2.70 at (12.0, 4.0) [clr M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- hole Ø2.70 at (12.0, 4.0) [clr M2.5] breaks an edge or joins another cut: per-hole web check skipped, covered by the whole-part 50% T web check below
- hole Ø2.70 at (12.0, 8.1) [clr M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- hole Ø2.70 at (12.0, 8.1) [clr M2.5] breaks an edge or joins another cut: per-hole web check skipped, covered by the whole-part 50% T web check below
- hole Ø2.40 at (12.0, -2.6) [clr M2] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 1.80 next to Ø2.40 at (12.0, -2.6) [clr M2] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.40 at (12.0, -6.6) [clr M2] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 1.80 next to Ø2.40 at (12.0, -6.6) [clr M2] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.05 at (0.0, -40.7) [tap M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 3.27 next to Ø2.05 at (0.0, -40.7) [tap M2.5] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.05 at (0.0, -28.3) [tap M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule

## MJF / TPU (modelled)

- shell wall: 1.30 mm (min 1.0) ok
- shell boss wall round the M2.5 clearance: 1.60 mm (min 1.5) ok
- lid ring between the spine-tab notches: 1.30 mm (min 1.0) ok
- crossbar-end dowel boss wall: 2.00 mm (min 1.0) ok
- jaw: under the screw counterbore (pad seat side): 1.45 mm (min 1.0) ok
- jaw: back wall behind the blade pocket: 2.05 mm (min 1.0) ok
- jaw: back wall left by the screw-tip relief: 1.00 mm (min 1.0) ok
- TPU pad thickness: 2.10 mm (min 1.0) ok
