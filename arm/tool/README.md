# chuk (tool changer) + knub (ball end) + gryp + gryp mini: design for review

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../electronics/BEFORE_FIRST_SESSION.md).

> **DO NOT MAKE: wrong geometry in export (2026-12-22).** vcad drops or mangles cuts in these files. Don't slice, quote or order from them, or from any export of them:
> - `chuk_el05.loon`, `chuk_rs00.loon`, `knub_lymb.loon`, `knub_mini.loon`, `knub_pro.loon`: the shared `chuk_ring` has wrong geometry in export, do not make. Small pieces are gone elsewhere. vcad warns ("the cut was missed") but still reports ok.
> - `proto/chuk3_base.loon`, any STL or STEP of it, and anything sliced from it. vcad gives no warning at all. The stored STL, G-code and round 1 kit had the wrong shape and have been removed; `proto/PROTO.md` says what must pass before they come back.
>
> - `chuk3_el05.loon`, `chuk3_rs00.loon`: no warning at all. Both share the same bad `chuk_tool_plate`: about 15 mm³ is missing in total, mostly from the lugs (z -7.7 to -6.35), and the mesh is open. `chuk_adapter` is an open mesh with small slivers left in the leaf-spring reliefs. The leaf springs and `pad_arcs` match the design in shape, but their meshes are open too.
>
> The design is unchanged. Each part has its own cause and gets its own vcad fix, so a new vcad release alone doesn't clear this. Remove a note only after the fix for that part has landed and a point-by-point check of the new export against the design passes. Volume, open edges and a section view aren't enough.

Status: design only. Nothing built, bought, quoted or cut. Names locked by Cam (2026-12-16): the tool changer is **chuk** (as in a drill chuck). The line brief called it "nub",
and earlier commits on this branch called it "knub". **knub** is now the ball end: the arm's default end effector
when no tool is fitted, a round ball like the Booster K1's hands.

Shop names (Cam, 2026-12-16): this doc's "mini / lymb / pro" are the shop's **lymb mini / lymb pro / lymb max**.
gryp fits lymb pro and max; gryp mini fits lymb mini.

- `gen_chuk.py` and `gen_gryp.py` emit loon. Both evaluate with `loon2vcad` and render with `vcad-render`
  (vcad-app @ 1ef2545, built locally).
- `numbers.py` gives mass, force, payload and cost. Masses marked "geometry" are hand-computed from the drawn parts.
  Every cost is an estimate unless labelled.
- `gen_gryp.py` is a copy of `muni-master-plan/hardware/gripper/gen_gripper.py` (gripper v2), changed here.
  The original is untouched.

| render | what |
|---|---|
| `chuk_rs00_locked_iso.png`, `chuk_rs00_open_iso.png` | RS00 arm half + tool plate, from below, locked / open |
| `chuk3_rs00_locked_iso.png`, `chuk3_arm_face.png` | chuk v3 (lens mount, proposed): tool locked; arm face with claws, leaves, pogo holes, latch |
| `chuk_ring_lugs.png` | chuk ring from below: 3 lugs with lead-in steps, stop tabs, detent grooves |
| `chuk_arm_rs00_face.png`, `chuk_arm_el05_face.png` | arm half tool face: bolts, datum pins, 9-pos contact strip at 180° |
| `knub_mini_iso.png` | knub ball Ø64 locked on the mini chuk (lymb/pro balls: `knub_*.loon`, render opt-in `KNUB_RENDER=1`, slow) |
| `gryp_iso_open.png`, `gryp_section.png` (y=0), `gryp_drive_section.png` (x=0) | gryp at 100 mm open: racks, 20T pinion, hub, spacer, 688ZZ, guide bars |

**D27 source:** no D27 decision doc was found in `muni-master-plan` or `rose`.
The only source is one line in the side-session notes (`nerv-ecosystem.md`): "two datum pins,
quarter-turn ring, 48 V + CAN-FD contacts, mate-last enable". The rest is my design.

## 1. chuk

**One tool-side interface for the whole line, two arm-side adapters.**
- The tool side (Ø52) is the same on mini, lymb and pro: any tool fits any arm.
- The arm side has two bolt patterns:
  - lymb and pro: J7 = RS00, 6× M3 on Ø27.
  - mini: J7 = EduLite 05, 6× M4 ▼3 on Ø24, level face (no spigot), its own 3× Ø4 pins on Ø17.7, 3 mm proud.
  - Same part outline either way: `gen_chuk.py --arm rs00|el05`.

The radial layout gives every feature its own ring, so nothing shares space with the motor's pins or bolts:

| r (mm) | feature |
|---|---|
| 10.5–17 | output bolts + counterbores; EL05 Ø4 pins between the bolts: on Ø17.7 ±0.03 (r 8.85), 3 mm proud, by RobStride's sheet and 3D file. The arm half that counts is the lathe version, [`head/neck/chuk/LATHE.md`](../../head/neck/chuk/LATHE.md), do not make yet |
| 18–24 | 9-pos contact strip, tangential, centred on 180°; datum pins at r 21, 60° (round) and 300° (diamond) |
| 24–26 | adapter wall; the harness enters radially at 180° through a 9 mm notch |
| 26–32 | bayonet: ring (Ø64) rides on the adapter OD; tool lugs r 26–28.8 sit above ring lugs r 26.4–29.2 |

| item | design |
|---|---|
| published flange | the tool plate's bottom face. The arm half counts in arm mass, the tool half against payload |
| datum | 2× Ø4 h6 pins stand 4 mm proud: the round one locates, the diamond clocks. Axial datum: face to face |
| clamp | bayonet v2 (2026-12-18), see **Bayonet** below. 3 lugs, 30° wide. The ring turns 45°, a 10° lead-in ramp slides under each tool lug, the lug top dwells flat, a 0.4 mm ridge drops into a groove (detent), and a stop tab ends the turn |
| contacts | 9 pogo pins at 2.54 in the arm half, gold pads in the tool plate: 48 V ×2, GND ×2, CANH, CANL, MOT_A, MOT_B, EN |
| mate-last | EN stands 0.5 mm proud vs 1.0 mm for the rest: it closes only when seated and breaks first |
| switching | **not built, EN has no wire (1c).** Was: tool 48 V stays dead until EN closes. A 60 V eFuse (TPS2660 class) sits on the contact strip's PCB. The tool straps EN to GND. Inrush is limited on the arm side, so the pins never make or break live current |
| CAN | the chuk sits on nerv's **bus B**, which nerv's DESIGN.md already lists as "J5, J6 (RS02), J7 (RS00), gripper" (XT30 2+2). CAN 2.0 at 1 Mbit today (EL05 manual); the contacts are fine for CAN-FD. nerv's J15 (4th CAN-FD, "second limb or tool bus") is the upgrade path for a CAN-FD tool, at the cost of 2 more harness conductors |
| MOT_A/B | **no wire, keep empty** (contact map, 1c). Was: optional pass-through for nerv's J16 (DRV8871 brushed, 12 V, ILIM 0.78 A, "gripper or tool without a RobStride"). Needs 2 more conductors in the J7 coil. It's what makes a light gryp mini possible (§3) |
| harness | RS00 and EduLite are not hollow. The J7 harness keeps rose_fork's 3/4-turn coil round the J7 cartridge, then enters the adapter at 180° through a notch in the wall and shoulder. The ring has a 70° window, so the cable clears it open and locked. Roll stays ±180° |
| tool ID | by CAN ID (gryp = a fixed motor ID), no ID pin |
| gaps | adapter shoulder Ø62 sits 1 mm off the RS00 body face (RS00 output stands 1 mm proud): tight, check on the real motor |

Mass (as drawn, unpocketed): arm half **82 g** (bayonet v2; was 66). It replaces the ~24 g bare tool-flange disc, so the arm grows ~58 g.
Tool half **34 g**. Pocketing could take ~30% off both; not done.
Cost (est): arm half $86 / $34 at q1 / q10; tool half $28 / $10.
The spec assumed a $15–25 cap. At q10 this adds ~$9–19 per arm, ~0.3–0.6 points of margin on a $2,999 lymb.

**Finish (Cam, 2026-12-17):** the chuk ring and adapter are **black anodized**, to match the gryp renders.
The datum pins stay bare steel, and the tool plate finish isn't decided.

**Bayonet** (v2, 2026-12-18, `gen_chuk.py`; modelled, nothing built):

v1 was wrong. Its wave spring sat between the adapter shoulder and the ring top, which pushes the ring, and so its lugs,
away from the arm. It could never clamp a tool. v2 turns the spring round.

**Force path.** The adapter grows to 7.5 mm (was 6), so the arm gets 1.5 mm longer at the chuk. Stack, seated, z in mm:
- a spiral retaining ring in an adapter OD groove (z −6.5..−5.7, with 1.0 mm of aluminium under it);
- a 0.3 mm shim washer on it;
- the wave spring, 1.6 mm seated;
- the ring's upper section, riding 2.0 mm of adapter OD (z −3.8..−1.8).

The spring pushes the ring toward the arm, so the ring lugs pull the tool lugs up against the adapter face. Free, the ring
rests on the shoulder; a seated tool holds it 0.3 mm down. Clamp load runs tool lug → ring lug → ring → spring → shim
→ retaining ring → adapter.

**Lock.** Turn the ring +45°. Each ring lug has three zones:
- 10° of lead-in: 4° fast (1.2 mm rise, no load), then 6° gentle (the last 0.3 mm, about 6°, which carries the preload);
- 20° of flat dwell, so there's no wedge and vibration can't back it out;
- a 3° stop tab that hits the tool lug at exactly 45°.

**Detent.** An M3 ball plunger, radial in the ring skirt at each lug centre, drops into a Ø2 dimple in the tool lug's outer face.
It's separate from the clamp spring. A ridge on the clamp spring would have taken about 9 N·m to turn over.

**Wave spring.** Sized 2026-12-18 with the handbook wave-spring formula; nothing bought or quoted.
- 17-7 PH flat wire 0.5 × 2.8, 2 turns crest-to-crest, 8 waves a turn;
- ID 52.4 / OD 58.0, free height about 2.9 mm, seated 1.6 mm;
- about 300 N at a rate of about 235 N/mm, with stress about 870 MPa at 300 N (17-7 PH CH900, roughly half its UTS).

Rejected options:
- A single-turn wave washer in this space is either too weak or over-stressed (≥1300 MPa).
- 0.4 mm wire reaches about 1580 MPa.

This exact spring is probably made to order. Find the nearest catalogue size before committing to it.

**Clamp** (hand estimates):
- At 300 N, the face holds about 12 N·m of tipping before it gaps (3 lugs at r 27.6, ×1.5 geometry).
- That's about 4× the max's 2.9 N·m static case (3 kg, 100 mm out), before dynamics.
- Turning torque at the Ø64 grip is about 1.3 N·m of dwell friction and about 2.1 N·m peak on the gentle ramp (μ 0.15).
  The plunger adds a little.

**Open:**
- the retaining ring is broken by the harness notch at 180° (a spiral ring spans 9 mm; check it);
- check ring wobble on its 2 mm bearing;
- the mini (el05) uses the same ring and stack;
- the ramp is drawn as steps (machine it smooth);
- bench-check torque and preload on a printed ring first.

**Tool keep-out (found by the gryp look pass, 2026-12-17):** the chuk ring's skirt hangs 1.5 mm below the tool plate's
bottom face, out at r 29.2–32. A tool body must stay inside r 29 for the first 2 mm under the plate, or sit on a
2 mm spacer: Ø52/Ø30 × 2 is what gryp direction D uses. gryp v2 as drawn here breaks this rule (plate_top is 70 × 56).
The knub ball clears it: it's only about r 12 at that depth.

**gryp D tool plate** (`gen_chuk.py --tool --gryp`, same plate for gryp and gryp mini, from fab4/gryp/BOM.md on
`claude/gryp-beauty-618404`):
- 4× Ø3.4 holes, 90° countersunk from the top, at r 17.5, at ±20° and ±140°.
- Ø6.5 × 3 underside pockets at r 19.25, at 0°, 90° and 270°.
- A cable hole at 180°, r 20–23, y +4..+12, under the pad strip.

The requested 4th pocket at 180° is dropped: it sits under the pad-strip pocket and would leave a 0.4 mm web.
Free bands for a pocket at r 19.25: about 80–118°, 242–280° and −2..+2°.

## 1c. chuk v3: lens mount: **the chuk design (Cam, 2026-12-18: "go v3")**

v2 (§1 and `gen_chuk.py`) is superseded. It stays in the repo for reference. The finish carries over: the arm half is black anodized.

**Contact map, line-wide** (2026-12-18, wiring changed 2026-12-24).
**An arm half or a tool's ring gets four wires only: 90 inside, 150 inside and the pair at 210.** The places marked "no wire" below stay empty,
on the arm's side and in every tool. The head and the arm tools fit each other's chuk, and the head has ground, 16.8 V for charging and USB there.
Rule: each pair of wires sits on one angle, one wire per radius, 3 mm apart. Each tool pad arc runs from (angle − 2°) to (angle + arc).
Angles are seen from the motor side, looking at the back of the arm half. **The tool turns by +45° into the lock, so each pin comes in
from the higher angles.** Until 2026-12-23 the pads were drawn the other way round: the 48 V pin slid over the CAN pads during the turn.

| angle | arm and its tools, r 18.5 | arm and its tools, r 21.5 | arc | head and neck, r 18.5 | head and neck, r 21.5 |
|---|---|---|---|---|---|
| 90° | GND | EN: no wire in the arm, the tool ties it to GND | GND 47°, EN 4° | ground | ground |
| 150° | 48V | **no wire, keep empty** (was MOT_A) | 30° | motors' plus | ground |
| 210° | CANH | CANL | 30° | **no wire, keep empty** | **no wire, keep empty** |
| 270° | **no wire, keep empty** (was T1_N) | **no wire, keep empty** (was T1_P) | 30° | charging plus, 16.8 V | charging plus, 16.8 V |
| 330° | **no wire, keep empty** (was ESTOP) | **no wire, keep empty** (was MOT_B) | 30° | USB | USB |

- **Before anyone wires one of the empty places:** put it into [`contacts.mjs`](../../head/neck/contacts.mjs) and run it. It prints what meets what when the head sits on an arm or an arm tool on the neck. What that does is in the [neck's notes](../../head/neck/README.md).
- **The head has no stop contact any more.** The robot is stopped by the stop button outside the head.
- **EN switches nothing today.** The arm's cable has four wires: plus, minus and the CAN pair. So 48 V is on the arm's open contacts whenever its port is on. Where this file says the 48 V stays dead until EN closes, don't count on it. Fit or remove a tool only with the pack or bench supply unplugged.
- `gen_chuk3.py` still draws the pins and pads under their old names. Parts and pads stay as they are, only the wires are left out.

`gen_chuk3.py`; renders `chuk3_rs00_locked_iso.png` and `chuk3_arm_face.png`. Modelled only. The ring is gone: **the tool turns**,
like a camera lens. J7 can make the turn itself (tool in a dock, J7 +45°), so tool changes need no hand. By hand you twist
the tool, which leaves one fewer motion to learn.

**Arm half:** one black-anodized disc, Ø60 × 10.
- Its face is the reference.
- A 4 mm skirt below the face holds 3 fixed claws, each 40° wide, at 0 / 120 / 240°.
- Parts: a leaf spring on each claw, one latch pin with a flush release button on the side, and 7 pogo pins.
- Gone from v2: the turning ring, retaining ring, shim, wave spring, ball plungers and datum pins (about 12 parts down to about 6).

**Tool half:** a plate Ø48 × 5 (gryp's is 7 with thicker lugs, for the final arm half: `gryp-chuk-plate.md`) with:
- a Ø16 × 1.5 spigot;
- 3 outward lugs reaching r 28.1: two 40° wide, the first one 60° (−20 to 40°), so the tool goes in only one way;
- a latch hole, Ø5.1 × 2.5, with a shallow ramp on its unloaded edge;
- arc-shaped contact pads.

**Location, 3 constraints, nothing redundant:**
- The spigot in its bore locates radially.
- The plate top on the face locates axially and in tilt.
- The latch pin in its hole sets the angle.

**Clamp.**
- The tool goes in with its lugs in the gaps between the claws (80° gaps), then turns +45°. The lugs ride onto the leaf springs.
- Each leaf is 17-7 PH, 0.75 × 3.15, over the whole claw, in two heights, picked for each claw. Drawing, force and stress: `chuk-spring.md`. (The 0.75 × 3.2 × 15 leaf in `numbers.txt` and `gen_chuk3.py` is the old one.)
- **Don't rely on this clamp until the spring is tested.** By hand it is too weak for the max's full payload.
- **Power on only with a tool locked in.** Look for all three leaves before a tool goes in: a loose one can short the power.
- The leaves push the lugs up, which pulls the plate onto the face. About 53 N per leaf, 159 N total, 45 to 274 with all tolerances.
- **This is the weak point to bench first:** a thicker leaf or a two-leaf stack is the fallback.
- Twist to lock is about 1.2 N·m. J7 has the torque on every arm.

**Latch.** (The new arm half has a Ø5 pin that stands 2 mm out; the tool half here fits that one. The arm half drawn by `gen_chuk3.py` is the old one with Ø3.)
A Ø3 pin, spring-loaded down, at r 21.5 / 20°. It rides on the plate top during the turn and drops into the hole at 45°.
That one part gives the click, the angle datum and the anti-rotation lock. The side button lifts it. For automatic changes, the
dock has a post that presses the button. That cam isn't drawn yet.

**Contacts sequence themselves** (the pads' order; which ones get a wire is in the contact map above)**.** Seven pogo pins sit on two radii (r 18.5 and 21.5) at 90 / 150 / 210 / 270°. As the tool turns, each
pin wipes an arc pad on the tool:

| pin | pad arc | makes |
|---|---|---|
| GND | 47° | as soon as the tool seats |
| 48V, CANH, CANL, MOT_A, MOT_B | last 30° | mid-turn |
| EN | last 4° | only at lock |

So mate-last enable is geometry, not a short pin. Removal reverses the order: EN breaks first. Two radii share angles because
each pin's 45° sweep doesn't overlap the next one's.

**vs v2:**

| | arm half | tool half |
|---|---|---|
| v2 | 82 g, $106 / $42 | 34 g, $28 / $10 |
| v3 | 55 g, $102 / $39 | 27 g, $24 / $8 |

v3 also drops 2 contact positions: 48V and GND are single, not doubled. All est; see `numbers.txt`.
The visible end becomes a plain Ø60 black disc with one button.

**Costs and open items:**
- The pogo tips wipe 45° on every change, so they need gold pads and a wear test.
- Single 48V and GND pins: check the current per pin once a pin part is picked.
- gryp D's plate (fixed 2026-12-18, `gen_chuk3.py --tool --gryp`): the pads go on a 0.8 mm PCB ring in a pocket over the screw heads, so no hole opens on the pins' r 17.6–22.4 band. The pocket and the ring stay closed at 4–32° outside r 19.3, so the latch pin bears on solid metal. 4× M3 csk at r 17.5, 40 / −30 / ±140, button-head pockets r 19.25 at 0 / 90 / 270, 2.5 deep. gryp4 matched on `claude/gryp-beauty-618404`.
- **The contact ring in gryp has no board file yet, so it can't be ordered.** Its own job, after the head and the desk base. When it is drawn:
  - **Pad order**, looking at the ring's gold side (the side that touches the arm half), latch hole on the right, going counterclockwise from
    the latch: GND with EN outside it, 48V with MOT_A, CANH with CANL, T1_N with T1_P, ESTOP with MOT_B, back to the latch. First name r 18.5, second r 21.5.
    **MOT_A, T1_N, T1_P, ESTOP and MOT_B are only names of places: no wire and no copper track to them,** see the contact map in 1c.
  - **Turning:** seen like that, the tool turns counterclockwise into the lock, so every pad starts at its contact's locked place and reaches on counterclockwise. GND is longest
    and closes first, EN is shortest and closes last.
  - **Plate file:** `gryp-chuk-plate.stl`, 7 thick with 2.35 lugs. Checksum, sizes the shop has to hold and all checks: `gryp-chuk-plate.md`. Only the plate is measured, not the contact ring. **Not released for making yet.**
  - Picture, actual size, drawn from the exported parts: `chuk-contacts.pdf` (`chuk-contacts.png`). Page 2 laid on page 1 must put every contact on its own colour.
  - Outline: r 17.1 to 22.9, cut back to r 19.15 from 3.6 to 32.4° round the latch hole. Pads stay 0.5 from the edge.
- **Nothing in the chuk switches a tool's 48 V.** A tool's 48 V is live as soon as its contact closes, about 33° before the lock, and the contact takes the
  inrush. The switch planned in the table above was never designed. It is an open question for the contact ring's job, not a protection to count on.
- **Rule for the first robot: change hands only with that arm's port off** (coordinator, 2026-12-23). nerv switches each port on its own. The program's "change hand" step:
  1. The robot sits or is held, and the arm rests on something. Port off means the arm's motors let go, and with them whatever else hangs on that port:
     the neck on one side, the waist on the other. On the waist's side never change a hand while the robot stands (nerv).
  2. Port off.
  3. Wait until no motor on that arm answers any more, then 10 s longer.
  4. Change the tool and let it lock.
  5. Port on, never sooner than the full wait: the port's transistor has to cool down. Recognise the tool before the arm moves.
  - The 10 s are a start value, not calculated: RobStride doesn't publish the motors' capacitors. A motor needs at least 15 V to run and draws at most 18 mA
    at rest, so silence means the big part is gone and some volts may stay. Before the first change, measure once with a meter at the open chuk how long it takes to fall under 12 V,
    with every motor and gryp on, and set the wait to at least twice that.
- Any future tool body must be turnable (the knub ball and gryp D's round shell are).
- Not drawn yet: the release cam, the dock, and adapter pocketing (−10 g possible).
- nogn wants this mount for the head: it would need about 2 more positions and a link spec (sent them a brief).

## 1b. knub (ball end)

**LOCKED by Cam (2026-12-16, "Yes, lock both"):** knub mounts on the chuk like any tool; sizes Ø64 lymb mini / Ø72 lymb pro / Ø84 lymb max
(this doc's mini / lymb / pro); a knub ball ships in the box with every lymb.

**OUTDATED (2026-12-23):** the knub plates (`knub_*.loon`) are the v2 plate and don't fit chuk v3 or the new arm half. Not redrawn.

**It's a tool: it mounts on the chuk like gryp does.** Arm end = chuk, always. `gen_chuk.py --tool --locked --knub D`.

- **Body:** one PA12 (MJF) print: the standard Ø52 tool plate with the 3 bayonet lugs and 2 datum bores,
  and a hollow ball of 2 mm wall hanging off it. Two pressed steel bushings in the datum bores.
- **No pad strip.** knub is passive. **48 V is still on the arm's contacts behind the ball whenever the arm's port is on,** nothing switches it off (EN has no wire, 1c). Firmware reads "no tool on bus" as knub.
- **Size per arm:** mini Ø64 (= the chuk ring OD, the smallest that reads as a ball not a cap), lymb Ø72, pro Ø84.
- **Mass (geometry, PA12):** mini 34 g, lymb 40 g, pro 51 g. Cost ~$27 / $13 (q1 / q10, est), one size or all three.

Why not fixed:
- A fixed ball would have to come off for every tool. Mounted, the swap is one quarter-turn.
- It makes the chuk the one arm end on every arm, so there's no second end-cap part to keep in step.
- It costs ~34–51 g of payload, which is under 6% on every arm.
- The case for fixed: the ball becomes structure and takes pushes and falls. Here those loads go through the bayonet lugs
  and the PA12 lugs. If bench pushes crack lugs, print the plate in alu and keep the PA12 ball (+~25 g).
  That's a v1 call.
- The ball doesn't cover the chuk ring (Ø64 OD at the top). On the mini, the Ø64 ball is flush with it.
  A soft TPU sleeve over ring + ball is an option if Cam wants one continuous round end.

## 2. gryp (lymb, pro): v2 made buildable (`gen_gryp.py`)

**Superseded on layout:** Cam picked direction D, with the EduLite on the tool axis ("stop A, D is the play", 2026-12-16). **Details locked by Cam 2026-12-18** (rose claude/gryp-beauty-618404 @ 4d62f6b+, GRYP-LOOK.md, numbers3.txt v4: gryp 591 g, gryp mini 434 g on chuk v3).
See rose `claude/gryp-beauty-618404` @ 79c7756, `arm/tool/GRYP-LOOK.md` / `gryp4.py`. The drive, force and stroke numbers below
still apply. Two known faults in this v2 drawing aren't fixed here: the chuk keep-out (§1), and a closed-pose clash.
In the closed pose, rack_l's carrier tab and the finger top sit inside the pinion's r 11, which stops the jaws at about 16 mm
open (arithmetic from the look pass, not re-checked).
- **The POM racks fail at the 6 N·m peak, here as in D:** Lewis bending is about 62–97 MPa, and the overhang bends the rack
  (modelled, rose `claude/gryp-beauty-618404` @ a590036, `checks4.txt`). Cam's fix for D is 6061 hard-anodized racks.
  The rack line items in §6 and `numbers.py` are POM and not updated here.
- **Stall heating:** the force table below uses the sheet's stall torque on a 150 × 150 plate. In open air on that plate, continuous
  stall is about 0.64 N·m at 40 °C (look pass), not 1.1, so read the "continuous" row as a limit, not a rating.

The 4040 router (3.175 mm end mill) can't cut module-1 teeth, so the gear set is bought. The EduLite
output is a flange, not a shaft, so the pinion needs a hub. And v2's racks were held only by the mesh
(`rack_geom`; the fingers pass through an open palm slot): there was no guide.
- **Drive:** stock steel m1 **20T** pinion (r 10, face 10) on a Ø8 shaft pressed into a turned **Ø32×6 hub disc**.
  The hub bolts to the EduLite output: 6× M4; the EduLite's own three Ø4 pins (on Ø17.7) centre it and carry the torque.
- **EduLite mount:** stood off 7 mm on a Ø46/Ø35 spacer ring (front 8× M3 on Ø41.5), so the hub fits. plate_r gets a Ø35 bore.
- **Shaft support:** the far end runs in a **688ZZ** pressed into plate_l. plate_l's window is split to leave the boss.
- **Racks:** stock **POM m1, 10×10, 72 long** (travel + 2r + 2 at r 10). They're the wear item.
- **Guide:** each rack is captured between the pinion and a routed guide bar (70×50 framed, 3.175) with a POM rub strip.
  Upgrade path if that's sloppy: MGN7 rail. Two carriages need ≥ 2×carriage + 2×stroke ≈ 145 mm of rail
  (MGN7C), longer than the 70 mm body.
- **Mount:** plate_top loses the Ø61 lobe and its 6× M3, and carries the chuk tool plate (4× M3).
- **Mass: 542 g + 34 g tool half = 576 g.** v2's 485 g had no guide, hub, spacer or bearing.
- **Grip:** from the sheet's stall table (a gripper holds at stall), with η 0.8:

  | case | torque | squeeze per finger | holds (μ 0.5, SF 2) |
  |---|---|---|---|
  | continuous | 1.1 N·m | 44 N | 2.2 kg |
  | 175 s | 1.8 N·m | 72 N | 3.7 kg |
  | peak, 1 s | 6 N·m | 240 N | — |

  v2's "112 N rated" used the rotating rating (1.8 N·m at 100 rpm), which doesn't apply to holding.
- **Stroke:** 50 mm per side, 0–100 mm opening. No-load jaw speed is 450 mm/s: cap it in firmware.
- **CoM:** ~45 mm below the flange; grasp point ~125 mm below.
  Straight out, that offset adds ~6% to the payload moment on a 734 mm arm.
- **Cost:** $203 / $138 at q1 / q10 including the tool half. The spec had 200 / 140.

## 3. gryp mini: first sizing (rough, not drawn)

**~150 g is not reachable with an EduLite:** the motor alone is 242 g (sheet).
- **EduLite version:** same drive pattern at r 8 (16T), 2 mm plates, POM racks 8×8×48, guide bars.
  - Mass: 368 g + 34 g = **402 g**.
  - Grip: 55 N per finger continuous, 300 N peak. Stroke 30 mm per side.
  - Cost: $166 / $116.
- **Light version, not possible with today's contact map (1c, MOT_A/B stay without a wire).** It was: drive it from nerv's J16 brushed channel through the chuk's MOT_A/B pins.
  - An N20-class gearmotor + leadscrew (self-locking, so no holding current) puts ~150 g in reach.
  - No electronics in the tool, but no encoder: it's position-blind unless you add a sensor.
  - It's not RobStride and not CAN. Cam's call.

## 3b. When the power goes: the gripper may let go

**Nobody knows whether the EL05 gripper keeps holding without power. Assume it lets go.** Nothing in it locks: rack and pinion can be pushed back, and there's no spring. What's left is friction.
- **By hand, for the mini (pinion r 8):** the motor's own friction is 0.13 N·m from the manual's no-load current, perhaps only 0.05. That leaves about 4 to 10 N on each finger. With a friction of 0.5 at the fingertips (guess) it carries 1.1 to 3 times the weight of 0.35 kg. **At rest it might just hold, in a jolt of a few g it won't.** Friction in the racks would help, soft parts that relax would hurt; neither is counted.
- **Test that settles it,** with the real gripper and fingertips, clamped to the bench, not on an arm:
  1. Grip a soft 0.35 kg block with the force used in work, then cut the 48 V. Ten times warm, ten cold. Does it slip within a minute?
  2. Same, but pull the block down with a spring scale until it slips. Note the force.
  3. Drop the clamped gripper with the block by 50 mm onto foam, with an accelerometer on it.
  - **What step 2 has to reach, without any margin:** 26 N if the arm falls from at most 60° outward, 56 N from any pose. Pull in the direction where the grip is weakest. In step 3 the accelerometer should read at least 8 g, or 16 g. These are lymb's figures, simulated without braking, for 0.35 kg, 24 random falls each. Hitting the body, a table or the floor isn't in them.
  - **By the estimate above it won't pass:** 4 to 10 N. So this test isn't urgent.
- **To make it hold for sure** it would need a spring that closes it, a self-locking gear or a brake. None is planned.

**Rule for every test with something in the gripper on an arm** (coordinator, 2026-12-22):
- **Nobody within 2.5 m of the shoulder,** at any arm height, on the robot and on the bench.
- The load is tied to the arm with a short cord, and it's soft or unbreakable.
- With an empty hand, 1.5 m from the robot's feet. Where both apply, the larger distance counts.
- It ends only when two things are measured: the brake test with the motor that's really used at J2, and whether the gripper holds without power. Details: lymb's `arm/build/MINI-POWER.md`.

## 4. Is Cam's EduLite 05 the EL05?

From the documents, yes: "EduLite 05" is RobStride's product name and EL05 is its model code.
- The EL-series sheet (2026-09-22) titles the page "EDULITE 05 - ¥299".
- The manual in `Product Literature/CAN2.0/EL05/` has "EDULITE 05" on the cover and "EL05 instruction manual" inside.
- The product photo on the sheet shows a label reading "RobStride Edulite 05" with S/N `EL05P0120251029002`.
- Mass, ratio, torque, speed and size all match: 242 g, 9:1, 1.8 / 6 N·m, 430 rpm, Ø46×44.
- RS05 (`rs05.yaml`, `RS05User Manual`) is a different motor.

Whether **Cam's unit** is that product needs a label check: S/N starting `EL05P`, Ø46×44, ~242 g.
That's a 30-second look.

## 5. Payload left (published, continuous, straight out, at the flange)

| arm | published | bare chuk | knub ball | with gryp (576 g) | with gryp mini (402 g) |
|---|---:|---:|---:|---:|---:|
| mini | 0.60 kg | 0.60 | **0.57** (Ø64, 34 g) | 0.02 (don't pair) | **0.20** |
| lymb | 1.00 kg | 1.00 | **0.96** (Ø72, 40 g) | **0.42** | 0.60 |
| pro | 3.00 kg | 3.00 | **2.95** (Ø84, 51 g) | **2.42** | 2.60 |

- The brief's "mini ~0.45 / lymb ~0.5 / pro ~2.5" assumed 150 g and 485 g grippers: correct the brief.
- These are flange-equivalent numbers. The CoM offset (§2) costs a few more percent.
- The chuk arm half adds ~58 g to every arm beyond the bare disc. Re-run each arm's payload model with it
  (not done here). The mini's wrist is EduLites, so its model is the most sensitive.

## 6. Cost and what blocks a first build

| | q1 | q10 |
|---|---:|---:|
| chuk arm half (per arm) | $106 | $42 |
| chuk tool half (per tool) | $28 | $10 |
| gryp incl. tool half | $203 | $138 |
| gryp mini (EduLite) incl. tool half | $166 | $116 |
| knub ball (PA12 print + bushings) | $27 | $13 |

EduLite at $82: a reseller page read on Oct 20 (repo notes). The sheet lists ¥299.

Blockers:
1. Parts have no part numbers yet and nothing is bought: 20T/16T m1 pinions, POM racks, 688ZZ, pogo strip, eFuse. Needs Cam's go.
2. The contact-strip PCB (eFuse + pogo landing) isn't designed: there's design intent only.
3. Four turned parts need a lathe or a shop: adapter, ring, tool plate, hub/spacer. The 4040 can't turn.
   A v0 could be a printed ring on a routed adapter.
4. Measure the RS00 tapped depth (5 on the sheet, 6 in the 3D file) and check the EL05 pin circle, Ø17.7. Bench the EduLite in hand: label, and stall heating in gryp
   (the sheet's thermal rows assume a 150×150 plate).
5. The bayonet (v2) is modelled and its wave spring sized. It's unverified: the spring is a handbook estimate, likely made to order, and the clamp and torque are hand estimates.

## Decisions that are Cam's
- ~~chuk v2 or v3~~: v3 (Cam, 2026-12-18).
- One tool interface across the line (recommended) or a sized pair.
- Chuk at ~$42 per arm at q10 vs the spec's $15–25, or v0 arms with a plain cap and the chuk later.
- gryp mini: EduLite at ~402 g (0.20 kg left on the mini), or a J16 brushed drive to chase 150 g.
- Accept gryp at 576 g and correct the brief's payload-left numbers.
- EN on a pogo pin with a local eFuse (recommended), or no switching.
- Run MOT_A/B (J16) and/or J15 CAN-FD through the J7 harness, or bus B only. **MOT_A/B would need the contact map (1c) checked again first.**
- Guide bars (recommended for v0) or an MGN7 rail.
