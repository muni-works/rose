# Mini: one parts list with prices

**Bow and lugs are dropped (Cam, 2026-12-23). A handle for a hoist replaces them. Don't buy or make the lugs, their pins or the "WITH LUGS" screws.** They're still in the list and in the sums below. The handle is drawn: [`HANDLE.md`](loon/mini/HANDLE.md), one part, milled 7075, 75 g.

**Nothing is ordered, and nothing on this list can be ordered yet.** Every metal part waits for a measured motor, a reviewed drawing and a measured export file. State of 2026-12-23, US dollars, without shipping, duty and tax.

**All together about $13,110, likely between $9,700 and $17,800.** The biggest unknown is the milled metal: no shop has quoted any of it.

| | About | Range | Basis |
|---|---:|---:|---|
| Motors in legs and waist | $2,325 | 2,325 to 3,516 | shop pages |
| Milled metal: legs, pelvis, chest | $4,155 | 2,000 to 6,100 | **guess** |
| Bought small parts, battery, wiring | $975 | 720 to 1,350 | mostly guess |
| nerv power board, 5 bare, 2 assembled | $925 | 840 to 1,010 | nerv's estimate |
| Both arms, without grippers | $3,500 | 2,800 to 4,400 | lymb's estimate |
| Head and neck, without a computer | $780 | 640 to 920 | skul's estimate |
| Two grippers | $450 | 400 to 550 | skul's estimate |

Not in it: covers, the overhead support with its bow (about $250, guess), spare parts, tools. The computer is already here.

**Lists kept by others, linked and not copied:** [arms](https://github.com/muni-works/rose/blob/claude/j1-rs02/arm/build/MINI-PARTS.md) (lymb), [head and neck](https://github.com/muni-works/rose/blob/claude/skul-cooling/head/PARTS.md) (skul), [power board](https://github.com/muni-works/rose/blob/nerv-a3-jlc/electronics/nerv/fab/nerv_bom.csv) (nerv).

## Motors in legs and waist
| Motor | Where | Number | Each | Together | Dearer shop |
|---|---|---:|---:|---:|---:|
| RS06 | hip roll, pitch, yaw, knee | 8 | from $210 | $1,680 | [$312](https://www.roboticscenter.ai/store/product/robstride-06) |
| RS02 | waist | 1 | from $145 | $145 | [$228](https://www.roboticscenter.ai/store/product/robstride-02) |
| RS00 | ankles | 4 | from $125 | $500 | $198, search result only |

- "From" prices: [AIFITLAB's RobStride page](https://aifitlab.com/collections/robstride-motor), read on 2026-12-23, all in stock. "From" is the cheapest version; which one that is still has to be checked.
- The shoulder motors (RS02) are in the arms' list. Two RS00 and one EL05 are already here; the arms count them.
- **First buy one RS06, one RS02 and one RS05 to measure, if Cam agrees.** The robot needs them anyway. What to measure: [`measure/`](measure/README.md).

## Milled metal
All prices are my own guesses for one robot from an online shop, possibly wrong by half. Weights come from the drawings.

| Part | Drawing | Material | Number | Weight each | Each, guess |
|---|---|---|---:|---:|---:|
| Rear plate | `pelvis_mech` | 7075-T6, 9.5 mm | 1 | 383 g | $140 |
| Waist bracket | `pelvis_mech` | 7075-T6 | 1 | 200 g | $200 |
| Hip arm, left and right, **each marked "7075"** | `pelvis_mech` | **7075-T651,** certificate with at least 435 MPa yield | 2 | about 300 g | $200, for 6061; 7075 somewhat more |
| Upper thigh | `leg_mech` | 7075-T6 | 2 | 225 g | $180 |
| Lower thigh | `leg_mech` | 7075-T6 | 2 | 413 g | $300 |
| Shin | `leg_mech` | 7075-T6 | 2 | 439 g | $300 |
| Crank 1 and 2 | `leg_mech` | 7075-T6, 5 mm | 4 | 15 g | $40 |
| Ankle cross | `leg_mech` | 7075-T6 | 2 | 51 g | $80 |
| Foot lug, front and rear | `leg_mech` | 6061-T6 | 4 | 39 g | $60 |
| Foot plate | `leg_mech` | 6061-T6, 6 mm | 2 | 121 g | $70 |
| Rod sleeve, long and short | `leg_mech` | steel | 4 | about 13 g | $15 |
| Cones for the rod ends, 4 per leg | `leg_mech` | steel, turned | 8 | 0.5 g | $10 |
| Chest front plate | `chest_mech` | 7075-T6, 12 mm | 1 | 543 g | $220 |
| Chest rear plate | `chest_mech` | 7075-T6, 10 mm | 1 | 558 g | $220 |
| Chest deck with waist hub | `chest_mech` | 7075-T6 | 1 | 381 g | $200 |
| Neck plate | `chest_mech` | 7075-T6, 10 mm | 1 | 353 g | $100 |
| Bracket for the charging socket | `chest_mech` | 6061-T6 sheet, 3 mm | 1 | 22 g | $15 |
| Shield behind the charging socket | `chest_mech` | plastic sheet (polycarbonate), 1 mm, bent | 1 | 5 g | $5 |
| Bracket for the fuse holder | `chest_mech` | 6061-T6 sheet, 3 mm | 1 | 13 g | $15 |
| **DROPPED, don't make:** lug for the support's bow | `support_mech` | 7075-T6 | 2 | 519 g | $120 |

## Bought small parts, battery, wiring
| What | Number | Each | Basis |
|---|---:|---:|---|
| Battery, 48 V, 12 cells in series, 145 x 120 x 40 mm: [CASFROM](https://www.amazon.com/CASFROM-Replacement-Battery/dp/B0HCNX7ZC8) or [CPZZ](https://www.amazon.com/CPZZ-Rechargeable-Connector-Continuous-Skateboard/dp/B0H4569DLM) | 1 | $250 | **guess, no price seen:** both pages refused to load. Similar packs: $209 and [$320](https://boneeboard.com/products/12s-battery-pack-for-electric-skateboard), search results only. Pack and leads together must not be below 30 mOhm |
| Charger for 12 cells, 50.4 V at most, output isolated from mains earth | 1 | $40 | guess |
| Converter for the computer, XP Power DTE6048S12, 48 to 12 V | 1 | $78 | nerv, distributor search, stock not checked |
| Brake resistor, TE HCF80, 4.7 ohm, two side by side give 2.35 | 2 | $52 | search result only, for [another value](https://uk.rs-online.com/web/p/chassis-mount-resistors/2059516) (GBP 39.35) |
| M5 rod end, male, DIN ISO 12240-4 series K | 8 | $27 | search result only, for a [similar one](https://www.motion.com/products/sku/00148497). Check ball 11.11, width 8, 33 mm to the ball |
| Bushing [igus GFM-0810-10](https://uk.rs-online.com/web/p/plain-bearings/2692709) and [GFM-0810-08](https://uk.rs-online.com/web/p/plain-bearings/2692708) | 4 + 4 | $1 | search result only (GBP 0.60) |
| Ankle pins 8 mm hardened, 4 mm and 3 mm pins (three of the 4 mm go into the waist motor's disc and three into each hip-roll motor's, **required**), shims 5x10x0.5 | 1 lot | $20 | guess |
| Screws for legs, pelvis and chest. **Waist motor's disc: 6x M4x14, each hip-roll motor's disc: 6x M4x16, all class 12.9, never 8.8,** bagged and labelled apart | 1 lot | $40 | guess |
| Neck bracket screws: 4x M5x18 in front, 4x M5x30 behind, those also hold the handle | 8 | in the line above | |
| **DROPPED, don't buy:** the "WITH LUGS" set, 4x M5x25 class 12.9 and 4x M5x25 flat button head with washers | 0 | | |
| Stop switch that stays pressed, start button | 1 each | $30 together | guess, no models chosen |
| Charging socket Weipu SP1312/S2, plug SP1310/P2 for the charger's cable, and a cap that closes flush with the cover | 1 + 1 + 1 | $10 | nerv: socket about $3.60 at DigiKey; the rest is a guess, no cap chosen |
| Fuse for the charging wire: holder Schurter 0031.1622, fuse Schurter SHF 6.3 x 32 mm. **Value open** until the pack's label states a charging current | 1 + 1 | $12 | nerv: holder about 8 pounds in a box of 50, fuse about $1 |
| Tool, stays out of the robot: test cable for the `Q1` check, XT60 to fit nerv's `J1` (XT60PW-M) and two stackable 4 mm banana plugs, about 1 m, 0.75 mm2 or thicker. Red is plus on pin 2, black minus on pin 1 | 1 | $10 | guess; nerv's wish |
| Lead from the pack to nerv: XT60 at nerv's `J1`, the separate battery cut-off in between. The cut-off has to interrupt plus. **The pack's own plugs are open:** probably XT60 for the output and XT30 for charging (search extracts, 2026-12-23, nobody has seen the page). **Never charge through the XT60.** A photo of the pack settles it | 1 | $15 | guess, without the cut-off: no model chosen |
| **DROPPED, don't buy:** pins for the support's bow, 12 mm hardened, with split pins | 2 | $5 | guess |
| Wire, plugs, clips, sleeves for legs and chest | 1 lot | $80 | guess |
| Battery tray and straps, rubber soles | 1 lot | $50 | guess; the tray is Cam's decision |

Screw lengths and numbers per joint: [`LEG.md`](loon/mini/LEG.md), [`PELVIS.md`](loon/mini/PELVIS.md), [`CHEST.md`](loon/mini/CHEST.md). **Don't buy screws for motor outputs before the hole depth is measured.**

## Before anything is ordered
1. One motor of each type measured, one page each: [`measure/`](measure/README.md). The battery too.
2. Each drawing reviewed, each exported file measured. Only that exact file goes to a shop.
3. Quotes for the metal, with Cam's yes.
