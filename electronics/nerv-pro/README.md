# nerv pro: the power board of rook full

**First plan. Nothing is routed, simulated in detail, measured or ordered.** The mini keeps [`nerv`](../nerv) unchanged. Cam's yes to a bigger board: 2026-12-26.

![Block diagram and board](plan.svg)

- [`nerv-pro.loon`](nerv-pro.loon): the board's outline and the parts the big currents flow through, at true size. The control parts come from nerv's file in the next step.
- [`picture.ts`](picture.ts) writes `plan.svg`; the board in it is read from the Loon file.

## What it has to carry
Simulated walk with shoves ([`mini/walk/new-legs`](../../mini/walk/new-legs)), scaled to 70 kg, +-30 %. The program holds the total to 80 A, worked out every 5 ms. In the simulation that costs nothing: 32 of 48 shoves stay up at 36 V, 33 without the limit.

| At 36 V, shoved | Highest | Longest above the slow trip | Slow trip | At once |
|---|---:|---:|---:|---:|
| Total | 118 A for 5 ms | 0.31 s above 50 A | 50 A after 0.65 s (0.48 at the earliest) | 160 A |
| One leg | 107 A for 5 ms | 0.23 s above 45 A | 45 A after 0.6 s | 140 A |

- **The slow trips sit at what the plugs take for good:** XT90 45 A for 85 C of warming ([Amass](https://www.china-amass.net/uploads/XT90PW-M-SPEC.pdf)). Lasting current, 35 A in all and 20 A per leg, is watched by the program as on nerv.
- Arms and waist take nerv's leg branch as it is: 17.9 A after 0.35 s, 52 A at once.
- **Leg wire:** two 14 AWG silicone wires per pole. At the trip each carries 22.5 A, by scaling about as warm as the mini's 16 AWG at 16 A.

## What changes against nerv
| Block | nerv | nerv pro |
|---|---|---|
| Battery plug, fuse | XT60, 40 A soldered | XT90, 80 A bolted, 70 V DC, breaks 2,500 A |
| Polarity guard | 1 transistor | 2 |
| Breaker | 2 transistors, 1 mOhm | 3 transistors, 0.5 mOhm |
| Leg branches | 1 + 1 transistors, 2 mOhm, XT30 | 2 + 2, 1 mOhm, XT90 with CAN pins |
| Arms, waist | 2 branches | 3, same circuit |
| Brake | 1 channel | nerv's channel twice, one resistor each |
| Head | 48 V out, bought module | 16.8 V made on the board |
| Start | pulse through resistors, one per branch | one charger for all |
| Controller, stop, CAN, 5 V, 3.3 V | | the same. The waist's CAN is on the left arm's bus, so the end resistors move to the last motors |

**All big transistors are one type, Infineon IPT015N10N5,** nerv's breaker type. That gets rid of the port transistor nobody had in stock: it was only needed because nerv's first idea charged the motors through it.

## Charging the motors' capacitors, whatever size they have
A converter (TI LM5013, 100 V) works as a current source. It fills one branch after the other through a small transistor each. The main transistor may close only once the plug is above 90 % of the bus, nerv's hardware lock.

| Capacitors on the branch | Time, 2.5 A, motors drawing 15 W |
|---:|---:|
| 1 mF | 0.02 s |
| 6 mF | 0.14 s |
| 50 mF | 1.1 s |

- **A short can stay forever:** the chip limits its own current. Up to 5 ohm the plug never charges and the branch stays off. After 3 s without success the program gives up.
- What limits it is the motors' own draw while they wake up: 15 W works at any size, 30 W doesn't. RobStride gives 18 mA per motor, about 1 W, for the types looked up so far.
- 2.5 A is assumed from TI's 3.2 A peak limit. The table is a simple calculation, a full simulation comes with the circuit.

## The head's supply on the board
A second LM5013: 16.8 V, 2 A, ahead of the breaker behind nerv's 5 A fuse, so it stays on through a motor stop. About 30 x 22 mm and 6 dollars of parts, about 3 W of heat.
- Its input needs nerv's 5 V converter's filter: the bus peaks at up to 96 V when a short is cut (simulated on nerv), the chip takes 100.
- **It doesn't limit at 2 A exactly.** In a fault up to about 3 to 5 A flow, over both contacts at 270.
- It's a supply, not a charger. Fine here, this head has no battery.

## Room and heat
**130 x 100 x 27 mm, flat on top of the battery** (rose), 8 layers. Flat back up against an aluminium plate, tall parts down. The draft fits without overlap. Open with rose: room for the plugged-in cable halves beyond the edge.

| Heat, calculated | Walking | At 35 A lasting |
|---|---:|---:|
| Battery to bus | 4.5 W | 6.2 W |
| Legs, arms, waist | 3.2 W | 5.2 W |
| Head supply, 5 V | 3.9 W | 5.2 W |
| **Together** | **about 12 W** | **about 17 W** |

Without a fan and without the plate, scaled from nerv's figures by area, that's about 27 to 37 C over the air on average when walking, 40 to 53 at 35 A, hot spots 15 to 25 more. The plate brings it down. Not calculated yet.

## Parts and cost
Stock and prices from JLC's public parts list on 2026-12-26, small quantities.

| Part | Per board | In stock | Each |
|---|---:|---:|---:|
| IPT015N10N5, transistor | 19 | 1,670 | $1.6 |
| TPS48111, breaker chip | 6 | 9,993 | $3.4 |
| WSK25121L000FEA, 1 mOhm | 4 | 3,679 | $1.2 |
| WSK25122L000FEA, 2 mOhm | 3 | **223** | $3.4 |
| LM5013, converter | 2 | 20,481 | $1.3 |
| XT90PW-M / XT90PW(2+2)-M | 1 / 2 | 6,813 / 3,162 | $0.9 / 2.3 |
| XT30PW(2+2)-M | 3 | 23,921 | $0.6 |
| Fuse 0998080, 80 A | 1 | 0 at JLC, [377 at DigiKey](https://azcus.digikey.com/en/products/detail/littelfuse-inc/0998080-UX-2M8/15297491) (search result, page not opened) | $12.3 |
| Brake fuse 0680L7000 | 2 | **46** | $1.1 |

**About 550 to 950 dollars per board when two are built,** 1,100 to 1,900 together, five bare boards included. nerv's own estimate is 1,100 to 1,750 for two. Parts are about 190 of it per board, the rest is board, assembly, shipping and duty. Estimate, no quote.

## Open
- [ ] Room for the plugged-in cables (rose)
- [ ] The battery has to give 80 A for 0.3 s and up to 118 A for some ms. Its own protection isn't chosen
- [ ] Cutting a short at 160 A instead of 80: simulate again, clamps and transistors
- [ ] Lands of XT90PW(2+2) and the fuse compared with the makers' drawings by somebody else
