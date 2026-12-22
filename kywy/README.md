# kywy

> ## Parked 2026-12-22 (Cam)
>
> **Approved direction:** a low-voltage (2S) body board plus a smaller pack case. Neither is started. Requirements: [LOW-VOLTAGE.md](LOW-VOLTAGE.md).
>
> **Printable for looks only:** egg cap, egg belly, head front and back, bill, eyes, feet. **Don't print** the hip frame, U-bracket or links: their servo holes aren't confirmed.
>
> **Blockers:**
> - The current pack case and nogn don't both fit in the egg.
> - Nothing on kywy charges the pack, and no 2S body board exists.
> - The head overlaps the egg and the cap has no opening. Two options are in [HEAD-OPTIONS.md](HEAD-OPTIONS.md).
> - The LX-225 horn screw size is unknown.
>
> **Next step on resuming:** Cam picks a head option, since it sets the room inside. Then rerun `tools/packsearch.rs` with that head and the 76 × 44 × 23 mm pack, and only then fix the body board outline.

*Formerly "bubi", a blue-footed-booby concept. That design was dropped for kywy, and its files are only in git history (before this branch's rename commit).*

A kiwi-congruent desk biped: an egg on legs with a long bill. Design stage only. Every image is a render; nothing is built or ordered.

## Look (v2)

Microduck shows its skeleton and colour-blocks a duck head. kywy goes the other way: **one big egg shell that hides everything**, with honest mechanics only below it.

- **The egg:** a warm-paper cap over a warm-black belly, split by one tilted seam. No wings, no tail, no neck: the egg is the bird.
- **The head:** a smaller paper egg pressed into the front, with two black dot eyes.
- **The bill:** long and warm black. **Its tip is the one orange accent, the pilot light.** It is also the working end (see below).
- **The legs:** exposed servos in warm black, with paper toes that match the cap.
- **Size and servos:** 241 mm standing, 13 servos (5 per leg, plus neck pitch, head pitch and head yaw).

Renders: `renders/kywy-34.png`, `kywy-side.png`, `kywy-front.png`, `kywy-bill-lit.png` and `kywy-dance-34.png` (the probe pose). The model is native Loon (`loon/`); evaluate and render with vcad:
`vcad eval-json loon/kywy.loon`
`vcad render loon/kywy.loon renders/kywy-34.png --photoreal --preset iso --size 600x750 --samples 16`
Concept renders come from `loon/concept-0-today.loon` through `loon/concept-5-all.loon` (sheet: `renders/kywy-concepts.png`). Bill-lit and probe entries are `loon/kywy-bill-lit.loon` and `loon/kywy-dance.loon`.

## What it does (v1: keep it simple)

1. **Walks.** This is table stakes. It comes from a trained policy, not scripted keyframes.
2. **Focus timer.** Software only. It sits still while you work, taps the desk when time is up, then waddles through your break.
3. **The bill light.** This is the distinct one. The whole bill is a **light pipe**: warm black and matte when off, glowing along its full length when on, brightest at the tip (`renders/kywy-bill-lit.png`). When it's off, the tip alone stays lit as the pilot light. One LED, or a short RGB strip at the bill root, shines down a moulded translucent bill under a smoked or black-tinted skin. No other desk robot has a glowing beak. It's also the robot's single status channel: timer state, charging, "your build broke".

Deferred for later: the plant probe, phone tapper, sniff sensor and calendar nudge.

## Runs ipse

What made microduck work is that people run their own policies on it. kywy gets that by being an **ipse body**, so every muni bot shares one runtime, one sim and one policy workflow.

What that takes, read against `~/Developer/ipse` (README, `docs/split.md`, `docs/architecture.md`):

- **A Linux aarch64 SBC, not an MCU.** ipse is a Rust std runtime (`ipse_pons::step` organs). The split contract puts safety, the e-stop path and the locomotion policy on-board. Candidates are the RK3566 class (what microduck uses) or a Pi Zero 2 W. Whether ipse's organ set fits in 512 MB is unmeasured. This is the first electronics decision.
- **`KywyBody`, the real body:** the LX bus driver (half-duplex TTL UART with position, temperature and voltage readback; baud and packet format are from memory, not yet confirmed against Hiwonder's docs). It implements ipse's one body interface, the same way `K1Body` does for the K1.
- **`SimKywyBody`:** kywy in phyz, with the body authored in vcad. `loon/model.loon` is the native parametric source, evaluated directly by vcad.
- **The policy walker:** trained in phyz, delivered as a policy card. ipse's skill-card and `dojo verify` workflow is how a user's own policy gets checked and loaded. That's the custom-policy story, with sim and runtime matching.
- **The bill light** is an organ output, like `say` or `thermal`.

**Not checked:** whether phyz and the policy trainer handle a 13-DoF servo biped with position-only servos and no torque control. The LX-225 is position-commanded; whether it reports load is unconfirmed. Microduck and Open Duck show RL walking works on servos of this class, but they trained in MuJoCo, not phyz.

## Still open

- **SBC choice and RAM:** whether ipse fits.
- **The kywy body in phyz** (vcad loon export) and a first sim stand.
- **Light pipe:** material and the LED path through the head-yaw joint.
- **Sizing:** torque against the LX-225. Its specs are still from resellers only.
- **Probe reach:** in the probe pose the bill tip doesn't reach desk height yet. It needs more neck range or a lower head.
- **BOM and price:** not done yet. Pollen's microduck sells for $399.

## Controller: can nerv run it?

**No. kywy needs a different, smaller board.** nerv is rose's limb controller productized: an STM32H723 with CAN-FD buses, a 48 V hot-swap and a brake chopper, sized for RobStride (shared notes, `nerv-ecosystem.md`; rose `electronics/limb-controller/DESIGN.md`). kywy is wrong for it on every count:

| | nerv | kywy needs |
|---|---|---|
| compute | STM32H723, an MCU with no Linux | a Linux aarch64 board: ipse is a Rust std runtime, and the split contract keeps safety and the walking policy on-board |
| bus | CAN-FD ×2–4 | one half-duplex TTL UART (LX bus) |
| power | 48 V, 45 A hot-swap, regen brake | 7.4 V 2S pack, about 13 small servos, no regen worth braking |
| cost | ~$45–70 at q10 (estimate) | a few dollars of carrier parts plus the SBC |

So the split mirrors rose at desk scale:
- **SBC = the brain.** RK3566 class, like microduck. A Pi Zero 2 W is cheaper, but it has 512 MB of RAM, and ipse's on-board footprint is **unmeasured**. Measure ipse's on-board process set (RSS and CPU at a 50 Hz policy tick) on a Pi Zero 2 W and on an RK3566 board before choosing. That test decides the SBC.
- **The kywy carrier = the limb controller.** A small new board: a half-duplex buffer for the LX bus, IMU, bill LED driver, 2S charger, 5 V buck and power switch. Diagram: `renders/kywy-blocks.png`.
- **What it can borrow from nerv:** blocks, not the board. The USB-C block, and nerv's wire protocol / HAL ideas if the carrier ever gets its own MCU. A software stop in ipse plus a physical power switch is enough at this size. nerv's hardware e-stop loop isn't needed.

## Body: 3D printed, ASA?

The whole body prints. The egg (184 × 136 × 148 mm) fits a 256 mm-class printer bed as two shells, cap and belly.

| part | material | why |
|---|---|---|
| shell cap, belly, head | **ASA**, matte | UV- and heat-stable (no yellowing on a sunny desk, holds up near servo heat), matte finish reads premium. Downsides: it needs an enclosed printer and gives off fumes while printing, which is our problem, not the customer's. PETG is the fallback. |
| servo brackets, hip frame, leg links | PETG or PA-CF | Stiffness and creep near the servos. ASA works too, but it's brittler at thin snap features. |
| bill | **translucent** PETG or clear SLA resin, with a smoked/black outer skin or tint | It has to carry light. A printed light pipe will glow unevenly. **Prototype this first.** Moulded clear PC/acrylic is the production answer. |
| toes | TPU 95A, paper colour | grip on a desk, quiet footsteps, and they survive falls |

Not yet checked: wall thickness, print time, and whether the cap needs a removable panel for battery access.

Renders: `renders/kywy-inside.png` (cap lifted, insides labelled) and `renders/kywy-blocks.png` (electronics diagram, not a render).

## Brain: which Pi (from brain sim, 2026-12-16)

Answer from the ipse "brain sim" session, from `ipse/docs/mind-budget.md`. M = measured, on one core of an arm64 Linux VM on Apple M-series. E = estimate. Nothing was run on a Pi.

- **Organ CPU (M):** the minimal no-camera set (door, amygdala, vestibular, modulators, thalamus, workspace, cortex rules, drives, memory, body_card, endocrine) sums to about 1.5–2 % of one Apple core. The camera organs (occipital, stereo, tags and the rest) are the only heavy ones; kywy drops them.
- **On an A53 (E):** about 6–12 % of a core for the organs. The policy forward pass adds 1–3 ms per step for an S0-sized net, which is 5–15 % of a core at 50 Hz. A smaller kywy policy scales down with MACs.
- **RAM (E, never measured):** 50–120 MB as about 12 separate processes, or 20–40 MB as one "monolith" process.
- **Verdict:** a **Pi 4 (≥ 2 GB)** is the smallest board brain sim trusts, and a **Pi 5** is the comfortable choice. A Zero 2 W could work only with the monolith build, no phyz forward model in insula, an int8 policy, and RSS measured first.
- **Next:** run `mind_profile` and `ps -o rss` on the target Pi before locking the board.

A Pi 4 or 5 is 85 × 56 mm, larger than the 65 × 30 mm envelope in `kywy-inside.png`. It needs repackaging (a vertical board behind the battery), or a Compute Module 4/5 on the carrier.

## Decision (Cam, 2026-12-16): CM5 on the kywy carrier

The brain is a **Raspberry Pi Compute Module 5** on a new **kywy carrier** board. Brain and limb controller become one stack:

- **The carrier carries:** the CM5's board-to-board connectors, a half-duplex LX bus buffer on a CM5 UART, IMU, bill-LED driver, 2S charger, 5 V buck, power switch and USB-C.
- **Envelopes in the model:** carrier 70 × 52 × 5 mm, CM5 + heatsink 55 × 40 × 12 mm. The CM5 board is 55 × 40 mm. Both fit over the battery, under the cap (`renders/kywy-inside.png`).
- **nerv isn't used.** The carrier replaces both nerv and a separate Pi. The shared blocks (USB-C, and the wire protocol if the carrier ever gets an MCU) are still borrowable.

**Open, and not checked:**
- CM5 power draw and heat inside a closed ASA egg. Plan for a heatsink plus a vent at the seam, and measure.
- The 5 V buck rating for the CM5 under load.
- Which CM5 RAM/eMMC variant to use (brain sim: ≥ 2 GB).
- CM5 price, which isn't looked up yet.
- Running `mind_profile` and `ps -o rss` on a CM5 to confirm the footprint.

## The carrier is brain mini

Cam: the kywy carrier becomes muni's brain board, in a mini/pro/max family across kywy, frog and rose. The proposal is in the shared notes (`brain-family.md`). For kywy that means:

- **kywy = brain mini:** CM5 + the shared realtime **core** (nerv's STM32H723 block) + a one-wire TTL servo bus + 2S power. An RP2350 would do for kywy alone, but one core everywhere means one firmware tree.
- **Why a realtime MCU at all:** the half-duplex LX bus allows only about 50 Hz for 13 servos (E). A tick-driven MCU sequences it deterministically and holds a stand pose if Linux stalls. That's the same S0/S1 split rose's brain uses.
- **pro (frog) and max (rose)** share the architecture and firmware: the ipse body interface, nerv's wire protocol and sync frame, the black-box trace format. They don't share the PCB, because a CM5 socket can't take an Orin NX.

**v2 (elegance and profit):** a brain is a nerv core plus a Linux module. mini and pro are **one PCB** with stuffing options, so there are only two brain PCBs. Brain mini's one-wire bus also speaks Feetech STS (LeRobot SO-101 arms, Open Duck) and Dynamixel TTL, so it can sell bare as a maker brain. kywy is the gateway into that board. Full write-up: shared notes `brain-family.md`.

## v3: nerv is the core, brains are hats

Cam asked: make nerv the core, with 12/24/48 V input. The answer is **one board, two hats**:
- **nerv everywhere**, with wide input 7–58 V (2S to 12S, set by stuffing) and a new TTL servo-bus port.
- A **CM hat** (2× 100-pin, CM4/CM5 footprint) or an **NX hat** (260-pin SO-DIMM, Jetson footprint; takes Orin Nano/NX *and* RK3588 modules such as Turing RK1) stacks on a nerv to make it a brain.

What each robot becomes:
- **kywy:** 1 nerv + CM hat
- **lymb arm:** 1 nerv
- **frog:** 2 nervs, one with a CM hat
- **rose:** 5 nervs, one with an NX hat

This replaces the "kywy carrier" and brain mini/pro/max above. Diagram: `renders/brain-family.png`. Sources, hat interface and tradeoffs: shared notes `brain-family.md` v3.

**Tiers (Cam, 2026-12-16):** the hat is optional.
- **nerv mini:** no hat, commanded over USB from a computer.
- **nerv pro:** with a CM hat.
- **nerv max:** with an NX hat.

**kywy = 1 nerv pro.** ipse keeps the walking policy on-board, so kywy can't be a tethered mini.

**Rename (Cam):** the hat-less tier is **nerv base**, not "mini". So: nerv base (USB) / pro (CM hat) / max (NX hat). Read "nerv mini" above as "nerv base".

## nerv review response (rose branch `claude/nerv-review` a9a2b45, `electronics/limb-controller/review/decisions.md`)

What this means for kywy:
- **Front end:** kywy uses the **LV stuffing** (2S–6S: eFuse, no brake, ~2 mΩ shunt). The HV stuffing (7S–12S, LM5069, brake) is for rose and frog. LM5060 confirmed 5.5–65 V (SNVS628H), but the review rejects it: it has no current limit.
- **5 V:** comes straight from the LM5164. The 12 V rail exists only in HV.
- **Servo port:** an H723 single-wire half-duplex UART with a 3.3/5 V selectable buffer. The new Stop gate S12 makes VBAT pass-through impossible in HV. The LX-225 / STS3215 / Dynamixel levels still need datasheet checks.
- **Hat link:** USB FS plus a 1 kHz UART/SPI for S0↔S1, because H723 USB HS needs an external ULPI PHY (to verify). The hat can see the e-stop state but can't drive it.
- **Fit:** v0.2 is 150 × 46 mm, which lies flat in the egg with a CM5 stacked on top. The LV board size is open until the v0.3 route.

## Battery: hart mini (from the hart battery session, rose `claude/battery-line`, `battery/DESIGN.md`)

Every muni pack uses the Molicel P50B 21700. kywy's is the **hart mini**:
- 2S1P: 7.2 V nominal, 8.4 V full, 7.0 V cutoff (nerv's floor)
- 36 Wh, about 72 × 78 × 29 mm and 0.24 kg (E)
- XT30 power, plus JST-GH I2C to a BQ34Z100 fuel gauge

It replaces the 2× 18650 envelope.

> **Superseded 2026-12-22: the internals don't fit.** See "Packing: it doesn't fit" at the end. The fits below ignored the hip frame, the head and the servos' real size.

**Packing** (old random search over box envelopes in the egg, 3 mm wall, hip yaw servos fixed):
- **Fits at today's egg size if the nerv LV board is ≤ ~110 × 46 mm.** The pack lies flat mid-body, with nerv + CM5 stacked above it under the cap. The neck servo drops about 8 mm (the neck pivot isn't moved in the geometry yet).
- **With nerv v0.2's 150 × 46 mm, the egg has to grow about 10 %** (about 202 × 150 × 163 mm).

So the nerv LV stuffing needs a ≤ 110 mm length target, which has been sent to the nerv review.

**nerv's answer on 110 mm:** the target is recorded (`claude/nerv-review` decisions.md). It needs: no on-board RJ45, one bus-A XT30 instead of three, the brake FET moved, and the PD block on the bottom side. It's known after the v0.3 placement. If it doesn't close with the HV parts fitted, Cam chooses among:
- **(a)** one 110 mm board
- **(b)** two outlines (110 / 150), which breaks one SKU
- **(c)** keep 150 mm and grow kywy's egg about 10 %

## Fab status (2026-12-16)

The prototype print set, sizing and BOM are in `fab/README.md`.
- **Not ready to print servo-touching parts:** they use placeholder LX-225 hole patterns.
- **LX-225 is adequate:** the binding case is 32 % of peak with ×2 dynamics.
- **BOM ≈ $719 at q1, ≈ $498 at q100.** That's above the $200–400 gateway brief, and the servos are 55 % of it.

## Price: $999 (LOCKED by Cam, 2026-12-16)

kywy is priced at **$999**. Against the q100 BOM of about $498 (E, `fab/bom.csv`), that's about 50 % gross margin before assembly, test, packaging and shipping. It positions kywy as the ipse robot for makers and developers, not a $399 toy. Microduck ($399) and Reachy Mini ($399–499) are comparisons, not anchors.

## hart mini, print-ready case (rose `claude/battery-line` @ 2e00cae)

The case is 84 × 88 × 37 mm, up from 72 × 78 × 29. The old search found a fit; the real one doesn't (see the end).

## Compute after the CM hat (retired by Cam, 2026-12-16)

The compute line is now nerv (body) + nogn (brain): mini = Turing RK1 8 GB, pro = Orin Nano, max = Orin NX. kywy's CM5 hat (40 × 55 mm) is gone.

**nogn mini doesn't fit today's egg.** The old search (BRAIN = 100 × 79 × 22 mm stacked on nerv LV, plus hart mini 84 × 88 × 37) finds no layout until the egg grows **~1.2×** (241 → ~290 mm tall). A Pi-5-sized board (85 × 56) also needs about 1.2× in this search. It's a random search, so read it as "needs a bigger egg", not an exact scale.

Options (PROPOSED, Cam's call):
1. **nogn mini, egg ×1.2.** Same brain as the rest of the line. Mass is up roughly 15–25 % (G), so redo `tools/sizing.rs` (the LX-225 margin was 27 % of peak, so it likely still holds). Cost: RK1 8 GB in place of the CM5 is about +$50–100 per unit (G, the RK1 price isn't checked here) plus the nogn carrier. The q100 BOM goes from ~$498 to ~$600–650 (G), against $999.
2. **nerv base only, brain on the host (lymb pattern).** The egg stays 241 mm and the BOM drops ~$95. But a $999 robot that needs a computer to walk is a weaker product, and ipse's policy would run off-board.
3. **A nogn-mini-compatible small carrier** (RK1 is SO-DIMM 260, 69.6 × 45 mm) sized for kywy. That's a second carrier, so it works against "one brain board".

Lean: **1** if the bigger body is acceptable, because the whole line shares one brain. RK1 outputs DisplayPort, not HDMI. kywy has no display port, so that doesn't matter here.

### Decision: option 1 (Cam, 2026-12-16)

nogn mini goes inside, and the egg grows ×1.2 (radii 110/82/89 mm). kywy now stands about **260 mm** (was 241). **That layout doesn't fit** (see below). `tools/sizing.rs`: about 1.92 kg (E), binding case 32 % of LX-225 peak with ×2 dynamics, still adequate. Egg shells still fit a 250 mm bed (cap 218 mm). BOM line: RK1 + nogn carrier replace CM5 (G), so the q100 BOM is now about $600 (G) against the $999 price.

## Packing: it doesn't fit (2026-12-22)

The parts list doesn't fit in the ×1.2 egg. `loon/internals.loon` holds the envelopes, `loon/pack-check.loon` measures the old layout's overlaps with vcad booleans, and `tools/packsearch.rs` searches every axis-aligned position against the real Loon solids.

- **The old layout collides.** nerv and the hip frame overlap by 15.8 cm³, nogn and each hip yaw servo by 13.7 cm³, the pack and each hip servo by 5.2 cm³.
- **No other layout works.** The pack and nogn alone don't fit together, even with zero clearance on a 2 mm grid.
- **The head takes much of the front.** 94 cm³ of it sits inside the egg at neutral, before any motion, and the cap has no opening for it. The neck servo also overlaps the head.

Assumed: hip yaw servos stand up through the frame with the shaft down, 4 mm of case below the plate. Tilted placements weren't searched.

What would fit, with 2 mm clearance, 12 mm of connector room per item, and the head not moving:

| change | result |
|---|---|
| pack case about 76 × 44 × 23 mm instead of 84 × 88 × 37 | fits |
| pack case 80 × 56 × 30 mm | only with parts touching each other |
| nogn moved off the robot | only with parts touching each other |
| egg ×1.10 | doesn't fit |
| egg ×1.15 (about 278 mm tall, cap 250 mm long) | fits |
| today's 85 × 56 mm nerv and nogn, same egg and pack | doesn't fit |

**There is also no working electronics chain yet:**

- `electronics/nerv` takes 36–50.4 V and drives CAN. kywy has a 7.2 V pack and TTL servos. The "nerv LV" in the parts list was never designed.
- Nothing on kywy charges the pack. hart mini charges externally, and nogn's USB-C feeds a pack that has its own charger, which the mini leaves off.
