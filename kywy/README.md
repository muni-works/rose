# kywy

A kiwi-congruent desk biped: an egg on legs with a long bill. Design stage only. Every image is a render; nothing is built or ordered.

## Look (v2)

Microduck shows its skeleton and colour-blocks a duck head. kywy goes the other way: **one big egg shell that hides everything**, with honest mechanics only below it.

- **The egg:** a warm-paper cap over a warm-black belly, split by one tilted seam. No wings, no tail, no neck: the egg is the bird.
- **The head:** a smaller paper egg pressed into the front, with two black dot eyes.
- **The bill:** long and warm black. **Its tip is the one orange accent, the pilot light.** It is also the working end (see below).
- **The legs:** exposed servos in warm black, with paper toes that match the cap.
- **Size and servos:** 241 mm standing, 13 servos (5 per leg, plus neck pitch, head pitch and head yaw).

Renders: `renders/kywy-34.png`, `kywy-side.png`, `kywy-front.png`, `kywy-bill-lit.png` and `kywy-dance-34.png` (the probe pose). To regenerate them:
`uv run --with numpy --with trimesh --with scipy --with matplotlib --with pillow --with shapely python render.py`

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
- **`SimKywyBody`:** kywy in phyz, with the body authored in vcad. `model.py` is the parametric source; a loon export is still to be done.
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
