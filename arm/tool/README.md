# nub (tool changer) + gryp + gryp mini — design for review

Status: design only. Nothing built, bought, quoted or cut. "nub" is the working name.
`gen_nub.py` writes loon in gen_gripper.py's dialect; **it has not been evaluated**
(no `loon2vcad`/`vcad-render` on this machine). Run it through loon2vcad before trusting the geometry.
Numbers: `python3 numbers.py > numbers.txt`. Every cost is an estimate unless labelled.

D27 source: no decision doc for D27 was found in `muni-master-plan` or `rose`.
The only source is one line in the side-session notes (`nerv-ecosystem.md`): "two datum pins,
quarter-turn ring, 48 V + CAN-FD contacts, mate-last enable". Everything else here is my design.

## 1. nub

**One tool-side interface for the whole line, two arm-side adapters.**
- Tool side (Ø52): identical on mini, lymb and pro. Any tool fits any arm, there's one tool ecosystem,
  and gryp mini works on a lymb.
- Arm side: lymb and pro use J7 = RS00 (6× M3 on Ø27). The mini uses J7 = EduLite 05
  (6× M4 ▼3 on Ø24, Ø17.7 pilot, 3× Ø4 pins). That's two adapter bores, one part outline.
  `gen_nub.py --arm rs00|el05`.
- Ø52 is oversize for the mini's Ø46 motor. It costs ~10 g there and buys interchangeability.

| item | design |
|---|---|
| published flange | the tool half's outer face. The arm half counts in arm mass, the tool half against payload |
| datum | 2× Ø4 h6 pins on Ø38 in the arm half: round at 90°, diamond at 270°. They locate and clock. The axial datum is the flat face-to-face contact |
| clamp | bayonet ring on the arm half with 3 lugs (30° wide), turned 45° to lock. Lugs on 3° ramps pull the tool 1.5 mm axially. Wave spring preload, ball detent at locked |
| contacts | 7-pos spring pogo block (2.54 pitch) in the arm half; gold pads on a small PCB in the tool half: 48 V ×2, GND ×2, CANH, CANL, EN |
| mate-last | EN's plunger sits 1.0 mm lower, so it touches only in the last 0.5 mm of the ramp, i.e. once seated and locked. It also breaks first on unlock |
| switching | tool 48 V is dead until EN closes. A 60 V eFuse/load switch on the arm-half PCB (TPS2660 class) has EN on that pin. The tool straps EN to GND. Inrush is limited on the arm side, so hot-plug never arcs the pogo pins |
| CAN | CAN 2.0 at 1 Mbit today: the EL05 is CAN 2.0 (manual). Contacts and stubs stay CAN-FD-clean (short stub, 120 Ω only at the bus end on nerv) |
| harness | RS00 and EduLite are not hollow. The J7 harness keeps rose_fork's 3/4-turn coil round the J7 cartridge, then enters the adapter through a 10 mm radial notch at 180° (the ring has a matching window) and lands on the arm-half PCB with a clamp. Roll stays ±180° |
| feed | bus B (XT30 2+2, nerv) daisy-chains J5, J6, J7, then the nub. No spare conductor goes back to nerv, so EN switches locally. Tool ID is by CAN ID (gryp = a fixed motor ID), not a pin |

Mass (est): arm half 49 g (replaces the ~24 g bare disc: +25 g on the arm); tool half 18 g.
Same on every arm. Cost (est): arm half $84 / $33 at q1 / q10; tool half $28 / $10.
The spec assumed a $15–25 turned cap. At q10 this adds ~$8–18 per arm, about 0.3–0.6 points
of margin on a $2,999 lymb.

## 2. gryp (lymb, pro): v2 made buildable

The drive is v2's unresolved item. The 4040 router (3.175 mm end mill) can't cut module-1 teeth,
so the gear set has to be bought. The EduLite output is a flange, not a shaft: a Ø16 or Ø20 pinion
sits inside its Ø24 bolt circle, so it needs a hub.

- **Drive:** stock steel m1 20T hubbed pinion (r 10) on a Ø8 shaft, pressed into a turned 6061 hub
  disc (Ø32×6). The hub disc bolts to the EduLite output (6× M4, pilot on Ø17.7, torque through the 3× Ø4 pins).
  The shaft's far end runs in a 688ZZ in plate_l. r goes 8 → 10 so the bolt heads clear.
- **Racks:** stock m1 POM racks, 10×10, cut to 68. Quiet, light, the wear item. They replace v2's sheet racks, which had no cut teeth.
- **Guide (new):** v2's fingers had no linear guide. Added: one MGN7 rail (110) under the palm, one MGN7H carriage per finger.
- **Mount:** plate_top loses its Ø61 lobe and 6× M3 and becomes the nub tool plate's carrier.
- Mass **541 g** + 18 g tool half = **559 g** (v2 was 485 g, which had no guide and no hub).
- Grip, from the sheet's **stall** ratings (a gripper holds at stall) and η 0.8:
  continuous 1.1 N·m → 44 N per finger (holds 2.2 kg, μ 0.5, SF 2); 1.8 N·m for 175 s → 72 N; 6 N·m peak → 240 N for ~1 s.
  v2's "112 N rated" used the rotating rating (1.8 at 100 rpm), which doesn't apply to holding.
- Stroke: 50 mm per side, 0–100 mm opening (v2 geometry). No-load jaw speed 450 mm/s: cap it in firmware.
- Cost: $212 / $147 at q1 / q10 including the tool half. The spec had 200 / 140.

## 3. gryp mini: first sizing (rough)

**The ~150 g target isn't reachable with an EduLite:** the motor alone is 242 g (sheet).
- EduLite-driven, 2 mm 5052, m1 16T (r 8), POM racks 8×8×48, MGN7 rail 80: **372 g + 18 g = 390 g**.
- Grip: 55 N per finger continuous, 300 N peak. Stroke 30 mm per side (0–60 mm).
- Cost: $174 / $123 at q1 / q10.
- To get near 150 g you'd drop the RobStride for a hobby-class servo (~55 g) plus a small CAN/48 V
  bridge in the tool. That breaks "all RobStride, all CAN" and is Cam's call.

## 4. Is Cam's EduLite 05 the EL05?

From the documents, yes: the product called EduLite 05 is the EL05.
- RobStride's EL-series sheet titles the page "EDULITE 05".
- RobStride's manual in the `EL05` folder has "EDULITE 05" on the cover and "EL05 instruction manual" inside.
- Mass (242 g), ratio (9:1), torque (1.8 / 6 N·m), no-load speed (430 rpm) and size (Ø46×44) match across both.
- The label in the sheet's photo shows an S/N starting `EL05P`.

What the documents can't settle is whether Cam's unit is that product. Check its label: an S/N
starting `EL05` and a Ø46×44 body at ~242 g.

## 5. Payload left (published, continuous, straight out, at the flange)

| arm | published | with gryp (559 g) | with gryp mini (390 g) |
|---|---:|---:|---:|
| mini | 0.60 kg | 0.04 (don't pair these) | **0.21** |
| lymb | 1.00 kg | **0.44** | 0.61 |
| pro | 3.00 kg | **2.44** | 2.61 |

The brief's "mini ~0.45 / lymb ~0.5 / pro ~2.5" assumed 150 g and 485 g grippers. Correct the brief.
The nub arm half adds ~25 g to every arm beyond the disc: re-run each arm's payload model with it (not done here).

## 6. Cost and what blocks a first build

| | q1 | q10 |
|---|---:|---:|
| nub arm half (per arm) | $84 | $33 |
| nub tool half (per tool) | $28 | $10 |
| gryp incl. tool half | $212 | $147 |
| gryp mini incl. tool half | $174 | $123 |

Blockers:
1. Parts aren't chosen by part number or bought: m1 pinions (20T and 16T, hubbed), POM racks, MGN7 rails, pogo block, eFuse. Cam's go.
2. The nub arm-half PCB (eFuse + pogo landing) isn't designed: schematic intent only.
3. Turned parts (adapter, ring, tool plate, hub disc) need a lathe or an outside shop. The 4040 can't turn them.
   A v0 can be a printed ring on a routed adapter.
4. `gen_nub.py` isn't evaluated, and gryp's v2 loon in muni-master-plan isn't updated with the new drive (left untouched there).
5. Bench the EduLite in hand: label, stall hold heating on gryp's small plate (the sheet's 1.1 N·m assumes a 150×150 plate).
6. The EL05's 3× Ø4 output pin PCD isn't dimensioned on the drawing: measure it.

## Decisions that are Cam's
- One tool interface across the line (recommended) or a sized pair.
- Accept nub cost of ~$33 per arm at q10 (vs $15–25), or ship v0 arms with a plain cap and the nub later.
- gryp mini: an EduLite at ~390 g (0.21 kg left on the mini), or a non-RobStride drive to chase 150 g.
- gryp at 559 g and the brief's payload-left numbers corrected.
- EN as a pogo pin with a local eFuse (recommended), or no switching (cheaper, hot-plug arcs).
- A tool-ID pin, or CAN ID only (recommended).
- The real name for "nub".
