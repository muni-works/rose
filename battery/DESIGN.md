# hart — battery line detailed design (rev B, 2026-12-16). Name: Cam 2026-12-16; trademark and domain not checked.

Study design. Nothing built, ordered or tested. Tags: [page] SOURCES.md, [repo], [est], [unverified].
Numbers: `out/sizing.txt`, `out/design.txt`; CAD sources: `cad/pack-*.loon`.

## 0. Picks taken (Cam 2026-12-16: "go with all your recommendations"). Each is a default, Cam to confirm.

| # | pick |
|---|---|
| cell | **one SKU: Molicel INR-21700-P50B** everywhere (mini, head, pro, max). See 1 |
| D1 | keep **max = 12S2P 432 Wh** as one brick (Class 9 ground shipping accepted; see 7) |
| D2 | rose full = **2 × max, two bays**, ideal-diode ORing, hot swap |
| D3 | robot-mode charge ceiling **4.15 V/cell** (49.8 V); 4.20 V only via a "full" setting |
| D4 | mini on 21700 (**kywy's bay grows**: note left for kywy); nerv floor stays 7 V, mini cutoff 3.5 V/cell |
| D5 | **muni builds packs in Cleveland** (read of "factory will be in cleveland"): muni is the manufacturer and owns UN38.3 per design. Reverses the pack-maker start |
| D6 | spares: mini $79, pro $349, max $649, only with or after a robot, US ground only |
| D7 | **off-the-shelf CAN BMS** for pro/max: Daly smart BMS + CAN (protocol publicly documented [page]); decoder on nerv |

Superseded 2026-12-18/19: own BMS design in `BMS.md`; head uses `hart-bms-lv` rev C (`electronics/hart-bms-lv`; the mini variant is parked, `BMS.md` §2), pro/max target `hart-bms-hv` (schematic only, no layout/fab). Daly/JK remain bench bridges.

## 1. Cell: why 21700, why P50B

| option | pro config | Wh | cells | note |
|---|---|---|---|---|
| 21700 P50B 5.0 Ah | 12S1P | 216 | 12 | one string, 60 A |
| 18650 (3.0–3.5 Ah class) | 12S2P | 216–250 | 24 | twice the welds, holders and IR tests [unverified cell figures] |

216 Wh in 12 cells needs ~5 Ah cells; only 21700 gives that, and the head and rose mini bay are already 21700.
**P50B over P45B** [page, Molicel TDS V1.1]: 5.0 Ah vs 4.5; 60 A vs 45 A continuous; charge −20 to 60 °C vs
0 to 60 °C (Cleveland winters: a P45B can't take regen below 0 °C); max charge 25 A (regen headroom). DCIR
12.8 mΩ at 50 % SOC, 71 g max. P45B was sold out on the one US page that loaded. Risk: single-source cell —
qualify Samsung 50S as a second source (same can, lower current) [unverified].

## 2. Packs

| | mini | head (internal; 3S1P P50B confirmed by Cam 2026-12-16) | pro | max |
|---|---|---|---|---|
| config | 2S1P | 3S1P | 12S1P | 12S2P |
| Wh nameplate | 36 | 54 | 216 | 432 |
| V nom / full / robot-full / cutoff | 7.2 / 8.4 / 8.3 / 7.0 | 10.8 / 12.6 / — / 9.0 | 43.2 / 50.4 / 49.8 / 36.0 | same as pro |
| outer mm (fab rev D, `fab/`) | 84 × 88 × 37 | in head | 178 × 88 × 73 | 139 × 81 × 168 |
| mass [est] | 0.24 kg | 0.25 | 1.24 | 2.23 |
| pack R [est] | 31 mΩ | 45 | 157 | 79 |
| continuous, thermal (sealed, +15 K) | 9.8 A | 8.0 | **7.3 A** | **12.2 A** |
| short burst | 22 s at 50 A to +10 K | — | 26 s at 50 A | 103 s at 50 A |
| BMS trip, 1 s / 100 ms (`BMS.md` §4) | parked | 10 / 20 A | 60 / 80 A | 100 / 120 A |
| short-circuit current (fuse duty) | 298 A | 302 | 325 | 646 |
| fits bay | kywy: grows from 72×38×20 (2×18650) | head/SPEC.md | frog PACK 150×96×48 [repo]: **10 mm longer, 18 taller** | rose mini 4×3×2 upright bay [repo k1_structure]: matches layout |

**Continuous rating is thermal, not the cell's 60 A.** A sealed box sheds ~0.6–0.8 W/K; at 157 mΩ the pro
holds 7.3 A for +15 K. Walking RMS is 2.5–4.9 A (sizing), so continuous duty fits with margin; hops and
stand-ups are seconds long and the cells' thermal mass carries them. The BMS figures (60 A pro, 100 A max) are 1 s trip
levels: what the electronics allow briefly, not what the pack sustains. Publish neither as a claim.

## 3. Electrical

**Cell interconnect.** pro/max: 0.3 mm Cu / 0.1 mm Ni clad strip, 10 mm (pro) / 14 mm (max) wide, 0.08 / 0.06 mΩ
per link → 0.5 W per link at 60 A. mini/head: 0.15 × 8 mm pure Ni (0.69 mΩ; fine at < 10 A). Clad strip
needs a welder rated for it (kWeld/DC welder class) [unverified]; fallback 2 × 0.2 mm pure Ni.
**Sense leads**: one per series node, 26 AWG silicone, with a 0.5 A fusible link per lead at the cell end.
**Fuse** (rev D, datasheet read 2026-12-19): pack-internal, protects the wiring and connector from a failed-short BMS (FETs welded). It is the level-2 backstop, so it has to sit above the BMS peaks and still clear the short. **The 325 A (pro) / 646 A (max) below use the cells' DC resistance (12.8 mΩ). A short first sees the AC resistance (6.5 mΩ), which gives up to about 610 A (pro) and 1,200 A (max). The max pick below no longer has enough interrupt rating; see "Short circuit" below.** Needs DC rating ≥ 58 V and interrupt rating ≥ 1 kA. Bolt-down MIDI style, 30 mm centres, M5.

| | pro | max |
|---|---|---|
| **primary** | Littelfuse BF1 58V **142.5631.6102** (100 A, M5 two-hole) | Littelfuse BF1 58V **142.5631.6122** (125 A, M5 two-hole) |
| alternate | OptiFuse MIDA-100A | OptiFuse MIDA-125A |
| BMS peak it must not nuisance-blow on | 80 A for 100 ms, 60 A for 1 s | 120 A for 100 ms, 100 A for 1 s |
| cold R / typ. drop | 0.44 mΩ / 70 mV | 0.34 mΩ / 70 mV |
| typ. I²t | 42,500 A²s | 62,500 A²s |
| rating at 65 °C ambient | 90 A | 112 A |
| opening time at the short [interpolated, **not** measured] | 325 A = 325 %: about 0.3–3 s | 646 A = 517 %: about 0.1–1 s |

Why these:
- **UL.** BF1 is UL Recognized (UL 248 special purpose), which the UL 2271 submission will want. The OptiFuse MIDA datasheet lists agency approvals as N/A, so it is the alternate, not the pick.
- **Max is 125 A, not 150 A.** The current Littelfuse datasheet says 150 A and 200 A BF1 parts are for short-circuit protection only. A 150 A fuse derates to 113 A anyway. At 125 A the 120 A / 100 ms BMS peak is 96 % of rating, well under the 150 % / 90 s minimum-opening point.
- **Pro is 100 A, not 80 A.** 80 A would sit at the BMS's own peak, with 66 A allowed at 85 °C.
- **Interrupt rating.** The BF1 datasheet (rev 05/2026) says 2000 A @ 58 V dc for 40–150 A, but the product page and older datasheet say 1000 A. Design to 1 kA. Both beat the 646 A max short. OptiFuse MIDA datasheet: 1000 A @ 58 VDC.
- **Slow fuse, fast BMS.** The fuse only opens after the BQ76952 SCD (under 200 µs) and the FETs have failed to. A pro-sized short held for up to 3 s is the fault the cell strips must survive; check it in the §9.2 short test with the FETs bypassed.
- **Mounting.** 4.5 ± 1 Nm on M5 (BF1) or 2–3 Nm (MIDA). Bolt it to the tinned copper bus lugs, never to the printed case. OptiFuse body is 42 × 12 × 8 mm (1.65 × 0.47 × 0.31 in); the BF1 outline is in the Littelfuse STEP file, not read yet.
- **Short circuit** (2026-12-22, calculated, nothing measured). At 50.4 V, cells plus about 5 mΩ (pro) / 3 mΩ (max) of links and wiring:

  | pack | short, DC to AC resistance | current when the FETs start to open (30 µs delay, 1 µH) | fuse needed |
  |---|---|---|---|
  | pro | 320–610 A | 320–570 A, up to 283 A per FET | ≥ 58 V, > 610 A |
  | max | 640–1,200 A | 600–920 A, up to 229 A per FET | ≥ 58 V, > 1,200 A |
  | two max in parallel | 1,280–2,400 A | not allowed | – |

  Candidate for both: Littelfuse MEGA 70 V, `0998100` (pro) / `0998125` (max), 2,500 A at 70 V DC (datasheet rev 09/07/2023), 68.6 mm long, M6 or M8. It derates like BF1 (about 90 A at 85 °C for the 125 A part). BF1's product page gives 1,000 A at 58 V, which covers pro but not max.
- **mini:** 20 A blade-type 32 V is fine at 8.4 V [est].
- Price: MIDA-100A $3.21 each at 10+ on Jameco, 1,038 in stock [page, 2026-12-19]. BF1 price not read.

**BMS** (pro/max): historical pick, superseded by own BMS (`BMS.md`; `hart-bms-hv` schematic for pro/max, no layout yet). Original rev B/C pick: **Daly K-series smart BMS** (3–24S, 40/60/100 A, CAN + RS485 + dual UART [page: dalybms.com K-series, 2026-12-16]): 12S 60 A for pro, 12S 100 A for max. CAN 250 kbit/s, 29-bit IDs, host-polled; data IDs 0x90
pack V/I/SOC, 0x91 cell min/max, 0x92 temps, 0x93 FET state, 0x95 cell V, 0x96 temps, 0x97 balance, 0x98 faults
[page: powermon daly_can]. Protections OV/UV/charge-OC/discharge-OC/short/temperature; balancing passive
[unverified current]. **Board dimensions, standby current and peak limits not found — modelled 110 × 66 × 11 mm,
300 µA** (→ ~350 days 50 %→0 % for pro). Freeze the exact Daly part before UN38.3: a BMS swap later is a new design.
**mini** (rev D; the `hart-bms-lv` mini variant meant to replace this is parked, `BMS.md` §2): off-the-shelf 2S protection board (OV/UV/OC/short) + **BQ34Z100-G1** gauge on I²C to kywy's carrier through a 2-pin JST-GH (SDA, SCL; GND comes through the XT30). No CAN (kywy has none on its servo side).
- **Why this gauge:** the head pack (rev C) already uses the BQ34Z100-G1 over HDQ, so mini and head share one IC, one P50B golden image and one set of lab work. It supports I²C and HDQ, 2–4 cells and above, Impedance Track, 100 mAh–32 Ah, < 145 µA normal and < 30 µA full sleep, 14-pin TSSOP [page: ti.com/product/BQ34Z100-G1, 2026-12-19]. TI lists a newer drop-in, BQ34Z100-R2, aimed at larger batteries and PbA/NiMH; no gain for 2S Li-ion.
- **Sense resistor:** 2 mΩ. TI lists charge/discharge to 32 A with standard configuration; mini peaks at 40 A, so scale the current-gain settings and check on the bench [unverified].
- **Chemistry:** P50B is probably not in TI's chemistry table. Use the closest Li-ion ID, then run one learning cycle (charge, rest, discharge, rest), or run TI's chemistry-matching tool on a P50B discharge log [unverified]. Set terminate voltage to 3.5 V per cell (7.0 V) to match nerv's floor.
- **Fallback:** Analog Devices MAX17205, ModelGauge m5 EZ: no characterization or learning cycle, native 2S/3S, I²C only, SHA-256 auth, 1k price from $2.79 [page: analog.com, 2026-12-19]. Take it only if the BQ34Z100-G1 learning cycle becomes a time sink. I²C only, so it can't serve the head's HDQ pack.
- **End state:** hart-bms-lv (BQ76952 + RP2350, BMS.md §2) does SOC in firmware and replaces the gauge board. The BQ34Z100-G1 is the beta stopgap.
- **Open:** BQ34Z100-G1 price is behind TI login; the module is hand-placed on a small board until then.
**head**: unchanged, its own board.
**Precharge**: none in the pack; nerv has its own hot-swap inrush limit [repo]. The ORing board also limits.
**Switch / ship mode**: BMS FETs off via button (hold 3 s) or CAN; ships in that mode at ~30 % SOC (spares).

**Connector** (pro/max, one part): Amass AS150U, 2 power + 4 signal, DC 500 V. Amass's sheet for the board-mount version (AS150UPB) rates the power pins at 80 A (under 60 °C rise after 4 h, 8 AWG) and 100 A for up to 1 min, signal pins at 3 A [page, SOURCES.md]. Resellers list 70–75 A continuous and 140 A peak with no duration. That covers pro/max continuous (7–12 A thermal) and robot peaks (≤ 76 A est). The max pack trips at 120 A for 100 ms. No published figure covers pulses under 1 min on the cable-mount part, so that needs a bench check. It is not blind-mate by design: the bay holds the plug on a floating mount with lead-in:
| pin | use |
|---|---|
| P+ / P− | pack power |
| S1 / S2 | CAN H / CAN L |
| S3 | sense: shortened pin, breaks first → BMS + nerv see "pack leaving" before power breaks |
| S4 | CAN GND / wake |
mini: XT30-class power + a separate 2-pin JST-GH for I²C — **different family from HV, cannot cross-mate (S12)**.

**Regen**: P50B accepts 5 A standard, 25 A max charge [page]. Default BMS charge-OC trip 30 A (pro) / 50 A (max)
[est], above nerv's firmware regen cap: ≤ 5 A sustained (1C pro) and 10 A (max), with the brake taking
peaks. At 49.8 V robot-full the 110 % brake trips at 54.8 V, 5.2 V below 60 V. If the BMS opens anyway,
the brake alone holds the bus — keep nerv's fixed 60 V ceiling and TVS as the backstop.

**Multi-bay ORing (rose full, any 2-bay robot)**: ideal-diode controller per bay, LM5050-1 (5–75 V [page: TI])
or LM74800-Q1 / LTC4359 [unverified], 2 × 100 V MOSFETs per bay. Blocks pack-to-pack current and regen
into packs (all regen → brake). Hot swap: pull one brick, the other carries. A small harness board in the
robot, not on nerv and not in the pack.

## 4. Mechanical

- **Case**: PC/ABS (UL94 V-0 grade), 2.5 mm wall. Protos printed (PA12 MJF like rose's case); production
  injection-molded two-piece with a tongue-and-groove gasket, ultrasonic or screwed closure.
- **Inside**: printed (later molded) cell holders, 22 mm pitch, 1.5 mm ribs; fishpaper rings on + ends;
  silicone pads between tiers and against the case; BMS on top (pro) or on the dock face (max, as rose's bay).
- **Ingress**: target IP54 mated [est]; Gore-type adhesive vent (Ø10, white disc in renders) for pressure
  equalisation **and** a weaker relief region in the case so a venting cell does not burst the box.
- **Thermal**: sealed; NTC on 2 cells (pro) / 4 (max) to the BMS; no fan. Charge inhibited < 0 °C by the BMS
  (cell allows −20 °C, but keep margin) [est].
- **Case split**: base + lid at 14 mm below the top, 1.6 mm silicone gasket in a groove (black ring in `render-*-open.png`), 6 × M3 into heat-set inserts (protos) / ultrasonic weld (production) [est].
- **Latch**: two 3 mm guide rails on the base slide in bay slots along x; a spring pawl in the bay drops into a keeper notch in the base (yellow, −x end); the yellow button on top lifts the pawl through a pushrod in the bay. The connector at +x is on a floating mount in the bay (±1 mm) with lead-in. Same parts for pro and max.
- **Relief panel**: a 1.0 mm thinned panel on the +y wall (white in renders) fails first if a cell vents, directing gas sideways away from the latch hand position [est; needs test].
- **Fuel gauge**: 5 green LEDs on the side (−y), press-to-show, driven from BMS SOC; same SOC on CAN.
- **Renders**: `renders/render-{mini,pro,max}-closed.png` and `-open.png` (lid off), labelled
  render, of the study models. Not a design release; no drawings yet.

## 5. Chargers

Every charger mates the pack connector through a charge cable, CC/CV, with an end voltage that can be set:
pro/max 49.8 V (robot mode) / 50.4 V, 5 A (1C pro, 0.5C max); mini 8.3 V, 2 A; head charges in-robot (USB-C PD).
Candidates are the ones in README §5 — **no charger price could be read; all [unverified].** Requirement on
whichever is picked: UL/ETL listed for the US, fixed or programmable end voltage, no output until a pack is
sensed. Dev/factory and optional customer charger: **Grin Cycle Satiator, standard model (8 A max), USD $335** [page: ebikes.ca search, 2026-12-16; HV model $340, out of stock]. Programmable end voltage, so it does robot mode (49.8 V). Bundled charger: a UL-listed 50.4 V 5 A unit, still [unverified].

## 6. nerv integration (notes for the nerv session; nothing edited there)

nerv reads the Daly CAN (poll 0x90/0x91/0x92/0x98 at 2–10 Hz) on **bus X at 250k** (the uplink is CAN-FD ≥ 1 Mbit/s and cannot carry it — nerv session, claude/nerv-review decisions.md, 2026-12-16); S3 sense into a GPIO interrupt;
regen cap per pack size from the board ID / a pack-size frame; low-V derate below 3.5 V/cell, stop at 3.3;
mini via I²C gauge on kywy's carrier. LV/HV keyed differently. 7 V floor unchanged.

## 7. Regulation for a Cleveland pack maker (muni) — see README §6 for the base rules

- muni is the manufacturer: **UN38.3 per design** (2S1P, 3S1P, 12S1P, 12S2P = 4 designs), test summary
  published to customers and carriers (173.185(a)(3)). Epec cites ~16 packs, 4–6 weeks, $5–7k per design
  [page, 2021 blog]. Freeze cell, BMS, enclosure and connector first.
- Shipping from Ohio: pro under 173.185(c)(1)(iv) highway-only; max Class 9; mini small-battery; USPS mini only.
  Prototypes before UN38.3: 173.185(e) low-production / prototype rules apply [unverified: read before shipping
  any proto].
- **Factory**: cell storage and a welding line bring the local fire code official, the insurer, and OSHA. Ohio's current code is the **2025 Ohio Fire Code, based on IFC 2021 (Chapter 12 from IFC 2024), amended by the State Fire Marshal**, and it adds a **new operational permit for lithium-ion and lithium metal battery storage (105.5.53)** [ohio.gov SFM documents via search, 2026-12-16; text of 105.5.53 not read]. Cleveland local amendments not checked. **A fire-protection engineer reads 105.5.53 and IFC 320 before the lease is signed.**
- Professionals: DG consultant, UN38.3 lab, Subpart H trainer, fire-protection engineer, insurer, UL 2271 lab
  if asked, lawyer (cell supply, product liability).

## 8. Cost, built in Cleveland (BOM.csv; all [est] unless the BOM row says page)

| | mini | pro | max |
|---|---|---|---|
| parts + labour, qty 1 | ~$84 | ~$320 | ~$511 |
| parts + labour, per pack at 100 | ~$34 | ~$165 | ~$269 |
| + UN38.3 (~$6k/design ÷ 100) | ~$94 | ~$225 | ~$329 |
| spare price (D6) | $79 | $349 | $649 |

Cells at $5.50 (100+) and $8 (1) are **unverified street prices**; at the one page-read price ($14–15.95)
pro rises ~$100. Mold tooling, the welder and test gear are capex (BUILD.md), not in per-pack cost. The mini
spare at $79 is under its cost with UN38.3 amortised over only 100 — fine over volume, or raise to $99.

## 9. nerv answers (nerv session, rose claude/nerv-review decisions.md, 2026-12-16; not pushed there)
- BMS CAN goes on nerv bus X (MCP251863-class) at 250 kbit/s; the uplink stays CAN-FD.
- At robot-full 49.8 V the bus sits under the 54.8 V brake threshold, so regen would flow into the pack
  (up to ~20 A). nerv firmware therefore reads bus current (INA228) and forces the brake as a current sink
  above the 5 A (pro) / 10 A (max) cap; the comparator stays as the voltage backstop, 60 V ceiling kept.
  The BMS charge-OC trip (30 / 50 A est) stays above that ~20 A.
- S3 lost → GPIO interrupt → motors ramp to damped.
- BMS opening mid-regen: ~91 V/ms at 20 A into 220 µF; the µs brake path covers it. Bench-verify.
- Open on nerv: the 7 V floor needs a front end below the LM5069's 9 V minimum (LTC4364 unverified).
  Until then the hart mini (7.0–8.4 V) is not supported by nerv's HV front end.


## 10. fab package (rev D)
Print files, strip DXFs and wiring maps in `fab/` — see `fab/README.md` for what is ready (fit-check proto) and what blocks a live-cell build.
