# nx-hat mechanical / footprint notes

Footprints in `lib/nxhat.pretty/`:
- `M2_M_Key_2242_TE_2199230.kicad_mod` (J31). The geometry is a placeholder. Do not fab from it.
- `Samtec_FTSH-120-01-L-DV-K_VBAT.kicad_mod` (J40). The land pattern comes from Samtec's drawing.

## J31 M.2 M-key 2242 socket

**Part number problem.** TE 2199230-4 is **not an M-key part**. TE's product page lists it as "M.2 0.5PITCH 4.2H KEY E", 67 positions, 21.9 x 8.7 x 4.2 mm. Its customer drawing is C-2199230 rev B3. The PDF was fetched, but its text could not be extracted. Pick a real M-key 4.2H socket before layout. Candidates are Amphenol MDT420M02001 and the TE M-key equivalent [verify]. After that, rename the footprint and replace the pad geometry with numbers from that part's drawing.

What the footprint encodes:

| item | value | source |
|---|---|---|
| pad numbering | 1..75, 59-66 absent (M key). 67 signal pads | PCI-SIG M.2 pinout (M key removes 59-66) [verify section/figure; spec not on disk] |
| pin pitch | 0.5 mm per side; odd and even sides offset 0.25 mm. Pin n at x = (n-38) x 0.25 mm, so pin 1 is at -9.25 and pin 75 at +9.25 | M.2 0.5 mm pitch, 75 positions. Card width 22 mm [verify] |
| key centre | x = +6.125 mm (centre of pins 59-66) | derived from the numbering above [verify against spec key dimension] |
| pad size | 0.30 x 1.20 mm | [verify] (placeholder) |
| row y | odd row y = -1.0 mm, even row y = +1.0 mm | [verify] (placeholder) |
| hold-down pads "MP" | 1.6 x 2.2 mm at x = ±11.3 mm | [verify] (placeholder) |
| standoff | PTH, 2.5 mm drill, 5.0 mm pad, at (0, 42.0) from the pad-row centreline. Fits an M2 press-in standoff or nut | 2242 = 42 mm card. The 42 mm datum is the card contact edge, which sits inside the socket and is not on the pad centreline [verify offset from socket drawing] |
| F.Fab | socket body 22 x 5.2 [verify], plus 22 x 42 card area | |
| F.CrtYd | -12.6..12.6 x -3.1..44.8 mm, covering the socket and the card | |

Pin check against nx_hat.loon: J31 uses 45 pins. All 45 exist in the footprint (script check: 0 missing).

## J40 hat header, Samtec FTSH-120-01-L-DV-K

Sources (local copies in /private/tmp/claude-501/s/045372448964/scratchpad/conn/):
- `samtec_fp2/fp.pdf`: "RECOMMENDED PCB LAYOUT FOR FTSH-1XX-XX-XXX-DV-XXX", rev H, fig 1. Pad 0.029" = **0.74 mm** wide. Pitch 1.27 mm. Overall row span 0.270" = **6.86 mm**, so the half span is 3.43 mm. Pad length 0.110" = **2.79 mm**. This gives pad centres at x = ±2.035 mm and an inner row-to-row gap of **1.28 mm**. [verify that 2.79 is the pad length; reading it from text extraction alone is ambiguous]
- `samtec_cat/ftsh_smt.pdf`: Voltage Rating **280 VAC / 396 VDC**, current 3.4 A per pin (2 pins powered). 54 V VBAT is well inside the connector rating.
- Hold-downs: plain -DV-K has no board-lock or hold-down pads. Those come only with -EL and -A options (`samtec_mkt/ftsh_mkt.pdf`). -K is the polyimide pick-and-place pad. **The VBAT-to-hold-down spacing does not apply: there are no hold-down pads.**
- The KiCad stock `PinHeader_2x20_P1.27mm_Vertical_SMD` uses 2.4 x 0.74 pads at ±1.95 (1.5 mm inner gap). The custom footprint uses Samtec's land instead.

### Spacings (copper to copper, pads 5 and 6 removed)

| pair | gap |
|---|---|
| pin 3 (VBAT) to pin 7 (+5V_HAT), same row | 2.54 - 0.74 = **1.80 mm** |
| pin 4 (VBAT) to pin 8 (+5V_HAT), same row | **1.80 mm** |
| pin 3 to pin 8 / pin 4 to pin 7, diagonal | sqrt(1.28² + 1.80²) = **2.21 mm** |
| pin 1/3 to pin 2/4 across rows | 1.28 mm (all VBAT, no issue) |
| normal adjacent pads (reference) | 0.53 mm |

IPC-2221B Table 6-1, 51-100 V: B1 internal 0.1 mm, B2 external uncoated (sea level) 0.6 mm, B4 external coated 0.13 mm. [verify: these values are from memory; the standard is not on disk]. The minimum gap is 1.80 mm, which is 3x the B2 requirement. Even with pins 5 and 6 populated, the gap would be 0.53 mm, which fails B2 (0.6 mm) uncoated. Removing pins 5 and 6 is required, and with them removed the layout passes. FTSH is adequate, so no 2.0 mm alternative is needed. Keep VBAT traces off the pin 5/6 area and route them outward from pins 1 to 4.

### J40 pin assignment (from nx_hat.loon)

| pin | net | pin | net |
|---|---|---|---|
| 1 | HAT_VBAT | 2 | HAT_VBAT |
| 3 | HAT_VBAT | 4 | HAT_VBAT |
| 5 | (no pad) | 6 | (no pad) |
| 7 | +5V_HAT | 8 | +5V_HAT |
| 9 | GND | 10 | GND |
| 11 | HAT_USB_DP | 12 | GND |
| 13 | HAT_USB_DN | 14 | GND |
| 15 | ETH_A_P | 16 | GND |
| 17 | ETH_A_N | 18 | GND |
| 19 | ETH_B_P | 20 | GND |
| 21 | ETH_B_N | 22 | GND |
| 23 | HAT_TX | 24 | ID_SDA |
| 25 | HAT_RX | 26 | ID_SCL |
| 27 | HAT_SCK | 28 | GND |
| 29 | HAT_MOSI | 30 | GND |
| 31 | HAT_MISO | 32 | GND |
| 33 | HAT_CS | 34 | GND |
| 35 | HAT_SYNC | 36 | GND |
| 37 | ESTOP_STATE | 38 | GND |
| 39 | NC | 40 | GND |

Footprint has 38 pads. J40 uses 37 pins, and all of them exist in the footprint. Pin 39 is an unused pad. Update the J40 footprint field in the loon to `nxhat:Samtec_FTSH-120-01-L-DV-K_VBAT`. That edit was not made here.
