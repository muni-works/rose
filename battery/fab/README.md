# hart proto fab package (rev D, 2026-12-16)

Generator note: the Python generator was removed under the no-Python rule; the STL, DXF, wiring and fit artifacts here are the checked-in rev D outputs. Native CAD sources are `battery/cad/*.loon` (including `skul-weld-jig.loon` for the head jig).
Nothing has been sent to a shop, printed or ordered.

## Is it ready for fab?

**Ready now — a fit-check proto with dummy cells (no live cells):**
| file | what | process |
|---|---|---|
| `<pack>/case-base.stl`, `case-lid.stl` | case, base/lid split, gasket groove + tongue, 4 × M3 heat-set bosses, guide rails, pawl keeper, connector window, 5 LED windows + button, Ø8 vent seat, 1.0 mm relief panel | P1S PETG-CF for fit; PA12 MJF (V-0 grade asked of the shop) for real packs |
| `<pack>/holder-*.stl` | cell holders, Ø21.4 pockets 4 deep, Ø16 weld windows, 22.0 pitch | same |
| `<pack>/strips.dxf` | every series link, true size, face A/B layers, sense tabs; node labels on NOTE | laser/waterjet 0.3 Cu + 0.1 Ni clad (mini 0.15 Ni) |
| `<pack>/wiring.csv` | series order: node → cells → face → link → BMS sense pin | build traveler |
| `<pack>/fit.json` | outer size, split height, P1S check, **clash = 0.0 cm³** cells + holders vs case and lid | — |
| `../renders/render-<pack>-fab.png` | the print files, lid lifted (render) | — |

All STLs are watertight single bodies; all three packs fit the P1S bed (250 mm).

**Outer size grew** from the rev B study model (gasket lips + boss zone): mini 84 × 88 × 37, pro 178 × 88 × 73,
max 139 × 81 × 168 mm. These replace the DESIGN.md / shop-draft sizes for the robots' bays.

**Not ready — blocks a live-cell build:**
1. **BMS envelope and mounting**: rev D reserves a placeholder 110 × 66 × 11 mm [est] pocket (Daly-class). The chosen
   `hart-bms-lv` rev C (head, 66 × 20 mm; its mini variant is parked, `../BMS.md` §2) and the head pack CAD supersede that for head; `hart-bms-hv`
   (pro/max) is schematic-only with no board layout. The mini/pro/max cases, holders and wiring have not been
   re-checked against the final BMS and harness. *Buying or laying out boards is Cam's go.*
2. **AS150U panel cut-out** (32 × 18 mm reserved, [est]) and the floating mount in the robot bay: confirm on the
   Amass drawing.
3. **Fuse** part number frozen (MIDI 58 V, 1 kA interrupt) and its holder footprint added to the end zone.
4. **Max tier crossing**: the link from group 6 (tier 0) to group 7 (tier 1) is a side strap bolted at the wall
   (noted in `max/wiring.csv`); it has no geometry yet.
5. **mini gauge**: **open again**, the mini variant is parked (`../BMS.md` §2). Was: resolved by the `hart-bms-lv` mini variant (BQ76952 coulomb counter, I²C on J5, charger DNP);
   the standalone BQ34Z100 board is dropped. The mini case still needs a mechanical fit check against that board.
6. **Insulation and creepage review** of the 50 V pack (fishpaper map, strip-to-case distance) by someone who has
   built packs.
7. **Robot side** (not this package): the bay's spring pawl and pushrod, the connector float mount, and the
   2-bay ORing board (LM5050-1 class) PCB. Those belong to the frog / rose / nerv sessions.

**Not ready — blocks shipping any pack to a customer:** UN38.3 per design, the Ohio Li-ion storage permit
(2025 OFC 105.5.53), hazmat training, carrier DG account (README §6, DESIGN §7). Those need professionals and Cam.

## Proto build (first article, per pack: 2 fit-check + 2 live, after 1–3 above)
1. Print base, lid, holders. Heat-set 4 × M3 inserts. Check fit with 21700 dummies (aluminium Ø21 × 70 rods).
2. Cut strips from `strips.dxf`. Load matched cells (BUILD.md step 1–2) into holders, polarity per `wiring.csv`.
3. Weld links face A, then face B. Pull-test coupon. Sense leads to each node tab in `wiring.csv` order.
4. BMS, fuse, connector, LEDs, NTCs. Pre-close test (BUILD.md step 6). Close with 1.5 mm silicone cord.
5. EOL test (BUILD.md step 8). Log everything against the serial.

## Proto shopping list (for Cam's go; nothing ordered)
| item | qty for 2 + 2 of each pack | note |
|---|---|---|
| Molicel P50B | 2·(2+12+24)+10 spare = 86 | matched lots |
| hart-bms-lv rev C PCBA (head only; mini parked) | 5 | **DO NOT ORDER, on fab hold (see `electronics/hart-bms-lv/fab/FAB_README.md`)**; JLCPCB; head charger fitted, mini DNP |
| hart-bms-hv (pro/max) | — | schematic only; no layout or fab yet |
| Amass AS150U pairs | 8 | |
| MIDI 58 V 100 A / 150 A + holders | 3 / 3 | |
| Cu/Ni clad strip 0.3+0.1, Ni strip 0.15 × 8 | 1 m / 1 m | or cut parts from strips.dxf |
| M3 heat-set inserts, M3 × 8 screws, 1.5 mm silicone cord, Ø8 adhesive vent, fishpaper rings, NTC 10k | lot | |
| prints (PA12 MJF) | 4 cases + holders per pack | |
