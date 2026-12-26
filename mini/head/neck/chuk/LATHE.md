# Chuk, arm half: version for a lathe

**The mini doesn't use the RS00 half.** It stays here as it is.

**Do not make.** Not seen by any shop, no real part measured. `arm-rs00-lathe` and `arm-el05-lathe`, 7075, 78.5 and 77.8 g. Same outside, same fit, same contacts as the older ones. **Pockets for insulated pin holders at 90, 150 and 210:** `PINS.md`.

**Replaced, don't make: `arm-rs00` and `arm-el05`.** They were never on main. They are on the branch `claude/skul-cooling`, in `head/neck/chuk/`.

**What was in the way:** the corners of the pockets under the claws. They are sharp in the older drawing, and no cutter gets into them from the open side.

**2026-12-26, EL05 and chest half: true circles.** The round outlines were drawn in one-degree steps, now they are arcs, so both export as an exact STEP. Fits as before: round faces move by 0.0012 at most, heights and stop walls not at all. The ends of the two slots moved by 0.02 and now stop 0.01 short of the stop walls. That is below the rest face, nothing touches there. Each half is drawn as one body at full height, so the claw ring is 31.00 outside like the rest, it was 30.99. The neck cover's ledge at r 31.3 keeps 0.30. The RS00 half keeps its steps.

**What changed, all of it hidden once a motor is on:**
- **Two slots from the motor side,** 0.6 deeper outward than the pocket, 11 degrees long, at the two stop walls (199 and 319 degrees). An end mill 2 across clears the corner through them, so the lug still meets a flat wall. Their upper end is part of the seat for the spring.
- **No relief under the claws any more.** It only made room for the spring's two dimples. Six holes, 2.0 across, from the motor side take the dimples, 0.6 into the claw. A dimple has 0.4 of room each way.

**How it can be made:** lathe with driven tools and a second spindle, from round bar.
1. Claw side: outside, rest face, middle bore, inside of the claw ring. Then the three gaps, the pockets with a T-slot cutter (12 across, neck 4 at most), contact holes, latch hole, screw heads, and the button hole from the side.
2. Motor side: face, wire channels, the two slots, the six dimple holes, the stop screw's hole.

**For the drawing that goes to a shop:**
- Rest face to the claw's underside **3.60 + 0.05 / - 0.10**, also at the upper end of the two slots. Those are cut from the other side, so this is the hard size. What it does to the spring: next section.
- Floor under the claws level with the rest face or up to 0.1 lower, never higher.
- Bottom corner of the middle bore: 0.1 at most, or a small groove. The tool's spigot has a sharp edge.
- Inside corners of the wire channels and gaps: radius 1.5 is fine.

## The one on the chest, under the neck

`arm-chest-lathe`, written by `chest.mjs` from the EL05 one, 76.0 g. Everything the head touches is the same.
- **Pockets for the pin holders** at 90, 150, 270 and 330: `PINS.md`.
- **No raised pad:** it stands on its whole face, 62 across. The chest plate has to be flat there, without a recess. Don't mix: a flat one over a recess has nothing under its screws.
- **No pin holes.** Those are for a motor's disc, here friction holds.
- Six M4 on a 24 circle, their heads 2.8 over the chest plate. Pick the length from that.
- By hand: 100 N sideways on the crown gives 17.8 Nm at the plate, 123 N on the worst screw. Tightened to 2 Nm each holds about 2,500 N.
- Exported file: closed, matches the drawing (0.000). The head's plate turns in and its contacts meet exactly as with the EL05 one.

## The 3.60 and the spring's force

By hand, same sum as in `shared/hand/chuk-spring-load.mjs`, nothing tested. Each leaf is picked by measuring its claw. Lug, sheet, leaf height and measuring error all at their worst at once.

| Size | Force of one leaf | Stress at most | Three leaves, tool tips at |
|---|---|---|---|
| 3.50 | 51 to 106 N | 1,202 MPa | 3.5 Nm or more |
| 3.55 | 40 to 95 N | 1,202 | 2.8 |
| 3.60 | 36 to 85 N | 1,202 | 2.5 |
| 3.65 | 32 to 81 N | 1,142 | 2.2 |
| 3.70 | 21 to 76 N | 1,082 | 1.5 |

- The head needs 1.3 Nm, moving and leaning 20 degrees. Worst case over all sizes from 3.50 to 3.65, with the leaf on the edge between the two heights: 2.05.
- **Smaller is harmless down to 3.50:** more force, same highest stress, and the thickest lug still has 0.12 of room. Turning the tool in gets a little harder.
- **Bigger is not:** at 3.70 hardly anything is left for the head.
- **Measure each claw at both ends.** The smaller number picks the leaf. More than 0.05 between the two ends: the leaf rocks, send it back. That limit is an assumption.

**Checked on the exported files**

| | Result |
|---|---|
| Against the drawing | closed, deepest difference 0.023 (RS00), 0.012 (EL05), 0.000 (chest) |
| Against the older files | differ only at the slots, the dimple holes and the filled relief |
| Arm tool's plate turned in (`lathe-turn.rs`) | touches nowhere from 48 degrees to the lock, room over the lugs 1.03, the same as before |
| Past the lock | stops after 1 degree on the whole flat wall, the same as before |
| Contacts (`shared/hand/chuk-mate.rs`, pads from `lathe-pads.mjs`), both files, also with 0.4 of side play and 1.5 degrees of twist | goes in one way only, ground first, enable last, no wrong pairs, step for step the same as the older RS00 |

**Strength against the older part** (`lathe-push.rs`, RS00 and EL05 with the same results, blocks of 0.5, average over the worst 5 mm3). The loads are only for comparing:

| Load | Older | Lathe |
|---|---|---|
| claw at 220 lifted with 500 N | 83 MPa | 78 |
| claw at 340 lifted with 500 N | 93 | 86 |
| stop wall at 199, 1,000 N | 97 | 99 |
| stop wall at 319, 1,000 N | 103 | 104 |

**Whole EL05 half with the arm's loads** (`lathe-whole.rs`, added up by `lathe-whole.mjs`): claws pull, rest face pushes, worst direction, 58 N of spring pull on top, held at the raised pad. Same blocks and average as above. The tool counts as stiff, how the load spreads over the claws is an assumption.

| Load at the rest face | Highest stress | Reserve to 480 |
|---|---|---|
| 26.7 Nm with 343 N across, the arm's own worst stop | 112 MPa | 4.3 |
| 38.4 Nm with 346 N across, an older, higher figure | 160 | 3.0 |

Goal 1.5. It would give way at roughly 115 Nm. A fall onto the hand is about 180 by hand, so **a fall can bend it.**

**Printed gauges:** the two on `claude/skul-cooling` (`head/neck/chuk/gauge/`) stay valid. They only try the motor side: bolt holes, pins and flat face, and those are the same. Not printed yet, on the later print list.

**With the head's own contact ring** (`../ring/RING.md`): both files, ground first, no wrong pairs.

    sha256 arm-rs00-lathe.stl ce1ad3fd00042299a33ee18fb93b841679dda4e86d3a25b829e033ee8616ada1
    sha256 arm-chest-lathe.stl 42258d85ce1eee21dfd041523fb8d1522a7b7060b82f585356d02fca56112ddc
    sha256 arm-el05-lathe.stl f5bf969b583d64e0b187332cbe4c6a81dbc52c74b39a62c53981f5edfd74bb7c
