# nerv: what an order needs

**Nothing is ordered. Order only with Cam's yes.** Board and shop files: this version, with the pre-charge path at each port (2026-12-24). Checked by the coordinator on 2026-12-24.

**5 bare boards, 2 of them assembled.** Parts sit on both sides: 139 on top, 241 on the bottom, 380 per board, 131 part numbers. `2252e0c2` had parts on both sides too, so the kind of assembly doesn't change.

Prices were seen on 2026-12-24. JLC's stock and part prices come from its own parts search. **The other shops are search engine views, some may be old: look again before buying.** No tax included.

## Parts JLC doesn't have

The other 126 of 131 part numbers are in stock there. Tight: `U21` 7 left (2 needed), `D3`/`D79` 10 left (4 needed), `U1` 26 left (2 needed).

| Part | Number | On 2 boards | Buy | Where, stock, price for one |
|---|---|---|---|---|
| **`Q11` to `Q14`, port transistor** | **Nexperia PSMN2R0-100SSFJ** | 8 | **12 (4 spares)** | [RS UK](https://uk.rs-online.com/web/p/mosfets/0219461P): 2,000, 4.68 GBP from 10. [DigiKey UK](https://www.digikey.co.uk/en/products/detail/nexperia-usa-inc/PSMN2R0-100SSFJ/17874087): 7.27 GBP, 3.63 from 100. [DigiKey France](https://www.digikey.fr/en/products/detail/nexperia-usa-inc/PSMN2R0-100SSFJ/17874087): 1,469. Other DigiKey pages said 0, so check the live page |
| `C71` to `C73` | Panasonic 100SXV27M | 6 | 8 | [DigiKey Canada](https://www.digikey.ca/en/products/detail/panasonic-industry/100SXV27M/10315802): 1,780, 5.61 CAD |
| `Q4` | Nexperia PSMN5R5-100YSFX | 2 | 4 | [DigiKey UK](https://www.digikey.co.uk/en/products/detail/nexperia-usa-inc/PSMN5R5-100YSFX/17084898): 1,088, 2.62 GBP |
| `D1` | Littelfuse 8.0SMDJ51CA | 2 | 4 | [DigiKey](https://www.digikey.bg/en/products/detail/littelfuse-inc/8-0SMDJ51CA/10269572): 2,990, 4.84 EUR |
| `F2` | Schurter 3403.0281.23 | 2 | 4 | Mouser, seen through [thepartsdirect](https://thepartsdirect.com/part/3403028123~schurter): 1,276, $1.46 |

All five in **one parcel to JLC**. JLC [takes 2 %, $10 at least, and duty and 13 % tax as a deposit](https://jlcpcb.com/help/article/how-to-consign-parts-to-jlcpcb). It answers for the soldering, not for these parts. In `fab/nerv_bom.csv` the port transistor's shop number says "sent in".

**Only PSMN2R0-100SSFJ for `Q11` to `Q14`.** The circuit and its resistors are made for it. PSMN2R3, PSMN2R2, PSMN2R9, IPM018N10NM5LF2, AOLV66935 and RY7P250BM were looked at for the board without the pre-charge path, see STATUS.md, "Port trips".

`Y4` is now Seiko Epson X1E0000210177: JLC ran out of the YXC crystal on 2026-12-24. Same pins and pads (Epson's TSX-3225 sheet), 9 pF instead of 18 pF, which suits the two 10 pF capacitors beside it better.

## Cost, 5 bare boards, 2 of them assembled

**Estimate, no quote.** Delivery to the US assumed.

| | USD | From |
|---|---|---|
| 5 boards, 8 layers, 1 oz, filled vias | 80 to 300 | weakest number: no current price is public for this stack |
| JLC's parts for 2 boards | 290 to 315 | its parts search today, 287 for the exact number, 314 with its smallest lots |
| Assembly, both sides | 310 | [price page](https://jlcpcb.com/help/article/pcb-assembly-price) (2026-10-22), about 200 of it for loading 131 part numbers |
| The five missing parts, with spares | 150 to 200 | table above, the port transistors at $6 to $10 |
| Postage to JLC and its fee | 60 to 100 | postage assumed |
| Shipping to us | 25 to 50 | assumed |
| US duty, 25 to 37.5 % | 200 to 450 | two board shops disagree: [25](https://www.ourpcb.com/blog/china-us-pcb-tariffs-2026), [37.5](https://www.nextpcb.com/blog/pcb-manufacturing-tariffs-2026-china-sourcing). Not checked officially |
| **Together** | **about 1,100 to 1,750** | plus sales tax, plus JLC's deposit until it comes back |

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

Not needed for that: pack, the head's 16.8 V module.

## What could still make this version useless

- **The motors' input capacitance isn't measured, 330 uF each is assumed.** If the measured total times 1.2 is above 2.4 mF on a leg port or 4.1 mF on an arm port, that port can't switch on, and the board needs other parts. Cam owns 1 EL05 and 2 RS00: both types could be measured before an order (optional). RS02, RS05 and RS06 stay assumed. Per leg: 4 RS06, 2 RS00. Per arm with hand: 2 RS02, 2 RS00, 2 EL05.
- Voltage peaks and the breaker chip are only simulated or calculated. If the bench shows higher peaks than 100 V, the board has to change.
