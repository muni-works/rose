# hat skunkworks: a bigger nerv hat (2026-12-16, design study, not a commitment)

Rose branch `claude/hat-skunkworks` (worktree `~/Developer/rose/.claude/worktrees/hat-skunkworks`), folder `electronics/hat-skunkworks/`. Not pushed. No orders, no vendor contact, no paid compute.

Labels: **[S]** = sourced (link), **[E]** = estimate (reasoned), **[G]** = guess.

> **Out of date on the nerv count (2026-12-22).** This study assumed nerv v0.3, one per limb. The current [nerv](../nerv/SPEC.md) is one per robot, for frog too. So the "4-5 nervs", "2 nervs", limb Ethernet ports and 5-port switch below no longer apply.

## TL;DR
- **Recommend: "kore"**, a Jetson **T4000** (Blackwell, 64 GB, 40–70 W) carrier. It's the only module that runs a real VLA plus a 7B-class LLM plus 4–6 cameras on one robot without a tether.
- The 100M hat link is fine for control. kore breaks two other nerv assumptions:
  - **power:** 70 W won't go through nerv's DF40 VHAT pins.
  - **size:** a 100 × 87 mm module plus its heatsink won't sit on a 110 × 46 nerv.
- So **kore carries nerv and takes its own power from the pack**, the "hat carries nerv" layout the nerv session already proposed for the NX hat. nerv itself needs no change.
- Price: **nerv kore $899 bring-your-own T4000** (cf. nerv max $449 BYO Orin), or **$4,499 with T4000 fitted** [E]. The module is $2,999 at 1ku after July's hike [S], so the module dominates every number.
- Cheap alternative: **"nogn"**, an RK3588 + RK1828 LLM co-processor hat at ~$599 [E]. It beats the Orin NX 16 GB on LLM tokens/s for less money. It loses on CUDA, vision and VLA toolchains.

## 0. Resolving D6: Jetson-class kore vs the RK3588 rose brain
D6 is still open in nerv-ecosystem.md and brain-family.md: "GPU kores (Jetson-class)" vs rose `electronics/brain/DESIGN.md` (RK3588S2 + H7). This study's answer:

- **For real-time control, D6 doesn't matter.** S0 (1 kHz) lives on nerv's H723 in every design. The Linux brain only sends targets over the 100M hat link or CAN-FD. Neither choice changes nerv.
- **For rose's whole-body workload, Jetson-class wins.**
  - A VLA policy, a 7B agent and 4–6 cameras need ≥ 32 GB, FP8/FP4 tensor cores and CUDA (section 2).
  - RK3588 has 6 TOPS and no CUDA, and can't run VLA stacks unchanged.
  - An RK3588 brain is fine for kywy/frog-class bots running small RL policies.
- **Resolution (proposal):**
  - **rose = kore** (T4000; AGX Orin is dead on price).
  - **frog = NX hat** with Orin NX, or an RK1 if headless.
  - **kywy/skul-lite = CM hat.**
  - The RK3588S2 brain board in rose DESIGN.md retires: the NX hat already takes an RK1 in the same socket (brain-family v3), so the RK path survives as a module choice, not a board.
- **Cost of choosing Jetson:**
  - $2,999 per module at 1ku [S1], against ~$359 for an RK1 32 GB [S9]
  - 70 W against ~15 W
  - one more carrier PCB
- **Cheaper middle (nogn):** RK1 + RK1828 matches the NX on LLMs, but not on VLA. Use it only if Cam values cost over the VLA toolchain.

## 1. Survey: what beats an Orin NX 16 GB (2026)

| module | AI | memory | power | form factor | price (1ku unless noted) | availability |
|---|---|---|---|---|---|---|
| **Orin NX 16 GB** (baseline) | 157 TOPS (Super) | 16 GB LPDDR5 | 10–40 W | 260-pin SO-DIMM 69.6 × 45 | **$999** [S1] (was $599) | shipping |
| Orin Nano 8 GB | 67 TOPS | 8 GB | 7–25 W | SO-DIMM | **$399** [S1] | shipping |
| AGX Orin 32 GB | 200 TOPS [G, from memory] | 32 GB | 15–40 W | 699-pin, 100 × 87 [G] | **$1,799** [S1] (was $899) | shipping |
| AGX Orin 64 GB | 275 TOPS [G, from memory] | 64 GB | 15–60 W | 699-pin | **$2,999** [S1] (was $1,599) | shipping |
| **Jetson T4000** (Thor) | 1,200 FP4 sparse TFLOPS; NVIDIA claims ~2× AGX Orin on LLM/VLA [S2] | 64 GB LPDDR5X, 256-bit [S2] | **40–70 W** [S2] | same as T5000 (Thor 699-pin class, 100 × 87 [G]) | **$2,999** [S1] (was $1,999); Arrow q1 $2,199 pre-hike [S3] | shipping; JetPack 7.1 |
| Jetson T5000 (Thor) | 2,070 FP4 sparse TFLOPS [S4] | 128 GB | 40–130 W [G, from memory] | same as T4000 | **$4,999** [S1]; devkit $5,499 [S5] | shipping |
| Qualcomm IQ-9075 | 100 TOPS dense (50 TOPS SKU too) [S6] | 36 GB [G] | ~20–40 W [G] | SMARC 2.2 / COM-HPC Mini (AOM-6741, EXMP-Q911) [S6] | not published [S6]; $400–800 module [G] | shipping, via partners |
| Qualcomm IQ-10800 | 700 TOPS sparse / 350 dense, up to 18 Oryon cores [S7] | ? | ? | reference design | early access only [S7] | not buyable |
| RK3588 (Turing RK1 32 GB) | 6 TOPS NPU [S8] | 32 GB | 5–15 W [E] | Jetson SO-DIMM compatible (brain-family v3) | **$359** (32 GB, 2026 guide) [S9] | shipping |
| RK1828 LLM co-processor | 20 TOPS, ~5 GB in-package DRAM, ~56–70 tok/s on Qwen2.5-7B (vendor numbers) [S10] | 5 GB | ~5–10 W [G] | M.2 2280 / SO-DIMM [S10] | not sold separately; $1,029 devkit [S10]; $180–280 module [G, Geniatech table] | samples / kits |
| RK3688 / RK3668 | 16–32 TOPS (sources conflict); RK3668 44 TOPS sparse [S11] | — | — | — | — | RK3668 ES Q1 2027 [S11]: not for this study |
| AMD Ryzen AI Embedded X100 (Strix Halo) | 126 TOPS platform [S12] | 64/128 GB LPDDR5X | **up to 85 W** [S13] | COM-HPC Client B **120 × 120** [S13] | not published; $4,000 devkit [S12] | modules from Sapphire, congatec etc. |
| Intel Core Ultra series 3 (Panther Lake) | 180 TOPS platform (NPU 50 + GPU 120) [S14] | DDR5 | 25–65 W [G] | COM-HPC / COM Express (ADLINK COM-HPC-mPTL) [S14] | not published | shipping |
| Hailo-10H M.2 | 40 TOPS [G]; ~10 tok/s on 1.5–2B models [S15] | 8 GB on module [G] | ~2.5 W [G] | M.2 | ~$320 [S15, ambiguous] | shipping |
| Axelera Metis M.2 / M.2 Max | 214 TOPS [G]; Max has up to 16 GB [S16] | up to 16 GB | ~5–10 W [G] | M.2 | €230–242 (2025, non-Max) [S16] | shipping |
| Apple silicon | M4 mini-class | 16–64 GB | 20–65 W | no SoM exists; only a whole Mac mini | — | **out:** no module, no carrier route, no Linux RT story |

**Read-out**
1. Only NVIDIA gives a step up that our software (Isaac/ROS, LeRobot, VLA stacks such as pi0/GR00T, TensorRT-LLM) runs on unchanged.
   - AGX Orin 64 GB now costs the same $2,999 as a T4000 [S1], so **AGX Orin is dead on value**. T4000 has the same memory, newer silicon, FP4, and roughly 2× the throughput.
2. The x86 options (AMD X100, Panther Lake) are strong but too big: a 120 × 120 module at 85 W [S13]. They're priced like a PC and have no robot-grade I/O. Revisit for rose torso v2.
3. Qualcomm IQ-9075 is real, cheaper and frugal. But prices aren't public and the software isn't CUDA. Keep it on the watch list; IQ-10 isn't buyable.
4. Accelerators bolted to a cheap SoC (Hailo, Axelera, RK1828) beat the NX on LLM tokens per dollar and per watt, but not on VLA/vision flexibility.
   - **RK1828** is the most interesting: it runs a 7B model at ~60 tok/s (vendor numbers) [S10]. A guess for the Orin NX 16 GB running a 7B Q4 is ~15–20 tok/s [G].

## 2. What "more capable" means for muni
Workload targets for a whole robot. Rates are estimates; nothing here is benchmarked.

| load | rose (humanoid) | frog (quad) | needs |
|---|---|---|---|
| VLA policy (pi0/GR00T-class, ~2–3 B params) at 10–50 Hz chunks | yes | optional (frog agent) | 16–32 GB, FP8/FP4 tensor [E] |
| local LLM/VLM agent ("tang", frog agent), 7–8 B at ≥ 20 tok/s | yes | yes | ≥ 8 GB just for weights + KV [E] |
| locomotion RL policy at 50–500 Hz | yes | yes | tiny; CPU or GPU [E] |
| cameras: 2 head stereo + 2 wrist + 1–2 body | 4–6 | 2–4 | 4–6 CSI/GMSL lanes, ISP, NVENC for teleop [E] |
| real-time control | nerv per limb (1 kHz, CAN-FD) | 2 nervs | the hat just sends targets |
| telemetry + Rerun recording, teleop video | yes | yes | NVMe, encoder |

So the bar is **≥ 32 GB unified memory, FP8/FP4 tensor cores, 4–6 cameras, and 40–70 W you can feed from a 12S pack**. 12S at 216 Wh [S, battery-line.md] gives ~3 h of compute alone at 70 W [E]. Only AGX Orin 64 and Thor clear the memory and compute bar. The NX at 16 GB can't hold a VLA and a 7B LLM at once [E].

## 3. Three concepts

| | **nogn** (value) | **kore** (recommended) | **kore max** (halo) |
|---|---|---|---|
| compute | RK1 (RK3588, 32 GB) + RK1828 on M.2 | **Jetson T4000 64 GB** | Jetson T5000 128 GB |
| AI | 6 + 20 TOPS INT8 [S8, S10] | 1,200 FP4 TFLOPS [S2] | 2,070 FP4 TFLOPS [S4] |
| LLM | ~60 tok/s 7B (RK1828 vendor numbers) [S10] | 7–8B at a high rate, VLA + LLM together [E] | several models at once [E] |
| VLA | weak: no CUDA, convert to RKNN [E] | native | native |
| power | 15–25 W [E] | 40–70 W [S2] | 40–130 W [G] |
| connector | 260-pin SO-DIMM (as NX hat) | Thor B2B (as T5000) | same PCB as kore |
| cameras | 2 × CSI + USB | 4–6 × CSI (or GMSL deser option) | same |
| module cost | $359 + ~$230 [S9][G] | $2,999 [S1] | $4,999 [S1] |
| who | skul, kywy-plus, LLM-first bots | rose, frog pro/max | rose research, labs |

Note: nogn is mostly the existing NX hat PCB (RK1 is pin-compatible with Orin NX per brain-family v3). Use the M.2 slot for the RK1828. So nogn is almost free to design: a stuffing and BSP variant, not a new hat.

## 4. Fit against nerv (v0.3, `rose claude/nerv-review`)

| interface | nerv provides | kore needs | verdict |
|---|---|---|---|
| hat link | 100BASE-TX, cap-coupled, + USB 2 + UART/SPI/sync/I2C/e-stop on DF40C-40 J20 | joint targets/state for 1 nerv: 1 kHz × ~256 B ≈ 2 Mbit/s [E]. Whole rose over CAN/ETH: < 15 Mbit/s [E] | **fine.** Cameras never cross the link; they land on the hat |
| more nervs | — | rose has 4–5 nervs | add a **small Ethernet switch** on kore (e.g. a 5-port 100M/1G switch IC, [G] KSZ9897-class) so every limb nerv gets a home-run 100M port. That's better than chaining |
| power | VHAT = VIN, pre-switch, 4 DF40 pins through PTC F1, sized for a **40–50 W** hat (nerv OPEN.md); +5 V on 2 pins | **70 W peak + 10–15 W for cameras, NVMe and fan ≈ 85 W** [E] | **does not fit.** DF40 per-pin current is unverified in nerv OPEN.md. On 2S (7 V) VHAT is useless at this power anyway. **kore takes the pack directly on its own XT30** and leaves VHAT unused (or uses it only for presence/sense) |
| input range | 2S–12S, PD EPR 48 V | 9–58 V wide buck → module VDD_IN (Thor VDD_IN range [G] 9–20 V; check the datasheet behind the NVIDIA login) | kore is **4S–12S only** [E]. A USB-C PD EPR 140 W (28 V × 5 A) input is possible as a bench option [E] |
| e-stop | ESTOP_STATE read-only; hat on VIN pre-switch | same | fine, as with the NX hat |
| outline | nerv 110 × 46, J20 on the bottom | module ~100 × 87 [G] + heatsink, board ~120 × 100 [E] | **kore carries nerv** on 3 standoffs, as the nerv session proposed for the NX hat (STATUS.md, "hat carries nerv") |
| heat | nerv brake resistor sits off-board | 70 W needs a fin stack + fan, ~25–35 mm tall [E] | the fan blows across the module only. Keep the hot air away from nerv's brake/FET zone. Module up, nerv below |

**What nerv would need to change: nothing required.** Optional for nerv v0.4:
1. A **VIN pass-through tab** (an XT30 output beside XT60 in), so one pack cable feeds both boards.
2. Confirm DF40 per-pin current, and either cap the VHAT budget at 40 W or document that bigger hats bring their own power.
3. Freeze the J20 pin map, so the NX hat, nogn and kore share it.

Tell the nerv session; don't edit its files.

## 5. Recommendation: kore

```
          12S pack (hart) ──XT30──┐
                                   ▼
 ┌──────────────── kore (≈120 × 100 mm, 8-layer [E]) ───────────────────┐
 │  TVS + hot-swap (LM5069-class) ─ 9–58 V → 12 V/8 A buck ─┬─ VDD_IN ─┐ │
 │                                  ├─ 5 V/5 A (fan, USB, cams)        │ │
 │                                  └─ 3V3 (switch, misc)              │ │
 │                                                                     ▼ │
 │   ┌──────────── Jetson T4000 (64 GB, 40–70 W) ─────────────────┐     │
 │   │ CSI ×4–6 ── cam FFCs (2 head stereo, 2 wrist, opt. GMSL)    │     │
 │   │ PCIe ── M.2 M NVMe        PCIe/USB ── M.2 E Wi-Fi/BT         │     │
 │   │ MGBE/1G ── 5-port switch ─┬─ J20 DF40 hat link → nerv below  │     │
 │   │                           └─ 4 × GH ETH → limb nervs (rose)  │     │
 │   │ USB 3 ×2 ext, USB-C (recovery/dev), DP → HDMI                │     │
 │   │ UART/SPI/SYNC/I2C/ESTOP ── J20 (same pin map as NX hat)      │     │
 │   └────────────────────────────────────────────────────────────┘     │
 │   fin stack + 40 mm fan (fan PWM/tach from module)                    │
 └──────────── 3 standoffs ── nerv (110 × 46) hangs below ───────────────┘
```

### BOM estimate (carrier only, then with module)

| item | q1 | q100 | label |
|---|---:|---:|---|
| PCB 8L ~120 × 100, HDI-free | $90 | $18 | [E] |
| assembly | $150 | $25 | [E] |
| Thor module connector + mating hardware | $40 | $20 | [G] |
| power: hot-swap, wide buck ~100 W, 5 V, 3V3 | $35 | $15 | [E] |
| Ethernet switch + magnetics-less GH ports | $20 | $9 | [G] |
| M.2 ×2, FFC ×6, USB, HDMI, connectors | $25 | $12 | [E] |
| heatsink + fan (custom fins q100) | $45 | $15 | [E] |
| misc passives, EEPROM, LEDs, TVS | $15 | $6 | [E] |
| **carrier total** | **≈ $420** | **≈ $120** | [E] |
| T4000 module | $3,299 | $2,999 | q1 [G] (distributor markup over the $2,999 1ku [S1]); q100 at the 1ku price [S1] |
| NVMe 512 GB | $60 | $45 | [G] |
| **kore with module** | **≈ $3,780** | **≈ $3,165** | [E] |

Plus a nerv underneath: ~$45–70 q10 [E, nerv DESIGN.md].

### Price against nerv max ($449 = nerv + NX hat, BYO module)
- **nerv kore, BYO T4000: $899** [E]. ~$190 of carrier + nerv cost at q100 leaves good margin. Gives buyers a Thor dev path well under the $5,499 devkit [S5].
- **nerv kore, T4000 fitted: $4,499** [E]. ~30 % margin at q100 (module $2,999 + ~$165 parts + nerv). Thin at q1.
- **nogn (nerv + NX hat in RK1 + RK1828 stuffing): $449 BYO, or $1,099 fitted** [E].

### Name: kore (working name, Cam 2026-12-16)
- "kore" is the "GPU kores (Jetson-class)" from decision D6. nogn stays the label for the cheap RK tier.
- **Possible clashes, from memory, not searched:**
  - Kore.ai (conversational AI software)
  - KORE Wireless (IoT connectivity)
  - Both are AI/IoT-adjacent. Run a trademark search (USPTO class 9) before shipping the name.

## 6. Decisions for Cam
0. **D6:** accept rose = kore (Jetson T4000), with the RK3588S2 brain board retired and RK kept as a module option in the NX hat?
1. **Is a $3k+ module a muni product, or BYO only?** BYO at $899 is low-risk; fitted at $4,499 ties up cash in NVIDIA inventory.
2. **Does rose's brain stay in the head (skul + NX hat) or move to the torso?** 70 W plus a fan won't fit skul's head. kore implies a torso brain, with skul as a camera/display head.
3. **Is "bigger hats bring their own power" a rule?** That freezes nerv's VHAT at ≤ 40 W and the J20 map in v0.3.
4. **Should nogn be a stuffing variant of the NX hat?** A cheap LLM tier, but it needs an RKNN toolchain.
5. **Ethernet switch on the brain hat** for rose's 4–5 nervs, versus CAN-FD uplink only.
6. Trademark-check "kore" before using it publicly.

## 7. M.2 as the hat interface (Cam's idea, 2026-12-16): nerv is the carrier, compute plugs into an M.2 slot
Cam's intent: nerv (with the STM32) is the carrier, and compute is a pluggable M.2 card. One slot would unify CM, NX and kore. Earlier draft (nerv as an M.2 card in a PC) was a misread, now dropped.

**Problems with the idea:**
- **Who is host.**
  - Standard M.2 cards (Hailo, Axelera, RK1828, NVMe) are PCIe devices and need a PCIe root complex. The H723 has no PCIe, so it can't host them.
  - So the plugged-in card would have to be the host itself: a full SoC + RAM on an M.2 card, talking *to* nerv over the slot's USB 2.0 (nerv is already a gs_usb device) or SDIO/UART.
- **Power.**
  - M.2 carries 3.3 V only, ~3 A on M-key (PCIe M.2 spec) [G], so ~10 W.
  - Fine for a Pi-class or RK3566 compute card. No good for Orin NX (40 W) or T4000 (70 W).
  - Feeding more needs extra power pins, which makes the slot non-standard.
- **Cameras, NVMe, display.** These need the compute's own lanes. On a 22 mm card they have nowhere to go, unless the slot also routes them through nerv. That makes nerv a full carrier, which is the CM/NX hat problem again.

**DECIDED (Cam, 2026-12-16): B. Keep the DF40 hat link** as nerv's one compute interface. M.2 lives on the hats, for accelerators and NVMe. A and C are dropped.

**Options considered:**
- **A. M.2-style "core card" for small compute (≤ ~10 W).**
  - nerv gets an M.2 E/B-key socket with a **muni pin map**: USB 2.0 + UART/SPI + sync/e-stop/I2C, and 3.3 V plus a VBAT pin.
  - Cards: RK3566/RK3576, an i.MX 9, or an RP2350/ESP32 "dumb" card.
  - Cheap, compact, and fits kywy/lymb. It's still a custom pin map, so it isn't plug-in for off-the-shelf M.2 cards.
- **B. Keep the DF40 hat link as the unified interface** (it already carries power, USB, ETH, UART, SPI, sync, e-stop and ID). Put M.2 slots on the hats for accelerators (NX hat and kore already have M.2).
  - Recommended. Big compute brings its own carrier anyway.
- **C. nerv grows a small PCIe-capable SoC** so standard M.2 accelerators plug straight in.
  - Then nerv *is* a CM hat. Rejected.

**Supply flag (CircuitHub part search, 2026-12-16):** STM32H723**VG**T6 shows **0 stock** there. H723**VE**T6 (512 KB) shows 595 in stock. Check nerv's flash need, or the VG lead time, before any build. Workspace "Municipal Robotics" has no projects yet.

## 8. Stock check + kore lite (CircuitHub search_parts, 2026-12-16)
| module | MPN | stock | 1ku price |
|---|---|---:|---:|
| T4000 | 900-13834-0000-000 / -001 | 424 / 482 | $2,999 [S1] |
| T5000 | 900-13834-0080-001 | 176 | $4,999 [S1] |
| AGX Orin 32 GB | 900-13701-0040-000 | 2,504 | $1,799 [S1] |
| AGX Orin 64 GB | 900-13701-0050-000 | 978 | $2,999 [S1] |
| Orin NX 16 GB | 900-13767-0000-001 | 2,703 | $999 [S1] |
| Orin Nano 8 GB | 900-13767-0030-000 | 802 | $399 [S1] |

Arrow lists the T4000 -001 with ~497 in stock and a 12-week lead time (search snippet, not opened). Older SKUs: Orin NX -000 is "available until stocks are exhausted".

**kore lite = AGX Orin 32 GB.**
- Saves $1,200 per module.
- 32 GB still holds a VLA plus a 7B agent at Q4 [E].
- No FP4, and roughly half the T4000's throughput (NVIDIA's ~2× claim [S2]).
- Same 40 W budget as the Orin NX, so it fits the hat power rule better.
- **Open:** is AGX Orin pin-compatible with the Thor 699-pin? [G: partly, check the NVIDIA design guide behind the login]. If yes, one kore carrier takes lite / kore / max.

## 9. One hat for mini/pro/max (Cam, 2026-12-16: unify, sell fitted instead of BYO resale)
**Constraint:** no one socket takes a CM5 (2 × 100-pin B2B), the 260-pin SO-DIMM (Orin Nano/NX, RK1), and the 699-pin AGX/Thor. One PCB means one socket.

**Proposal: the SO-DIMM 260 hat is the one product** (the NX hat PCB that already exists, rose `claude/nerv-review`). Tiers are set by the module muni fits:

| tier | module | memory | AI | module 1ku | system cost q100 [E] | shop price [G] |
|---|---|---|---|---:|---:|---:|
| **mini** | Turing RK1 (RK3588) 8 GB | 8 GB | 6 TOPS NPU | $169 [S9] | ≈ $315 | $599 |
| **pro** | Orin Nano 8 GB | 8 GB | 67 TOPS | $399 [S1] | ≈ $545 | $899 |
| **max** | Orin NX 16 GB | 16 GB | 157 TOPS | $999 [S1] | ≈ $1,145 | $1,699 |
| ultra (kore, separate PCB) | AGX Orin 32 / T4000 | 32–64 GB | — | $1,799–2,999 [S1] | ≈ $2.0–3.2k | $2,999–4,499 |

How the system cost is built: nerv ~$60 [E] + hat ~$46 at q100 (nx-hat DESIGN.md, est) + module + NVMe ~$40 [G]. All three tiers are fitted, tested and imaged by muni.

**What this buys:**
- One carrier, one BSP pair (L4T + Rockchip), one test fixture, one enclosure, one ipse image per module.
- The CM hat retires.
- D6 dissolves: RK vs Jetson becomes a tier choice, not a board choice.

**What it costs:**
- **kywy:** CM5 → RK1 8 GB. Roughly +$50–100 per unit [G, CM5 price unchecked]. And the hat is 100 × 79, so check kywy's egg.
- **RK1 on the NX hat:** Turing says it's Jetson pin-compatible (brain-family v3). Per-function coverage (CSI, PCIe, USB 3, power-up sequencing) is unverified. **The nx-hat session should run a pin check against RK1.**
- **Resale margin:** BYO buyers who already own a module lose the cheap path. A bare-hat SKU could stay for them.
- **Fitted inventory:** muni holds modules (Orin NX 2,703 and Nano 802 in CircuitHub stock today).

**Option later: muni's own module.** rose `electronics/brain` already has an RK3588S2 chip-down board (100 × 76, 8-layer HDI, module/carrier split).
- Re-pinned to SO-DIMM 260, it becomes muni's own mini module, with no Turing margin.
- Hard part: an HDI LPDDR layout, and nobody has built it. Not before v1.

**Recommendation:**
- One SO-DIMM hat, fitted, mini/pro/max as above.
- kore stays the only second PCB (ultra/halo, AGX Orin 32 or T4000).
- Retire the CM hat.

## 10. Simplified stack: nogn (Cam, 2026-12-16)
**Intent:** simplify. One compute board, **nogn**. It runs on its own and also stacks on nerv. Own the module eventually, but de-risk first.

**Two products, not four:**
- **nerv:** the body (STM32, CAN-FD, 48 V, brake, e-stop).
- **nogn:** the brain. This is the NX hat PCB renamed: SO-DIMM 260 carrier.
  - **Standalone:** its own power in. USB-C PD, 3S pack/charger, and a 9–58 V wide buck for a dock or VBAT. The NX hat already works without nerv for skul.
  - **Stacked:** DF40 hat link to nerv (Ethernet, USB, UART, SPI, sync, e-stop, ID). No nerv change.
  - **Tiers:** set by the fitted module. mini = RK1, pro = Orin Nano 8, max = Orin NX 16.
- **kore** shrinks to an optional "nogn ultra" (699-pin AGX Orin / T4000). It only gets built if rose needs it.

The earlier "nogn" (RK1 + RK1828 stuffing) folds in as a nogn mini option with an M.2 LLM card.

**Module roadmap: de-risk, then own:**
1. **v1, bought modules:** RK1, Orin Nano, Orin NX. Ships soonest; all three in stock (section 8).
2. **v2, muni module:** rose's RK3588S2 chip-down board (8L HDI, 100 × 76), re-laid as an **SO-DIMM 260 card in the RK1/Jetson pin map**.
   - It drops into the same nogn carrier. No carrier change, and it replaces the RK1 in nogn mini.
   - Bought Jetsons stay for pro/max: NVIDIA doesn't sell bare Orin silicon.
3. **Gate for v2:** the RK1 runs fully on nogn (pin check), and volume justifies an HDI LPDDR board. Guess: > 300/yr.

**REOPENED (Cam, 2026-12-17): kore is this thread's purpose now.** It's an in-house SoM to replace the RK1 in nogn: SO-DIMM 260, RK1/Jetson pin map. The nogn session has been asked for its current carrier pin usage.

~~ON HOLD (Cam, 2026-12-16): kore, the custom module.~~ v1 ships on bought modules only. The RK1 pin check still matters for nogn mini.

**Names (Cam, 2026-12-16):**
- **nogn** = the carrier: the NX hat PCB, standalone or stacked on nerv.
- **kore** = muni's own v2 RK3588S2 module (SO-DIMM 260, RK1/Jetson pin map).
- The Thor/AGX carrier loses the name. It's now just "nogn ultra (unbuilt)", built only if rose needs it.

**Rule that makes this work:** the SO-DIMM 260 pin map (RK1 = Jetson) is muni's module contract. Anything muni builds or buys must fit it.

## 11. RK1 on nogn: first-pass check (nx-hat session, 2026-12-16)
Full table: rose-nerv-review `electronics/nx-hat/RK1_CHECK.md` (uncommitted there). The RK1 pin table is only in Turing's RK1 datasheet V1.0, which isn't public (Discord/NDA), so most rows are unverified.

**Works on paper:**
- VDD_IN 5 V fixed (nogn's U5 covers it)
- POWER_EN pin 237, active high
- PCIe Gen3 x4 to NVMe (same TX/RX fix as Jetson)
- PHY on the module

**Risk:** the RK1 outputs native DP on DP1, where nogn assumes HDMI. Ship nogn mini without display until that's confirmed.

**Needs a DT overlay:** fan, I2S, I2C1 (PD), hat GPIOs.

**Unverified:** FORCE_REC to maskrom (pin 214), Ethernet pair order.

**Next: ON HOLD (Cam, 2026-12-16).** No contact with Turing for now. nogn mini stays unconfirmed, ships without display, and isn't listed as available.

### 11b. RK1 from the mainline kernel device tree (torvalds/linux `arch/arm64/boot/dts/rockchip/rk3588-turing-rk1.dtsi`, read 2026-12-16)
The datasheet is unreachable: both public mirrors 404 (garden.tplant.com.au, garden-d59.pages.dev). The device tree confirms:

- **Display = DisplayPort only.**
  - Comment in the DT: "On the RK1, USBDP0 drives the DisplayPort pins", with `dp-lane-mux = <0 1 2 3>` (all 4 lanes DP).
  - No `hdmi0` node is enabled.
  - **So nogn's HDMI path won't work with the RK1.** **DECIDED (Cam, 2026-12-16): no display on nogn mini.** The HDMI connector stays on the PCB, unused on mini (DNP option). Display is a pro/max feature.
- **Ethernet:** gmac1 RGMII to a PHY on the module (`ethernet-phy-id001c.c916` = Realtek RTL8211F class), gigabit. Good for the DF40 link.
- **PCIe:** `pcie3x4` (Gen3 x4) plus `pcie2x1l1` enabled.
- **USB:**
  - USB3 on usbdp_phy1 / usb_host1 only.
  - The USB0 bus is USB 2 only (u2phy0_otg = OTG/flash).
  - u2phy2 is a host.
- **Fan:** pwm-fan on `pwm0m2`, tach on GPIO0_A4 (falling edge).
- **I2C:** i2c0/i2c1 are PMIC regulators (internal); i2c6 = RTC (hym8563).
- **Console:** serial9 at 115200.

Still unknown without the datasheet: SO-DIMM pin numbers, FORCE_REC (pin 214), POWER_EN detail, sequencing.

## 12. kore chip survey: bare SoCs we can buy (2026-12-17)
kore = in-house SoM in the SO-DIMM 260 (RK1/Jetson) map, replacing the RK1 in nogn.

nogn needs from the module:
- PCIe x4 for NVMe, plus x1 for Wi-Fi
- 2 × 2-lane CSI
- GbE MDI (PHY on the module)
- DP/HDMI on DP1
- USB 2 × 2
- I2S, 2 × I2C, about 11 GPIOs
- runs on 5 V VDD_IN

Stock is from CircuitHub search_parts (Western distributors) unless LCSC is named. NVIDIA doesn't sell bare Jetson silicon.

| chip | CPU | NPU | PCIe | memory | stock / price | fit for kore |
|---|---|---|---|---|---|---|
| **Rockchip RK3588** (FCBGA1088, 23 × 23, 0.65 mm) | 4 × A76 + 4 × A55 [G] | 6 TOPS [S8] | **Gen3 x4** + Gen2 x1 [S, cnx] | LPDDR4X/5, up to 32 GB [G] | CircuitHub 0; **LCSC ~$66, 40 pcs (conflicting "not available" flag)**; RK3588J $81–84 | **best fit.** Drop-in RK1 replacement, same BSP as nogn mini. Supply runs through China. |
| Rockchip RK3588S2 (FCCSP1253, 17 × 17, 0.4 mm) | same | 6 TOPS | Gen2 x1 only (no Gen3) [S, cnx] | same | LCSC ~$61–64 (RK3588S) | rose brain board's chip. **Fails NVMe x4**, and 0.4 mm pitch forces HDI. |
| Rockchip RK3576 | 4 × A72 + 4 × A53 [G] | 6 TOPS [S, bliiot] | Gen2 x1 [G] | LPDDR4X/5, up to 16 GB [G] | **LCSC ~$23–25, 128 pcs** | cheap "kore lite". ~70 % of RK3588 performance at ~30 % of the price (claim). NVMe Gen2 x1 only. |
| Qualcomm QCS6490 (1287 BGA) | 1 × A78 2.7 GHz + 3 × A78 + 4 × A55 [G] | 12 TOPS Hexagon [G] | Gen3 x2 + x1 [G] | LPDDR4X/5 [G] | **920 in stock, MOQ 1** (4,000 on reel, MOQ 2k) | strong CPU + NPU and in stock. Needs Qualcomm's PMIC chipset and gated docs; BSP is Qualcomm Linux. Watch. |
| MediaTek Genio 1200 (MT8395) | 4 × A78 + 4 × A55 [G] | ~4.8 TOPS (sources conflict) | Gen3 [G] | LPDDR4X/5 [G] | **646 in stock** (106 industrial) | similar class to RK3588, Western stock. MT6365 PMIC; docs via MediaTek. Alternative. |
| NXP i.MX 95 (FCPBGA716) | 6 × A55 + M7 + M33 [G] | 2 TOPS eIQ Neutron | Gen3 x1 × 2 [G] | LPDDR5 [G] | **1,386 + 588 + 560 + 510 in stock** | best supply and docs, safety-oriented. **CPU too weak** (A55 only) for policies. |
| Renesas RZ/V2H (1368 BGA) | 4 × A55 + 2 × R8 + M33 | 80 TOPS sparse DRP-AI3 [S, cnx] | Gen3 [G] | LPDDR4X [G] | 60 + 48 in stock; $108.69 single (2024) [S] | big vision NPU and realtime cores, weak CPU. Niche. |
| TI AM69A (1414 FCBGA) | 8 × A72 [G] | 32 TOPS [S, TI desc] | Gen3 [G] | LPDDR4 [G] | **0 in stock** | good robot SoC, no stock. Out. |
| Rockchip RK3668 / RK3688 | A725/A730 class | 16–44 TOPS | Gen3/4 [G] | LPDDR5 | ES Q1 2027 [S11] | future kore v2; not buyable now. |

**Recommendation:**
- **kore v1 = RK3588**, full chip, not S2.
  - Drop-in for the RK1 (Turing uses the same chip), so one BSP with nogn mini.
  - PCIe Gen3 x4 for NVMe.
  - 0.65 mm pitch: maybe no HDI needed [G]. Check the stackup against the Rock 5B/RK1 class.
  - Western stock is 0. Buy from LCSC or a Rockchip agent; confirm lead time.
- **Hedges:**
  - QCS6490 (in stock, A78 + 12 TOPS) and Genio 1200 (in stock) if Rockchip supply or politics bite.
  - RK3576 for a cheap kore-lite.
- **Watch:** RK3668 (ES Q1 2027) for kore v2.
- **Reuse from the rose brain board:** its power tree (RK806 + RK860 ×3), eMMC and approach. The SoC footprint changes (FCCSP1253 → FCBGA1088). Its DRAM grows from 2 GB to 8–16 GB.

## 13. In stock + a stronger NPU, or make our own (Cam, 2026-12-17)
Cam's bar: the chip must be **in stock**, with a **stronger NPU** than the RK3588's 6 TOPS.

CircuitHub search_parts, 2026-12-17:

| part | role | stock | NPU | notes |
|---|---|---:|---|---|
| **QCS8550** (QCS-8550N-0-PSP1890+HS-MT-02-0-AC) | SoC | **500, MOQ 1** | **48 dense INT8 TOPS** [S, Qualcomm] | Kryo 8-core up to 3.2 GHz, LPDDR5X 4 × 16-bit up to 16 GB [S]. Non-PoP package, so external DRAM. Radxa's coin-sized rcore Q8550 shows it fits a small module [S, linuxgizmos]. |
| **QCS9075** / IQ-9075 (FCBGA1723) | SoC | **219, MOQ 1** | **100 dense TOPS** (4-PMIC SKU) [S, Qualcomm] | 8 × Kryo ≤ 2.36 GHz, 36 GB LPDDR5 ECC on the EVK [S]. Large package, 4 PMICs: too big for 69.6 × 45 [G]. |
| PM8550 / PMM8650 | the PMICs those SoCs need | **0** | — | Qualcomm sells the chipset (SoC + PMICs + docs) to approved customers. **Chip-down Qualcomm is gated** by PMIC supply and docs, not by SoC stock. |
| Lantronix Open-Q 8550 SOM (QC8550-1AP-EO) | QCS8550 module | 850 | 48 TOPS | a bought SoM, not in-house. Stopgap or reference. |
| Hailo-10H, DEEPX DX-M1, RK1828 | discrete NPUs | not sold bare (M.2 cards only: Hailo-10H 0 at CircuitHub; DX-M1 ~$159–190 cards; RK1828 cards ~$238–249) [S, search] | 20–40 TOPS | can't go chip-down on the module. Possible as an M.2 card on nogn. |
| AMD Versal AI Edge (XCVE2302) | FPGA "own NPU" | 0 | — | out of stock, and a big toolchain lift. |

**Make our own NPU:** custom silicon is out of reach for muni: years and $10M+ [G]. An FPGA NPU is out of stock and heavy. So "make our own" means **our own module around a bought SoC**, not our own NPU.

**Paths:**
1. **kore = QCS8550 chip-down (recommended if Qualcomm will sell us the chipset).**
   - 48 dense TOPS, 8× the RK3588.
   - The SoC is in stock. The PMICs and docs need Qualcomm IoT chipset access via a distributor (Arrow/Avnet), which is vendor contact and Cam's call.
   - BSP: Qualcomm Linux, upstream support improving [G].
2. **kore = RK3588 chip-down + an NPU M.2 card on nogn.**
   - Everything is buyable (LCSC + cards). Total ~6 + 20–40 TOPS.
   - Costs the second M.2 slot (or the NVMe slot), and the accelerator isn't on the module.
3. **Stopgap:** a bought QCS8550 SoM (Lantronix, 850 in stock) on an adapter, while path 1 is pursued.

**Not chosen:** QCS9075, 100 TOPS. It's the strongest in stock, but its package, 4 PMICs and 36 GB of DRAM suit an AGX-size "ultra" board, not a 69.6 × 45 SO-DIMM [G].

**DECIDED (Cam, 2026-12-17): pursue the QCS8550 for kore.** Spec: rose `claude/hat-skunkworks` `electronics/kore/SPEC.md`. Includes a chipset-access request draft for Cam to send (not sent).

**DECIDED (Cam, 2026-12-17): kore v0 = RK3588 (a dry run), kore v1 = RK3668 (ES Q1 2027).** Both fit nogn natively (HDMI, RGMII, 2 × USB2 host, PCIe x4). QCS8550 (closed) and TI (expensive) are parked. See kore/SPEC.md sections 7–12.

## Open / unverified
- Thor module pinout, VDD_IN range and connector part number sit behind the NVIDIA developer login; none of it was read.
- The DF40 per-pin rating (nerv OPEN.md) is unverified.
- T4000 real VLA/LLM rates on our stack: no bench.
- The RK1828 numbers are vendor figures only.
- Qualcomm prices.

## Sources
- S1 CNX Software, NVIDIA Jetson price rise, 2026-07-22: https://www.cnx-software.com/2026/07/22/nvidia-increases-the-price-of-jetson-modules-and-devkits-by-up-to-101/
- S2 NVIDIA blog, T4000 + JetPack 7.1: https://developer.nvidia.com/blog/accelerate-ai-inference-for-edge-and-robotics-with-nvidia-jetson-t4000-and-nvidia-jetpack-7-1
- S3 Arrow T4000 listing: https://www.arrow.com/en/products/900-13834-0000-000/nvidia
- S4 CNX Software, AGX Thor / T5000: https://www.cnx-software.com/2025/08/19/3499-nvidia-jetson-agx-thor-developer-kit-2070-tops-jetson-t5000-som-for-robotics-and-edge-ai/
- S5 VideoCardz, AGX Thor kit $5,499: https://videocardz.com/newz/nvidia-raises-jetson-prices-by-up-to-101-agx-thor-now-costs-5499
- S6 Qualcomm IQ-9075: https://www.qualcomm.com/products/internet-of-things/robotics-processors/iq9-series/iq-9075
- S7 Qualcomm IQ10: https://www.qualcomm.com/internet-of-things/products/iq10-series
- S8 Geniatech RK3588 vs Orin Nano: https://www.geniatech.com/rk3588-vs-jetson-orin-nano/
- S9 Turing RK1 price: https://turingpi.com/?p=721866 and https://www.jeffgeerling.com/blog/2024/turing-rk1-2x-faster-18x-pricier-pi-5/
- S10 CNX Software, RK1820/RK1828 modules: https://www.cnx-software.com/2025/12/30/rockchip-rk1820-rk1828-so-dimm-and-m-2-llm-vlm-ai-accelerator-modules-devkits-and-benchmarks/ and https://linuxgizmos.com/forlinx-20-tops-m-2-ai-accelerator-supports-pcie-cascading-for-local-llm-inference/
- S11 CNX Software, RK3668: https://www.cnx-software.com/2026/11/17/rockchip-rk3668-switches-to-cortex-a725-and-cortex-a520-cores-engineering-samples-planned-for-q1-2027/
- S12 CNX Software, AMD Ryzen AI Halo devkit: https://www.cnx-software.com/2026/06/16/4000-amd-ryzen-ai-halo-developer-platform-features-126-tops-ryzen-ai-max-395-processor/
- S13 Sapphire EDGE+ APEX X100 COM-HPC: https://www.sapphiretech.com/en/commercial/edge-plus-apex-x100_som-module
- S14 The Robot Report, Panther Lake for robotics: https://www.therobotreport.com/intel-expands-panther-lake-processor-edge-applications-to-robotics/
- S15 Hailo-10H: https://botmonster.com/hardware/hailo-10-ai-accelerator-edge-inference-review/ and https://computingforgeeks.com/?p=173764
- S16 Axelera Metis M.2 Max: https://www.cnx-software.com/2025/09/09/axelera-metis-m-2-max-edge-ai-module-doubles-llm-and-vlm-processing-speed/
- Internal sources: nerv v0.3 `electronics/limb-controller/v03/{OPEN,STATUS}.md` and `nerv.loon` J20; nx-hat `DESIGN.md` (rose `claude/nerv-review`); notes `brain-family.md`, `battery-line.md`, `skul-desk.md`.
