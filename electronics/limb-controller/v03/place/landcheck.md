# nerv v0.3 land-pattern check (read-only)
Datasheets fetched from ti.com/lit/ds/symlink, text + rendered pages. Coordinates: footprint convention, mm, pad 1 at -x/-y.
Convention: TI "(x)" between pad rows = pad-centre to pad-centre.

## U1 TPS48111QDGXRQ1 -> nerv:TI_DGX0019A_VSSOP-19 : MATCH
SLUSEE5E (Jan 2022, rev Apr 2026). Fig 5-1 / Table 5-1 p.5-6; DGX0019A outline p.47, land p.48 (4226944/A).
- TI: 20 positions numbered 1-10 left (down), 11-20 right (up); pin 16 removed (Fig 5-1 goes 15 PU -> 17 CS-). 0.5 pitch, pad 1.45 x 0.3, rows (4.4) c-c. No exposed pad drawn.
- Footprint: 19 pads, "16" absent, x = +-2.2 (4.4 c-c), 0.5 pitch, 1.45 x 0.3, pad 1 top-left, 20 top-right. No EP. All match.

## U27 ISOUSB211DPR -> nerv:TI_DP0028A_SSOP-28_7.5x10.3mm_P0.65mm : MISMATCH (row pitch)
SLLSFC5D (Nov 2021, rev Apr 2025). DP0028A-C02 outline p.39, land p.40 (4231707/A 03/2025).
- TI IPC-7351 standard: 28X (2) x (0.45), 26X 0.65 pitch, rows (9.3) c-c, (7.3) inner gap (2 + 7.3 = 9.3 confirms c-c).
  HV/isolation option: 28X (1.65) x 0.45, (9.85) c-c, (8.2) inner gap.
- Footprint: 2.0 x 0.45 at x = +-4.70 -> 9.4 c-c, 7.4 inner gap. Off by +0.1 mm (each row 0.05 out). Pitch, size, numbering (1 top-left, 14 bottom-left, 15 bottom-right, 28 top-right) match.
- Impact small (0.05 mm toe shift), but the "assumed" value in OPEN.md is now read: use 9.3.
Corrected table (IPC standard): size 2.000 x 0.450 for all
  n=1..14 : x=-4.650, y=-4.225+0.65*(n-1)
  n=15..28: x=+4.650, y=+4.225-0.65*(n-15)
  (HV option if creepage wanted: size 1.650 x 0.450, x=+-4.925.)

## U22 TPS26750SRSMR -> Package_DFN_QFN:QFN-32-1EP_4x4mm_P0.4mm_EP2.9x2.9mm : MISMATCH (EP + pad length)
SLVSH67 (Sep 2024, no rev letter). RSM0032B outline p.65, land p.66 (4219108/B).
- TI: body 4.0, 0.4 pitch, 32X (0.55) x (0.2), rows (3.85) c-c, package EP 2.8 +-0.05, land EP (2.8) square. Pin 1 left-top, 1-8 left, 9-16 bottom, 17-24 right, 25-32 top.
- KiCad: 0.7 x 0.2 at +-2.0 (outer edge 2.35 vs TI 2.20; inner edge 1.65 both). EP 2.9 x 2.9 (TI 2.8) -> EP-to-pad gap 0.20 vs TI 0.25. Numbering/pin-1 match.
Corrected table: signal pads 0.55 x 0.20 (rotated 0.20 x 0.55 on top/bottom)
  1..8  : x=-1.925, y=-1.4+0.4*(n-1)          size 0.55x0.20
  9..16 : x=-1.4+0.4*(n-9),  y=+1.925         size 0.20x0.55
  17..24: x=+1.925, y=+1.4-0.4*(n-17)         size 0.55x0.20
  25..32: x=+1.4-0.4*(n-25), y=-1.925         size 0.20x0.55
  33 EP : 0,0 size 2.80x2.80 (TI shows 0.2 vias; KiCad paste split 4x1.17 can stay, rescale to ~2x2 grid of 1.12)

## U21 TPD4S480RUKR -> Package_DFN_QFN:QFN-20-1EP_3x3mm_P0.4mm_EP1.65x1.65mm : MISMATCH (pads + EP)
SLVSH00 (Nov 2024, no rev letter). RUK0020B outline p.25, land p.26.
- TI: body 3.0, 0.4 pitch, 20X (0.6) x (0.2), rows (2.8) c-c, package EP 1.7 +-0.05, land EP (1.7). Pin 1 left-top, 1-5 left, 6-10 bottom, 11-15 right, 16-20 top (16 at right end).
- KiCad: 0.85 x 0.2 at +-1.45 (outer 1.875 vs 1.70, inner 1.025 vs 1.10), EP 1.65 (TI 1.7). Numbering matches.
Corrected table:
  1..5  : x=-1.4, y=-0.8+0.4*(n-1)  size 0.60x0.20
  6..10 : x=-0.8+0.4*(n-6), y=+1.4  size 0.20x0.60
  11..15: x=+1.4, y=+0.8-0.4*(n-11) size 0.60x0.20
  16..20: x=+0.8-0.4*(n-16), y=-1.4 size 0.20x0.60
  21 EP : 0,0 size 1.70x1.70
(Both U21/U22 KiCad lands are generic IPC and will likely solder; differences are 0.05-0.18 mm. DNP parts.)

## U29 TPS16630PWPR -> Package_SO:HTSSOP-20-1EP_4.4x6.5mm_P0.65mm_EP3.4x6.5mm_Mask2.75x3.43mm_ThermalVias : MISMATCH (pads + mask opening)
SLVSET9G (Sep 2018, rev Apr 2026). PWP0020T outline p.41, land p.42, stencil p.43 (4224598/A 10/2018).
- TI package thermal pad: 2.16-2.96 (x) by 2.21-2.96 (y). Land: 20X (1.5) x (0.45), 0.65 pitch, rows (5.8) c-c; pad 21 metal (3.4) x (6.5) (note 9), solder-mask-defined opening (2.96) x (2.96); 0.2 vias at (1.3) pitch. Stencil 2.96x2.96 @0.125 mm.
- KiCad: 1.575 x 0.40 at +-2.8625 (5.725 c-c); EP copper 3.4 x 6.5 (match); mask opening 2.75 x 3.43 (TI 2.96 x 2.96); vias 3x5 at 1.3 (consistent). Numbering/pin-1 match.
Corrected table:
  1..10 : x=-2.90, y=-2.925+0.65*(n-1)  size 1.50x0.45
  11..20: x=+2.90, y=+2.925-0.65*(n-11) size 1.50x0.45
  21    : copper 0,0 3.40x6.50; mask opening 0,0 2.96x2.96; paste 2.96x2.96 (0.125 stencil); vias x in {-1.3,0,1.3}, y in {-2.6,-1.3,0,1.3,2.6}
So PowerPAD answer for OPEN.md: exposed pad max 2.96 x 2.96, land opening 2.96 x 2.96 on 3.4 x 6.5 copper.

## J20 Hirose DF40C-40DS-0.4V -> Connector_Hirose_DF40:Hirose_DF40C-40DS-0.4V_2x20_P0.4mm : UNVERIFIED
Hirose catalog URL (the one in the KiCad descr) returned "Forbidden" to curl; alternate mirrors were not fetched (blocked in this session). Nothing compared against Hirose's drawing.
- Footprint as-is (for reference only): 40 pads 0.2 x 0.7, 0.4 pitch, x=-3.8..+3.8, odd row y=+1.54, even y=-1.54 (3.08 c-c), pad 1 at (-3.8,+1.54); descr states stacking height 1.5 mm.
- Per-contact current rating and mating plug stacking heights: UNVERIFIED (not read). Need the DF40 catalog PDF fetched manually.
