# kywy fab package: prototype 0

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../electronics/BEFORE_FIRST_SESSION.md).

**kywy is parked. don't print or make any of these parts yet: the exported shapes haven't been checked against the design.**

**`egg_cap` and `egg_belly`: wrong geometry in export, do not make.** Their STLs were removed. Don't export or make them for now.

Everything that bolts to an LX-225 uses placeholder hole patterns. Nothing has been ordered or printed.

Regenerate from `kywy/` with native Loon and vcad (no Python):
`for p in hip_frame u_bracket link_thigh link_shin foot head_front head_back bill eye; do vcad export loon/fab-$p.loon fab/stl/$p.stl; done`
Sources: `loon/fab.loon` (parametric parts) and one entry per part `loon/fab-*.loon`. `vcad eval-json loon/fab-<part>.loon` reports bounds, volume and triangle count.

## Parts (`stl/`, `parts.csv`, plate: `../renders/kywy-fab-plate.png`)

`parts.csv` lists all 11 parts. `stl/` holds nine, without `egg_cap` and `egg_belly`. The nine are exported from `loon/fab.loon`, pass `tools/stlcheck.rs` and fit a 250 mm bed. The plate render shows the older parts. Solid mass of all 11 is about 567 g. Slicer infill will cut the thick parts.

| part | qty | material | notes |
|---|---:|---|---|
| egg_cap | 1 | ASA, warm paper | **wrong geometry in export, do not make.** 2.5 mm wall. 4 magnet posts at the seam (6 × 3 mm N52). Lifts off by hand for battery access. |
| egg_belly | 1 | ASA, warm black | **wrong geometry in export, do not make.** Alignment lip, 4 magnet posts, 2 leg openings, USB-C slot with 3 vents each side at the back (`../renders/kywy-belly-back.png`). |
| hip_frame | 1 | PETG | The chassis: hip yaw servo pockets, M3 bosses to the belly. The pack and nerv sit on it. |
| u_bracket | 7 | PETG | Generic servo U: hip roll/pitch, ankle, neck. **Horn hole size provisional.** |
| link_thigh / link_shin | 2 + 2 | PETG | Servo cradle + spar + horn plate. **Horn hole size provisional.** |
| foot | 2 | TPU 95A, paper | Four toes, flat sole, horn post. **Horn hole size provisional.** |
| head_front / head_back | 1 + 1 | ASA, paper | 2 mm shell, eye sockets, bill socket, yaw opening. |
| bill | 1 | translucent PETG or clear SLA | Solid light pipe with a 5 mm LED pocket at the root. |
| eye | 2 | warm black | Press fit. |

The horn holes follow the drawing (8 on a 14 mm circle), but their 2.2 mm diameter is a guess: `HORN_HOLE` in `loon/params.loon`. The case and ear holes are still placeholders.

How the shells and links join:

- The magnet pads sit against the wall (their y follows it) and overlap it by 1 mm.
- The belly lip has a root fused into the wall below the seam, 0.2 mm clearance to the cap, and notches where the cap's pads come down.
- The links' lightening pocket is open on the side away from the horn plate.

**Check every export with `tools/stlcheck.rs`.** `vcad eval-json` reports a part as ok even when its mesh has open edges, loose bodies, or came out empty:
`rustc --edition 2021 -O ../tools/stlcheck.rs -o /tmp/stlcheck && /tmp/stlcheck stl/*.stl`

Still wrong, not fixed:

- **Link horn plates, screw access:** the holes go through the plate, but three of the eight (the top ones) run into the spar behind it, so no screw or driver gets in from that side. Fix it when the horn screw is known.
- **Horn screw size:** unknown. Get it from Hiwonder or a real servo, set `HORN_HOLE`, then re-export the four parts.
- **The internals don't fit the egg,** and the cap has no opening for the head. See "Packing" at the end of `../README.md`.

An LX-225 dimension drawing is on [openelab.io](https://openelab.io/fr/products/lx-225-bus-servo) (a reseller). It gives a 40 × 20 × 40 mm case, 51 mm over the shafts, and horns with 8 holes on a 14 mm circle. It doesn't give the horn screw size, so `HORN_HOLE` is provisional.

### USB-C: panel-mount extension (nothing bought)

What the port has to carry: USB-C power at up to 20 V, 3 A (both CC wires passed through), and USB 2.0 data for flashing and recovery. SuperSpeed isn't needed: nogn's USB-C is a USB 2.0 connector. **Charging won't work from any cable until kywy has a 2S charger.**

| part | drawing | fit |
|---|---|---|
| [SparkFun CAB-15455](https://www.sparkfun.com/panel-mount-usb-c-extension-cable-6.html), $14.20 | [full](https://cdn.sparkfun.com/assets/8/0/8/7/4/ACCA-2517_Model.pdf): 26.4 × 8 mm flange, two M3 at 18 mm, 32 mm deep, 145 mm long | **Best match.** Clears the belly, frame and legs behind the slot. No current rating given; power runs on one 24 AWG wire. |
| [Adafruit 6069](https://www.adafruit.com/product/6069) | [partial](https://cdn-shop.adafruit.com/product-files/6069/P6069+PCM-0726_TYPE_C___________F-M_L300MM.pdf): body size not dimensioned; 12–18 mm round hole, 300 mm long | Sealed, but needs a round hole in place of the slot. No current rating given. |
| [DataPro 1678](https://www.datapro.net/products/1678.html) | needs a customer login | Rated 100 W and 10 Gbps. Panel up to 2.5 mm. Fit not checked. |

To use the SparkFun part:
- Add a flat vertical pad inside the wall, which slopes about 40° here, with two M3 holes at y = ±9 mm.
- Move the vents nearest the slot (y = ±11), because the screws land on them.
- Keep the 14 × 8 mm slot; the plug's overmould passes through it.
- Reserve 42 × 26.4 × 8 mm behind the wall, not 20 × 18 × 10 (done in `loon/internals.loon`).
- Test USB 2.0 with the plug both ways up. The drawing wires only the A-side data pins.

The slot height (`USB_Z`, z = -45) stays provisional.

## Sizing (`../tools/sizing.rs`): LX-225 is adequate

Run `rustc ../tools/sizing.rs -o /tmp/kywy-sizing && /tmp/kywy-sizing`. Mass is about 1.92 kg (E), with brackets, links and hip frame at their solid CAD mass (198 g). The binding case is the knee in a 60 mm crouch, for the probe: 0.38 N·m static, 0.75 N·m with ×2 dynamics. That's **32 % of the LX-225's 2.39 N·m peak at 7.2 V** and 95 % of an *assumed* 0.80 N·m continuous rating. Cam accepted that margin (2026-12-22). The hip roll during weight shift is next, at 31 % of peak.

The verdict depends on Hiwonder's real continuous torque and on a bench check, because the reseller figure doesn't say whether it is stall torque.

## BOM (`bom.csv`)

| | q1 | q100 |
|---|---:|---:|
| total | **~$719** | **~$498** |
| of which: 13× LX-225 | $390 | $273 |
| of which: CM5 2GB/16GB | $92.50 | $92.50 |

Prices: the LX-225 figures are reseller prices (Hiwonder's own page wasn't readable). The CM5 price is from Raspberry Pi's product brief. The P50B price is retail. nerv, the pack electronics, print time and the small parts are estimates.

**Price implication (Cam's call):** the q100 BOM of about $500 rules out the $200–400 gateway brief and microduck's $399. The servos alone are 55 % of it. The levers:
- a cheaper bus servo (Feetech STS3215-class; price unchecked)
- 4 DoF per leg, which drops hip yaw (11 servos)
- a CM5 Lite / 1 GB, only if ipse's RSS measures small
- or price kywy as the ipse developer bot (~$599–699)

No price is proposed to the shop.

## What blocks a first build

1. **The LX-225 drawing.** Horn screw size, horn spline and mounting ear pattern. The horn hole size and the ear holes are guesses (`loon/params.loon` `HORN_HOLE`, `loon/fab.loon` `hip-frame`). Fix it from Hiwonder's drawing, or measure one servo with calipers.
2. **Electronics for prototype 0.** nerv LV doesn't exist yet: the v0.3 placement and the ≤ 110 mm target are in the nerv session. Bench stand-in, no new hardware design:
   - a Pi 5 or CM5 IO board, tethered
   - Hiwonder's bus debug board or any half-duplex USB-TTL adapter on the LX bus
   - a 2S pack through a fuse
3. **Head internals.** Head pitch and yaw servos (2 × 40 × 20 × 51 mm) inside a 42 × 36 × 35 mm-radius head isn't packed or checked. The neck pivot also has to drop about 8 mm (README "Battery").
4. **Light pipe.** A printed bill will glow unevenly. Print a test in translucent PETG and in clear SLA before committing.
5. **ipse body.** `KywyBody`, `SimKywyBody`, a vcad/loon export for phyz, and a first trained stand/walk. Nothing exists yet.
6. **Servo voltage.** The LX-225's 6–8.4 V rating is a snippet from Hiwonder's page, unconfirmed. The pack runs 7.0–8.4 V.

## Must not claim

Nothing about kywy is built, measured or tested. Don't claim:
- walking (it's planned, from a trained policy)
- runtime (not computed)
- any spec as measured
- the LX-225 figures as Hiwonder's own
- ship dates, a price, or safety or child-safety ratings
- the deferred features (plant probe, phone tapper, sniff)
