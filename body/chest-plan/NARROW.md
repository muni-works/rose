# Narrow shoulders for the mini: does it fit?

**Box check, started 2026-12-22. DO NOT MAKE.** Cam picked the direction ("full idea and mini idea are best so far"). No size here is final. Arm sizes are lymb's estimates, nothing is measured.

| | Planned |
|---|---|
| Torso | **65 mm longer,** legs unchanged. Shoulder and neck plate go up together |
| Height | **about 1.04 m** with skul's neck (1.01 today) |
| Shoulder motor's face | 78.5 mm from the middle, above the battery |
| From there to the upper arm's axis | **71 mm** (89 before), same motors. 63 has no tolerance at all (lymb) |
| Across the shoulders | **about 383 mm** |
| Neck | skul's slim neck, its turn motor in the top of the chest. So the shoulder motors don't move further in |
| Battery | keeps its 10 mm per side for the barriers |

## Order
1. **The end stop that catches a falling arm. Both fit in the box check, see below. Not calculated for strength yet, and J2's has to move to one side.**
2. Shoulder: motors, bearing, cable loop over the full range. Open, lymb.
3. Chest: gas path, cooling air, nerv's board, brake board. Open.
4. Arm against the body: first result below.
5. Sitting down and getting up with the new widths. Not started.

## Arm against the body, first result
Script `narrow.ts`. Simple shapes, no tolerances, hand counted as wide as the forearm. "Limp" is an arm hanging straight down.

| Shoulder motor's face to arm axis | Across the shoulders | Limp arm to thigh | Outward lean for 8 mm of air | Upper arm to the chest's side | Hand past the middle in front, inner stop as today | Same, inner stop at that lean |
|---:|---:|---:|---:|---:|---:|---:|
| 63 mm | 367 mm | -7 mm, touches | 2.5 degrees | 15 mm | 158 mm | 137 mm |
| **71 (planned)** | **383** | **0** | **1.5** | **22** | 150 | **133** |
| 79 | 399 | 8 | none | 30 | 142 | 130 |
| 89 (before) | 418 | 18 | none | 40 | 132 | 120 |

- **At 383 mm a limp arm just touches the thigh.** Plan: it rests 2.5 degrees outward. The hand still reaches further across the front than with the wider shoulder, because the shoulder sits further in.
- **Fingers:** 71 mm isn't quite enough for the 25 mm we want. At rest the gap to lymb's disc is about 17 mm level with the shoulder axis, 24 at 30 mm below it, 30 at 60 mm below. 25 everywhere needs about 77 to 79 mm, so 12 to 16 mm more across. Otherwise a soft edge at the top. Open.
- **Not counted yet:** legs moving outward, a real gripper, thick clothes on the arm, twisting the upper arm near the chest, the arm while sitting.

## End stops, first result
From lymb, calculated, nothing laid out (`arm/study/arm-range/README.md`, #218). Limp arm, no braking, worst pose:

| | Forward and back (J1) | Outward (J2) |
|---|---|---|
| Must catch, 0.35 kg in the hand | up to 31 N.m, about 8 J | up to 105 N.m, about 9 J |
| Spring gives by | 25 degrees | 10 degrees |
| Place | a coil around the shoulder motor, inside the chest | below the motors, where the upper arm begins |
| Good enough? | yes, if it fits | **up to 60 degrees outward.** Above that only after the brake test |

**The first stop fits in its new shape** (lymb: calculated and simulated, wire not confirmed by a spring maker; script `torso_height.ts`): a flat ring round the shoulder motor's face, 120 mm across, from 7 mm behind the face to 13.5 in front, then a disc to 16.5. The first shape, 125 across and 28 deep, would have needed a torso 86 mm longer (script `stop_room.ts`, older numbers).

- **Air to the battery: 12.5 mm.** hart wants at least 10 in every direction, only metal there, no wires, plugs or plastic. That leaves 2.5 for tolerances.
- **The disc must not be visible** (coordinator). The chest's skin closes over it, 19.5 mm out from the motor's face, with a hole of about 84 mm for the arm. The chest gets about 217 mm wide at the shoulders and stays 188 below.
- **The shoulder's top is about 31 mm above the neck plate,** the head's underside at 44. How that looks is open, Cam decides.
- The chest's plate gets a step, 7 mm lower under the ring. Strength not calculated.
- Springs only in front of and behind the motor lose 30 degrees of range or more, so that's out (lymb).
- **In a fall the hand hits the thigh before the stop has caught the arm:** the spring gives up to 10 degrees, about 7.5 mm at the hand per degree. Plan: padding on thigh and hand, rest at 2.5 degrees outward. From 60 degrees, unbraked, 0.35 kg: 2.0 m/s and 4 J (lymb). With 500 N the padding gets squeezed 16 mm, so about 24 mm of foam, for example 12 on each side. Not laid out. It protects the robot, not a finger in between.
- **Cable:** a flat spiral for J1 covers the full range by its length. For J2 115 degrees outward works on paper, as a flat spiral on one side. That makes the shoulder about 107 mm deep, and J2's stop moves to the other side, not laid out yet.

## Above the battery: how tall the torso gets
Script `torso_height.ts`. hart's wanted height, from the pack's top up, under the shoulder motor:

| | mm |
|---|---:|
| Empty air | 15 |
| Shield: 0.5 stainless steel, 2 mineral board | 2.5 |
| Air under the brake board | 3 |
| Brake board, 80 across, with parts | 8 |
| Air to the motor, plus 2 for tolerances (a guess) | 4 |
| **Together** | **32.5** |

**That needs a torso 64.7 mm longer, so 65.** The chuk needs nothing extra: there are 58 mm between the pack and the neck motor's space, and it needs 32.5.

- hart's bare minimum of 10 mm of air isn't used, because no gas test has shown that it's enough.
- The shield reaches 10 mm past the pack's edge or bends down there.
- The board can't stand upright behind the shoulder motors: it is 68 mm high there and only about 50 are free.
- **Steel above and below the brake board is fine** (brake, calculated): at least 1 mm of air under its coils after tolerances, no steel screw or edge within about 10 mm beside a coil, and the 50 mm to all three encoders are a real minimum. Cables to nerv short, plus and minus side by side.
- **Nothing is left over for a bigger gas opening** at the pack's top.
- **The upper gas opening blows out right below the shoulders:** no cable, motor or burnable skin behind or above it, and a steel lip that turns the gas backwards (hart).
- **Brake resistors stay on the left rail.** The shoulder motor is now about 50 mm above them instead of 6.

## nerv's board, first result
nerv asks for **80 x 110 mm** (88.5 high before), the same thickness, and about 50 mm to the side for the battery plug. The sums here are for 5 W. **nerv now plans with 6 W,** maybe 5 after savings, and by hand gets 81 C at the breaker with air only in front, 72 with air behind too (more than 3 CFM). Both get tested. All sums by hand, +-50 %, nothing measured.

- **Height: it fits in the box check,** with the lower edge at z 121 as before: board to z 231, upper plugs to about 256, neck plate from 290.5. The chest's skin up there isn't drawn yet, so the room in front of the upper plugs is open. 70 x 125 would end at about z 271 with its plugs, which is tight.
- **Air: at most 45 C along the front.** That needs an air guide, so the board gets the air right after the neck motor, before pack and rails warm it. Then by hand, with 5.9 W from the neck and 5 W from the board:

  | Air after the board | 30 C room | 35 C room |
  |---|---:|---:|
  | 3 CFM | 37 C | 42 C |
  | 2 CFM | 40 C | 45 C |

  Without a guide it can mix with the leaving air, up to 50 or 55 C at 3 CFM. A gap 80 mm wide and 11 deep gives about 1.6 m/s at 3 CFM and 1.1 at 2, if all of it goes through there.
- **A raised spot on the front plate, about 40 x 25 mm, takes 5 W out of the board** through a soft pad. The plate passes that on to the rails at about 4 K, the pad adds 2 to 5.
- **But the shoulder motors heat the same metal.** For walking with the arms down I'd expect 45 to 55 C at the plate, a guess. With the arms held out it goes toward the rails' limit of 60, and then the spot doesn't help. Open: keep nerv's plate apart from the shoulder motors' mount, or limit the arm time. Bench: the heated box, see [`../BENCH.md`](../BENCH.md).
- **Still too warm in the worst case:** nerv gets about 75 C at the breaker in a 35 C room without help from the plate, and its first warning comes at 70. In a 30 C room about 70.
- **nerv lowers the load in steps before anything trips** (planned, not written): 70 C warning, arms down, a walk ends within 30 s; 80 C sit; 95 C the hardware switches off and the robot drops. Whether a walk always ends within 30 s isn't simulated.

**Battery plug, latch and frame (coordinator, hart):** in a shake and drop test no signal contact opens for more than 0.1 ms and no power contact for more than 10 microseconds (nerv), also with worn contacts, dust and moisture. Frame and latch carry the pack's whole weight, never the contacts. The robot's half of the plug floats and moves with the pack.

## Top of the torso, one shared interface (draft: skul neck, gryp chuk, rose torso)
Heights from the chuk's top face, up is plus.

| | Value | From |
|---|---:|---|
| Space in the chest for the turn motor, plugs included, wires leading down | at most 50 mm wide, 30 mm deep | skul, rose |
| Shoulder motors, nearest point to the middle | 40 mm at 0 to -10, 38 at -20, 36 at -30. Highest point 14 mm above the chuk's face, further out | rose |
| Widest round part with 5 mm of air | 69 mm at 0 to -10, 66 to -20, 62 to -30 | rose |
| Head's underside | +44 mm | skul |
| Nod axis | +71 mm | skul |
| Crown | about +164 mm | skul |
| Chin at its lowest, every nod | about +27 mm | skul |
| Weight above the chuk | about 1.3 kg, of it 0.95 nodding | skul, estimate |
| Balance of the nodding part | 8 mm behind the neck axis, 26 above the nod axis | skul, estimate |
| Chuk, ring you see | about 70 mm across with the neck's bearing in it (66 without), 78 if the contacts don't fit inside the ring | gryp, estimate |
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
- **Width against the shoulders (rose):** a 66 mm ring fits with about 6 mm of air, 70 with 3 to 5, 78 all round would touch the shoulder motors. Screws and latch go to the front and back.
- **Turn motor, open.** All three are 46 mm across and have CAN:

  | | EL05 | RS05 | Damiao DM-J3507, 48 V |
  |---|---|---|---|
  | Highest voltage (makers' manuals) | **60 V** | **60 V** | 54 V |
  | Rated / peak | 1.8 / 6 Nm | 1.6 / 5.5 Nm | 0.8 / 3 Nm |
  | Length, mass | 44 mm, 242 g | 44 mm, 191 g | 37.9 mm, 150 g |
  | Lower end below the chuk's top face | about -28 mm | about -28 mm | about -22 mm |
  | Plug | out of the side, to about r 33 | same type | none out of the side |

  The leg ports can reach 56.7 V while braking (brake, by calculation). If the head's port can too, the DM-J3507 only works with its own protection. **Then the RS05 is my first choice.** Its plug would need a pocket under one of the three lugs, where it turns along with the neck when locking. That isn't drawn, and the base would need about 33 mm of height instead of 28. In the torso it's about 31 mm deep, 1 more than reserved. Nothing is ordered.
- **Lock in a fall, all 1.3 kg above the chuk, side pull and straight pull both counted in full. 7075, never printed** (coordinator). By hand, yield 500 MPa:

  | | Worst lug at 20 g | Factor at 20 g | Bends for good at | Same, halved for corners and uneven contact |
  |---|---:|---:|---:|---:|
  | All three lugs carry | 495 N | 6.5 | 130 g | **65 g** |
  | One lug doesn't carry | 1,204 N | 2.7 | 53 g | **27 g** |

- **Latch:** has to stop about 5 Nm of turning at 20 g, 13 at 100 g (head 8 mm off the middle plus 3 Nm from the motor). That presses on its tooth with 24 and 63 MPa, so it isn't the weak spot. Whether it can jump out in a jolt isn't calculated for the new size.
- **Screws into the torso, one of them not holding:** worst screw 304 N at 20 g with six all round, 609 N with four at front and back. The steel isn't the limit, the thread in the torso is. If it holds 500 N (a guess for an insert in plastic), six are good to 33 g, four only to 16 g. **So the screws need metal under them.**
- **A free fall is far worse than 20 g** (rose, by hand, no simulation): the torso's top hits at about 4.6 m/s. If the contact gives by 10 mm, that's 109 g on average and about 218 at the peak, with 30 mm 36 and 73. The lock above bends for good at 27 to 130 g, so a free fall can break it. Proposal: a cheap part breaks first, at about 25 Nm. skul and the coordinator haven't agreed yet, and nothing is drawn before that.
- **The neck gets its own bearing, no fall load goes through the motor's** (coordinator). **Proposal: one crossed roller bearing round the motor, inside the chuk's depth, so the neck gets no taller.** 50 x 66 x 8 mm, 80 g, for example THK RA5008. The cover turns in it as a 1 mm aluminium tube round the fixed motor (r 24 to 25), 13 MPa at 25 Nm. By hand the bearing sees about 1.25 kN at 20 g. THK gives 7.19 kN as the lowest static rating of this series, so the factor is at least 5.7. It makes the ring about 4 mm wider. Its own data sheet and price still have to be looked up. Two thin ball bearings (50 x 62 x 6) side by side aren't enough.
- **Wires:** 16 contacts, as planned before: 48 V and ground for the head, both again for the neck motors, CAN, the network pair, two seat contacts, EN and STOP. The nod motor needs no contacts of its own, it shares the turn motor's supply and CAN. nerv has to confirm that.
- **Above the chuk only flat strips fit past the motor,** and the turn needs a coil about 5 mm high above it. That's why the motor sits lower than the -17 mm in skul's sketch, and the desk base gets about 28 mm of height instead of 23 (coordinator).
- **Seeing whether it's locked:** a mark that lines up only in the locked position, and power only comes on once it's locked. **The contacts never open or close under 48 V** (coordinator): the seat contacts switch it off before the power contacts part. Not drawn.
