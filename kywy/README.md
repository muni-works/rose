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
