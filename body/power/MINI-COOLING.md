# Heat in the mini's chest

**A closed chest gets too hot. It needs a fan and vents, and the pack must not be used in a closed chest at all.** Nothing here is measured; the sums are rough, +-50 %. Fan, slots and air guide aren't drawn yet.

Sized for a 35 C room; the claim is 30 C. The lowest limit of any part counts for the whole robot, the head included.

## Heat going in
| Source | W | From |
|---|---:|---|
| Pack at 10 A, slow walking | 16 | 157 mohm pack resistance |
| nerv board at 10 A | 5 | nerv, calculated (21 W at 30 A and hot) |
| Neck motor, head moving a lot | 4 | gryp |
| Brake board | 3 | **guess** |
| **Walking, arms hanging** | **28** | |

| Both shoulder motors together | RS02 | RS03 |
|---|---:|---:|
| Arms hanging | 0 | 0 |
| Arms straight out, empty | 32 | 7 |
| Arms straight out, 0.35 kg each | 57 | 13 |

Calculated by lymb. Cam hasn't chosen the shoulder motor.

## What it reaches in a 35 C room, after a long time
**Closed chest, or fan dead: about 82 C air just walking.** A closed chest sheds only about 0.6 W per degree, the low end of `../../battery/DESIGN.md`'s figure for a sealed box. The robot has to notice a dead fan and sit down or be carried off, not carry on.

**With 5 CFM really flowing through the chest:**

| | Air leaving | Rails, RS02 | Rails, RS03 |
|---|---:|---:|---:|
| Walking, arms hanging | 43 C | 46 C | 46 C |
| Both arms straight out, empty | 45 to 52 C | 72 C | **52 C** |
| Both arms straight out, 0.35 kg each | 47 to 60 C | **92 C** | **57 C** |

Rail temperatures assume the shoulder, neck and nerv heat spreads evenly over both rails (850 cm2) and air moves along all of it. Close to the motor they get hotter.

**In plain words: RS03 shoulders come out just under 60 C in every case here,** too close to call safe before it's measured. **RS02 shoulders don't:** with 0.35 kg in each hand the rails pass gryp's 75 C if the arms stay out. The plan for the first mini is RS02 with a time limit; Cam decides.

**How long both arms may stay out with RS02 and 0.35 kg: 1 minute,** lymb's limit from the motor's windings. The rails alone would take about 10 minutes to reach 75 C. After that the robot lowers its arms; it doesn't switch them off.

**Again and again: 1 minute out, then 4 minutes down.** By this sum the rails then swing between about 54 and 57 C. With 1 out and 3 down they peak at 59, just under lymb's 60. Up to about 60 % of the time out would still keep gryp's plate at 75 C, but not the shoulder motors. Not checked: whether the windings cool enough in 4 minutes, the pack's own limit, and how much hotter the rail is right at the motor.

## Limits
| Part | Limit | From |
|---|---:|---|
| Neck plate | 75 C | gryp |
| Air at the neck motor | 50 C | maker's manual, through gryp |
| Air at the shoulder motors | 50 C | maker's range, through lymb |
| Rail where an RS02 shoulder bolts on | 60 C | lymb, so an empty arm can stay out |
| Pack surface, printed parts, wires, anything a person can touch | **open** | pack: the lower of 60 C and what hart gives |

## Air path, planned
Fresh air goes through a duct to the neck plate and neck first, then down past nerv and the rails, and leaves lower down.

- it stays off the pack; the outlet doesn't blow on the pack, on a person's hands, or back toward the inlet
- slots small enough to keep fingers and loose screws out, and nothing that drips in from above
- the fan's speed signal plus a temperature sensor show a failed or blocked fan
- 5 V fan, run by a controller on the panel board; full speed if that controller hears nothing

## Three measurements that would help most
1. **A shoulder motor holding 4.7 N.m,** bolted to a rail-sized plate: input power and plate temperature over time.
2. **Pack resistance,** warm, at 10 A.
3. **A printed chest-sized box with a 30 W heater inside,** closed and then with a fan: air and wall temperature.
