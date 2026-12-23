# nerv: bigger, split, or fewer parts? (2026-12-23)

**For the coordinator and rose. Nothing decided.** Area on both sides together, courtyards' boxes, nothing placed. "Measured" comes from the parts in `nerv.loon`, "estimate" is by hand.

## What has to fit

| | mm2 | |
|---|---|---|
| Parts drawn today | 15,554 | measured |
| Hot-swap transistors at ports 1-4 and 7 | 246 | measured |
| Four coils for the limbs: 1.4 mm wire, 16.5 turns, **26 x 10 x 10 mm** | 1,300 | by hand |
| Three coils for ports 5-7: 1.0 mm wire, 12.5 turns, 15 x 10 x 10 mm | 590 | by hand |
| Better shunts at `RS1`, `RS20` and the limbs (BVR) | 320 | measured |
| Floating supply for `U2` | 150 | estimate |
| Charging a port first: 1 A source, selection, comparators, minus today's port test | 350 | estimate |
| **Together** | **about 18,500** | |

**Coils:** wound air coils, 0.67 uH by formula, so that 0.6 stay after 5 % of tolerance and the copper underneath. No core, so nothing saturates. Powder cores don't do it: the choke's type (17 x 17 mm) has about 0.44 of its 1.1 uH left at 200 A, read off and extrapolated. No maker, no sample, nothing measured. They only fit in front (11 mm) and each needs its own hold. Hot at 10 A about 0.7 W per limb coil.

**How full?** The old board was 84 % full and that was tight. With room for tracks 75 to 78 % is realistic.

## 1. Bigger board

| | Filled |
|---|---|
| 90 x 125 mm | 85 %, as tight as the old one |
| **90 x 135 or 100 x 120 mm** | **79 to 80 %** |
| 90 x 140 or 100 x 126 mm | 76 % |

For it: no new connector, the whole stop chain on one board, one design. Against it: needs the room in the chest.

## 2. Split in two, behind the choke

The line runs through `VBUS48`, right after the breaker's choke `L10`.

| | What's on it | mm2 | Size at about 75 % |
|---|---|---|---|
| **Board A** | pack input, breaker, processor, supplies, CAN | about 8,800 | 90 x 70 |
| **Board B** | all seven ports with coils, brake bus, charging | about 10,500 | 90 x 80 |

*Estimate, about 500 mm2 of connectors on each included.*
- **Why there:** the breaker's fast loop ends at the choke (1 uH), so a few nH of connector behind it hardly count. Each port's fast loop stays whole on board B with its own capacitors. Cutting anywhere else goes through one of them. For multisim to confirm.
- **Moving only the processor and its supplies** saves too little: 2,900 mm2, and the power board still needs about 90 x 118.
- **What the connectors add in risk:**
  - Power: 32 A lasting, 64 A peaks. At least two contact pairs, each able to carry it alone. One loose contact heats up unnoticed, all loose = robot limp.
  - Signals: about 40, among them the stop line for every port. **Open has to mean off:** pull-downs on board B, stop line twice, plug that can't go in wrong or halfway.
  - Shorts between neighbouring contacts, 48 V next to logic: needs its own list of failures and audit's reading.
- Needs about twice the depth: 11 mm in front and 6 behind for each board, plus the plates.

## 3. Fewer parts

| | Saves mm2 | Who has to say yes |
|---|---|---|
| ~~One 1 uF and one 1 M per port for all three sense clamps~~ | 0 | **audit says no** (2026-12-23): an open one stays hidden and leaves all three pins bare |
| ~~Neighbouring ports share their 2.2 uF at the feed~~ | 0 | **audit says no** (2026-12-23): an open one stays hidden and weakens two ports |
| **The panel's 5 V converter (`U56`, `U63`, `U64`) leaves nerv:** the panel makes its own | **about 350** | agreed with kore, not drawn |
| **Together, realistic** | **350** | |
| 10 input clamps instead of 14 | 260 | audit, after multisim |
| 47 uF only at the two leg ports. Then a leg plug must not fit an arm port | 290 | coordinator, brake |
| Port 6 left out for the first robot (its nod is barred, its turn motor unplugged) | about 800 | coordinator, Cam: no neck movement then |

- **Kept although there are two of them:** both fast trips, both latches, both PNPs per gate, both brake plugs, two diodes in series, two dividers per port (nerv and brake board must not share one). In each case the second one is there because the first can fail unnoticed.
- **Everything together saves about 1,500. 90 x 110 would still be 89 % full.** So fewer parts alone isn't the answer.

## Working size (coordinator, 2026-12-23): one board, 90 x 135 mm

rose's box check: it fits, 3.4 mm to the nearest part. 100 x 120 and the split don't (`NARROW.md`, #192). **A proposal until the trial placement has worked.**

| Battery plug | Full, before the 350 mm2 | after |
|---|---|---|
| in a notch, 23 mm wide, 23 to 30 mm deep | 82 to 83 % | 81 to 82 % |
| **at the top edge, no notch** (rose checks the cable) | **78 %** | **77 %** |

## Recommendation (before rose's check)

**One board of about 90 x 135 mm (or 100 x 120), without the panel's converter.** About 18,150 mm2, 77 % full with the battery plug at the top edge. It adds no connector to the power path or the stop chain, and it's one board to check instead of two.

**If rose doesn't have that room but has depth: the split behind the choke.** Not a smaller board with safety parts left out.

Uncertain: coils (no sample), charging circuit and floating supply (not drawn), and whether everything tall finds a place in front. A trial placement on the chosen size comes before any promise.
