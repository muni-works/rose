# nerv decisions for v0.3 (Cam, 2026-12-16)

| gate | decision |
|---|---|
| S1 regen | **both**: firmware regen-power cap (per-joint τ·ω, with a hardware backstop) **and** a bigger brake (~2.2 Ω). Re-rate Q2, D4 and the J3 connector (≈26 A at 57 V) |
| S4/S2/S7 hot-swap | **LM5069-class** real current/power limit, gate dV/dt capacitor, and a TVS whose clamp stays inside the controller's rating |
| S6/S8 USB | **isolated USB** (ISOUSB211-class plus an isolated 5 V supply); VBUS sensed on the isolated side |
| S3 / DFM | **4-layer re-route**. The 48 V path goes on continuous pours. Plan for 2 oz outer copper and ≥0.6 mm 48 V spacing, and reroute the In2/In4 signals off the planes |
| pro bus A | **CAN-FD data rate** for 4× RS04 at 1 kHz. Open: RobStride firmware must actually run FD on RS04. DESIGN.md says "most RS models list CAN-FD", and the motors default to CAN 2.0 at 1 Mbit/s. Verify on the bench before relying on it, and keep the bus X (MCP251863) fallback routed |
| S5 e-stop | not answered. Default: **two-channel in hardware** (ESTOP2 into the cut path) when a button is fitted. The shorting-plug software mode stays as locked |

## Scope change (Cam, relayed by kywy 2026-12-16): nerv is the one board, hats are optional

**This supersedes the power-population tiers in 3323258.** The tier names now mean the compute hat.
Power stuffing is a separate axis, set by the input voltage.

| tier | hat | used by |
|---|---|---|
| nerv base | none, commanded over USB | lymb arm ×1, frog ×1, rose limbs ×4 |
| nerv pro | CM hat (2× 100-pin CM4/CM5) | kywy ×1, frog ×1 |
| nerv max | NX hat (260-pin SO-DIMM: Orin Nano/NX, RK3588 SoMs) | rose ×1, replacing `electronics/brain` |

**Names (Cam, 2026-12-16):** nerv base (no hat) / nerv pro (CM hat) / nerv max (NX hat).
"base" avoids the clash with lymb mini. A lymb pro arm runs on a nerv base.

### Power stuffing by input (7–58 V, 2S–12S)

| stuffing | input | front end | brake | 12 V rail |
|---|---|---|---|---|
| LV | 2S–6S (7–25 V) | low-V eFuse/hot-swap footprint | DNP (Cam: off below 24 V) | none |
| HV | 7S–12S (24–58 V) | LM5069-class footprint, 2 oz pours | 2.2 Ω, fitted | local, for the brake driver only |

- **LM5060 range, checked:** 5.5–65 V recommended, 75 V abs max (SNVS628H p.4 §6.3/§6.1). That
  covers 7–58 V, but S4 already rejects the LM5060 because it has no current limit.
- **The LM5069-class pick does not reach 2S.** From memory the LM5069 starts at about 9 V
  (unverified). Hence two front-end footprints (LV/HV), or one wide-range limiter. To close: find
  one part with a real limit across 6–60 V, or accept two footprints.
- **Logic rail changes.** The LM5164 is rated VIN 6–100 V (SNVSAU4D p.4), but it cannot make 12 V
  from 7 V. v0.3 should run the LM5164 straight to 5 V (VOUT is set by FB; 1.2 V reference) and
  drop the board-wide 12 V rail.
  - The brake gate driver then needs its own 12 V only in the HV stuffing.
  - The DRV8871 runs from VBAT (6.5–45 V, SLVSCY9B p.4), so above 10S it must be DNP or fed from
    a regulated rail.
- **Shunt:** 0.5 mΩ suits 45 A. For LV, stuff about 2 mΩ so INA228 resolution holds; its
  ±40.96 mV range gives 20 A full scale at 2 mΩ (SLYS021A p.5).
- **FETs:** the same TOLL footprint in both. A cheaper 40–60 V part is possible in LV, but keep one
  MPN until the cost matters.
- **TVS:** stuff it by input class. A single part cannot clamp both 8.4 V and 58 V systems.

### TTL servo-bus port (new)

- **Circuit:** one-wire half-duplex on an H723 USART in single-wire mode, through a direction
  buffer with a selectable VIO (3.3 V or 5 V). VBAT goes to the servos through a PTC/eFuse.
- **Interlock, a new Stop gate (S12):** VBAT pass-through on a 12S board puts 50 V into 7.4 V
  servos. The servo supply must be a stuffing option that only exists in LV, or have its own
  buck, and the keyed connector must not mate with HV.
- **Voltage per family. All from memory, every value unverified; check each datasheet before layout:**

| family | supply | signal |
|---|---|---|
| Hiwonder LX-225 (kywy) | ~6–8.4 V (kywy runs 7.4 V) | half-duplex TTL, level and baud unconfirmed (brain-family.md flags the baud) |
| Feetech STS3215 (SO-101, Open Duck) | 7.4 V and 12 V variants exist | half-duplex TTL, 1 Mbit/s default |
| Dynamixel X TTL (XL430 etc.) | ~6.5–12 V | 3-pin TTL, 5 V logic per ROBOTIS, up to 4.5 Mbit/s |

### Hat header (proposed, matches the brain S0/S1 contract)

- Up to the hat: 5 V at ≥5 A for a CM5 (to verify; an Orin NX needs more), plus VBAT for the
  NX-hat's own regulator.
- Signals: USB 2 HS (the H723 OTG_HS needs an external ULPI PHY for HS; the embedded PHY is FS
  only, to verify against RM0468), or 100M Ethernet from the H723 MAC through a PHY-less RMII link
  or a switch.
  - Simplest: let the hat own its Ethernet and use USB FS plus a 1 kHz UART or SPI for S0 ↔ S1.
- Also: UART, SPI, sync/PPS, e-stop state (read-only to the hat: the hat must not be able to hold
  power on), and an I2C ID EEPROM.

### Size for kywy

- v0.2 is 150 × 46 mm. kywy's egg is about 184 × 136 × 148 mm outside, so the footprint fits
  flat.
- A CM5 (55 × 40 mm) stacks inside that footprint. Stack height is about connector + module,
  roughly 10–15 mm (unverified).
- The LV stuffing could shrink to about 90 × 60 mm under the CM5, but only after the v0.3 route.
  Open until then.

## (superseded) power-population tiers from 3323258

This follows the line pattern and the locked rule "one nerv for every arm size". Size the copper,
the hot-swap and the brake footprint for **max**. Lower tiers are DNP and value options on the same
board.

| | nerv mini | nerv pro | nerv max |
|---|---|---|---|
| serves | lymb mini / small RS02-RS00 arms | lymb, lymb pro (twin RS04 J2) | rose limbs, duets/cells, max envelope |
| brake resistor (off-board) | 4.7 Ω / 100 W | 2.2 Ω / 200 W | 2.2 Ω / 500 W, or 2 in parallel |
| hot-swap limit (R_sense value) | ~20 A | ~45 A | ~45 A + higher power-limit |
| firmware regen cap | low | per pro envelope | per max envelope |
| CAN | A + B | A (FD) + B + uplink | + bus X (MCP251863) |
| Ethernet (LAN8742 + RJ45) | DNP | fit | fit |
| isolated USB | fit (all tiers: it is the safety fix) | fit | fit |
| IMU / load cell / brushed driver | DNP | IMU | all |
| e-stop | button or shorting plug | button | button (2-ch hardware) |

Cost follows: mini drops Ethernet, IMU, ADC, MCP251863 and the DRV8871, worth ≈$20+ of the
≈$55–68 priced BOM. Re-price per tier once v0.3 has an MPN on every line.

Not started: the v0.3 schematic and route. This file records intent only.

## Product strategy (Cam, via muni, 2026-12-16)

1. **Sold standalone** as well as inside lymb, kywy, frog and rose. Plan a standalone datasheet,
   docs and a "for builders" listing on shop.muni.works, with the claim limits in 4.
2. **Prices:** base $249. pro $349 with BYO CM5. max $449 with BYO module (Orin or RK3588). The
   standalone boards do not stock SoMs. Inside muni's own robots the SoM is included.
3. **Servo-only base variant:** TTL bus port (LeRobot SO-101, Open Duck, Hiwonder), LV power, no
   CAN-FD, about $99–129. It is also bubi's controller.
4. **Claims:** no safety rating of any kind. Every page says "not safety-rated". The software stop
   is a convenience, never an e-stop. Only the hardware-button mode is a candidate for rating
   later, when a customer needs it. **FCC is the first certification** to plan.
5. **Build order:** base, then servo-only, then pro, then max with rose. **v0.3 is a base-only board.**

### Where these meet the review (reviewer notes)

- **Price vs cost, base $249.** Parts are about $55–68 priced plus an estimated $20–30 unpriced,
  before isolated USB, PCB, assembly, test and the brake resistor. Landed cost is plausibly
  $120–160 at small volume, so the gross margin is thin. Re-price after v0.3 has an MPN on every
  line.
- **Servo-only at $99–129.** This conflicts with "isolated USB on every tier" (S6) and with an H723
  plus a hot-swap. Cam needs to choose:
  - a cut-down stuffing of the base PCB (CAN, Ethernet, the HV front end and the brake left off;
    a simpler LV eFuse), or
  - its own small board.
  At $99 the parts budget is roughly $35–45. If USB isolation is dropped on this variant, S6 must
  be closed some other way. S12 (no HV into the servos) is satisfied by an LV-only build.
- **v0.3 base-only vs the hats.** That is fine, but put the hat header footprint, the 5 V hat
  supply capacity and the LV/HV dual front-end footprints on v0.3 anyway. Otherwise pro needs a
  full respin. Recommendation: route them, leave them unfitted.
- **Standalone sale and S1 regen.** Users will connect motors and supplies muni doesn't control.
  The firmware regen cap only works when nerv is the CAN master. A user who drives motors from
  their own host through nerv's bus still relies on the brake alone. Size the brake and state the
  regen limit (W) on the datasheet.
- **Claims and S5.** "Not safety-rated" removes the certification pressure but **not** the gate.
  The two-channel hardware cut, FET-short detection and the corrected watchdog timing still apply
  before anyone ships it.
- **FCC.** That is part 15 class B as an unintentional radiator (verify). The 50 MHz RMII, the
  550 MHz MCU, the buck converters and the CM5/Orin hats all count; a hat may need its own testing.
  A shield-can footprint (SH1) is already present. Plan a pre-scan with the v0.3 bring-up board.
- No conflict with the LV/HV stuffing plan: base can ship HV (lymb), and servo-only is LV.

## One board plus hats (Cam, 2026-12-16), supersedes items 3 and 5 above in part

- **Servo-only variant dropped.** At $99–129 it could not carry the H723, isolated USB and a
  hot-swap, so it would have become a second board. bubi and the LeRobot/Open Duck crowd use
  nerv's TTL servo port instead.
- **One board, one SKU: nerv.** The hat is the only variant: nerv, nerv + CM hat (CM5, BYO),
  nerv + NX hat (Orin/RK3588, BYO). The tier names base/pro/max and the prices $249/$349/$449 now
  mean board, board + CM hat, and board + NX hat. Build order: nerv first, then the CM hat, then
  the NX hat with rose.
- **One front end for 2S–12S** replaces the LV/HV stuffing plan. Use a surge stopper or hot-swap
  with a real current limit across roughly 4–80 V. The LTC4364 is a candidate, specs from memory,
  **unverified**. To close, confirm its range, current-limit method and FET SOA, against S2, S4 and S7.
- **Self-tracking brake.** The hardware comparator stays independent of firmware. Its threshold is
  latched at enable, at about 110% of VIN, with a fixed resistor ceiling at 60 V (the RS04 fault
  level) as a backstop. **Idea only:** prove that the sample-and-hold can't drift or be fooled by
  regen at enable.
- **Ports by role, not tier.** CAN-FD, the TTL servo bus (S12: servo supply limited to the servo
  rating whatever the pack), isolated USB, e-stop in, and the hat header on every board. Firmware
  picks the role from the board ID.

## Board art: follow torc (reference only, not an approved house style)

Source: muni `claude/torc-si-a21` @ a942a20, `hardware/torc/source/torc_a24_art.rs` (relayed by
the torc session, 2026-12-16).

- **Renders:** black mask and orange ink, as a cosmetic request only, never a fab requirement.
  Renders show real geometry, captioned "unbuilt study candidate".
- **Silk is function-first:** +/− and H/L at the power and CAN plugs, connector roles, test-pad
  names, BOOT/RST. Stroke font drawn as footprint graphics, about 0.8–1.0 mm high with a
  0.12–0.15 mm stroke.
- **No mask openings on bus copper.**
- **Rear:** "MUNI  NERV", a 7-char source hash on an arc, "STUDY  NO FAB", rear text mirrored.
  The muni squiggle is not placed yet (torc A2.4 doesn't place it either).
- **Silk is judged by KiCad DRC with `--severity-all`.**
- **v0.2 gaps against this:**
  - 3 `silk_over_copper` warnings on ART1.
  - Easter-egg art (EGG1 inside the MCU ring, the fork arm on the back) and the finish legend
    text are not function-first. Cam's call whether they survive into v0.3.
  - There is no source hash and no NO FAB mark on the board.

## v0.3 datasheet checks (2026-12-16; full report in [v03_checks.md](v03_checks.md))

- **Hat link:** the H723's USB PHY is full-speed only (DS13313 Rev 5 §3.43 p.50). ULPI for HS is
  **not usable on LQFP100**: PC2/PC3 are analog-only there (Table 7 p.59). So the hat gets
  **100M Ethernet from the H723 MAC**, as an RMII PHY to the hat's PHY or a PHY-less RMII link to
  be decided, plus USB FS and a 1 kHz UART/SPI for S0 ↔ S1. USB HS to the hat is dropped unless
  the MCU moves to a BGA/LQFP144 package.
- **Front end: still open.**
  - **LM5069** limits current linearly (55 mV, power limit, dv/dt) but its VIN is **9–80 V**
    (SNVS452G p.4). That covers 3S and up but misses 2S.
  - **TPS2663** covers 4.5–60 V but has an internal FET, 6 A max.
  - **LM74930** covers 4–65 V and blocks reverse current, but only trips; it does not limit
    linearly.
  - **LTC4364 and the other Analog Devices parts could not be checked** (analog.com
    unreachable).
  - Options to close it:
    - (a) LM5069 and declare 3S as nerv's minimum;
    - (b) a 2S stuffing via TPS2663 at ≤6 A;
    - (c) verify the LTC4364.
  - Cam's call, pending (c).
- **Isolated USB:** the ISOUSB211 does LS/FS/HS but needs power on both sides, so add an
  isolated DC/DC (SN6505 suggested) (SLLSFC5D).
- **Servo port:**
  - **Dynamixel X TTL:** 5 V logic, 6.5–12 V supply, up to 4.5 Mbit/s, JST EH 3-pin.
  - **STS3215:** 3.3 V drive OK (VIH 2 V min), 1 Mbit/s default; 6–7.4 V or 9–12.6 V versions,
    ranges unresolved.
  - **LX-225:** 6–8.4 V, 115200 baud; logic level not found.
  - Design: a 5 V-capable buffer with selectable VIO, a servo supply limited to ≤12.6 V and
    selectable (7.4 / 12 V), and the connector chosen per family. A JST EH 3-pin matches Dynamixel
    and most Feetech cables.

## USB-C PD power input (Cam, 2026-12-16): checked, not routed. Full notes in [pd_epr.md](pd_epr.md)

The plan is one board with three sources:
- USB-C PD EPR (lymb mini, kywy, the desk head);
- an enclosed 48 V supply in the box (lymb, lymb pro);
- the battery brick (frog, rose).

The last two share the main input.

- **EPR facts** (USB PD r3.3 v1.0):
  - 48 V is offered only by sources rated above 180 W. At 240 W that means 5 A (§3.2.5.3, Table 3.6).
  - The source checks the cable's e-marker: it must report EPR capable, 50 V and 5 A, or the
    source refuses EPR (§7.30.1.2).
  - An SPR-only charger gives ≤20 V / 100 W (§7.30.1.1).
  - The sink must send a keepalive every ~375 ms, or the source hard-resets (§7.30.5).
  - **Sink bulk capacitance is limited to 100 µF** (§4.7.1, Table 4.8). The 220 µF must sit
    behind the current-limited front end.
- **Parts:**
  - **TI TPS26750 + TPD4S480.** This is the only standalone 48 V EPR sink found. The TPS26750
    VBUS pin is rated 28 V, so the TPD4S480 does the high-voltage side and drives the blocking
    NFET. It is configured once; the MCU reads the contract over I2C.
  - Rejected for 48 V: AP33772S, CH224, PMG1-S3, all 28 V max; STUSB4531 needs an MCU plus
    external high-voltage parts.
- **ORing:**
  - USB-C → EPR blocking NFET → **LM74700** ideal diode → shared node ← LM74700 ← main input.
  - That node feeds the hot-swap (current limit, dv/dt), then the 220 µF.
  - LM74700 reverse block: under 0.75 µs, 75 V abs max, 60 V recommended (SNOSD17G). Two blocking
    elements in series mean regen can never reach the charger.
- **Below 48 V (recommended): motors enable only on a 48 V EPR contract.** With an SPR, 28 V or
  36 V contract, logic, config and USB still run, and the LED and host report "charger too small".
  - RS04 motors run 24–60 V, so 28/36 V would work. But that is a second power envelope to
    validate. Keep one envelope.
  - Cam's call if he wants reduced-power operation at 28/36 V later.
- **Regen:** nothing flows back to the charger, so the brake absorbs all of it.
  - With the self-tracking threshold, the brake latches at ~52.8 V (110% of 48 V). The 60 V
    ceiling stays.
  - The datasheet regen limit is unchanged, set by the brake's power: ~1.09 kW at 3.3 Ω, more
    at 2.2 Ω.
  - New: the bus must stay **≤60 V** for the LM74700's recommended rating, which the 60 V brake
    ceiling plus a bus TVS provide (S7).
- **Power budget:**
  - At 240 W input, bulk capacitance cannot cover peaks. Bridging 110 W extra for 0.5 s is 55 J,
    while the 220 µF holds 0.08 J between 48 and 40 V.
  - So on USB-C nerv needs a **firmware input-power cap** (~220 W, taken from the PD contract)
    that limits acceleration.
  - lymb mini's estimated >350 W peak moves run about 35% slower on USB-C; holds and normal moves
    fit.
  - Recommendation: lymb mini supports USB-C with the cap, and the 48 V supply in the box is the
    full-performance option.
  - **lymb and lymb pro: supply-only.**
  - kywy and the desk head fit easily.
- **Board impact:**
  - Separate power-only USB-C. The data USB stays isolated; its ground is a different domain,
    so it can't share a connector.
  - Receptacle: GCT USB4081 (24-pin, stated as 240 W). Datasheet still to read.
  - Adds about 2.5–3 cm² (estimate).
  - **Cost: no distributor price could be read** (DigiKey and Mouser blocked, LCSC empty). Guess
    $8–14 per board, not a price.
  - The hot-swap and isolated-USB decisions are unchanged. The PD path just becomes a second
    input to the same front end.
- **Stop gates:**
  - **S7:** add a USB VBUS TVS with stand-off above EPR's maximum voltage and clamp under 75 V.
    Tight; choose by datasheet.
  - **S2:** PD inrush is handled by the shared front end, but the PD node itself stays ≤100 µF.
  - **S1:** regen limit restated per input.
  - **S6:** unaffected, separate port.
  - The front-end 9 V minimum (LM5069) doesn't matter for PD (≥20 V).

### Cam's calls on the PD input (2026-12-16)
- Motors run **only on a 48 V EPR contract**. Below 48 V, logic and config only.
- **lymb mini on USB-C with the ~220 W firmware input-power cap: accepted.**
- Cost: run the real numbers before the cost is accepted (see the PD BOM pricing below).

### PD add-on cost (TI.com product pages, read 2026-12-16)

| part | qty | 1–99 | 1ku | source |
|---|---:|---:|---:|---|
| TPS26750 | 1 | $3.507 | $1.736 | https://www.ti.com/product/TPS26750 |
| TPD4S480 | 1 | $1.926 | $0.86 | https://www.ti.com/product/TPD4S480 |
| LM74700-Q1 (USB + main input) | 2 | $2.536 | $1.132 | https://www.ti.com/product/LM74700-Q1 |
| **priced subtotal** | | **$10.51** | **$4.86** | |

- **Not priced; guesses only:**
  - GCT USB4081 receptacle, ≈$2–4. Its GCT page confirms the 48 V DC / 5 A / 240 W rating
    (https://gct.co/connector/usb4081); no price is shown.
  - Two 5 A, ≥80 V NFETs for the USB path, ≈$1–2.
  - VBUS TVS and ~10 passives, ≈$0.5.
- **The main-input LM74700 needs a 45 A FET** (TOLL-class, like Q1). It is unpriced, the same
  gap as IPT015N10N5 in bom.csv. Note: it also adds an ideal diode to the 48 V path whether or not
  USB-C is fitted.
- **Total delta:**
  - ≈ **$14–17 per board at small volume**, ≈ **$8–11 at 1ku**, plus the 45 A FET.
  - That is above the earlier $8–14 guess at small volume.
  - Cheaper option: fit the USB-C PD block only on the boards that need it (DNP otherwise), and
    leave the main input as is. That saves the full delta on lymb / lymb pro / frog / rose boards.

## hart battery requirements (from the hart session, rose `claude/battery-line` battery/DESIGN.md §3/§6)

- **Packs:**
  - pro 12S1P and max 12S2P, 36.0–50.4 V, 49.8 V by default.
  - mini 2S1P with a 7.0 V cutoff, so nerv's 7 V floor stays.
- **Brake:** the tracking threshold is 54.8 V at 49.8 V. The fixed 60 V ceiling stays as the
  backstop for a BMS that opens mid-regen.
  - Check, load dump: at 20 A into 220 µF the bus rises at ~91 V/ms, so 50 → 60 V in ~0.1 ms.
  - The comparator → UCC27511 → FET path is in the µs range, so it covers this. Bench-verify.
- **Regen into the pack is capped at 5 A (pro) / 10 A (max)** (hart, 1C P50B).
  - The pack holds the bus near 50 V, under the 54.8 V brake threshold. So without action all
    regen (up to ~20 A at 1 kW) flows into the pack, past the cap, toward the ~30/50 A BMS trip.
  - **Rule:** firmware reads the INA228 bus current. When charge current exceeds the cap, it
    forces the brake (BRK_FORCE) as a current-regulated sink. The hardware comparator stays as
    the voltage backstop.
  - Add to S1: the regen limit per source — pack 5/10 A, USB-C 0 A (all to the brake), supply
    0 A.
- **2-bay robots** (rose full): an LM5050-1-class ORing board per bay, outside nerv. It blocks
  regen into the packs, so the brake takes it all.
- **BMS CAN (Daly):** 250 kbit/s, 29-bit IDs, host-polled at 2–10 Hz (0x90/0x91/0x92/0x98).
  - **Conflict:** this cannot share the uplink, which runs CAN-FD at ≥1 Mbit/s for the 1 kHz S0
    link.
  - **Resolution:** put the BMS on **bus X** (MCP251863, already on the board), at 250 kbit/s.
    So bus X must be fitted on any nerv that faces a hart pack.
- **Pack connector:** CAN H/L, an S3 short pin that breaks first (to a GPIO with EXTI interrupt),
  and GND/wake. Firmware ramps the motors to damped on S3 loss.
- **S12:** the mini connector (XT30 + JST-GH I2C) never mates HV. It is keyed differently from
  the HV pack connector.
- **Still open:** the 7 V floor needs a front end below the LM5069's 9 V minimum (see
  "v0.3 datasheet checks").

## Size target from kywy (rose `claude/kywy`, kywy/packing.py)

- **≤ 110 × 46 mm** with a CM5 stacked on top. Otherwise kywy's egg grows ~10% around the hart
  mini pack (72×78×29).
- The mini pack connects by XT30 plus JST-GH I2C to a BQ34Z100 gauge, on nerv's existing I2C bus
  beside the INA228.
- **Tension with "one board, one SKU":** v0.2 is 150 × 46 on 6 layers, and v0.3 must fit on 4
  layers with 2 oz 48 V copper, the brake FET, the PD block, isolated USB and the hat header.
  Where to find ~40 mm:
  - **Drop the on-board RJ45 + LAN8742A** (~20 × 16 mm plus magnetics). Ethernet comes from the
    hat or a GH-to-RJ45 pigtail, and the PHY stays on board feeding a 4-pin header.
  - **One bus-A XT30** instead of three. The split is already in the harness.
  - **Move the brake FET and resistor connector off the long edge.** Stack the TOLL FETs with
    bottom-side thermal pads to the mount.
  - **Put the PD block on the bottom side** (DNP when unused).
- If 110 × 46 still won't close with HV parts fitted, this is **Cam's call**: one 110 mm board at
  a higher layer count or tighter copper, or keep one schematic with two outlines (nerv 110 for
  LV/kywy, 150 for HV limbs). The second breaks "one SKU".

## Naming and shop (Cam, 2026-12-16, via muni)
- Lymb sizes are now **mini / pro / max**. This file's "lymb" is **lymb pro** ($2,999) and its
  "lymb pro" (twin shoulder) is **lymb max**. Earlier sections keep the old names.
- The shop sells nerv as a paid preorder ($249/$349/$449). Shop copy from here never says
  "free to reserve", "on the list" or "nothing is charged".

## Front end for 2S–12S (Cam, 2026-12-16)
- **TPS4811-Q1 (TPS48111Q1)**: 3.5–80 V operating, 100 V abs max, parallel FETs, pre-charge path
  for inrush (SLUSEE5E). Overcurrent is a **circuit-breaker trip, not a constant-current limit**.
  Cam accepted this. It replaces LM5069 and covers the 7 V hart mini floor.
- S2/S4 restated: inrush is controlled by pre-charge into the 220 µF, and a short trips the
  breaker. Set the trip threshold and blanking at schematic time.
- LTC4364 stays an unverified fallback.
- Orin Nano is reported as **5 V only** (NVIDIA forum 380399, unverified vs DS-11105). If true,
  the NX hat needs a ~30 W 5 V buck for Nano, and NX takes VSYS directly. See v03_checks_2.md.

## nerv is sold beside lymb, not in the box (Cam, 2026-12-16, via muni)
- No nerv and no 48 V supply ship in any lymb box. nerv is an optional add-on sold beside the arm.
- This supersedes the earlier "48 V supply in the box" (USB-C PD section) and "lymb and lymb pro:
  supply-only". Read those as: the customer provides the 48 V source (their supply or a hart pack),
  or uses USB-C PD on lymb mini with the ~220 W cap.
- No circuit change: nerv's inputs (main 2S–12S, optional USB-C EPR) already cover this.

## MCU supply flag (skunkworks session, CircuitHub part search, 2026-12-16)
- STM32H723VGT6 (1 MB flash) showed 0 stock; STM32H723VETx (512 KB) showed 595.
- VE and VG are the same die family in the same LQFP100 with the same pinout. Only the flash size
  differs (verify the DS13313 ordering table), so **no board change is needed**.
- **Open:** nerv firmware doesn't exist yet in any repo, so 512 KB can't be measured. Budget:
  1 kHz FOC/CAN-FD loop + USB + Ethernet stack + bootloader. That is plausibly under 300 KB with
  Embassy/Rust (est). The DFU/OTA A/B scheme doubles the image, which is what would push it past
  512 KB.
- **Rule:** the BOM lists both MPNs as alternates. Firmware gets a 240 KB image cap (A/B in 512 KB)
  until a VGT6 lead time is read.
