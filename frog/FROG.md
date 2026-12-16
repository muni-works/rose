# frog

frog is a 12-DoF research and education quadruped built from rose's parts. It is a design study:
nothing has been ordered, cut or built, every image is a render, and every number is a model
output or an estimate unless its tag says otherwise. Written 2026-12-16.

Tags: **[manual]** RobStride RS spec book 2026-10-09 (`~/Developer/robstride_assets`, read 2026-12-16).
**[kp]** kinepedia record, path given. **[lymb]** the lymb line's cost notes (lymb-line-spec.md, 2026-12-16).
**[model]** output of a script in this folder. **[est]** my estimate, no source.

| ![](renders/frog-34.png) | ![](renders/frog-side.png) |
|---|---|
| frog, 3/4 (render) | frog, side (render) |
| ![](renders/frog-front.png) | ![](renders/frog-back-34.png) |
| frog, front (render) | frog, rear 3/4 (render) |

## 1. Concept

**Use case: research and education quadruped**, not a muni street-work platform. The reasons:

- A street platform has to be sealed, carry a tool and run for hours. frog is an open 3.2 mm plate
  frame with bare motors (only RS02 has an IP67 variant [manual]). It carries about 3 kg (section 2)
  and runs about an hour.
- A lab robot is what these parts already do well: open firmware, RobStride motors anyone can buy,
  and rose's head and controller. It is also the shop's existing buyer, the same one the lymb arms sell to.

**Size class: Go2 / Lite3 class.** 13.8 kg [model], hip about 310 mm off the ground, 527 mm long.

**Legs: 3 DoF per leg** (ab/ad, hip pitch, knee), the default. Nothing in the use case needs a fourth.

**Reused from rose, part for part:**

| frog part | rose source | change |
|---|---|---|
| leg | `body/quad.py` `inline_parts`: the quad00 limb module that rose's humanoid grew out of (`body/README.md`). Ab/ad reversed on the yoke base with its output on the body wall, hip and knee motors in a pocketed 3.2 mm thigh box, direct knee, inline shin, TPU ball paw | none. Called with `mot='rs06', ab_mot='rs02', LT=LS=180`. **Not** the current rose mini leg: `k1_structure.py` takes only `quad.MOTORS` from it |
| leg motors | rose mini's leg motors (`body/fab/BOM.csv`): RS06 hip pitch + knee, RS02 | same SKUs |
| body | `quad.inline` box: two walls carry the ab/ad outputs, two decks, knees point in | new, about 120 lines in `frog.py`, using `quad.softbox`, `pocket` and `warren` |
| head | cortex (`head/cortex.loon`), docked through rose's dock parts | none. It sits on a two-plate neck over the front hips |
| controller | nerv (`electronics/limb-controller`): 2 CAN buses × 3 motors at 1 kHz | **one nerv per leg pair** (2 per frog): one leg per bus, exactly its rated load |
| battery | rose body pack (12S2P P50B, 432 Wh), halved | 12S1P, 216 Wh, 44.4 V nominal, same BMS and dock |
| skins, colours | rose palette: satin black skin, aluminium plates, municipal-orange accent, rose e-stop | printed PETG shell over the body; legs bare like lymb |

**Deviations from the brief.**
- **No fork joints.** frog's hip and knee each hang off a single motor output in the thigh box, as in the
  quad00 module; they are not lymb's "every pitch joint is a fork" (`arm/rose_fork.py`). I kept the module
  because it is the leg rose already has generator code for, and it packs a whole leg into one plate stack.
  A fork-joint leg would be a new design (decision 1).
- **Not rose mini's current leg.** The K1-layout mini leg (`k1_structure.py`) shares the motors and the
  3.2 mm plate idiom, not the module.

The quad00 leg before the module had a 2:1 sheet-gear knee (`body/leg.py`). That gear is the
lever if the knee ever needs more (section 6).

## 2. Actuator sizing ([model], `frog/sizing.py`)

Load cases:
- stand: four feet down
- trot: duty 0.5, half-sine vertical GRF, ±0.15 horizontal, 0.10 lateral, +10 % for swing
- walk: duty 0.75
- peak: trot peak × 1.5, for stumbles and landings
- get-up: from a 45° knee fold, a transient checked against peak

Thermal uses `arm/thermal_v10.py`'s method and constants. The motor is bare on its plates, so
G = h(A_can + 0.5 A_plates). Plate areas come from the module's own profiles (`quad.LIMB_PROFILES`). The RS06
can is 82.6 mm (`RS06-new.step`) × 49 mm [manual].

Two continuous limits:
- **Rotating-rated × f** is the limit for a moving joint: the manual's rating is measured turning at 100 rpm.
- **Stall-continuous × f** (0.63 × rated, the RS02/RS04 ratio in `fork_checks`; [est] for RS06) is the limit
  for a held pose. For the gaits it is a conservative lower bound.

| joint | motor | stand | trot RMS | walk RMS | cont. rotating (f) | cont. stall | trot ×rot / ×stall | walk ×rot / ×stall | stand ×stall | peak need | vendor peak | ×peak |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ab/ad | RS02 | 1.5 | 4.4 | 3.6 | 6.7 (0.96) | 4.2 | **1.54 / 0.97** | 1.88 / 1.19 | 2.7 | 11.9 | 17 [manual] | **1.43** |
| hip pitch | RS06 | 0.0 | 0.9 | 0.7 | 9.8 (0.89) | 6.2 | 11.4 / 7.2 | 14 / 8.8 | — | 2.3 | 36 [manual] | 15 |
| knee | RS06 | 3.6 | 6.2 | 5.1 | 9.7 (0.88) | 6.1 | 1.57 / 0.99 | 1.93 / 1.21 | 1.7 | 17.1 (get-up 5.6) | 36 [manual] | 2.10 |

All torques in N·m.

- **Binding joint: ab/ad (RS02)**, both in trot continuous and in peak. The knee is right behind it. The
  ab/ad load depends mostly on the assumed lateral GRF (0.10 Fz), so it is the number to check first in sim.
- **Payload on the back:**
  - trotting: 5.9 kg at 1.0× rotating-rated, **3.2 kg at 1.25×**
  - walking: 9.6 / 7.0 kg at the same margins
  - against the stall bound: 0 kg trotting, 2.6 kg walking
- **Published payload: 3 kg** (section 4).
- **Leg length matters.** At 210 mm segments the knee had about 20 % less margin. 180 mm with a taller
  stance (knee interior about 106°) is the pick.
- **The hip is oversized** (×11). An RS02 hip saves 0.9 kg and $260 at list, but rose's module takes one motor
  type for hip and knee, so that is a module change (decision 3).

**Sets compared** ([model], same cases; payload at 1.0× rotating-rated, all margins ≥ 1; list price for 12 motors [kp]):

| ab/ad / hip / knee | mass | trot payload | walk payload | motors at list | note |
|---|---:|---:|---:|---:|---|
| **RS02 / RS06 / RS06** | 13.8 kg | 5.9 kg | 9.6 kg | $2,260 | **pick**: rose mini's leg motors, buildable in the module today |
| RS06 / RS06 / RS06 | 14.8 | 7.0 | 8.6 | $2,520 | +1 kg and +$260 for an RS06 ab/ad |
| RS02 / RS02 / RS06 | 12.9 | 6.9 | 10.6 | $2,000 | needs a mixed thigh box (module change) |
| RS02 / RS06 / RS03 | 14.9 | 4.8 | 11.1 | $2,320 | RS03 has no drawing in the model and is US-backordered (lymb notes) |
| RS02 / RS02 / RS02 | 11.9 | 1.8 | 5.0 | $1,740 | knee peak ×1.15: too thin |

**Motor set and prices:**

| motor | qty | list ([kp], retrieved 2026-11-29..12-15) | landed, used for cost |
|---|---:|---|---|
| RS06 | 8 | $210 (`actuator.wiki/data/actuators/robstride/rs06.yaml`) | $235 [est] |
| RS02 | 4 | $145 (`.../robstride/rs02.yaml`) | $190 [lymb] |
| total | 12 | $2,260 | $2,640 |

**nerv load:** about 18 A peak bus current per leg pair at the trot peak [model]. That is under nerv's 40 A peak
and 45 A trip. The average is far lower, about 3 A per pair while trotting.

## 3. CAD and renders

- `frog/frog.py` builds the robot from `body/quad.py` and `body/leg.py`. It writes `out/stl/` (48 meshes),
  `out/frog.loon` (which uses `head/cortex.loon` for the head), `out/mass.json` and `out/geometry.json`.
- `frog/clash.py` checks every leg part against every body part, and front legs against rear legs. It covers
  stance, ±30° of thigh swing, ±15° of ab/ad, and their combinations. All clear [model].
  - At 20° of ab/ad the inner thigh plate touches the skin on two legs, so **ab/ad range is ±15°**.
  - Not swept: knee fold, and the shin is 2.5 mm off the skin side.
- `frog/render.sh` renders through `vcad-render --photoreal`, the renderer and style of `body/renders/body-node`.
  The white wedge and horizon band are that studio's backdrop (compare `body/renders/body-node/mini-34.png`).
  Each image is a render:
  - `frog/renders/frog-34.png`
  - `frog/renders/frog-side.png`
  - `frog/renders/frog-front.png`
  - `frog/renders/frog-back-34.png`

```bash
U="uv run -q --with manifold3d<3 --with numpy --with trimesh --with scipy --with shapely --with ezdxf --with networkx --with mapbox_earcut"
$U python frog/frog.py && $U python frog/clash.py && $U python frog/sizing.py && python3 frog/bom.py && sh frog/render.sh
```

`manifold3d<3` matters: version 3 drops `FillRule`, which `body/` imports.

## 4. Specs a shop can publish (all **modelled**: "derived" in the shop's spec schema; draft in `shop.yaml`)

| spec | value | basis |
|---|---|---|
| height, standing, to top of head | 571 mm | `geometry.json` (dock at 450 mm) + cortex height 121 mm |
| height to top of back | 368 mm | `geometry.json` deck 362 + 6 mm skin |
| length × width | 527 × 339 mm | `geometry.json` |
| mass with battery and head | 13.8 kg | `sizing.py`: actuators 6.49 + plates and skins 4.19 [model] + battery, head, nerv, harness 3.15 [est] |
| degrees of freedom | 12 (3 per leg) | design |
| payload on the back | up to 3 kg | trot at 1.25× rotating-rated continuous: 3.2 kg; walk against the conservative stall bound: 2.6 kg |
| battery | 216 Wh, 44.4 V Li-ion (12S1P 21700), swappable | design |
| runtime | about 2.5 h standing, about 1 h walking | [est]: 63 W standing, 154 W trotting at 0.6 m/s, 85 % usable |
| actuators | RobStride RS06 ×8, RS02 ×4 | design |
| compute | cortex head: Jetson Orin NX 16 GB, stereo cameras, mics, speakers, face screen | `head/SPEC.md` |
| controllers | 2 × nerv, CAN at 1 kHz per joint | `electronics/limb-controller/DESIGN.md` |
| top speed | **not published** | the model has no gait or speed result. The 6.3 m/s foot-speed ceiling is kinematic only |

## 5. Cost and price (`frog/bom.py`, lymb method: landed retail motors, 3 % fees + 3 % warranty, $50/h)

| | q1 | q10 |
|---|---:|---:|
| motors (12) | $2,640 | $2,640 |
| everything else (plates, skins, 2 nerv, battery, charger, cortex, IMU, e-stop, harness, crate) | $2,710 | $2,045 |
| labour (20 h / 10 h) | $1,000 | $500 |
| **unit cost, with cortex** | **$6,350** | **$5,185** |
| unit cost, headless (bring your own compute) | $5,100 | $4,135 |

Margin after fees and warranty, q1 / q10:

| price | with cortex | headless |
|---|---|---|
| $5,999 | −12% / 8% | 9% / 25% |
| $6,999 | 3% / 20% | 21% / 35% |
| **$7,999** | **15% / 29%** | 30% / 42% |
| $8,999 | 23% / 36% | 37% / 48% |

**Recommendation: $7,999 with the cortex head, reservation-only, built in batches of 10.**
That is 15% margin on a single unit and 29% in a batch, the same shape as lymb pro ($3,999: 14% / 30%).
A headless frog at $5,999 (9% / 25%) is a decision for Cam.

**Against comparable quadrupeds** (kinepedia list prices; record paths under `~/Developer/actuator.wiki/data/robots/`):

| robot | price | mass / payload | record |
|---|---|---|---|
| Unitree Go2 Air | $1,600 (no controller) | about 15 kg / about 7 kg | `unitree/go2-air.yaml` |
| Unitree Go2 Pro | $2,800 (no controller) | about 15 kg / about 7–8 kg | `unitree/go2-pro.yaml` |
| DEEP Robotics Lite3 Basic | $4,250 | about 12 kg / 5 kg continuous | `deep-robotics/lite3.yaml` |
| Mangdang Mini Pupper 2 | $649 | 0.45 kg | `mangdang/mini-pupper-2.yaml` |
| Unitree A2 | £22,320 | about 42 kg | `unitree/a2.yaml` |
| DEEP Robotics X30 Pro | $63,000 | | `deep-robotics/x30-pro.yaml` |
| Boston Dynamics Spot | $74,500 | 32.5 kg | `boston-dynamics/spot.yaml` |

frog does not win on price or payload. A Go2 costs a fifth as much and carries more, on Unitree's
custom geared motors. What frog sells is openness and kinship:
- every part is purchasable and repairable
- the firmware and CAD are open
- the controller, head, motors and plates are the same ones in the lymb arms and rose
- the head comes off and works on a desk, or on rose

The price only stands up if frog is listed as a muni research platform. It does not hold as a cheaper Go2.

## 6. What blocks a first build

1. **RS06 envelope disagrees with the spec book.** `body/quad.py` MOTORS has the RS06 at D88 × L64 with
   output and back patterns marked ASSUMED. The spec book [manual] says D82 × H49, and `RS06-new.step`
   measures D82.6.
   - Sizing uses the measured can.
   - The CAD still draws rose's larger envelope, so the published width and length are slightly conservative.
   - Read the bolt patterns off the STEP before any plate is cut. This also blocks rose mini's fab package.
2. **Thermal margins rest on estimates.** These are the rotating-vs-stall split, the 0.63 stall factor, and the
   ab/ad lateral load. Against the stall bound the trot is at 1.0×. Before publishing any payload,
   bench-measure an RS02 on a yoke and an RS06 on a thigh box (torque to 120 °C, turning and held). If it
   comes up short, the levers are:
   - an RS06 ab/ad (+$260)
   - the 2:1 sheet-gear knee from `body/leg.py`
3. **No gait.** There is no controller, sim or policy for frog. Locomotion is the product, so a policy in
   sim (MuJoCo / Isaac with this geometry) comes before any hardware order.
4. **Priced on estimates.** nerv PCBA, the cortex BOM (Orin NX, carrier and the rest are NOT PRICED in
   `body/fab/BOM.csv`), the battery and the plates all need quotes.
5. **nerv for legs.** It was designed around an arm. Check its connectors against RS06 (XT30 + GH1.25)
   versus the XT30(2+2) bus, its brake resistor sizing for leg regen (landings), and that it carries an IMU
   or a place to mount one.
6. **Masses not weighed.** Head (1.1 kg), nerv, harness and battery are estimates. The plates and skins
   come from CAD volumes.
7. `body/quad.py` `dog()` is broken (`LT` undefined, line 683). frog doesn't use it.

## 7. Must not claim on the shop page

- that frog exists, walks, trots, climbs or has been tested. It is a design: say "in design" and "render"
- any top speed, step height, slope, stair or jump figure. None is modelled
- a payload above 3 kg, or any payload without "modelled"
- any runtime figure not labelled as an estimate
- weatherproofing, any IP rating, outdoor or street use, or snow
- a ship date or lead time. Reservation-only, no build queue (shop-architecture.md: "Never invent a number")
- that the motors, nerv or cortex are muni-made. RobStride motors are bought in; nerv and cortex are muni designs, unbuilt
- comparisons that read as "better than Go2 / Lite3" on any number
- the RS06 or RS02 rated torque as frog's joint torque. The leg's continuous torque is derated ([model] RS06 about 9.7 turning, 6.1 held)
- an ab/ad range beyond ±15°

## 8. Decisions for Cam

1. Research quad (this design) vs. a street-work platform. The latter needs sealed motors and more torque, so it waits for rana / torc.
2. Legs: keep the quad00 limb module (this design), or redesign them around lymb's fork joint as the brief suggested.
3. Price: $7,999 with cortex (recommended), and whether to also list a headless frog at about $5,999.
4. Module change: a mixed thigh box (RS02 hip, RS06 knee) saves 0.9 kg and $260. An RS06 ab/ad buys margin for $260 more.
5. Deposit %, and whether frog takes reservations before a sim gait exists.
6. Name: `frog` was also an old BVR rover hostname (`frog-0`), and is an unrelated coding agent at `~/Developer/frog` / frog.toys.
