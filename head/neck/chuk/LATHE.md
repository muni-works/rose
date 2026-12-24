# Chuk, arm half: version for a lathe

**Do not make.** Not seen by any shop, no real part measured. `arm-rs00-lathe` and `arm-el05-lathe`, 7075, about 79 g each. Meant to replace `arm-rs00` and `arm-el05` (one block, milled from many sides). Same outside, same fit, same contacts.

**What was in the way:** the corners of the pockets under the claws. They are sharp in the older drawing, and no cutter gets into them from the open side.

**What changed, all of it hidden once a motor is on:**
- **Two slots from the motor side,** 0.6 deeper outward than the pocket, 11 degrees long, at the two stop walls (199 and 319 degrees). An end mill 2 across clears the corner through them, so the lug still meets a flat wall. Their upper end is part of the seat for the spring.
- **No relief under the claws any more.** It only made room for the spring's two dimples. Six holes, 2.0 across, from the motor side take the dimples, 0.6 into the claw. A dimple has 0.4 of room each way.

**How it can be made:** lathe with driven tools and a second spindle, from round bar.
1. Claw side: outside, rest face, middle bore, inside of the claw ring. Then the three gaps, the pockets with a T-slot cutter (12 across, neck 4 at most), contact holes, latch hole, screw heads, and the button hole from the side.
2. Motor side: face, wire channels, the two slots, the six dimple holes, the stop screw's hole.

**For the drawing that goes to a shop:**
- Rest face to the claw's underside **3.60 ± 0.05**, also at the upper end of the two slots. Those are cut from the other side, so this is the hard size.
- Floor under the claws level with the rest face or up to 0.1 lower, never higher.
- Bottom corner of the middle bore: 0.1 at most, or a small groove. The tool's spigot has a sharp edge.
- Inside corners of the wire channels and gaps: radius 1.5 is fine.

**Checked on the exported files**

| | Result |
|---|---|
| Against the drawing | closed, deepest difference 0.023 |
| Against the older files | differ only at the slots, the dimple holes and the filled relief |
| Arm tool's plate turned in (`lathe-turn.rs`) | touches nowhere from 48 degrees to the lock, room over the lugs 1.03, the same as before |
| Past the lock | stops after 1 degree on the whole flat wall, the same as before |

**Strength against the older part** (`lathe-push.rs`, RS00, blocks of 0.5, average over the worst 5 mm3). The loads are only for comparing:

| Load | Older | Lathe |
|---|---|---|
| claw at 220 lifted with 500 N | 83 MPa | 78 |
| claw at 340 lifted with 500 N | 93 | 86 |
| stop wall at 199, 1,000 N | 97 | 99 |
| stop wall at 319, 1,000 N | 103 | 104 |

**Open:** the EL05 version wasn't run for strength, its claws and slots are the same. The printed gauges and the contact check were done with the older files. The contact holes haven't moved.

    sha256 arm-rs00-lathe.stl 4a17cdbdb9579e6a9d6eb20c02d8175ca4d48bd541d36c131f68c604dc3ae517
    sha256 arm-el05-lathe.stl c61a748eb8a795fe4d3bbcba18999a4416f4c9e8c412b00a67b6d84abf8b5220
