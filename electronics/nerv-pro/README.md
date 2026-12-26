# nerv pro: the power board of rook full

**Full circuit, routed on 6 layers. Nothing is measured or ordered.** The mini keeps [`nerv`](../nerv) unchanged. Cam's yes to a bigger board: 2026-12-26.

![Block diagram and board](plan.svg)

- [`nerv-pro.loon`](nerv-pro.loon): the circuit, 509 parts, the placement and all copper.
- [`build.sh`](build.sh) exports it and runs all checks. [`drc.sh`](drc.sh) is its last step: KiCad's design rules with our own on top ([`nerv-pro.kicad_dru`](nerv-pro.kicad_dru)).
- [`picture.ts`](picture.ts) writes `plan.svg`; the board in it is read from the Loon file.

## What it has to carry
Simulated walk with shoves ([`mini/walk/new-legs`](../../mini/walk/new-legs)), scaled to 70 kg, +-30 %. The program holds the total to 80 A, worked out every 5 ms. In the simulation that costs nothing: 32 of 48 shoves stay up at 36 V, 33 without the limit.

| At 36 V, shoved | Highest | Longest above the slow trip | Slow trip | At once |
|---|---:|---:|---:|---:|
| Total | 118 A for 5 ms | 0.31 s above 50 A | 50 A after 0.65 s (0.48 at the earliest) | 160 A |
| One leg | 107 A for 5 ms | 0.23 s above 45 A | 45.6 A after 0.65 s (0.48 at the earliest) | 139 A |

- **What the plugs take:** the battery's XT90 45 A for good, at 85 C of warming ([Amass](https://www.china-amass.net/uploads/XT90PW-M-SPEC.pdf)). The leg's XT90(2+2) only 30 A for good and 60 A for one minute ([Amass](https://datasheet.lcsc.com/datasheet/pdf/a11713f8aff3715867398e4b36c74373.pdf?productCode=C3040694)). The leg's slow trip at 45.6 A is after 0.65 s, so it fits. Lasting current, 35 A in all and 20 A per leg, is watched by the program as on nerv.
- Arms and waist take nerv's leg branch as it is: 17.9 A after 0.35 s, 52 A at once.
- **Leg wire:** two 14 AWG silicone wires per pole. At the trip each carries 22.5 A, by scaling about as warm as the mini's 16 AWG at 16 A.

## Standing on one leg with a bent knee
By hand from the joint torques of rook full, trunk level, +-30 %. The leg's slow trip is at 45.6 A.

| Knee bent by | Battery at 44 V | At 36 V, nearly empty |
|---:|---:|---:|
| 40 degrees | 21 A | 26 A |
| 60 | 34 A | 42 A |
| 70 | 42 A | 51 A |
| 90 | **59 A** | **72 A** |

- **What the robot can't do:** hold still on one leg with the knee bent more than about 65 degrees, or do a one-legged squat. For longer (20 A) it's 30 to 38 degrees. Both legs together are fine: 12 to 15 A each in a deep squat. Walking and catching a shove are fine, those peaks are shorter than the trip.
- **The program doesn't catch it yet.** Its limit of 80 A is for all motors together, one leg gets to 59 without reaching it. The breaker would cut the leg after 0.65 s and the robot would fall.
- **So the program needs a second limit: 40 A per leg, averaged over 0.45 s, and 50 A over 0.3 s.** It has to stop bending or put the other foot down before that. That allows about 58 degrees at 36 V and 68 at 44. Not written yet.
- **Why not 40 A over 0.3 s:** in rose's simulation 5 of 96 shoves go over that, for up to 0.2 s and up to 45 A, just when the leg needs it. The board takes 50 A for 0.3 s: calculated, the hottest copper warms by at most about 45 degrees, and the leg plug may carry 60 A for a minute. 50 A over 0.3 s alone would leave a gap, because lasting 46 to 50 A trips the hardware after 0.48 to 0.65 s. 40 A over 0.45 s acts before that. Whether a shove ever reaches it isn't simulated yet; the highest 0.65 s average was 30 A.

## What changes against nerv
| Block | nerv | nerv pro |
|---|---|---|
| Battery plug, fuse | XT60, 40 A soldered | XT90, 80 A bolted, 58 V DC, breaks 2,500 A |
| Polarity guard | 1 transistor | 2 |
| Breaker | 2 transistors, 1 mOhm | 3 transistors, 0.5 mOhm |
| Capacitors against the peak | 3 before the breaker | 4 before it, 2 behind it |
| Leg branches | 1 + 1 transistors, 2 mOhm, XT30 | 2 + 2, 1 mOhm, XT90 with CAN pins |
| Arms, waist | 2 branches | 3, same circuit |
| Brake | 1 channel | nerv's channel twice, one resistor each |
| CAN | 4 buses | 5 |
| Head | 48 V out, bought module | 16.8 V made on the board |
| Start | pulse through resistors, one per branch | one charger for all |
| Controller, stop, 5 V, 3.3 V | | the same |

**All big transistors are one type, Infineon IPT015N10N5,** nerv's breaker type. Brakes and charging use one type too, TI CSD19532Q5B, nerv's brake type.

## Short cut: the peak stays under 80 V
nerv's simulation with this board's parts: dead short right at a leg's plug, trips at the late end of their range (181 and 157 A), aged capacitors (30 of 47 uF, 53 mOhm), battery with 0.2 to 1 uH, one branch's or the breaker's trip slow, fast or missing.

| Highest voltage | Without the change | Two capacitors behind the breaker | One of those two loose |
|---|---:|---:|---:|
| Input of the head supply | 92 V | **67 V** | 77 V |
| Motor bus, input of the charger | 96 V | **69 V** | 79 V |
| Across a leg's transistors (100 V type) | 108 V | 91 V | **101 V** |

- **The breaker stays at 160 A.** The fix is two more polymer capacitors on the motor bus. Both converters take 100 V.
- Cut while braking at 55 V: 73 V at the head supply, 75 V on the bus, 100 V across the leg's transistors.
- 101 V on a 100 V transistor lasts well under a microsecond and only with a loose capacitor and a dead short at the plug.
- With Panasonic's 27 uF instead: 71 V on the bus, 80 with one loose.
- Approximate models, nothing measured.

## CAN: a fifth bus
Each motor takes 0.3 ms per exchange. The hand adds 20 to 25 % (coordinator's figure, 100 Hz).

| At 200 Hz | Motors | Four buses, waist on the left arm, neck on the right | Five buses |
|---|---:|---:|---:|
| Left arm with hand | 7 | 80 to 85 % | **62 to 67 %** |
| Right arm with hand | 7 | 74 to 79 % | **62 to 67 %** |
| Waist and neck | 5 | | 30 % |
| Each leg | 7 | 42 % | 42 % |

- **Drawn: a fifth bus for waist and neck.** nerv's fourth-bus circuit once more, about $3.40 of parts per board and one pin of the controller.
- Free instead: waist on a leg's bus, neck on the other's. The arms get the same 62 to 67 %, the legs 60 and 54 %. Not taken: a broken waist cable would then stop a leg.
- **The neck's CAN pair joins the waist's plug,** its power stays on the right arm's.

## Charging the motors' capacitors, whatever size they have
A converter (TI LM5013, 100 V) works as a current source behind the closed breaker. It fills one branch after the other through a diode and a small transistor each. The main transistors may close only once the plug has 83 % of the bus (79 to 86), nerv's hardware lock.

| Capacitors on the branch | Time, 2.5 A, motors drawing 15 W |
|---:|---:|
| 1 mF | 0.02 s |
| 6 mF | 0.14 s |
| 50 mF | 1.1 s |

- **A short can stay forever:** the chip limits its own current. Up to 5 ohm the plug never charges and the branch stays off. After 3 s without success the program gives up.
- It gets to about 91 % of the bus (calculated), so the lock was set to 83 instead of the 90 of the first plan.
- What limits it is the motors' own draw while they wake up: 15 W works at any size, 30 W doesn't. RobStride gives 18 mA per motor, about 1 W, for the types looked up so far.
- 2.5 A is assumed from TI's 3.2 A peak limit. TI doesn't give the pause after each limited pulse as a number, so this is a calculation, not a simulation.

## The head's supply on the board
A second LM5013: 16.8 V, 2 A, ahead of the breaker behind a 2 A fuse, so it stays on through a motor stop. About 6 dollars of parts, about 3 W of heat.
- **48 V stays off contact 270:** if the chip shorts, a clamp (`D48`) holds the output at 29 V at most until the fuse opens. By hand about 130 A for 0.4 ms (fuse 6 A2s, coil and wiring about 0.16 ohm). The clamp takes 171 A for 1 ms.
- **It doesn't limit at 2 A exactly.** In a fault up to about 3 to 5 A flow, over both contacts at 270.
- It's a supply, not a charger. Fine here, this head has no battery.

## Room and heat
**110 x 100 mm, flat on top of the battery** (rose), 31 mm high in all. Tall parts and plugs down, transistors and small parts up towards rose's aluminium plate.
- **All 509 parts fit without overlap** in KiCad. It's tight: about three quarters of the front is taken.
- **The back isn't flat:** the transistors are 2.3 mm high. The plate needs a soft heat pad over them, about 3 mm more height.
- **Cables, 25 mm free left and right: the XT90 fits.** Plugged in it reaches 13.5 mm past the board's plug ([Amass](https://www.china-amass.net/uploads/XT90PW-M-SPEC.pdf)), which leaves 11 mm for the bend of two 14 AWG. Shrink tube instead of Amass' rear cover, the cover takes 5 mm more.
- **Arm wire, planned:** two pairs of 20 AWG side by side, same length, joined at both ends (lymb). At 17.9 A for good about 70 C over the air, calculated. Not drawn yet.
- **6 layers are enough, 8 aren't needed.** See the next section.

| Heat, calculated | Walking | At 35 A lasting |
|---|---:|---:|
| Battery to bus | 4.5 W | 6.2 W |
| Legs, arms, waist | 3.2 W | 5.2 W |
| Head supply, 5 V | 3.9 W | 5.2 W |
| **Together** | **about 12 W** | **about 17 W** |

The table is the first estimate from the parts. Calculated from the finished copper, without fan and plate, degrees over the air: board on average / hottest spot. "Covered" means the back face gives off only 30 %.

| Load | 1 oz inside, open | 1 oz, covered | 0.5 oz inside, open | 0.5 oz, covered |
|---|---:|---:|---:|---:|
| Slow walk, 21 A in all, 9 A per leg | +29 / +60 | +41 / +75 | +31 / +78 | +44 / +95 |
| Shoved again and again, 35 A, 16 A per leg | +48 / +78 | +67 / +100 | +53 / +99 | +75 / **+124** |
| 35 A lasting, 12 A per leg | +45 / +74 | +64 / +94 | +50 / +93 | +70 / +116 |
| 35 A lasting, one leg 20 A | +47 / +74 | +66 / +95 | +52 / +92 | +73 / +116 |

Heat at 35 A lasting: 14.3 W with 1 oz inside, 16.1 with 0.5. Walking currents are effective ones at 36 V, so a nearly empty pack. The slow walk comes from the 690 W in [`full/SIZE.md`](../../full/SIZE.md), the shoved one from the simulation above (17 A in the busier leg), +-30 %.

- **Build-up: 6 layers, 1 oz outside, 1 oz inside.** Half an ounce inside makes the hottest spot about 20 degrees hotter, because the motor bus runs inside. JLCPCB makes 0.5 oz by default and offers 1 and 2 ([capabilities](https://jlcpcb.com/capabilities/pcb-capabilities)). No public price for the step found, the quote has to show it.
- **It needs the plate in any case.** At 40 C air and with a covered back, 35 A lasting would be near 135 C at the hottest spot, slow walking near 115.
- Biggest drop in the copper at 35 A: 54 mV across the motor bus. Most through one via: 2.6 A.

## Routing
![The six layers](layers.png)

| Layer | What's on it |
|---|---|
| Front | plugs, controller, signals, start charger's path |
| Inside 1 | ground, whole |
| Inside 2 | signals, one strip for the head supply |
| Inside 3 | 48 V motor bus, with an island of 3.3 V under the controller |
| Inside 4 | signals, strips from the battery input to the two small fuses and to C92 |
| Back | power transistors, signals |

- **KiCad 10.0.9: 0 errors, 0 open connections.** 210 warnings: 199 because KiCad's library isn't set up in the check, 11 about plug outlines at the board's edge and the plus and minus marks in the leg plugs' footprints.
- **Three checks KiCad doesn't have**, all in [`drc.sh`](drc.sh), so they run on every build:
  - [`metal-check`](../../shared/metal-check): a part's own metal over foreign copper. The first routing had 537 places too close, now 0. The routes and areas keep clear of the metal by rule, 24 small parts moved.
  - [`via-check`](../../shared/via-check): enough vias on every power path, at most 3.5 A each. Both leg shunts had 8 where 14 were needed, now 22.
  - [`thin-check`](../../shared/thin-check): takes the thin tracks of the power nets away and lists the pads that are cut off. **It found two more:** the head supply's capacitors `C101` and `C103` reached ground only by thin tracks. Fixed. 51 pads may hang on thin tracks, each with its reason in [`nerv-pro.thin.json`](nerv-pro.thin.json).
- One input capacitor each (`C96`, `C101`) sits right next to the two LM5013.
- **Filled and capped vias stay:** 427 of 1,575 have their hole in a pad, most under the transistors, shunts and clamps, where they carry the current and heat. At JLCPCB that costs nothing extra from 6 layers up ([their page](https://jlcpcb.com/help/article/pcb-via-covering)). Another maker may charge for it.
- **White print:** every plug has its name, no part numbers, checked by the same program as nerv's.

## Parts and cost
Stock and prices from JLC's public parts list on 2026-12-26, small quantities.

| Part | Per board | In stock | Each |
|---|---:|---:|---:|
| IPT015N10N5, transistor | 19 | 1,670 | $1.6 |
| CSD19532Q5B, small transistor | 8 | 10,398 | $2.4 |
| TPS48111, breaker chip | 6 | 9,993 | $3.4 |
| WSK25121L000FEA, 1 mOhm | 4 | 3,679 | $1.2 |
| WSK25122L000FEA, 2 mOhm | 3 | **223** | $3.4 |
| LM5013, converter | 2 | 20,481 | $1.3 |
| SRP1265A-470M, coil | 2 | 3,356 | $1.1 |
| MCP2518FD / TCAN1044AV, CAN | 2 / 2 | 1,747 / 44,225 | $2.6 / 0.6 |
| XT90PW-M / XT90PW(2+2)-M | 1 / 2 | 6,813 / 3,162 | $0.9 / 2.3 |
| XT30PW(2+2)-M | 3 | 23,921 | $0.6 |
| Fuse MIDI 80 A 58 V, JDT 0498080.J | 1 | 985 | |
| Metal spacer for M5, 4.5 mm high or a little more, at most 10 mm wide, under the fuse's lugs. **Fitted by hand, not from JLC's list** | 2 | | |
| Brake fuse 0680L7000 | 2 | **46** | $1.1 |
| Capacitor APAQ 101AVHA470M1012, 47 uF 100 V | 6 | 180 | $1.2 |
| Fuse 0680L2000, head | 1 | **20** | $1.1 |
| Clamp 5.0SMDJ18A, head | 1 | 2,155 and more, several makers | $0.4 |

- **Fuse:** 0998080 in the first version was wrong, that's the larger MEGA size with 51 mm between the holes. JDT's figures (58 V, breaks 2,500 A, 41 x 12 x 8 mm) are from the shop's listing, no sheet found. Same size with a sheet: OptiFuse MIDA-80A, but it only breaks 1,000 A at 58 V. The pack is 50.4 V.
- **Capacitor:** any 100 V polymer type of 10 mm, up to 13 mm high, at least 27 uF and at most 35 mOhm fits. Panasonic 100SXV27M goes on the same land. **Not AISHI SPZ1KM470G12:** the shop lists it as 100 V, by the maker's table that size is the 80 V type.

**About 550 to 950 dollars per board when two are built,** 1,100 to 1,900 together, five bare boards included. nerv's own estimate is 1,100 to 1,750 for two. Parts are about 190 of it per board, the rest is board, assembly, shipping and duty. Estimate from the first plan, no quote.

**Kept cheap:** 6 layers, 1 oz copper, filled vias at no extra cost, one type for all big transistors and one for all small ones, nerv's part types elsewhere. 14 pulse resistors fell away. Parts on both sides are needed, one side is too small.

## Lands against the makers' drawings
Compared on 2026-12-26 by the drawer. The coordinator looked at both plugs too and agrees; for the battery plug the sheet prints no signs, the chamfered side is minus as on the leg plug. Fuse, coil and capacitor: the drawer's reading only.

| Land | Drawing | Result |
|---|---|---|
| Leg plug `AMASS_XT90PW22_M` | [Amass XT90PW(2+2)-M](https://datasheet.lcsc.com/datasheet/pdf/a11713f8aff3715867398e4b36c74373.pdf?productCode=C3040694), page 3 | **Was wrong, corrected: + and - were swapped.** Seen from above with the opening away from you, + is on the right. One signal pin moved from 4.65 to 4.55 mm. Slots for the feet 0.85 x 1.95 as on the battery plug: the 1.50 on this sheet is shorter than its own 1.70 foot |
| Battery plug `AMASS_XT90PW_M_2026` | [Amass XT90PW-M](https://www.china-amass.net/uploads/XT90PW-M-SPEC.pdf) | KiCad's land has the right positions and signs, but holes of 3.8 where Amass asks for 3.9 (+0.1), and slots of 0.6 x 1.4 instead of 0.8 x 1.9. Own land with 3.95 and 0.85 x 1.95 |
| Fuse `Fuse_MIDI_30mm_M5` | [OptiFuse MIDA](https://www.optifuse.com/optifuse_ecommerce_tools/datasheets/MIDA.pdf), [Littelfuse 0498](https://wmsc.lcsc.com/wmsc/upload/file/pdf/v2/lcsc/2312190945_Littelfuse-0498080-MXT-HD_C19283190.pdf) page 2 | 30.0 mm between the holes in both, fits. Fuse 41 to 42 x 12 mm |
| Coil `L_Bourns_SRP1245A` | [Bourns SRP1265A](https://www.bourns.com/docs/Product-Datasheets/SRP1265A.pdf) | Same land, fits |
| Capacitor `CP_Elec_10x12.6` | [APAQ AVHA](https://datasheet.lcsc.com/datasheet/pdf/1ad2fe44c89a95713fa5fd1fe213717a.pdf?productCode=C20415677) | 10 x 12.3 mm, KiCad's standard land |

## Voltages
Checked with [`voltage-check`](../../shared/voltage-check). 66 parts have a row over their rating, all of a kind known from nerv ([STATUS.md](../nerv/STATUS.md)): 48 V or 5 V on small pins after a chip or transistor has already failed, and clamps or Zeners that conduct on purpose. The reasons don't depend on the current, so they hold at 160 A too.
- **One that does:** 101 V across a leg's 100 V transistors, see above.
- **Not in the check, 9 parts:** the Molex plugs of brake and head and the programming contacts (no sheet), the inputs of the comparators `U22`, `U42`, `U30`, `U38` (their limit counts from their own supply, all behind 20k or more) and three pins of `U7` at 3.3 V or less.

## Open
- [ ] What 1 oz inside costs more: only the quote shows it
- [ ] Pick the two metal spacers under the 80 A fuse. Its body hangs about 4 mm below its two lugs. They carry the full current, so brass or copper
- [ ] Program: 40 A per leg over 0.45 s and 50 A over 0.3 s, and the board reports both averages. First check the 0.45 s one against rose's shoves
- [ ] The battery has to give 80 A for 0.3 s and up to 118 A for some ms. Its own protection isn't chosen
- [ ] Plus and minus of both XT90 types checked on the real part
- [ ] **Before a leg cable is made: beep out CAN_H and CAN_L on the real leg plug.** Its two signal contacts sit side by side, the sheet doesn't say which hole belongs to which
