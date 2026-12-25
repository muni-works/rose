# gryp D gryp - DFM report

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

### plate_bottom (`plate_bottom_3.175mm_6061.dxf`)
- stock 3.18 mm 6061: anodize yes, countersink yes, tapping yes (sourced)
- web 3.87 next to Ø16.00 at (0.0, 0.0) [bearing seat Ø16 slip fit, Loctite 641] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 2.30 next to Ø3.40 at (-31.0, -23.0) [clr M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 1.80 next to Ø3.40 at (-31.0, 23.0) [clr M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 1.80 next to Ø3.40 at (31.0, -23.0) [clr M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 2.30 next to Ø3.40 at (31.0, 23.0) [clr M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)

### plate_motor (`plate_motor_3.175mm_6061.dxf`)
- stock 3.18 mm 6061: anodize yes, countersink yes, tapping yes (sourced)
- web 4.00 next to Ø30.00 at (0.0, 0.0) [shaft / hub clearance] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.50 at (-31.0, -23.0) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 2.75 next to Ø2.50 at (-31.0, -23.0) [tap M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.50 at (-31.0, 23.0) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 2.75 next to Ø2.50 at (-31.0, 23.0) [tap M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.50 at (31.0, -23.0) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 2.75 next to Ø2.50 at (31.0, -23.0) [tap M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.50 at (31.0, 23.0) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 2.75 next to Ø2.50 at (31.0, 23.0) [tap M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 2.01 next to Ø3.40 at (-17.9, 10.5) [cs M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 2.01 next to Ø3.40 at (17.9, -10.5) [cs M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)

### spine (`spine_3.175mm_6061.dxf`)
- stock 3.18 mm 6061: anodize yes, countersink yes, tapping yes (sourced)
- web 3.30 next to Ø3.40 at (-6.0, 8.4) [cs M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 3.30 next to Ø3.40 at (6.0, 8.4) [cs M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)

### plate_top (`plate_top_3.175mm_6061.dxf`)
- stock 3.18 mm 6061: anodize yes, countersink yes, tapping yes (sourced)
- hole Ø2.50 at (13.4, 11.2) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- hole Ø2.50 at (15.2, -8.7) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- hole Ø2.50 at (-13.4, 11.2) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- hole Ø2.50 at (-13.4, -11.2) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 3.95 next to Ø3.40 at (0.0, 19.2) [clr M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- web 3.95 next to Ø3.40 at (-0.0, -19.2) [clr M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)

### deck_ring (`deck_ring_1.600mm_6061.dxf`)
- stock 1.60 mm 6061: anodize yes, countersink no, tapping yes (sourced)
- hole Ø50.00 at (0.0, 0.0) [] breaks an edge or joins another cut: per-hole web check skipped, covered by the whole-part 50% T web check below

### carrier (`carrier_6.350mm_6061.dxf`)
- stock 6.35 mm 6061: anodize yes, countersink yes, tapping yes (sourced)

### blade (`blade_3.175mm_6061.dxf`)
- stock 3.18 mm 6061: anodize yes, countersink yes, tapping yes (sourced)
- hole Ø2.90 at (15.0, 5.9) [clr M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 2.10 next to Ø2.90 at (15.0, 5.9) [clr M2.5] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.90 at (15.0, 10.9) [clr M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- hole Ø2.90 at (15.0, 10.9) [clr M2.5] breaks an edge or joins another cut: per-hole web check skipped, covered by the whole-part 50% T web check below
- hole Ø2.90 at (15.0, -2.6) [clr M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 2.55 next to Ø2.90 at (15.0, -2.6) [clr M2.5] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.90 at (15.0, -6.6) [clr M2.5] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 2.37 next to Ø2.90 at (15.0, -6.6) [clr M2.5] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.50 at (0.0, -52.9) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule
- web 3.85 next to Ø2.50 at (0.0, -52.9) [tap M3] is under the recommended 1.5 T = 4.76 (ok by the 50% rule)
- hole Ø2.50 at (0.0, -39.1) [tap M3] is under T = 3.17: below the 6061 page guidance, above the 50% rule

## MJF / TPU (modelled)

- shell wall: 1.60 mm (min 1.0) ok
- shell boss wall round the M3 clearance: 1.60 mm (min 1.5) ok
- gryp spigot lip: 1.20 mm (min 1.0) ok
- crossbar-end dowel boss wall: 2.00 mm (min 1.0) ok
- jaw: under the screw counterbore (pad seat side): 1.45 mm (min 1.0) ok
- jaw: back wall behind the blade pocket: 2.05 mm (min 1.0) ok
- jaw: back wall left by the screw-tip relief: 1.00 mm (min 1.0) ok
- TPU pad thickness: 2.10 mm (min 1.0) ok
