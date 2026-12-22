# hart — the muni battery line: hart mini / hart pro / hart max

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../electronics/BEFORE_FIRST_SESSION.md).

> **rev D (2026-12-20):** detailed design in `DESIGN.md`, own BMS in `BMS.md` (`electronics/hart-bms-lv` for head; mini parked,
> `hart-bms-hv` schematic for pro/max), head pack in `SKUL-PACK.md`, Cleveland line in `BUILD.md`, `BOM.csv`, CAD sources in
> `cad/*.loon`, renders `renders/render-*-{closed,open,fab}.png`. Where DESIGN.md differs from this file, DESIGN.md wins.

Design and investigation only. Nothing ordered, quoted, built or tested. No pack exists.
Every figure is tagged: **[repo]** read from a repo file, **[page]** read from a vendor or regulator page
(URL + date in `SOURCES.md`), **[est]** an estimate, **[unverified]** from memory or a search snippet.
Numbers: `out/sizing.txt` and `out/sizing.json`.

## 1. The packs

| | mini | pro | max |
|---|---|---|---|
| configuration | 2S1P | 12S1P | 12S2P |
| cell | Molicel P50B 21700 (5.0 Ah, 60 A) [page] | Molicel P50B 21700 (5.0 Ah, 60 A) [page] | P50B, 24 cells |
| energy (nameplate) | 36 Wh | 216 Wh | 432 Wh |
| mass | 0.24 kg [est] | 1.24 kg [est] | 2.23 kg [est] |
| nominal / max / cutoff | 7.2 / 8.4 / 7.0 V (3.5 V/cell, see 2) | 43.2 / 50.4 / 36.0 V | 43.2 / 50.4 / 36.0 V |
| pack thermal limit, continuous (sealed, +15 K) [est, DESIGN.md §2] | 9.8 A | 7.3 A | 12.2 A |
| BMS trip after 1 s (BMS.md §4) | parked, see BMS.md §2 | 60 A | 100 A |
| BMS trip after 100 ms (BMS.md §4) | parked | 80 A | 120 A |
| connector, continuous | XT30 ~30 A [unverified] | AS150U-F 70 A, 140 A for 1 min [page, SOURCES.md] | same as pro |
| brick size (model) | 62 × 86 × 36 mm (model reuses the 86 mm width; real mini is ~76 × 44 × 23) | 172 × 86 × 58 mm | 172 × 86 × 102 mm |
| connector | XT30-class keyed LV (must not mate HV) | AS150U-class + 2 signal | same as pro |
| US ground regime | 49 CFR 173.185(c) small battery | 173.185(c)(1)(iv) highway-only ≤ 300 Wh | **Class 9 fully regulated** |
| USPS | mailable (≤ 100 Wh) | not mailable | not mailable |

Pro and max differ only by parallel count: same 12S stack, same connector, same BMS family, same
charger. One 12S brick *could* serve everything (frog max = 2 pro, rose = 2–3 pro), but that needs
ORing in the robot and buys nothing electrically; the reason to keep max is one bay instead of two.
The reason to drop max is shipping: 432 Wh is over the 300 Wh highway exception and becomes fully
regulated Class 9 (section 6). **This is Cam's call (decision D1).**

### kywy voltage
LX-225 working voltage "6-8.4V", stall 4 A, idle 100 mA, 25 kg·cm at 7.4 V — from a search snippet of
hiwonder.com/products/lx-225 (the page itself returned 429) and RobotShop [unverified]. That is 2S.
3S (12.6 V) would over-volt the servos. So mini is 2S. Re-check on Hiwonder's page before release.

## Robot → pack

| robot | pack | count | Wh | stand W | walk W | stand h | walk h | peak A (pack) | source |
|---|---|---|---|---|---|---|---|---|---|
| kywy | mini | 1 | 36 | 12 | 30 | 2.5 | 1.0 | 38 | [est] |
| frog mini | pro | 1 | 216 | 59 | 108 | 3.1 | 1.7 | 38 | W [repo] frog/out/sizing.json @bfa4723; peak [est] |
| frog pro | pro | 1 | 216 | 59 | 120 | 3.1 | 1.5 | 51 | same |
| frog max | max | 1 (or 2 pro) | 432 | 85 | 214 | 4.3 | 1.7 | 76 | same |
| rose mini | max | 1 | 432 | 75 | 121 | 4.9 | 3.0 | 51 | mass 18 kg [repo] family.py; W [est] |
| rose full | max | 2, two bays | 864 | 150 | 293 | 4.9 | 2.5 | 51 each | mass 55.5 kg EST [repo]; W [est] |
| cortex head | its own 3S1P 21700, ~50 Wh, internal, not swappable | 1 | 50 | | | | | | head/SPEC.md [repo] |
| lymb arms | none (mains) | | | | | | | | |

Runtime hours use 85 % usable energy and are **estimates, not claims**. Rose has no power budget in the
repo (only `batt_kwh` 0.30 / 0.60); the rose rows are frog-style estimates: electronics + holding +
0.30 mech CoT at 0.7 m/s / 0.8. Rose full at 864 Wh is over family.py's 600 Wh target; 3 pro (648 Wh,
3.7 kg) is the closer fit if Cam prefers one brick size. Peaks are guesses at hop / stand-up bus power
divided by the near-empty voltage; frog's hop is power-limited at half no-load speed [repo], which bounds it.
The cortex head charges from the body pack through the dock pads (20 V / 5 A) [repo].

## 2. nerv checks (rose `claude/nerv-review` @7fca226, `review/decisions.md`)

| check | mini | pro / max |
|---|---|---|
| inside nerv 7–58 V | 8.4 V max OK. **Empty 2S is 6.0 V, under nerv's 7 V floor:** set BMS UV and nerv cutoff to 3.5 V/cell (7.0 V); loses ~10 % of capacity. Or ask nerv for a 6 V floor (D4) | 36.0–50.4 V, OK |
| brake | none | **none on any nerv revision** (nerv, 2026-12-22); a hardware brake is being designed. It must never turn on with a healthy pack: above 52.5 V with tolerance |
| charge target | — | 4.15 V/cell (49.8 V) by default: better cycle life [est] |
| 13S? | — | **no**: 54.6 V full is already where torc's voltage fault can act. 12S is the ceiling |
| regen is charge current | yes | P50B charge limit is far below its 60 A discharge [unverified: check sheet]. Today none reaches the pack: nerv's input diode blocks it. Limits for a later two-way input: `BMS.md` §5, at most 5 A pro and 10 A max |
| connector current | XT30 ~30 A [unverified] > 20 A cont | nerv input is XT60 [repo] (~60 A, unverified) at ~45 A hot-swap per board. Pack side AS150U-F (70 A continuous, 140 A for 1 min [page]) feeds **one nerv**. Two nervs on one pack aren't supported: overloaded together they can draw 140–180 A for part of 0.5 s, and the 120 A trip would drop the whole robot |
| S12 (no HV into servos) | LV pack connector physically different from HV | HV connector does not mate LV |

Multi-pack robots (rose full, or frog max on 2 pro): **ideal-diode ORing per bay** in the robot harness
(a small board, not on nerv). It gives hot swap without power loss and stops a full pack dumping into
an empty one; it blocks regen into the packs, so the robot needs its own brake. Recommended.
**Not allowed yet: two max packs in parallel.** The short-circuit current (up to about 2,400 A, calculated) is beyond the pack fuse and nerv's input fuse. See DESIGN.md §3.
Single-bay robots power down on swap (the cortex head rides through on its own 3S cell).

## 3. The brick

- **Enclosure:** PC/ABS shell (printed for protos, molded at volume), printed cell holders, nickel strip;
  foam pads; IP54 target [est] (sealed, gasketed lid, connector sealed when mated). No vents: losses are
  small at walking current (pro at 3 A: ~1 W I²R [est]); peaks are short. Thermistors on the cells.
- **Latch:** spring pawl in the robot bay, button on the brick top (yellow in the renders), brick slides
  in along x and blind-mates the end connector. Same latch for pro and max (max is taller only).
- **Connector:** one power + signal blind-mate. Signal: CAN H, CAN L, and a short "first-break" sense pin
  so the BMS (and nerv) see a pull before the power blades break. Pro/max: AS150U-class. Mini: XT30-class.
- **Fuel gauge:** 5 LEDs + press button on the side; the same SOC is on CAN.
- **Main fuse:** pack-internal MIDI-style fuse (pro 100 A, max 125 A; part numbers in DESIGN.md §3) as a
  backstop to the BMS FETs.
- **Switch:** BMS soft switch (button / CAN wake) for on/off; no high-current mechanical switch.
  Shipping mode = BMS FETs off; spare ships at storage SOC.
- **Renders:** `renders/render-{mini,pro,max}-{closed,open,fab}.png` — renders of the study/fab CAD
  (`cad/pack-*.loon`). Not a design release.

## 4. BMS

Requirements: 12S (pro/max) and 2S (mini) Li-ion; common port (charge = discharge = regen); OV/UV/
charge-OC/discharge-OC/short/over- and under-temperature; precharge or soft-start into nerv's input caps
(nerv has its own hot-swap, so pack precharge is optional); balancing ≥ 50 mA passive, active preferred
for 2P; storage/ship mode with < 100 µA drain [est]; CAN with a **documented** frame list giving SOC,
voltage, current, temperature, faults and a "about to open" warning. nerv reads it on its CAN uplink;
if the BMS protocol is proprietary, nerv firmware carries a decoder per BMS.

| candidate | fit | CAN | price | read |
|---|---|---|---|---|
| JK-PBD6A16S10P (8–16S, 100 A, 0.6 A active) | max / pro | CAN listed | $113.50–173.72 | shop.jkbms.com, 2026-12-16 [page] |
| Daly smart BMS 7–17S, 40–100 A, CANBUS + BT | pro | CANBUS | $42.80–63.90 | bmsdaly.com, 2026-12-16 [page] |
| Orion BMS Jr (1–16S, 60 V max) | dev reference: programmable, documented CAN | CAN 2.0B | $460 with CAN, sensor extra | orionbms.com, 2026-12-16 [page] |
| ENNOID Master-LV + LTC681x | open source, VESC-tool CAN | isolated CAN | orders halted until Jan 2027 | ennoid.me, 2026-12-16 [page] |
| 2S BMS + BQ34Z100-G1 gauge (2 mΩ shunt, I²C) | mini | none (gauge over I²C to kywy carrier) | gauge IC price behind TI login | ti.com, 2026-12-19 [page]; was to be replaced by a hart-bms-lv mini variant, now parked (BMS.md §2) |

Pick (superseded 2026-12-18/19): **own BMS in `BMS.md`** — `hart-bms-lv` rev C for head (fab package in
`electronics/hart-bms-lv/fab/`, on fab hold; mini parked, BMS.md §2), `hart-bms-hv` schematic for pro/max (no layout/fab yet). Daly/JK remain bench
bridges only; regen contract and hart-can v0 are in `BMS.md` §5–6.

## 5. Chargers (no price page could be read; all [unverified])

| pack | pick | price |
|---|---|---|
| mini | in-robot: kywy's carrier already has a 2S charger [repo]; spare: 8.4 V 2 A brick | ~$10–15 [unverified] |
| pro / max | generic 50.4 V 5 A CC/CV with the same connector, bundled | ~$40–70 [unverified] |
| pro / max, option | Grin Cycle Satiator (programmable, can charge to 4.15 V/cell) | ~$300–350 [unverified] |
| head | USB-C PD in the head (BQ25713-class) [repo] | — |
Any charger must be set to stop at 50.4 V (or 49.8 V in robot mode) and must not mate with the mini.

## 6. Regulation and shipping (details and URLs in SOURCES.md)

- **UN38.3** for every cell and battery design (49 CFR 173.185(a)); test summary required from the maker
  *and subsequent distributors* (a)(3). 2S1P, 12S1P, 12S2P and the head's 3S1P are each a separate design.
  A new cell, cell count, configuration, BMS or a structural/enclosure change is a new design [unverified:
  UN Manual 38.3.2.2 from memory]. Lab test ~$5–15k and 4–8 weeks per design [est].
- **Ground, US:** ≤ 100 Wh: 173.185(c) small-battery exception (mark, 1.2 m drop test for batteries alone).
  **≤ 300 Wh by highway/rail only: 173.185(c)(1)(iv)**, marked "LITHIUM BATTERIES—FORBIDDEN FOR TRANSPORT
  ABOARD AIRCRAFT AND VESSEL" [page: CFR 2024 edition on GovInfo; live eCFR not reached — verify].
  > 300 Wh (max): fully regulated Class 9 — UN PG II packaging, label, shipping papers, Subpart H trained
  staff, carrier DG agreement (UPS: separate agreement [page snippet]).
- **USPS:** ≤ 100 Wh only (Pub 52 9D [page]). Mini yes; pro/max never.
- **Air:** UN3480 alone is cargo-aircraft-only at ≤ 30 % SOC; from 1 Jan 2026 packed-with (PI 966) also
  ≤ 30 % SOC [page: IATA 2026 guidance]. > 100 Wh is Section I. **Plan: ground only, as assumed.**
- **Returns / damaged packs:** 173.185(f), ground only, PG I packaging, special carrier agreement.
- **Standards:** UL 2271 / IEC 62133-2 not legally required for robots, but buyers and insurers ask
  [unverified]. NYC LL 39 targets e-mobility, very likely not robots [unverified].

| pack | spare, ground | with robot, ground | air |
|---|---|---|---|
| mini 36 Wh | (c), USPS ok | (c) | cargo only / 30 % SOC rules |
| pro 216 Wh | (c)(1)(iv) highway only, not USPS | same | Section I, cargo only |
| max 432 Wh | Class 9 full | Class 9 (UN3481) | Section I, cargo only |

**Pack maker on an already-tested design:** muni can ship on the maker's UN38.3 test summary only if the
pack is *that* design: same cell, configuration, BMS and enclosure. A muni enclosure, latch, connector
or BMS swap likely makes it a new design [unverified]. So either take the maker's brick as-is (fastest)
or have the maker own UN38.3 for muni's exact SKUs, with muni part numbers on the summary.

**Needs a professional:** DG/hazmat consultant (confirm current eCFR, packaging, training, return kit);
UN38.3 lab; Subpart H trainer (needed for max and any air); UPS/FedEx DG account; product-safety lab
if UL 2271 is asked for; a lawyer for maker indemnity and change control.

## 7. Cost and price

| | mini | pro | max |
|---|---|---|---|
| cells, qty 1 | 2 × $15.95 = $32 [page: batteriesinaflash P45B] | 12 × $15.95 = $191 [page, P45B price used as proxy] | 24 × $15.95 = $383 |
| cells, 100 packs | 2 × $14.00 = $28 [page, 120+ tier] | $168 | $336 |
| BMS | hart-bms-lv ~$11–15 [est, BMS.md §8] | hart-bms-hv ~$26 [est] | hart-bms-hv ~$26 [est] |
| enclosure, connector, fuse, gauge, wiring | $30 → $12 [est] | $80 → $35 [est] | $100 → $45 [est] |
| build labour / pack maker margin | $50 → $10 [est] | $120 → $30 [est] | $150 → $40 [est] |
| UN38.3 amortised over 100 [est] | $100 | $100 | $100 |
| **total, qty 1 (proto, excl. UN38.3)** | **~$120** [est] | **~$450** [est] | **~$700** [est] |
| **total, per pack at 100** | **~$160 incl. UN38.3, ~$60 without** [est] | **~$380 incl., ~$280 without** [est] | **~$700 incl., ~$600 without** [est] |

Cell street price from search snippets is $5–9 [unverified]; at that price pro at 100 drops ~$100.
frog's BOM carries $240/$190 per 216 Wh pack [repo, est] — plausible only with cheap cells and UN38.3
paid elsewhere.

Recommendation:
- **Included with robot:** one pack per robot, priced into the robot. Not a line item.
- **Spare price:** mini **$79**, pro **$349**, max **$649** [est; Cam's $250–400 guess fits pro only at
  volume cell prices]. Charger sold separately ($59 pro/max [est]).
- **Spares only with or after a robot, US ground only.** Max spares need the Class 9 setup before any sale.

Draft shop records: `shop/hart-*.yaml` (not in muni-shop; not validated against its schema).

## Must not claim
- any runtime, cycle life, charge time or calendar life figure (none measured)
- UN38.3 passed, UL / IEC / CE certified, "safe", "fireproof", "airline-approved"
- hot swap on single-bay robots; IP rating (IP54 is a target)
- any capacity other than nameplate cell × count, labelled nameplate
- "ships by mail" / air shipping; international shipping
- that a pack exists, has been built or tested

## User instructions must say
- **Charge an empty pack within a month.** Left longer, its own electronics can drain the cells until the
  pack is dead for good. Worked out by hand, not measured (`electronics/hart-bms-hv/PROTECTION_REVIEW.md`, "Storage").
- **Never store a robot pack empty. Charge it to about half first.** Left at 3.0 V a cell, today's board can drain it past saving
  in about 2.5 weeks. By hand and partly guessed (`electronics/hart-bms-hv/PROTECTION_REVIEW.md`, "5 V supply and isolated CAN").
- **Storing a head or a spare pack: leave it about half full, 60 % on the display, switch it off, and bring it back to
  60 % every 6 months.** Half full ages the cells less than full. Kept that way it takes about a year until a cell is down
  to 3.0 V. By hand and partly guessed, see "Storage" there. **A warm store shortens it:** keep it cool. **It has to be switched off:** a head that's only unplugged
  from the neck runs on its pack until that is empty, and then the one-month limit above counts.
- **"USB-C makes the battery last longer. It hardly charges while the head is working."**
- **"An empty head can't be started from USB-C. Put it on the neck."**
- **Swapping the head pack, by a trained person** (planned; nothing built, steps 1 and 8 don't exist yet, and neither do the pack's holder, the hook for the neck wires and the flat cable; how the base comes off was checked by skul on the exported files, not on a print):
  1. **Switch the pack off while the head is still on the robot** (agreed with nogn and nerv, nothing built).
     - The robot sits or is on its support, arms hanging, motors off. **Check the support yourself and confirm it:** the robot has no sensor for it. Unplug USB-C.
     - Choose "battery swap" on the head or in the app. The robot cuts the neck's supply, the head shuts down on its pack, and the pack switches itself off, about 30 seconds after it accepts at the latest. Check that the head is dark.
     - Lifted the head without this? It runs on. Put it back on the neck and choose it there. If that doesn't work: "If the head won't switch off", below.
  2. Take the head off the robot. **Mini, gryp's plan, not tested; the latch, its button and the head's cover aren't drawn yet.** The pro isn't covered.
     - Switch the robot off, and leave it off until step 12: its supply would wake the pack. Wait 10 seconds for the voltage to fade (nerv's estimate).
     - Turn the head to its stop with flat hands behind the ear holes, without pressing anything. The direction isn't fixed yet.
     - Press the button deep in the chest's back with a fingertip or a pen, and start turning with the other hand. After about 3 degrees let go of the button and turn the rest, up to 45 degrees, with both hands.
     - **If the head pushes back or moves by itself, let go** and check that the robot is really off.
     - Lift the head straight up, about 1.7 kg, not by the two halves of the base. **Don't touch the contacts under the head:** with one broken part on the head's board, 11 to 12 V from its pack are on them until the pack is off (nogn).
  3. Lay the head upside down in a soft ring, base still on. **Open it only if it's dark.**
  4. Open the base: undo its six screws, three per half. Lift both halves together about 12 to 13 mm, then pull them apart sideways; they don't pass over the neck's ball in one piece. Lift out the loose dust foam. **From here the head must not stand upright:** without its base the inside would hang on two small ears.
  5. Undo the two front screws.
  6. Lift the inside out and open the fan's plug on the way.
  7. Lay the inside on its side on a soft cloth.
  8. Tap the pack's button. All four lights blinking slowly together mean: off. **Still handle the plug as live.**
  9. Unhook the neck wires and fold them aside: they cross above the battery's leg. **Leave the flat cable beside the leg alone, don't pull on it.** It stays plugged in, the pack lifts off past it. Then press the latch and pull on the housings, not on the wires. Take the pack out.
  10. Put the new pack in. **Look that no wire lies under the pack. If the holder doesn't close, don't force it.** Plug the pack in until the latch clicks, and put the plug back in its cradle.
  11. Hook the neck wires in again. Put the inside back with the fan plugged in, then the two front screws. Lay the dust foam back with its cut-outs at the battery legs. Join the base's halves just above the opening, push them in together, and put the six screws in. Only then turn the head upright.
  12. Mini, planned as well: head straight down into the neck, then turn it 45 degrees until the latch clicks. Switch the robot on. It must refuse to move the neck if the lock isn't closed. The neck's supply wakes the pack, also if you put the old one back, unless it stopped itself (next point).
- **After a short, an overcurrent or a heat stop the pack stays off and doesn't charge** until someone has opened the head, looked inside and pressed the pack's button. The head runs from the neck meanwhile and says why its battery is off. Unplug the neck and USB-C before opening. Look for:
  - **Short or overcurrent:** a pinched or bare wire, a loose or crooked plug, dark or melted spots on the plug or a board, a loose screw or metal chip, water.
  - **Heat:** a blocked or dead fan, blocked air openings, a loose sensor wire on a cell.
  - **Every time:** a pack that's swollen, dented, wet, leaking, smells sweet or burnt, or is still hot after half an hour.
  - **Found something on the pack, its plug or its wires: don't press the button.** Unplug the pack only if it's cool and undamaged at the plug. Mark it "don't use" and keep it away from anything that burns. **Smoke, hissing or a pack getting hotter: leave it, get away and call the fire service.**
  - **Found the cause elsewhere and fixed it, or found nothing:** press the button briefly. If the lights were off, that press only wakes the pack. Watch the blinking for 5 seconds, then press again. Blinks: 3 for a short or overcurrent, 4 for heat, a broken sensor or an unknown reason. **5 means: don't use this pack again.** If it stops again, don't press again; swap the pack and have the head checked.
- **If the head won't switch off:** wait 10 seconds after unplugging the neck and USB-C. If it's still on, swap the pack
  anyway, from step 4, and expect the plug to be live. Never cut the wires or open the pack. Mark that pack "don't use" and keep it away from anything that burns.

## Unknowns
P50B continuous/charge ratings and price from a page; JK/Daly CAN protocol, peaks, sleep current;
charger prices (no page read); connector ratings (Amass pages failed); LX-225 spec from Hiwonder's own page;
current eCFR text of 173.185(c)(1)(iv); rose power budget (none in repo); frog hop bus peak (estimated);
P50B regen/charge limit vs nerv regen cap; kywy's envelope is 2 × 18650 (72 × 38 × 20) — a 2 × 21700
mini needs ~76 × 44 × 23, or mini uses 18650s (~20 Wh) instead.

## Decisions for Cam
- **D1** keep max (12S2P, 432 Wh, Class 9) or one 216 Wh brick × N (all under the 300 Wh ground exception)
- **D2** rose full: 2 max (864 Wh) or 3 pro (648 Wh) — and whether rose wants two bays for hot swap
- **D3** robot-mode charge ceiling 4.15 V/cell (better cycle life, less Wh)
- **D4** mini: 2S 21700 (grow kywy's bay) or 2S 18650 (fits today); nerv floor 7 V vs 6 V
- **D5** pack maker's design as-is vs muni-specific brick (owns a new UN38.3)
- **D6** spare prices and whether max is sold as a spare at all
- **D7** BMS: off-the-shelf CAN vs own BMS — resolved to own BMS (`BMS.md`); `hart-bms-hv` layout still open
