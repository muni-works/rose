# nerv v0.3: USB PD 3.1 EPR (48 V) power-only input, research notes

Date read: 2026-12-16 (all sources). Research only. No accounts, carts or contact.

Price access: DigiKey returned a ~5 KB bot-block stub for every query. Mouser timed out. LCSC search page and API returned no product data. TI product pages show no 1ku price to an unauthenticated fetch. **All prices are "not found".** Pull them by hand before ordering.

Primary spec used: **USB Power Delivery Specification r3.3 v1.0, Oct 2026**, downloaded from https://usb.org/sites/default/files/USB_PD_R3.3_V1.0.zip (linked from https://www.usb.org/document-library/usb-power-delivery). Below it is cited as "PD r3.3". Page numbers are the printed page footers.

---

## 1. USB PD EPR facts

| Item | Fact | Source |
|---|---|---|
| Fixed EPR voltages | 28 V, 36 V, 48 V. 48 V is offered only when Port Max PDP is >180 W and ≤240 W, at PDP÷48 A. 28 V and 36 V are 5 A in that tier. | PD r3.3 §3.2.5.3, Table 3.6, p.45–46 |
| AVS (EPR) | 15 V min up to 28/36/48 V max, depending on the tier. Current = PDP ÷ V_AVS, max 5 A. An AVS APDO has no max-current field. | PD r3.3 Table 4.4, p.56; Table 3.6 note 2, p.46 |
| Max current | 5 A | PD r3.3 Table 3.6 / §3.2.5.3 item 7, p.45 |
| 240 W | EPR goes from max 100 W (SPR) to max 240 W (48 V × 5 A). | PD r3.3 p.22 (intro), §3.2.5.3 p.44 |
| Cable | The source must Discover Identity on SOP' and verify the cable "is EPR Capable, supports 50V, and supports 5A". If not, it sends Enter Failed ("Cable not EPR Capable") and stays in SPR. That means a 5 A / 50 V EPR e-marked cable. | PD r3.3 §7.30.1.2 step 10, p.233; §3.2.5.3 item 5, p.45 |
| EPR without an e-marker? | **No.** Without the e-marker check the source cannot enter EPR. The cable check is mandatory source behaviour, and the sink cannot override it. | same |
| SPR-only (≤20 V) charger | The sink first checks the EPR Capable bit in Source_Capabilities. If it is not set, the sink "remain[s] in SPR Mode". The sink gets ≤20 V (≤100 W, 5–20 V fixed/PPS/SPR AVS). | PD r3.3 §7.30.1.1 step 1, p.232 |
| How the sink sees the offered PDOs | Through Source_Capabilities (SPR) and EPR_Source_Capabilities (sent on EPR entry, on any capability reduction, after a soft reset, and in reply to EPR_Get_Source_Cap). TI's log shows an example 240 W offer: 5/9/15 V 3 A, 20 V 5 A, 28/36/48 V 5 A, AVS 15–48 V. In the TPS26750 these PDOs are readable over I2C (host interface). | PD r3.3 §7.30.2 p.233; TPS26750 DS SLVSH67 §8.2.3.5, Table 8-4 p.48–49 (https://www.ti.com/lit/ds/symlink/tps26750.pdf) |
| EPR entry | The sink sends EPR_Mode(Enter, Data = Operational PDP) and starts SinkEPREnterTimer. It waits for Enter Acknowledged, then Enter Succeeded, within tEnterEPR = 450/500/550 ms (min/nom/max). On timeout it sends a Soft_Reset and stays in SPR. The source also requires the EPR Capable bit set in the sink's RDO. | PD r3.3 §7.30.1.1–2 p.232–233; timer table p.249 |
| Keepalive | The sink must send EPR_Keep_Alive whenever it has been silent for more than tSinkEPRKeepAlive = 250/375/500 ms. If there is no traffic for more than tSourceEPRKeepAlive = 750/875/1000 ms, the source issues a Hard Reset. In EPR mode the sink may only use EPR_Request; a plain Request makes the source Hard Reset. No PR_Swap in EPR. | PD r3.3 §7.30.5 p.235; timers p.249 |
| Bulk cap | **cSnkBulkPd max = 100 µF** after a successful negotiation. cSnkBulk at attach: "See [USB3]". The USB3 value was not checked here: not found in PD r3.3. More capacitance "is permitted provided it is isolated from VBUS through current-limiting circuitry". It must be discharged/removed on disconnect, Hard Reset or swap. Also: iLoadStepRate ≤150 mA/µs, iSnkStdby ≤500 mA during voltage transitions, tSnkNewPower 15 ms. **So a 220 µF bulk cap must sit behind a current-limited switch (nerv's hot-swap front end), not hang directly on VBUS.** | PD r3.3 §4.7.1 (sink bulk cap) p.66; Table 4.8 + note 1 p.87 |
| Sink voltage tolerance | vSprMax = 24 V "Should tolerate". In EPR the sink obviously sees up to 48 V plus the source's tolerance. The exact EPR vSrcNew tolerance was not extracted: not found. | PD r3.3 Table 4.8 p.88 |
| Reverse current into the source | I found no explicit sink "shall not back-drive VBUS" clause in PD r3.3 by text search. The PD rules only define the source as not driving VBUS at vSafe0V (p.~67). **Not found** as a normative sink prohibition in the PD spec. It is likely in the USB Type-C spec, which was not checked. Design for zero back-feed regardless. | PD r3.3 (search) |

## 2. EPR sink controllers

| Part | EPR sink? Max V | Mode | External parts | Abs max | Package | Price |
|---|---|---|---|---|---|---|
| **TI TPS26750** | **Yes, 28/36/48 V + AVS** (DS §1). The datasheet shows a 48 V EPR sink log with keepalive (Table 8-4). | Standalone from a GUI-generated config (ADCIN1/2 strap + flash/EEPROM image), with I2C target for MCU status/PDOs. | **TPD4S480 required for EPR** (VBUS divider down to the 28 V-rated pin, CC/SBU 63 V OVP, gate driver for an external EPR blocking NFET) (DS §8.2.1, p.40). External HV NFET(s). | VBUS_IN/VBUS −0.3…**28 V**, CC 26 V (DS §5.1.1 p.5) | VQFN-32 RSM 4×4 mm | not found |
| TI TPD4S480 (companion) | n/a. "48V EPR Port Protector" | GPIO or auto-enable above 24 V | — | CC/SBU 63 VDC, ±65 V surge | WQFN-20 RUK 3×3 mm (DS SLVSH00, Nov 2024 §1) | not found |
| TI TPS25751 | Not EPR. Its datasheet front page lists PPS and liquid detect, no EPR line (SLVSH93A §1). Treat as **no**. | — | — | — | QFN 4×4 / 4×6 | not found |
| TI TPS26744 | **not found** (not checked) | | | | | |
| Diodes AP33772S | EPR/AVS **up to 28 V only** (DS DS46176 Description, p.1) | I2C, needs host MCU | ext. NFET (PWR_EN) | CC short protection 34 V (p.1) | W-QFN4040-24 | not found |
| WCH CH224Q / CH224A | PD3.2 EPR **≤28 V** (5–30 V request range, 140 W) | resistor / IO / I2C | — | not found | DFN10 / ESSOP10 | not found. WCH datasheet via LCSC mirror https://atta.szlcsc.com/upload/public/pdf/source/20250227/6D68A1393FFD6E9F0B2393231A5DDBA5.pdf (from search summary only; not read in full) |
| ST STUSB4531 | Standalone = **SPR only (≤20 V)**. EPR up to 240 W only in "hybrid" mode with ext HV protection and MCU software (ST FAQ/presentation, per search; https://www.st.com/en/interfaces-and-transceivers/stusb4531.html). DS DS15023 not read. | hybrid | ext HV protection | not found | not found | not found |
| ST STUSB4761 | **not found** | | | | | |
| STM32G0 UCPD | EPR is possible in the ST stack per community threads, but the HV front end is not integrated. **Not verified** from an ST primary doc. | MCU | ext HV protection | — | — | — |
| Infineon PMG1-S3 (CYPM1311) | EPR **28 V / 5 A (140 W)**, 28 V VBUS rating (Infineon PMG1-S3 page; https://www.infineon.com/part/CYPM1311-48LDXI) | MCU | — | 28 V | 48-QFN | not found |
| Infineon CCG7 | **not found** | | | | | |

**Recommendation:** TPS26750 + TPD4S480 is the only verified 48 V EPR sink found. It runs standalone from a GUI-made config, keepalive is handled by the PD controller (DS Table 8-4), and the MCU can read the contract over I2C. Every 28 V-class part (AP33772S, CH224, PMG1-S3) cannot reach 48 V.

## 3. ORing a 48 V USB-C input into a 6–58 V bus

Proposed topology (connector → bus):
1. **Type-C VBUS → TPD4S480-driven EPR blocking NFET** (TPS26750 DS Fig 8-4/8-5, §8.2.1 p.40). This NFET is off until the contract is up, so nothing at ≤5 V or pre-contract reaches the bulk cap. It also gives the PD controller its sink-path enable.
2. **LM74700-Q1 ideal-diode NFET**: ANODE = USB side, CATHODE = nerv bus. The datasheet gives a 20 mV regulated drop, reverse-current blocking in <0.75 µs, and "zero DC reverse current" (SNOSD17G §1). Abs max: ANODE −65…65 V, **CATHODE-to-ANODE −5…75 V** (§6.1 p.5). Recommended CATHODE-to-GND is 60 V (§6.3).
3. The main 6–58 V input gets its own LM74700 (or an existing diode) into the same node. The existing **hot-swap/current limit sits downstream of the OR node**, ahead of the 220 µF. That satisfies the PD r3.3 rule that capacitance above 100 µF be isolated by current limiting.

**Back-to-back question:** with a single ideal-diode FET (LM74700), the body diode points USB→bus, so the regen bus is blocked from the charger as long as the gate is pulled off. It does not need back-to-back FETs for reverse blocking. Back-to-back is needed in the *other* direction: to stop the bus from feeding the charger through stage 1 when the PD path is disabled before contract. Stage 1's FET source/drain orientation must be chosen so that its body diode also points USB→bus. Then two body diodes in series both block bus→USB.

When the brake chopper is idle and regen pushes the bus above 48 V (up to ~57 V chopper threshold): the LM74700 sees V(CATHODE) > V(ANODE) and turns the FET off in <0.75 µs. Reverse stress is (57 − 48) = 9 V, or 57–65 V with the USB side unplugged. That is inside the 75 V cathode-anode limit but **above the 60 V recommended cathode-to-GND** if regen overshoots past 60 V. A TVS/chopper clamp ≤60 V on the bus is needed for margin.

Do **not** use the LM74502 for this: "does not have reverse current blocking" (SNOSDE5A §3).

LTC4359 / LTC4412: **not checked** (no datasheet read).

## 4. Area and BOM delta

- **Receptacle:** GCT USB4081 (24-pin USB 3.2) is described as rated 240 W (48 V × 5 A), 20,000 cycles. GCT 16-pin parts (e.g. USB4805) list 5 A collectively for VBUS and 6.25 A for GND (GCT pages via search: https://www.futureelectronics.com/resources/featured-products/gct-240w-usb-type-c-connectors , https://www.mouser.in/new/gct/gct-usb4805-elevated-receptacle/). The USB4081 rating was not read in its own datasheet: verify. **A 6-pin receptacle with a 240 W / EPR rating: not found.**
- **BOM delta** (no prices found):
  - TPS26750 (4×4 mm)
  - TPD4S480 (3×3 mm)
  - 1–2 HV NFETs (≥80 V, 5 A)
  - LM74700-Q1 (SOT-23-6) + NFET
  - VBUS TVS (the TPS26750 DS says no external TVS is needed on CC with the TPD4S480; check the VBUS TVS separately)
  - ~10 passives
  - connector
- **Rough area:** ~2.5–3 cm² including the connector footprint. This is an estimate, not sourced.

Prices: **not found** for all parts (distributor automation blocked, see top).
