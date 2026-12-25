# Mini: one parts list for one whole robot

**Nothing is ordered. Nothing here may be ordered yet:** no real motor is measured and most milled parts have no exact STEP. State of 2026-12-25.

- **quote needed** = no public price found. No guess stands in for it.
- **read** = the shop's page was opened on that day. **search** = only seen in a search result, the page refused or wasn't opened. Look again before buying.
- Without shipping, duty and tax. Pounds and euros aren't converted.
- **here** = Cam already owns it.

## Sum of what has a price

| | |
|---|---:|
| Motors still to buy, cheapest shops (the RS06 is on back order there) | $3,609 |
| The same motors from one shop that has the RS types in stock | $5,634 |
| Everything else with a dollar price | $613 |
| Priced in pounds | £103 |
| Priced in euros | €42 |

**So about $4,220 plus £103 and €42 is known. The big part is missing:** all milled metal, both batteries, the power board and the printed gripper parts need quotes. There's no honest total before that.

## Already here

| What | Needed | Here | Still to buy |
|---|---:|---:|---:|
| Computer: Orin Nano Super dev kit, sits in the head | 1 | 1 | 0 |
| Camera, Raspberry Pi v2 | 2 | 2 | 0 |
| Motor RS00 | 8 | 2 | 6 |
| Motor EL05 | 4 | 1 | 3 |
| USB to CAN adapter | 1 | 1 | 0 |
| 3D printer | 1 | 1 | 0 |

## Motors

| Motor | Where | Needed | Buy | Each | Together | In stock elsewhere, each |
|---|---|---:|---:|---:|---:|---:|
| RS06 | hip x3 and knee, both legs | 8 | 8 | [$210](https://aifitlab.com/products/robstride-06-motor), read 2026-12-25, **back order** | $1,680 | [$312](https://www.roboticscenter.ai/store/product/robstride-06), read 2026-12-25 |
| RS02 | J1, J2 in both arms, waist | 5 | 5 | [from $145](https://aifitlab.com/collections/robstride-motor), read 2026-12-23 | $725 | [$228](https://www.roboticscenter.ai/store/product/robstride-02), read 2026-12-25 |
| RS00 | J3, J4 in both arms, ankles | 8 | 6 | [from $125](https://aifitlab.com/collections/robstride-motor), read 2026-12-23 | $750 | [$198](https://www.roboticscenter.ai/store/product/robstride-00), read 2026-12-25 |
| EL05 | J7 in both arms, both grippers | 4 | 3 | [$80](https://aifitlab.com/products/robstride-edulite-05-motor), search 2026-12-25 | $240 | [$150](https://www.roboticscenter.ai/store/product/robstride-05), shown there as a related part, read 2026-12-25, stock not checked |
| RS05 | neck | 2 | 2 | [$107](https://sonnyrobotics.com/products/robstride-rs05-motor), read 2026-12-25 | $214 | [$180](https://www.roboticscenter.ai/store/product/robstride-05), read 2026-12-25 |

## Made parts: metal

**All of it: quote needed.** Weights from the exported files, each piece. Threads and fits of the body's parts: [SHOP-TABLE.md](loon/mini/SHOP-TABLE.md).

| Part | File | Made from | Number | g each |
|---|---|---|---:|---:|
| **Chest** | | | | |
| Upright, front and rear | `loon/mini/chest_sheet.loon` | 7075 plate, 8 and 10 mm | 1 + 1 | 458, 705 |
| Deck | same | 7075 plate, 8 mm | 1 | 148 |
| Angle at the deck, two and two mirrored | same | 6061 angle, sawn | 2 + 2 | 17 |
| Waist hub | same | 7075, turned | 1 | 162 |
| Clamping ring, inner | same | 7075, 2 mm | 1 | 10 |
| Neck bracket | same | 5052 sheet, 6 mm, folded | 1 | 166 |
| Handle for the hoist | `loon/mini/handle.loon` | 7075, milled | 1 | 75 |
| **Pelvis** | | | | |
| Pelvis half | `loon/mini/pelvis_halves.loon` | 7075, milled | 2 | 299 |
| Waist cage | same | 7075, milled | 1 | 263 |
| Clamping ring, outer | same | 7075, 2 mm | 1 | 9 |
| **Legs** | | | | |
| Hip arm, left and right | `loon/mini/hip_arm.loon` | 7075, milled | 1 + 1 | 325 |
| Upper thigh, left and right | `loon/mini/thigh_upper.loon` | 7075, milled | 1 + 1 | 297 |
| Lower thigh, left and right | `loon/mini/thigh_lower.loon` | 7075, milled | 1 + 1 | 514 |
| Shin, left and right | `loon/mini/shin.loon` | 7075, milled | 1 + 1 | 559 |
| Foot, left and right | `loon/mini/ankle.loon` | 7075, milled | 1 + 1 | 294 |
| Crank 1 and 2, left and right | same | 7075 | 2 + 2 | 18, 17 |
| Cross | same | 7075 | 2 | 32 |
| Rod 1 and 2 | same | 7075, 8 mm round | 2 + 2 | 12, 4 |
| Rod pin | same | 42CrMo4, turned | 4 | 8 |
| Stop bar, 16 long | `loon/mini/pelvis_halves.loon` | 3003-H14, 5.5 mm round | 10, plus spares | 1.0 |
| Stop bar at hip forward/back, 16 long | same | 3003-H14, 4 mm round | 8, plus spares | 0.5 |
| Stop bar, 14 long | `loon/mini/ankle.loon` | same | 8, plus spares | 0.9 |
| **Arms** | | | | |
| Shoulder plate | `../arm/lymb_mini_shoulder.loon` | 7075, 6.35 mm | 2 | 149 |
| J1's stop block | same | 42CrMo4 | 2 | 70 |
| Part 2 | `../arm/lymb_mini_part2.loon` | 7075, milled | 2 | 248 |
| Part 3: front plate, rear plate, cup | `../arm/lymb_mini_part3.loon` | 7075 | 2 + 2 + 2 | 72, 100, 44 |
| Part 4 | `../arm/lymb_mini_part4.loon` | 7075, milled | 2 | 116 |
| Part 5 | `../arm/lymb_mini_part5.loon` | 7075, milled | 2 | 139 |
| J4's stop ring | same | 7075 | 2, plus 2 spare | 11 |
| Elbow piece | same | 3003-O, 4 mm | 4, plus 4 spare | 1.2 |
| J2's arc | `../arm/lymb_mini_j2_arcs.loon` | 3003-O, 3.175 mm | 4, plus 8 spare | 1.3 |
| Lid of J2's stop | same | 7075 | 2 | 4 |
| J2's bearing pin | `../arm/lymb_mini_j2_pin.loon` | 42CrMo4, turned | 2 | 22 |
| J7's spacer | `../arm/lymb_mini_j7.loon` | 7075, turned | 2 | 37 |
| **Couplings** | | | | |
| Arm half at the hand | `../head/neck/chuk/arm-el05-lathe.loon` | 7075, lathe | 2 | 78 |
| The same under the neck | `../head/neck/chuk/arm-chest-lathe.loon` | 7075, lathe | 1 | 76 |
| Latch pin and button | `../head/neck/chuk/latch-pin.loon`, `latch-button.loon` | 17-4PH | 3 + 3 | |
| Leaf spring, height picked by measuring | `../arm/tool/chuk-spring.loon`, `chuk-spring-high.loon` | 17-7PH sheet, 0.75 | 9 | |
| **Grippers, for both** | | | | |
| Coupling plate | `../arm/tool/gryp-chuk-plate.loon` | 7075, 7 mm | 2 | 34 |
| Laser parts, one bent | [gryp mini's list](../arm/tool/fab4/mini/BOM.md) | 6061 and 5052 | 9 per gripper | 59 per gripper |
| Hub | same | 6061, turned | 2 | 11 |
| **Neck** | | | | |
| Tray | `../head/neck/tray.loon` | 7075 | 1 | 32 |
| Coupling plate | `../head/neck/plate.loon` | 7075 | 1 | 33 |
| Sleeves, pin, pegs | `../head/neck/sleeve.loon`, `pivot.loon`, `peg.loon` | steel | 4 + 1 + 2 | 19 together |

## Made parts: printed

| What | Material | g | Price |
|---|---|---:|---|
| All covers: chest 351, pelvis 68, waist 45, legs 610, shoes 70, arms 554 | ASA | 1,698 | |
| Head shell, neck cover, neck arms, battery holders | ASA | about 280 | |
| Clips, saddles, pin holders. The legs' eight cable clips: 4 g. The two plates over the hip cables: 3 g | ASA | small | |
| **ASA together, without supports and failed prints** | | **about 1,970** | 3 spools of 1 kg, [$26.99](https://www.matterhackers.com/store/c/asa) each, read 2026-12-25, **out of stock:** $80.97 |
| Two ankle sleeves 12 each, gripper pads | TPU 95A | 26 | 1 spool, [$25.99](https://store.anycubic.com/products/tpu-filament), search 2026-12-25 |
| Gripper shells and jaws, both grippers | PA12, from a print service | 74 | quote needed |

## Bearings and joints

| What | Number | Price |
|---|---:|---|
| Waist bearing, crossed roller 70 x 86 x 8, IKO CRBS708 | 1 | [$310.75](https://www.3bgsupply.com/crbs708-iko), read 2026-12-25. In stock in the UK: [£219.61](https://taperedrollerbearings.co.uk/products/CRBS708T1-IKO-p407333296), read 2026-12-25, not in the sum. The type fits by size only, preload and seal aren't picked |
| Rod end M6 male, GAR 6 UK | 8 | [€4.70](https://www.kugellager-panta.de/en/home-vm/slide-bearing/rod-ends/maintenance-free-rod-ends/gar-galuk-external-thread-/gelenkkopf-m-6-aussengewinde2013-01-19-23-53-37-detail) each from 4, without tax, read 2026-12-25: €37.60 |
| Ankle bushing igus GFM-0810-10 | 4 | [$0.69](https://www.tme.com/us/en-us/katalog/bearings_113476/p,igus_967/), search 2026-12-25: $2.76 |
| Ankle bushing igus GFM-0810, 7 or 8 long | 4 | quote needed |
| J2's bush 20 x 23 x 10, cut to 7 | 2 | [$1.09](https://www.123bearing.com/accessories/bushes/pap/pap2010-p10), search 2026-12-25: $2.18 |
| Bush 12 x 14 for the neck's right arm | 1 | quote needed, no model picked |
| Gripper: pinion module 1, 16 teeth, bore 8 | 2 | [£10.01](https://uk.rs-online.com/web/p/spur-gears/5216222), search 2026-12-25: £20.02. It has a hub that has to come off |
| Gripper: rack module 1, 8 x 8, aluminum, cut to 48 | 4 | quote needed |
| Gripper: bearing 688ZZ, 8 mm shaft, POM sheet, gap pad, standoffs | for 2 | quote needed |

## Screws, pins

Lengths are the drawings'. **Buy none before the thread depths of the real motors are measured.**

| What | Where | Number | Price |
|---|---|---:|---|
| M4x16 cap head, 12.9 | hip arm 12, upper thigh 24, shin 12, cage 8 | 56 | [100 for $18.49](https://www.zoro.com/zoro-select-m4-070-socket-head-cap-screw-socket-black-oxide-alloy-steel-16-mm-length-100-pk-m4c16kcs/i/G0939967), search 2026-12-25 |
| M4x14 cap head, 12.9 | waist hub to motor | 6 | quote needed |
| M4x6 flat head | tongues of the pelvis | 4 | quote needed |
| M3x10 flat head, 12.9 | pelvis half to pitch motor | 12 | quote needed |
| M3x16 flat head | hip arm to roll motor | 16 | quote needed |
| M3x14 flat head | lower thigh to turn and knee motor | 32 | quote needed |
| M3x14 cap head, 12.9 | shin to ankle motors | 14 | quote needed |
| M3x12 flat head | cage to waist motor. The length isn't in the drawing, it's the arm's for the same motor | 9 | quote needed |
| M3x8 flat head | cranks 24, waist bearing 10, hip cover 4 | 38 | quote needed |
| M2.5 flat head, 6 to 16 long | waist bearing 12, covers | about 42 | quote needed |
| M2.5x6 flat head | cable clip on the lower thigh's ring | 2 | quote needed |
| M2x5 flat head | plate over the hip cable | 4 | quote needed |
| M2.5x12 for plastic | shoes | 4 | quote needed |
| M6x12 extra low head, two cut to 11 | rod ends to cranks | 4 | quote needed |
| M4 with nut, and M4 into the hub | angles 16, hub 8 | 24 | quote needed |
| M5x18 and M5x30, low round head, with nuts | neck bracket, handle | 4 + 4 | quote needed |
| M3x10 | chest cover | 4 | quote needed |
| Pins 4 mm | motor discs of pitch, roll, turn, knee and waist 27, cage 4 | 31 | quote needed |
| Pins 3 mm | cranks | 12 | quote needed |
| Pins 8 mm, hardened: 36, 28 and 24 long | ankle crosses | 2 of each | quote needed |
| Arms, every size | [arms' list](../arm/build/MINI-PARTS.md#screws-for-one-arm) | both arms | quote needed |
| Head and neck, every size | [head's list](../head/neck/SCREWS.md) | 1 set | quote needed |
| Grippers, every size | [gryp mini's list](../arm/tool/fab4/mini/BOM.md) | 2 sets | quote needed |
| **M3x10 flat head cut to 9.0,** gripper's coupling plate to its top disc | full x10 would press on the motor. No washer, the heads are sunk | 8 | quote needed |

## Boards and electronics

| What | Number | Price |
|---|---:|---|
| Power board nerv, 5 bare, 2 of them assembled | 1 lot | quote needed. Single part prices with links: [ORDER.md](../electronics/nerv/ORDER.md) |
| Board from 48 to 16.8 V for the head, in the chest | 1 | [$8.16](https://shop.rfid-life.com/products/500w-dc-dc-step-down-constant-voltage-constant-current-adjustable-power-module-dc12-95v-to-1-5-90v-high-power-18a-buck-converter), read 2026-12-25, the page also says out of stock |
| Contact ring for the neck, contact strips for the grippers, small circuit boards | 1 + 2 | quote needed |
| Spring pin, Mill-Max 0908-1 | 15 with a wire | quote needed, the only price found is years old |
| Brake resistor, TE HCF80J4R7J, 4.7 ohm | 2 | [£41.41](https://www.enrgtech.co.uk/category/resistors/chassis-mount-resistors), search 2026-12-25: £82.82 |
| Amplifier, Adafruit 3006 | 1 | [$5.95](https://www.adafruit.com/product/3006), read 2026-12-25 |
| Microphone, Adafruit 3421 | 2 | [$6.95](https://www.adafruit.com/product/3421), read 2026-12-25: $13.90 |
| Speaker, Same Sky CES-36269-24-L200 | 1 | [€4.48](https://www.digikey.at/en/products/detail/same-sky-formerly-cui-devices/CES-36269-24-L200/28173763), search 2026-12-25 |
| Stop switch that stays pressed, start button | 1 + 1 | quote needed, no models picked |

## Batteries

| What | Number | Price |
|---|---:|---|
| Robot: 48 V pack, 12 cells, with its own BMS, at most 145 x 120 x 40 mm | 1 | quote needed, **not picked.** No pack of that size with a public price found on 2026-12-25 |
| Charger for it, 50.4 V | 1 | quote needed, none with a public price found |
| Battery cut-off between pack and power board | 1 | quote needed, not picked |
| Head: pack of 4 flat cells, 16.8 V, with protection board and plug | 1 | quote needed, the maker proposes the cell |

## Cables and plugs

| What | Number | Price |
|---|---:|---|
| 16 AWG silicone, red and black: legs about 8 m, arms 7.2 m | 2 packs of 25 + 25 ft | [$35.58](https://www.ebay.com/itm/116996101322), search 2026-12-25: $71.16 |
| 26 AWG silicone, two colors, for CAN: the same way | 2 spools of 50 ft | [$8.80](https://bntechgo.com/bntechgo-26-gauge-silicone-wire-spool-black-50-feet-ultra-flexible-high-temp-200-c-600v-26-awg-silicone-rubber-wire-with-30-strands-of-tinned-copper-wire-stranded-wire-for-model-battery/), some colors $9.34, search 2026-12-25: $17.60 |
| Hip cables: 16 AWG ETFE, thin-walled, M22759/32-16, red and black | 1.6 m each | quote needed |
| The same: 26 AWG, M22759/32-26, two colors | 1.6 m each | quote needed |
| 20 and 22 AWG ETFE, elbow to hand | 3.4 m each | quote needed |
| 22 and 26 AWG ETFE, neck | 4 + 4 wires | quote needed |
| Plug XT30(2+2)-F, one per motor | 27 | [100 for $45.99](https://www.ebay.com/itm/285941576739), search 2026-12-25 |
| Camera cable, 22 to 15 pins, 200 mm | 2 | [$2.70](https://www.adafruit.com/product/5818), read 2026-12-25: $5.40 |
| Charging socket Weipu SP1312/S2 | 1 | [$3.60](https://www.digikey.com.mx/en/products/detail/weipu-connector/SP1312-S2-C/19092307), search 2026-12-25 |
| Its plug SP1310/P2, cap, fuse with holder | 1 each | quote needed |
| XT60 leads, angled plugs for the computer, crimps, sleeves, ties, tape. Six of the ties 2.5 wide, for the legs' cable clips | 1 lot | quote needed |
| Rubber sole 5 mm, battery straps, thread lock, glue | 1 lot | quote needed |

## Not in it
The hoist with its straps, the desk base for the head, tools, spare motors.
