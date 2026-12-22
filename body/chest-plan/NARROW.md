# Narrow shoulders for the mini: does it fit?

**Box check, started 2026-12-22. DO NOT MAKE.** Cam picked the direction ("full idea and mini idea are best so far"). No size here is final. Arm sizes are lymb's estimates, nothing is measured.

| | Planned |
|---|---|
| Torso | 55 mm longer, legs unchanged, 1.07 m tall |
| Shoulder motor's face | 78.5 mm from the middle, above the battery |
| From there to the upper arm's axis | about 63 mm (89 before), same motors |
| Across the shoulders | about 367 mm |
| Neck | skul's slim neck, its turn motor in the top of the chest. So the shoulder motors don't move further in |
| Battery | keeps its 10 mm per side for the barriers |

## Order
1. **The end stop that catches a falling arm. Open, lymb. Without one, no narrow shoulder.**
2. Shoulder: motors, bearing, cable loop over the full range. Open, lymb.
3. Chest: gas path, cooling air, nerv's board, brake board. Open.
4. Arm against the body: first result below.
5. Sitting down and getting up with the new widths. Not started.

## Arm against the body, first result
Script `narrow.ts`. Simple shapes, no tolerances, hand counted as wide as the forearm. "Limp" is an arm hanging straight down.

| Shoulder motor's face to arm axis | Across the shoulders | Limp arm to thigh | Outward lean for 8 mm of air | Upper arm to the chest's side | Hand past the middle in front, inner stop as today | Same, inner stop at that lean |
|---:|---:|---:|---:|---:|---:|---:|
| **63 mm** | **367 mm** | **-7 mm, touches** | **2.5 degrees** | **15 mm** | 158 mm | **137 mm** |
| 71 | 383 | 0 | 1.5 | 22 | 150 | 133 |
| 79 | 399 | 8 | none | 30 | 142 | 130 |
| 89 (before) | 418 | 18 | none | 40 | 132 | 120 |

- **At 367 mm a limp arm would rest on the thigh.** The inner stop has to hold it about 2.5 degrees outward. The hand still reaches further across the front than with the wider shoulder, because the shoulder sits further in.
- **Fingers can get pinched:** 15 mm between upper arm and chest is less than the 25 mm we ask for elsewhere. Either about 20 mm more in total width, or a soft or closed gap there. Open.
- **Not counted yet:** legs moving outward, a real gripper, thick clothes on the arm, twisting the upper arm near the chest, the arm while sitting.

## Above the battery, first result
Script `above_pack.ts`. Nothing has a tolerance yet, except 1.5 mm between board and motor. Heights from the pack's top.

| | mm |
|---|---:|
| Shoulder motor's lowest point over the pack's edge | 14 |
| Same, nearer the middle (up to 44 mm to the side) | 22 to 24 |
| Neck motor's space ends at | 48 |
| Free under the brake board, lying flat, 80 mm across and 8 high | 13 |

- **hart wants 15 mm of empty air over the pack, at least 10,** and over that a closed steel sheet with mineral board. With the brake board there, that's **about 5 to 8 mm too little** (sheet and board guessed at 3 to 6). Either the torso gets that much longer (60 to 63 instead of 55), or the brake board goes elsewhere. Open.
- The board can't stand upright behind the shoulder motors: it is 68 mm high there and only about 50 are free.
- **Nothing is left over for a bigger gas opening** at the pack's top.
- **The upper gas opening blows out right below the shoulders:** no cable, motor or burnable skin behind or above it, and a steel lip that turns the gas backwards (hart).
- **Brake resistors stay on the left rail.** The shoulder motor is now about 50 mm above them instead of 6.

## nerv's board, first result
nerv asks for **80 x 110 mm** (88.5 high before), the same thickness, and about 50 mm to the side for the battery plug. All sums by hand, +-50 %, nothing measured.

- **Height: it fits in the box check,** with the lower edge at z 121 as before: board to z 231, upper plugs to about 256, neck plate from 280.5. The chest's skin up there isn't drawn yet, so the room in front of the upper plugs is open. 70 x 125 would end at about z 271 with its plugs, which is tight.
- **Air: at most 45 C along the front.** That needs an air guide, so the board gets the air right after the neck motor, before pack and rails warm it. Then by hand, with 5.9 W from the neck and 5 W from the board:

  | Air after the board | 30 C room | 35 C room |
  |---|---:|---:|
  | 3 CFM | 37 C | 42 C |
  | 2 CFM | 40 C | 45 C |

  Without a guide it can mix with the leaving air, up to 50 or 55 C at 3 CFM. A gap 80 mm wide and 11 deep gives about 1.6 m/s at 3 CFM and 1.1 at 2, if all of it goes through there.
- **A raised spot on the front plate, about 40 x 25 mm, takes 5 W out of the board** through a soft pad. The plate passes that on to the rails at about 4 K, the pad adds 2 to 5.
- **But the shoulder motors heat the same metal.** For walking with the arms down I'd expect 45 to 55 C at the plate, a guess. With the arms held out it goes toward the rails' limit of 60, and then the spot doesn't help. Open: keep nerv's plate apart from the shoulder motors' mount, or limit the arm time. Bench: the heated box, with the breaker's 5 W and warm rails.

**Battery plug, latch and frame (coordinator, hart):** in a shake and drop test no signal contact opens for more than 0.1 ms and no power contact for more than 20 microseconds, also with worn contacts, dust and moisture. Frame and latch carry the pack's whole weight, never the contacts. The robot's half of the plug floats and moves with the pack.

## Top of the torso, one shared interface (draft: skul neck, gryp chuk, rose torso)
Heights from the chuk's top face, up is plus.

| | Value | From |
|---|---:|---|
| Space in the chest for the turn motor, plugs included, wires leading down | at most 50 mm wide, 30 mm deep | skul, rose |
| Air from there to each shoulder motor | about 7 mm, for tolerance, cables and heat | rose |
| Head's underside | +44 mm | skul |
| Nod axis | +71 mm | skul |
| Crown | about +164 mm | skul |
| Chin at its lowest, every nod | about +27 mm | skul |
| Weight above the chuk | about 1.3 kg, of it 0.95 nodding | skul, estimate |
| Balance of the nodding part | 8 mm behind the neck axis, 26 above the nod axis | skul, estimate |
| Chuk, ring you see | about 66 mm across, 78 if the contacts don't fit inside the ring | gryp, estimate |
| Chuk's fixed half in torso or base | about 78 mm across with screws and latch, from 0 to about -20 mm | gryp, estimate |
| Screws of the fixed half | 6x M3 on about r 36, may move to front and back only | gryp, estimate |
| Turn motor's lower end | about -22 mm with a DM-J3507 (proposed), -28 with the EL05, plus about 3 for wires | gryp, estimate |
| Lock | latch and claws in torso or base, the neck has only lugs and flat pads. Holds without power | gryp |
| Wires below the chuk | come out at about r 27, -20 to -28 mm, direction free | gryp, estimate |
| Loads in a fall, 20 g | 25 Nm at the chuk, 5 Nm at the nod axis | skul, rough |
| 100 N pulled | 16 Nm at the chuk (at the crown), 10 Nm at the nod axis (at the chin) | skul, rough |
| Heat of three motors close together | **open** | rose |
| Does the neck motor block the gas path or a barrier? | **open** | hart |

**Chuk, first figures (gryp, by hand, nothing drawn or tested):**
- **Width against the shoulders is open.** 78 mm across is more than the 50 mm plus 7 of air on each side. If the shoulder motors reach that high, screws and latch have to go to the front and back, and even the 66 mm ring may be too wide.
- **A motor can pass through the middle, but not the EL05 as it is:** its plug sticks out to r 33, right where the chuk's ring goes. The Damiao DM-J3507 (48 V version, 46 x 37.9 mm, 150 g) has no plug sticking out of its side. **A candidate only** (coordinator): its limit is 54 V, and if braking can push the bus above that, it's out or needs its own protection. nerv finds out. Shops list the 48 V version at about $130 to 195 (search results from 2026-12-22, stock not confirmed). Nothing is ordered.
- **In a 20 g fall the worst of the three lugs carries about 470 N:** 380 from the 25 Nm, 85 from a straight pull of 255 N at the same time, with all 1.3 kg above the chuk. That's 41 MPa in the lug and 72 in the wall beside it. **Safety factor against bending for good: about 7 in 7075, 3.7 in 6061** (yield taken as 500 and 270 MPa, no stress peaks at corners counted). A printed chuk isn't enough. The worst screw gets about 145 N from the 25 Nm, so the plate under it needs metal or proper inserts.
- **The 20 g are a guess. Rose's fall numbers are needed before anything is drawn,** then this gets calculated again, with the latch: it has to stop the head's half from turning, about 5 Nm if the head's weight and the motor's peak push the same way.
- **The turn motor must not carry those 25 Nm.** The maker gives no rating for its output bearing. The neck needs its own bearing round the post: with two bearings 12 mm apart, each one gets about 2,100 N. Room for that isn't in the neck yet.
- **Wires:** 16 contacts, as planned before: 48 V and ground for the head, both again for the neck motors, CAN, the network pair, two seat contacts, EN and STOP. The nod motor needs no contacts of its own, it shares the turn motor's supply and CAN. nerv has to confirm that.
- **Above the chuk only flat strips fit past the motor,** and the turn needs a coil about 5 mm high above it. That's why the motor sits lower than the -17 mm in skul's sketch, and the desk base gets about 28 mm of height instead of 23 (coordinator).
- **Seeing whether it's locked:** a mark that lines up only in the locked position, and power only comes on once it's locked. **The contacts never open or close under 48 V** (coordinator): the seat contacts switch it off before the power contacts part. Not drawn.
