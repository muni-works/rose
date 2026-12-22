# Flat lock for neck 2a, rough section
**Not a drawing to build from. Do not make.** Nominal sizes, by hand, one cut from side to side, nothing checked in 3D. The finished drawing starts once Cam has said yes to the neck and audit has answered on the head's underside. It then replaces `lock_and_catch.loon`.

![Rough section: desk, robot, hard fall](flat_lock_section.png)

**Basis (coordinator, 22 December 2026):** disc 22 mm, neck stands on the chest's skin, 0 mm sunk, skin's hole 84 mm. Lock and catch ring at most 40 mm below the plate's top (rose).

**Newer than the sketch (rose):** the neck plate goes 14 mm lower. With the larger bearing its top is 19.5 mm below the skin's top, right under the lip. Lock, lip, skin and shoulder motors keep their places. Depths on this page still count from the old plate, 4.5 mm below the skin's top.
- The lip becomes a ring of its own that stands on the plate, screwed on from above, with a gap for the latch. Its shape is open.
- **New depth limit, from the skin's top: about 46 mm, 44 are used.** The plate's hole sets it. The 40 mm below counted from the old plate.
- The flange swings through the plate's 80 mm hole with 1.4 mm of air, about 1.9 if it gets 0.5 mm smaller.
- The latch needs a notch only in the skin, not in the plate.
- The neck's foot stays at 75 mm across. At 77 only 0.15 mm would be left to the skin in a hard fall.

**It fits, and neither wires nor latch change the neck's shape.**

| | Result |
|---|---|
| Depth below the plate's top | 38.5 mm with a flange of 3 mm |
| Hard fall, 15.3 degrees | 8.4 mm to the shoulder motors (simple outline), 3.3 to the plate, 1.5 to the skin |
| Leaning point | 6 mm below the plate's top, 35.7 to the side |

## Wires past the bearing: fits
- They go inside the bearing, through slots in its 1.8 mm seat. With the motor's gap that's 2 mm of depth, enough for round wires up to about 1.6 mm outside. No flat strip needed there.
- From the plug they run round beside it, above the bearing, and then into the slots.
- Further up, beside the motor, only 1.2 mm are left. The head's wires stay flat strips there, as planned.
- **Open:** whether the plug's wires can turn within r 33. That needs the real plug.

## Latch: fits
- One piece that slides straight down by 2.2 mm. Its tongue stands beside a lug, its tab comes up at r 38.5 to 41.5, right beside the foot, 12 mm wide.
- **Gap in the lip: 16 mm wide instead of 22,** almost through its full height.
- **Notch in the skin at that spot: out to r 45.5, 16 mm wide,** because the tab leans out to r 44.1.

## Strength in a hard fall
80 Nm, one of three lugs not carrying, straight pull on top. 17-4PH, 1,000 MPa.

| | Stress | Factor |
|---|---:|---:|
| Lug | 197 MPa | 5.1 |
| Claw | 241 | 4.2 |
| Flange, 3 mm | 276 | 3.6 |
| Shoulder on the lip, at the latch's gap | 192 | 5.2 |
| **Torso's wall beside the lugs, 2 mm, if it bends alone** | **784** | **1.3** |
| **Tube at the flange, 1.8 mm, if it bends alone** | **767** | **1.3** |

**The last two are too thin if they bend alone.** The rings beside them help, by how much isn't known. If they take half, the tube has 2.6. Plan: wall 2.4 mm with the lugs another 0.4 mm inwards, and a thicker foot on the tube at the flange. Both grow inwards, not outwards. To be calculated properly on the finished part.

## Bearing: a second one instead of a backup edge
- **A backup edge under the bearing would come too late:** the balls are overloaded before a gap of 0.2 mm closes. It would also cost 2 mm of height.
- **Better: a slide ring at the upper end of the motor's sleeve,** 1 mm thick, about 37 mm above the ball bearing. The two share the tilting, and it costs no height.
- By hand the ball bearing then gets about 3,000 N, the slide ring about 12 MPa. **The 50 x 62 x 6 bearing in the sketch isn't enough:**

| Bearing | Static rating, from sellers' pages | Alone | With slide ring |
|---|---:|---:|---:|
| 50 x 62 x 6 (6710) | [2.7 kN](https://loyal.sg/product/s10246/988-61710-2RS.html) | 0.8 | 0.9 |
| **50 x 65 x 7 (61810-2RS1)** | [6.8 kN](https://uk.rs-online.com/web/p/ball-bearings/2076972) | 2.1 | **2.3** |

- **So 50 x 65 x 7.** It still fits within r 35 and needs 1 mm more height. If the lock sits 1 mm deeper, 39.5 mm on the robot, the neck stays as high as planned. The sketch still shows the smaller one, the section was repeated with the larger one and stays clear.
- Another version of that bearing (2RZ) is listed with only 4.15 kN. The maker's own sheet has to settle it.
- If the ball bearing gives way, slide ring and seat still hold the neck roughly in place, but not against being pulled off. That needs an edge of its own, not placed yet.
- **The motor's shaft may only turn the neck, not hold it.** So it needs a joint with some play. Otherwise its own bearing takes the fall first.

## Not solved
- **The two switches that feel the neck (hart):** the lugs' gaps are only 3 mm wide now, the old switches don't fit there.
- The bolt with its coil, beside the lock in the disc.
- An edge against pulling off, see above.
