# Mini: one parts list with prices

**Nothing is ordered, and nothing on this list can be ordered yet.** Every metal part waits for a measured motor, a reviewed drawing and a measured export file. State of 2026-12-23, US dollars, without shipping, duty and tax.

**All together about $12,700, likely between $9,600 and $17,400.** The biggest unknown is the milled metal: no shop has quoted any of it.

| | About | Range | Basis |
|---|---:|---:|---|
| Motors in legs and waist | $2,325 | 2,325 to 3,516 | shop pages |
| Milled metal: legs, pelvis, chest | $3,770 | 1,900 to 5,700 | **guess** |
| Bought small parts, battery, wiring | $960 | 700 to 1,300 | mostly guess |
| nerv power board, 5 bare, 2 assembled | $925 | 840 to 1,010 | nerv's estimate |
| Both arms, without grippers | $3,500 | 2,800 to 4,400 | lymb's estimate |
| Head and neck, without a computer | $780 | 640 to 920 | skul's estimate |
| Two grippers | $450 | 400 to 550 | skul's estimate |

Not in it: covers, the overhead support, spare parts, tools. The computer is already here.

**Lists kept by others, linked and not copied:** [arms](https://github.com/muni-works/rose/blob/claude/j1-rs02/arm/build/MINI-PARTS.md) (lymb), [head and neck](https://github.com/muni-works/rose/blob/claude/skul-cooling/head/PARTS.md) (skul), [power board](https://github.com/muni-works/rose/blob/nerv-a3-jlc/electronics/nerv/fab/nerv_bom.csv) (nerv).

## Motors in legs and waist
| Motor | Where | Number | Each | Together | Dearer shop |
|---|---|---:|---:|---:|---:|
| RS06 | hip roll, pitch, yaw, knee | 8 | from $210 | $1,680 | [$312](https://www.roboticscenter.ai/store/product/robstride-06) |
| RS02 | waist | 1 | from $145 | $145 | [$228](https://www.roboticscenter.ai/store/product/robstride-02) |
| RS00 | ankles | 4 | from $125 | $500 | $198, search result only |

- "From" prices: [AIFITLAB's RobStride page](https://aifitlab.com/collections/robstride-motor), read on 2026-12-23, all in stock. "From" is the cheapest version; which one that is still has to be checked.
- The shoulder motors (RS02) are in the arms' list. Two RS00 and one EL05 are already here; the arms count them.
- **First buy one of each to measure, if Cam agrees.** Nobody has measured a real motor.

## Milled metal
All prices are my own guesses for one robot from an online shop, possibly wrong by half. Weights come from the drawings.

| Part | Drawing | Material | Number | Weight each | Each, guess |
|---|---|---|---:|---:|---:|
| Rear plate | `pelvis_mech` | 6061-T6, 9.5 mm | 1 | 369 g | $120 |
| Waist bracket | `pelvis_mech` | 6061-T6 | 1 | 192 g | $180 |
| Hip arm, left and right | `pelvis_mech` | 6061-T6 | 2 | 289 g | $200 |
| Upper thigh | `leg_mech` | 7075-T6 | 2 | 225 g | $180 |
| Lower thigh | `leg_mech` | 7075-T6 | 2 | 413 g | $300 |
| Shin | `leg_mech` | 7075-T6 | 2 | 439 g | $300 |
| Crank 1 and 2 | `leg_mech` | 7075-T6, 5 mm | 4 | 15 g | $40 |
| Ankle cross | `leg_mech` | 7075-T6 | 2 | 51 g | $80 |
| Foot lug, front and rear | `leg_mech` | 6061-T6 | 4 | 39 g | $60 |
| Foot plate | `leg_mech` | 6061-T6, 6 mm | 2 | 121 g | $70 |
| Rod sleeve, long and short | `leg_mech` | steel | 4 | about 13 g | $15 |
| Cones for the rod ends, 4 per leg | `leg_mech` | steel, turned | 8 | 0.5 g | $10 |
| Chest front plate | `chest_mech` | 6061-T6, 12 mm | 1 | 522 g | $200 |
| Chest rear plate | `chest_mech` | 6061-T6, 10 mm | 1 | 537 g | $200 |
| Chest deck with waist hub | `chest_mech` | 6061-T6 | 1 | 366 g | $180 |
| Neck plate | `chest_mech` | 6061-T6, 10 mm | 1 | 339 g | $90 |

## Bought small parts, battery, wiring
| What | Number | Each | Basis |
|---|---:|---:|---|
| Battery, 48 V, 12 cells in series, 145 x 120 x 40 mm, XT30: [CASFROM](https://www.amazon.com/CASFROM-Replacement-Battery/dp/B0HCNX7ZC8) or [CPZZ](https://www.amazon.com/CPZZ-Rechargeable-Connector-Continuous-Skateboard/dp/B0H4569DLM) | 1 | $250 | **guess, no price seen:** both pages refused to load. Similar packs: $209 and [$320](https://boneeboard.com/products/12s-battery-pack-for-electric-skateboard), search results only. Pack and leads together must not be below 30 mOhm |
| Charger, 50.4 V, to match the pack | 1 | $40 | guess |
| Converter for the computer, [XP Power DTE6048S12](https://www.digikey.com/en/products/detail/xp-power/DTE6048S12/5931181), 48 to **12 V** | 1 | $90 | search result only. Whether the computer takes 12 V or needs 19 isn't settled |
| Brake resistor, TE HCF80, 4.7 ohm, two side by side give 2.35 | 2 | $52 | search result only, for [another value](https://uk.rs-online.com/web/p/chassis-mount-resistors/2059516) (GBP 39.35) |
| M5 rod end, male, DIN ISO 12240-4 series K | 8 | $27 | search result only, for a [similar one](https://www.motion.com/products/sku/00148497). Check ball 11.11, width 8, 33 mm to the ball |
| Bushing [igus GFM-0810-10](https://uk.rs-online.com/web/p/plain-bearings/2692709) and [GFM-0810-08](https://uk.rs-online.com/web/p/plain-bearings/2692708) | 4 + 4 | $1 | search result only (GBP 0.60) |
| Ankle pins 8 mm hardened, 4 mm and 3 mm pins, shims 5x10x0.5 | 1 lot | $20 | guess |
| Screws for legs, pelvis and chest | 1 lot | $40 | guess |
| Stop switch that stays pressed, start button, charging socket with a contact, fuse and holder for the charging wires | 1 each | $60 together | guess, no models chosen |
| Wire, plugs, clips, sleeves for legs and chest | 1 lot | $80 | guess |
| Battery tray and straps, rubber soles | 1 lot | $50 | guess; the tray is Cam's decision |

Screw lengths and numbers per joint: [`LEG.md`](loon/mini/LEG.md), [`PELVIS.md`](loon/mini/PELVIS.md), [`CHEST.md`](loon/mini/CHEST.md). **Don't buy screws for motor outputs before the hole depth is measured.**

## Before anything is ordered
1. One RS06, one RS02 and one RS00 measured, and the battery too.
2. Each drawing reviewed, each exported file measured. Only that exact file goes to a shop.
3. Quotes for the metal, with Cam's yes.
