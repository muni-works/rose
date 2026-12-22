# kywy fab package: prototype 0

**Status: not ready to print anything that touches a servo.** The shells, head, bill, eyes and feet can be printed as look-and-feel parts now. Everything that bolts to an LX-225 uses placeholder hole patterns. Nothing has been ordered or printed.

Regenerate from `kywy/` with native Loon and vcad (no Python):
`for p in egg_cap egg_belly hip_frame u_bracket link_thigh link_shin foot head_front head_back bill eye; do vcad export loon/fab-$p.loon fab/stl/$p.stl; done`
Sources: `loon/fab.loon` (parametric parts) and one entry per part `loon/fab-*.loon`. `vcad eval-json loon/fab-<part>.loon` reports bounds, volume and triangle count.

## Parts (`stl/`, `parts.csv`, plate: `../renders/kywy-fab-plate.png`)

The committed 11-part set (`stl/`, `parts.csv`) is exported from `loon/fab.loon`, passes `tools/stlcheck.rs` and fits a 250 mm bed. The plate render shows the older parts. Solid mass is about 569 g. Slicer infill will cut the thick parts.

| part | qty | material | notes |
|---|---:|---|---|
| egg_cap | 1 | ASA, warm paper | 2.5 mm wall. 4 magnet posts at the seam (6 × 3 mm N52). Lifts off by hand for battery access. |
| egg_belly | 1 | ASA, warm black | Alignment lip, 4 magnet posts, 2 leg openings, USB-C slot with 3 vents each side at the back (`../renders/kywy-belly-back.png`). |
| hip_frame | 1 | PETG | The chassis: hip yaw servo pockets, M3 bosses to the belly. The pack and nerv sit on it. |
| u_bracket | 7 | PETG | Generic servo U: hip roll/pitch, ankle, neck. **Placeholder horn pattern.** |
| link_thigh / link_shin | 2 + 2 | PETG | Servo cradle + spar + horn plate. **Placeholder.** |
| foot | 2 | TPU 95A, paper | Four toes, flat sole, horn post. **Placeholder horn holes.** |
| head_front / head_back | 1 + 1 | ASA, paper | 2 mm shell, eye sockets, bill socket, yaw opening. |
| bill | 1 | translucent PETG or clear SLA | Solid light pipe with a 5 mm LED pocket at the root. |
| eye | 2 | warm black | Press fit. |

**Don't print `hip_frame`, `u_bracket`, `link_thigh` or `link_shin`.** Their LX-225 hole patterns are placeholders. The `print` column in `parts.csv` says which parts are usable as look-and-feel prints.

How the shells and links join:

- The magnet pads sit against the wall (their y follows it) and overlap it by 1 mm.
- The belly lip has a root fused into the wall below the seam, 0.2 mm clearance to the cap, and notches where the cap's pads come down.
- The links' lightening pocket is open on the side away from the horn plate.

**Check every export with `tools/stlcheck.rs`.** `vcad eval-json` reports a part as ok even when its mesh has open edges, loose bodies, or came out empty:
`rustc --edition 2021 -O ../tools/stlcheck.rs -o /tmp/stlcheck && /tmp/stlcheck stl/*.stl`

Still wrong, not fixed:

- **Link horn plates:** the horn holes cut the spar and never reach the plate, so the plate has no holes. Waiting for the LX-225 drawing.
- **nerv sits inside the hip frame:** the carrier envelope in `tools/packing.rs` (z -25 to -17) overlaps the hip frame plate (z -24 to -20). The packing check doesn't model the hip frame.

**USB-C height is provisional** (`USB_Z` in `loon/fab.loon`, z = -45). The 14 × 8 mm slot passes the largest overmould the USB-C spec allows (12.35 × 6.5 mm). It can't line up with a connector on the carrier: the carrier can't go below z = -25 over the hip servos, and at that height the back wall belongs to the cap. So `tools/packing.rs` reserves 20 × 18 × 10 mm behind the slot for a receptacle on its own small board, wired to the carrier. No such board exists yet.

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

1. **The LX-225 drawing.** Case, horn spline and hole pattern, and mounting ear pattern. Every bracket, link, foot and the hip frame use placeholders (`loon/fab.loon` `SERVO_*`, `HORN_*`). Fix it from Hiwonder's drawing, or measure one servo with calipers.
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
