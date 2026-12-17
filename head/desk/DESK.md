# skul on a desk: the head as a standalone desk agent

Name (Cam, 2026-12-16): the head product is **skul**; it was called cortex, as it still is in the rest of `head/` and in other teams' notes.

Status: design study, 2026-12-16. Nothing built, ordered or quoted. Every image is a render.
Figures are labelled **page** (vendor page read on the date), **snippet** (search result only,
unverified), **repo** (a file in a muni repo) or **est** (my estimate). The design of record
is node v1.21 ([`../NODE-BRIEF.md`](../NODE-BRIEF.md), LOCKED), not [`../SPEC.md`](../SPEC.md):
the two disagree on compute (SPEC: Orin NX 16 GB on an A603; v1.21: Orin Nano Super devkit
board, no A603), pack and ports. This file follows v1.21.

## 1. What it does on a desk (software)

**The pitch, honestly:** it's the physical presence of your frog agents. frog already treats
every machine as a node in one pool ([frog README], [`node-protocol.md`]). The head joins
that pool as a node, so it can run small local models itself and send big turns to your Mac or
GPU box, and it gives the frog chief a face, a voice and ears. frog's own Pond design already
names this as a future direction: "a physical cortex head can be the chief's presence. It
speaks announcements... asks NEEDS YOU questions aloud, takes spoken answers as button choices,
and shows lead status on its display" (frog `docs/design/pond.md`, "Future" section).

> **Superseded 2026-12-16:** ipse already runs a talking head on a Jetson Orin (wake word, ASR, local LLM, our own TTS, XVF3800, node-face). The "nothing in any repo" rows below are wrong. See [`SOFTWARE-IPSE.md`](SOFTWARE-IPSE.md); Cam is considering ipse alone as skul's software.

**Which muni software:** frog (agent and pool) + tang (local inference). **Not ipse** for v1:
ipse is phase 0, a developmental mind for a Booster K1 in simulation (ipse README). It's the
long-term mind for rose bodies, not desk software. A desk head carrying ipse later is
possible, but it can't be sold on that today.

**First ten minutes (target, nothing of this exists end to end):**
1. Plug in USB-C. The face wakes, shows a 6-digit code.
2. On your Mac, frog › Settings › Share with my other machines › enter the code (pairing is the
   existing SPAKE2 flow in `node-protocol.md` §4). The head now appears in the pool map.
3. Say "hey frog, what's my build doing?". It answers from the chief: green/red, which lead
   needs you.
4. A NEEDS YOU item arrives ("vcad PR is green, merge?"). The head says it aloud and shows
   two buttons on its face. "Yes" (or a tap) resolves it as an explicit receipt in Pond.
5. Slide the camera shutter closed; the face shows the shutter state. Flip mic mute; the face
   shows muted.

**Built vs not (as of 2026-12-16, from the repos):**

| piece | state | source |
|---|---|---|
| frog agent, sessions, sandbox, MCP | built, shipping on macOS | frog README |
| node pool, 6-digit pairing, scheduler | built (Mac + Linux GPU box) | frog README, node-protocol.md |
| tang on aarch64 CUDA (Jetson) | **not built**: the release job is described as needed, not done | frog `docs/tang-linux-release.md` ("The job tang needs") |
| Pond chief / leads / NEEDS YOU | design + plan | frog `docs/design/pond.md` |
| head as chief's presence | idea, "Future" | pond.md |
| voice input | "in progress" (composer voice input) | frog ROADMAP |
| wake word, on-device STT/TTS, speaker ID | **nothing in any repo** | searched frog, ipse, rose |
| face UI (pip) | prototypes only (`head/face/face-studio.html`) | rose |
| shutter/mute state reporting, OTA, first-run | nothing | |
| head-as-node systems contract (`design/head-as-node/spec.md` @ `ce079c8`, cited by NODE-BRIEF) | **not found** in frog, ipse, rose or muni-shop | |

**Must exist before it ships:** tang aarch64 CUDA build running a 4B model on the module;
a head daemon (frog node + face + audio + sensors) as a systemd service; wake word + STT + TTS
running locally; the chief/Pond attention API and the head as its client; pairing-on-the-face
first run; OTA updates; shutter/mute state in the UI. Roughly: frog's Pond plus a new
"frog-head" daemon. Without Pond the head is a voice front-end to frog, which is thinner.

## 2. Desk form (what changes from the neck)

Rule kept: every desk head is the same head that docks on rose.

| | decision | state |
|---|---|---|
| stand | the 12° wedge puck from NODE-BRIEF ("The desk tilt lives in the puck, not the shell"), weighted, same cones, magnets and pads as the neck dock | modelled (`node-puck`), puck internals not designed |
| power in | USB-C PD on the back (v1.8: PD sink + 3S charger; 65 W charger ≈ 60 W in). Puck charges through the pads | v1.8 modelled; TPS25750 is NRND (page, TI) → use TPS25751 |
| dock pads | **open**: v1.21's rear shell has a closed bottom and the pads aren't in the print parts. SPEC says 20 V + 1000BASE-T1 + USB 2; USB-HEAD says body DC + USB 2. Until pads exist, "every desk head is a rose brain" is intent, not design | blocker |
| cooling | desk duty is 25 W continuous, worse than the robot (no airflow from motion). v1.21's intake band under the foot sits in the puck's shadow: the puck must leave a ≥ 3 mm air gap round the foot. Thermal pass not redone for v1.21 (NODE-BRIEF v1.4 open item) | open, MEASURE #1–2 |
| screen / face | 4" 720×720 flush, pip drawn on it. Dims to off after idle | modelled |
| mics | one choice for the BOM: **XVF3800 4-mic array** in the crown (already in `node.loon` as `node-xvf-*`, not in the LOCKED list). Beamforming + AEC are needed for voice over its own speakers | Cam to confirm |
| speakers | 2 × Visaton K 28 behind the ears, 2 × MAX98357A | modelled |
| cameras on a desk | stereo IMX219-83 (60 mm baseline) behind the chin: presence ("someone sat down"), gaze, showing it an object or a page. Not always-on recording | modelled |
| privacy | **proposed**: a camera shutter slider over the two chin windows, and a mic-mute slider on the back. v1.20 removed a shutter before the lock, so re-adding one is Cam's call. Mute is claimable only if it cuts mic power or data in hardware (XVF3800 supply or I2S/USB lines through the switch), with a state line the software can read but not override | rendered, not designed |

## 3. Compute

NVIDIA raised Jetson prices in July 2026. Old → new 1KU prices (CNX Software,
2026-07-22, page): Orin NX 16 GB $599 → $999; Orin NX 8 GB $399 → $649; Orin Nano 8 GB
$299 → $399; Nano Super devkit $249 → $399. SparkFun lists the Nano Super devkit at $399.00, in
stock (page, 2026-12-16). Seeed reComputer J4012 (NX 16 GB system) $1,399.00 (page). Seeed A603
carrier $199 (snippet). Turing RK1 8 GB $379.00, out of stock (page). CM5 8 GB about $85
(page, Seeed table; header price unclear). Orin NX 16 GB at Arrow: 24-week lead time (snippet).

What decides local models is **memory**, not TOPS. frog's own rule is 8B with ≥ 16 GB,
otherwise 4B (frog `docs/models.md`). No tok/s has been measured on any Jetson in our repos.

| option | memory | can run locally (expected, unmeasured) | module price | fits v1.21? | rose brain? |
|---|---|---|---|---|---|
| Orin Nano 8 GB | 8 GB shared | Qwen3 4B 4-bit + wake/STT/TTS + stereo; 8B tight | $399 1KU (page, CNX) | yes (devkit footprint) | weak for rose's S1 load |
| Orin NX 16 GB | 16 GB | Qwen3 8B + speech + vision together | $999 1KU (page, CNX) | yes, same SO-DIMM | yes, rose's spec'd brain |
| RK3588 (Turing RK1) on the NX socket | 8–32 GB | 4B on CPU/NPU, slowly; no CUDA, so tang's CUDA path doesn't apply | $379 8 GB (page), OOS | socket yes, software no | per D6 |
| Mac-paired (CM5 head, thin client) | — | nothing big locally; the Mac runs the model | ~$85 (page) | needs a new carrier | no |

**Pick: Orin Nano 8 GB for the desk head, with Orin NX 16 GB as the "max" option on the same
socket.** The pool covers the Nano's memory limit: heavy turns go to your Mac or GPU box, which
is what frog already does. NX 16 GB costs +$600 per module at 1KU for 8B-class local turns. That
upgrade is worth selling, but it's a bad default price. A Mac-paired CM5 head is cheaper still,
but it isn't a rose brain and needs its own carrier, so it breaks the "same head" rule.

### Prototype vs shipping board (Cam, 2026-12-16)

The prototype is the **Orin Nano Super devkit** (what v1.21 is built around). The shipping
intent is **nerv + NX hat + module**. Two findings:

1. **nerv doesn't fit the head as drawn.** nerv is 140 × 38 mm, shaped to the arm foot annulus
   (`electronics/limb-controller/DESIGN.md`). v1.21 is ~123 W outside, ~118 inside. A desk
   head also uses none of nerv's motor side (48 V hot-swap, brake chopper, CAN-FD motor buses).
2. brain-family v3 puts rose's NX hat on a **torso** nerv ("rose: 1 nerv max + 4 nerv
   base"), while skul puts the compute in the **head**. Those can't both be true.

**Recommendation:** ship the head with the **NX hat as a standalone head carrier** in the
devkit's footprint (≤ 100 × 79, so v1.21 doesn't move). It carries the SO-DIMM socket, NVMe,
CSI, HDMI/DSI to the panel, USB for the mic array, the PD + charger, and the hat header. The
same hat stacks on a nerv in a torso when a body needs it. That needs the hat's interface
(brain-family v3: 5 V/VBAT, USB 2, Ethernet, UART, SPI, sync, e-stop, ID EEPROM) to also work
with no nerv underneath. Cam's call.

Also unverified: whether NVIDIA's devkit licence allows reselling a devkit inside a product.
Don't plan any shipping unit on the devkit.

## 4. BOM (Orin Nano 8 GB, nerv-less NX-hat head carrier)

| part | qty 1 | qty 100 | basis |
|---|---:|---:|---|
| Jetson Orin Nano 8 GB module | 449 | 399 | 1KU $399 page (CNX); q1 +$50 est (no US q1 price found) |
| NX hat / head carrier PCBA (socket, NVMe, PD, charger, audio, I/O) | 150 | 46 | repo: `electronics/limb-controller/review/nx-hat.md` @ 824e435 (TI parts TI.com 2026-12-16, rest est) |
| NVMe 256 GB | 40 | 30 | est (only 1 TB prices found, ~$190–212, snippet) |
| Waveshare 4" HDMI LCD (C) 720×720 | 66.99 | 65.63 | page (q50–99 break) |
| Waveshare IMX219-83 stereo | 52.99 | 51.29 | page (q4+ break, garbled) |
| XVF3800 4-mic array | 50 | 45 | $49.99 launch (snippet, CNX 2025); q100 est |
| 2 × Visaton K 28 WPC BL | 7 | 6.50 | LCSC $3.41 (snippet); €3.02 @100 (snippet) |
| 2 × MAX98357A (Adafruit 3006) | 11.90 | 9.52 | page; on the hat at volume |
| 3 × Molicel P45B 21700 + BMS + nickel | 45 | 26 | cells $9.99 / $5.99 (snippet); BMS est |
| fan heatsink | 25 | 15 | est |
| shell (face + rear), ASA | 25 | 30 | est: q1 home P1S; q100 outsourced MJF/SLS + finishing |
| desk puck (weight, cones, magnets, pogo) | 25 | 12 | est |
| shutter, mute switch, fasteners, harness | 15 | 8 | est |
| 65 W USB-C PD charger | 25 | 15 | est |
| packaging | 10 | 6 | est |
| **materials** | **998** | **765** | |
| assembly + test | 240 (4 h × $60) | 60 (1 h) | est |
| **total** | **≈ $1,240** | **≈ $825** | |

- **NX 16 GB max:** module 1KU $999 (page, CNX): **≈ $1,840 at q1, ≈ $1,425 at q100**.
- **Prototype (devkit):** devkit $399 (page, SparkFun) replaces the module, the hat and the
  NVMe-less carrier, so **≈ $1,000 at q1** with labour. This is for our own build, not for sale.
- Not in these figures: tariffs (SparkFun warns of them), certification (FCC Part 15 for the
  radios on the module; UN38.3 to ship the pack), warranty reserve, shipping.

## 5. Price

Comparables (2026-12-16):

| product | price | compute | basis |
|---|---:|---|---|
| Reachy Mini Wireless (Pollen/HF) | $499 | Pi CM4, battery | page |
| Reachy Mini Lite | $399 | tethered to your computer | page |
| Loona | $429–499 | onboard + cloud | snippet |
| EMO | $279 | 1.2 TOPS + cloud | snippet |
| Rabbit R1 | $199, out of stock | cloud | page |
| StackChan | ~$99–125 | ESP32, cloud | snippet |
| Echo Show 8 | $149.99–179.99 | cloud | snippet |
| Jetson Orin Nano Super devkit (bare board) | $399 | local | page |
| Seeed reComputer J4012 (NX 16 GB, no screen/cam/battery) | $1,399 | local | page |

Mac mini base price: not found (Apple's page shows no price).

**Recommendation: $1,499 for the Orin Nano 8 GB head, $2,499 for the NX 16 GB "max".** That's a
44% / 43% margin at q100 and about 15% / 25% at q1. It's 3× Reachy Mini Wireless, and has to be
argued on what Reachy can't do: local GPU inference, a stereo camera, a 50 Wh battery, and the
same head is a rose brain. If that argument doesn't carry, the alternative is $999 for the Nano
head at ~16% q100 margin, which is a loss at q1. Either way the shop shows reservations only and
no price until the hat is quoted. Cam's call.

## 6. Shop record

Draft: [`shop-skul.yaml`](shop-skul.yaml) (status `in_design`, no price shown, specs
`modelled` from NODE-BRIEF). Must not claim:
- anything measured or tested: battery life, temperature, tok/s, model sizes it "runs"
- "private", "nothing leaves the device", "never records", "always listening" or any
  recording behaviour. The only privacy claims are the shutter (it physically covers the
  lenses) and, once it's designed to cut the mics in hardware, the mute
- ship dates, lead times, "works with rose today" (the dock pads aren't designed)
- safety ratings, certifications (FCC, UL, UN38.3) before they're held
- ipse, or any "mind"/"learns you" behaviour
- a price, until Cam sets one and the hat is quoted

## 7. What blocks a first unit

1. **Prototype (devkit):** print v1.21, a PD/charger board (unbuilt; TPS25750 NRND → TPS25751),
   pack, wiring. Then MEASURE #1–2 (fan, 25 W thermal) at desk duty on the puck.
2. tang aarch64 CUDA build, and a 4B model measured on the Nano.
3. The frog-head daemon: node + face + audio. Wake/STT/TTS chosen and running locally.
4. Shutter/mute design: is the shutter in (v1.20 took it out)? Mute wired to cut the mic in hardware.
5. Dock pads in the rear shell, and one pad contract (SPEC vs USB-HEAD).
6. **Shipping board:** the NX hat as head carrier: outline, interface, schematic, layout, quote.
   nerv as drawn doesn't fit.
7. Module supply: Orin NX 16 GB at 24 weeks lead (snippet).

## Decisions for Cam

1. Compute: Nano 8 GB default + NX 16 GB max (recommended), or NX 16 GB only?
2. Shipping board: NX hat as standalone head carrier (recommended), or re-outline nerv to fit the head?
3. Where rose's brain lives: in the head (skul) or on a torso nerv (brain-family v3)?
4. Re-add the camera shutter and mic mute to the locked v1.21 face?
5. Mics: XVF3800 in the crown (as `node.loon` has it), or the 2 × SPH0645 from SPEC?
6. Price: $1,499 / $2,499, or $999, or no price until quoted?
7. Software: frog-only (recommended), or name ipse on the listing?

## Renders

`sh desk/desk_render.sh` from `head/` → `desk/renders/` (vcad built from
`vcad/.frog/worktrees/tang-expr-bump` @ 234cb4138, because vcad main's tang-expr dep doesn't
resolve). Renders of an unbuilt design: `desk-hero`, `desk-side`, `desk-shutter-closed`,
`desk-back`. The shutter and mute are placeholder blocks: the parked shutter tab overhangs the
face's rounded corner (the flat face is only about ±50 wide), so the track needs real design.

[frog README]: https://github.com/muni-works/frog
[`node-protocol.md`]: https://github.com/muni-works/frog/blob/main/docs/node-protocol.md

## Decided (Cam, 2026-12-16)

1. Compute: **Orin Nano 8 GB default, Orin NX 16 GB "max"** on the same socket.
2. Shipping board: **the NX hat as a standalone head carrier** in the devkit footprint. It stacks on a nerv when a body needs one.
3. Rose's brain lives **in the head** (skul). The brain-family v3 line "rose = 1 nerv max + 4 nerv base" needs updating to match.
4. **Camera shutter and hardware mic mute are back in.** **No power button** (Cam weighed a Mac mini-style one, then chose none). The head wakes on USB-C or dock power and sleeps on idle. Open: how a user powers off on battery (shipping-mode cutoff in the BMS? a long hold of the mute slider?).
5. Mics: **XVF3800 in the crown.**
6. Price shown: **$1,499 (Nano) / $2,499 (NX max)**.
7. Software named: **frog, plus ipse** (name stays ipse; mynd rename parked). ipse appears on the listing as the research mind Rose is being built for, never as a feature the desk head ships with.

## NX hat result (nerv session, 2026-12-16)
One PCB, two stuffings (`claude/nerv-review` @ 824e435, `nx-hat.md`): 100 × 79 on the devkit holes, M.2 2230/2242, a 9–58 V wide buck in both roles, head stuffing = PD + 3S charger + hardware mute (DPDT: TPS22918 EN + status GPIO) + amps. Battery: 3S1P P50B, decided by Cam (see Battery). Open for Cam: dock pad contents (hat picked USB-HEAD's); the Orin SO-DIMM probably has no DSI, so the panel needs HDMI or a bridge; NX max on 65 W PD can't run and charge at once; nerv v0.3 should reserve the hat footprint.

## Battery (battery session, 2026-12-16)
Decided (Cam, 2026-12-16, in the battery session: "yes your recommendation pls"): **3S1P 21700, Molicel P50B** (the hart battery line's one cell, rose `claude/battery-line` `battery/DESIGN.md` rev B): 54 Wh nameplate, fills the 70 × 66 × 22 envelope exactly; 4S would need ~88 mm and a new shell. 9.0–12.6 V feeds the Orin NX directly (VDD_IN 5–20 V). **The Orin Nano is reportedly 5 V only** (NVIDIA forum thread 380399; DS-11105 not read), so the Nano head needs a ~30 W 5 V buck on the hat; see below. The hat keeps the BQ25713; no shell change. Runtime ~1.3 h at 35 W (estimate, not a claim). The shop record keeps SPEC's "about 50 Wh" until the battery line merges, so its quote stays citable.

## Power, prototype and shipping (2026-12-16)
No separate skul power board (Cam: use and improve nerv). Shipping power is the NX hat's head stuffing (rose `claude/nerv-review` @ c824a36, `review/nx-hat.md` § Head stuffing): TPS25751 PD sink, BQ25713 3S charger, ship-mode 3S protector (part open), wake on VBUS or dock PGOOD, DPDT + TPS22918 mic mute, 2 × I2S amps, PWM fan. **NX max ships with a 100 W PD charger**; the Nano is fine on 65 W.
Devkit prototype: an off-the-shelf USB-C PD trigger at **15 V** into the devkit's DC jack (P3768 input believed 9–20 V, unverified; 15 V stays clear of the edge). nerv v0.3's 12 V wide buck could power the devkit later; v0.2 can't.

## Hat checks (nerv session, 2026-12-16, rose `claude/nerv-review` `review/v03_checks_2.md`)
- Orin Nano module input: reportedly **5 V only** (forum, unconfirmed); NX takes 5–20 V. If true, the head stuffing adds a ~30 W 5 V buck for the Nano; the NX runs from VSYS. Confirm against DS-11105 before layout.
- BQ25713 at 20 V in: fine (3.5–24 V operating, 30 V abs max; TI datasheet).
- Ship-mode protector: **BQ77915** (2 µA hibernate, wakes on charger). This closes the no-power-button off path.
