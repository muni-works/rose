# nerv: what an order needs

**Nothing is ordered. Order only with Cam's yes.** Board and shop files: `2252e0c2`, checked by the coordinator on 2026-12-24.

**The board can't be ordered complete today: no big shop shows stock of the port transistor (`Q11` to `Q14`).** Find those 8 first, then buy the rest.

All prices were seen on 2026-12-24. JLC's stock and part prices come from its own parts search. **The other shops are search engine views, some may be old: look again before buying.** No tax included.

## Parts JLC doesn't have

For 2 boards. The other 121 of 126 part numbers are in stock there. Tight: `U21` 7 left, `D3`/`D79` 10 left (2 and 4 needed).

| Part | Number | Needed | Where, stock, price for one |
|---|---|---|---|
| `Q11` to `Q14`, port transistor | Nexperia PSMN2R3-100SSEJ | 8 | **[DigiKey](https://www.digikey.com/en/products/detail/nexperia-usa-inc/PSMN2R3-100SSEJ/17874083): 0, 2,000 expected on 2027-07-26.** [DigiKey Germany](https://www.digikey.de/en/products/detail/nexperia-usa-inc/PSMN2R3-100SSEJ/17874083): 7.26 EUR, stock not seen. [LCSC](https://www.lcsc.com/product-detail/C7508970.html): 0, $23.37. Small dealers claim stock ([JAK](https://www.jakelectronics.com/productdetail/nexperia-psmn2r3100ssej-65013267) 1,641), origin unknown: not for this part |
| `C71` to `C73` | Panasonic 100SXV27M | 6 | [DigiKey Canada](https://www.digikey.ca/en/products/detail/panasonic-industry/100SXV27M/10315802): 1,780, 5.61 CAD |
| `Q4` | Nexperia PSMN5R5-100YSFX | 2 | [DigiKey UK](https://www.digikey.co.uk/en/products/detail/nexperia-usa-inc/PSMN5R5-100YSFX/17084898): 1,088, 2.62 GBP |
| `D1` | Littelfuse 8.0SMDJ51CA | 2 | [DigiKey](https://www.digikey.bg/en/products/detail/littelfuse-inc/8-0SMDJ51CA/10269572): 2,990, 4.84 EUR |
| `F2` | Schurter 3403.0281.23 | 2 | Mouser, seen through [thepartsdirect](https://thepartsdirect.com/part/3403028123~schurter): 1,276, $1.46 |

All five in **one parcel to JLC**, a few spares of each in it. JLC [takes 2 %, $10 at least, and duty and 13 % tax as a deposit](https://jlcpcb.com/help/article/how-to-consign-parts-to-jlcpcb). It answers for the soldering, not for these parts.

**Live look at DigiKey by Cam, 2026-12-24: PSMN2R2-100SSEJ 0 in stock, 1,960 expected on 2028-01-03 and 40 on 2028-06-21, 26 weeks from the factory, 6.08 EUR for one, 4.09 from 10. IPM018N10NM5LF2AUMA1 0 in stock, no date given, 52 weeks from the factory, $10.35 for one, $7.11 from 10.** So none of the four types that were in the running can be bought there now. The earliest date seen is PSMN2R3's, 2027-07-26, and that one is only a search engine's view. AOLV66935 would be the best one, no shop found.

**Settled on 2026-12-24 (Cam looked, coordinator decided): Mouser has neither PSMN2R2 nor PSMN2R3. The board gets a pre-charge path at each port and takes PSMN2R0-100SSFJ instead. Don't buy it yet: first the new circuit has to pass its simulations, see STATUS.md.** 8 are needed for two boards, plus spares. The order of types below is history.

**PSMN2R3's figures were corrected on 2026-12-24:** with today's resistors normal charging is slightly over its limit (1.02 and 1.01). PSMN2R2 is better (0.87 and 0.88), Infineon's IPM018N10NM5LF2 about the same (1.00). **Order decided (coordinator, 2026-12-24), first boards only:** 1. AOLV66935. 2. PSMN2R2-100SSEJ with 56k / 150k. 3. IPM018N10NM5LF2 with 75k / 200k, **but it needs a board change at `Q12` first**, see STATUS.md. 4. PSMN2R3-100SSEJ with 75k / 200k. The first one an authorized dealer really has. The parts list changes only once the type is settled.

**No: Nexperia PSMN2R9-100SSE.** Fits the pads, but takes less than half the current of PSMN2R3 at 1 ms. Charging 1.96 and 1.86, dead short 2.95 and 2.59. Don't buy the remaining stock.

**Out for now, don't buy (coordinator, 2026-12-24): ROHM RY7P250BMTBC.** Made for hot-swap, same pads and pin order, so no board change. But its curve is drawn close to the typical failure point and only for 25 C. Counted like the others, already normal charging may be over the limit, see STATUS.md, "Port trips". Stock at DigiKey only from search results that contradict each other: 1,733 and 733 to ship at once, an older page 0 with 1,784 due on 2026-10-30. Check the live page.

**Not on the board as it is now: Nexperia PSMN2R0-100SSF** (listed as in stock at DigiKey, Cam's search, 2026-12-24). It fits the pads, but it's made for fast switching, not for limiting current. In the same simulation with worst parts a dead short comes to 7.5 on a leg and 9.4 on an arm, charging to 14.8 and 13.2 (PSMN2R3: 1.52, 1.23, 1.02, 1.01). No switch-on resistor helps both. **Don't let a shop offer it as a replacement for PSMN2R3-100SSEJ.** Details in STATUS.md, "Port trips".

**Fallback Infineon IPM018N10NM5LF2** (fits `Q11`, `Q13` and `Q14`, at `Q12` two ground vias are too close to its metal; 0 in stock at DigiKey, see the live look above). Simulated with worst parts, 1.0 is the limit of its 125 C curve:
- **With today's resistors, charging is at 0.9 or less up to 2.1 mF on a leg port and 3.6 mF on an arm port.** That is measured total times 1.2, so 1.75 and 3.0 mF measured. With the assumed 330 uF per motor and the 1.2, the leg is over that (2.4), the arm under (3.2 with 8 motors).
- **Other switch-on resistors alone do it for charging:** `R304`, `R404` 75k instead of 56k: 0.87 at 2.4 mF. `R504`, `R604` 200k instead of 150k: 0.88 at 4.1 mF. The trip times stay. **But a dead short at switch-on gets worse:** leg 1.84 instead of 1.56, arm 1.44 instead of 1.29 (PSMN2R3 today: 1.52 and 1.23, corrected). Not accepted by anybody yet.

## Cost, 5 bare boards, 2 of them assembled

**Estimate, no quote.** Delivery to the US assumed.

| | USD | From |
|---|---|---|
| 5 boards, 8 layers, 1 oz, filled vias | 80 to 300 | weakest number: no current price is public for this stack |
| JLC's parts for 2 boards | 300 | its stock prices, extra pieces included |
| Assembly, both sides | 300 | [price page](https://jlcpcb.com/help/article/pcb-assembly-price) (2026-10-22), about 190 of it for loading 126 part numbers |
| The five missing parts, with spares | 140 to 300 | table above, the transistors at $7.50 to $23 |
| Postage to JLC and its fee | 60 to 100 | postage assumed |
| Shipping to us | 25 to 50 | assumed |
| US duty, 25 to 37.5 % | 200 to 450 | two board shops disagree: [25](https://www.ourpcb.com/blog/china-us-pcb-tariffs-2026), [37.5](https://www.nextpcb.com/blog/pcb-manufacturing-tariffs-2026-china-sourcing). Not checked officially |
| **Together** | **about 1,100 to 1,800** | plus sales tax, plus JLC's deposit until it comes back |

## On hand for the first power-up

- Adjustable supply with current limit, 0 to 60 V, and a second one that reaches 54 V. **Above 35 V only with leads measured at 0.2 to 1 uH.**
- Multimeter, LCR meter (100 kHz) with a series capacitor, scope, thermocouple, stopwatch.
- Resistors: 1k, 47k, and 100 to 300 ohm 50 W.
- Cables: XT60 to banana, the `J2` bridge, the `J4` cable with a stop button that stays pressed until turned (pins 2 and 4 bridged).
- Programming cable Tag-Connect TC2030 with an SWD programmer, USB-C cable.
- Two brake resistors, TE HCF80J4R7J, screwed to metal: [DigiKey NZ](https://www.digikey.co.nz/en/products/detail/te-connectivity-passive-product/HCF80J4R7J/13166140) 53 in stock, 111.75 NZD each.
- Glue for `C71` to `C73`: **DOWSIL 744, white, 90 ml**, [from $14](https://www.silmid.com/us/silicones/silicone-rtv/dow-corning-744-rtv-white-90ml-tube). Its data sheet still has to be read.
- One motor of each type, to measure its capacitance (at most 0.1 mA flows).
- **A test program. The firmware doesn't exist yet.**

Not needed for that: pack, computer converter.

## What could still make this version useless

- **The motors' input capacitance isn't measured, 330 uF each is assumed.** If the measured total times 1.2 is above 2.4 mF on a leg port or 4.1 mF on an arm port, that port can't switch on, and the board needs other parts. Cam owns 1 EL05 and 2 RS00: both types could be measured before an order (optional). RS02, RS05 and RS06 stay assumed. Per leg: 4 RS06, 2 RS00. Per arm with hand: 2 RS02, 2 RS00, 2 EL05.
- The port transistor goes over its limit when it's switched on into a dead short (simulated). It's accepted for the first boards only.
- Voltage peaks and the breaker chip are only simulated or calculated. If the bench shows higher peaks than 100 V, the board has to change.
