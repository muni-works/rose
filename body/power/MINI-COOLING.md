# Heat in the mini's chest

**A closed chest gets too hot, so it needs a fan and vents.** Nothing here is measured; the sums are rough, +-50 %. The fan, its place and the vents aren't designed yet.

Size it for a 35 C room; the claim is 30 C. The lowest limit of any part counts for the whole robot, the head included.

## Heat going in
| Source | W | From |
|---|---:|---|
| Pack at 10 A, slow walking | 16 | 157 mohm pack resistance |
| nerv board | 6 | **guess** |
| Neck motor | 4 | gryp's "a few watts" |
| Brake board | 3 | **guess** |
| Each shoulder motor, arm hanging | 0 | |
| Each shoulder motor, empty arm straight out, 4.7 N.m | 16 | maker's figures, winding heat only |
| Each shoulder motor, worst pose with 0.35 kg, 6.3 N.m | 29 | same |

## What the air reaches, in a 35 C room, after a long time
A closed chest sheds about 0.6 W per degree, the low end of `../../battery/DESIGN.md`'s figure for a sealed box.

| | Heat | Closed chest | Air through the chest to stay at 60 C |
|---|---:|---:|---:|
| Walking, arms hanging | 29 W | **83 C** | 1 CFM |
| Both arms straight out, empty | 61 W | far over 100 C | 3 CFM |
| Both arms at the worst pose | 86 W | far over 100 C | 5 CFM |

**With a dead fan, the first column is what the chest heads for,** so the robot has to notice and do less.

**The side rails** (both together about 850 cm2) sit about 1.5 C above the chest air per watt in still air and about 0.6 with moving air. With 40 W in them and a fan that is about 25 C above the air, up to 85 C. **That is too hot next to a pack and printed walls.** Arms held out need a time limit, and the rails a limit for each part that touches or faces them. Neither is worked out.

## Still to do
- fan position with the chest 30 mm deeper, air path (in low, out high at the back, past nerv and the rails, not through the pack), slots, noise
- temperature limits for pack surface, plastic, wires and anything a person can touch
- how long both arms may stay straight out, and lowering them after that
- noticing a failed or blocked fan: speed signal plus a temperature sensor

## Three measurements that would help most
1. **An RS02 holding 4.7 N.m,** bolted to a rail-sized plate: input power and plate temperature over time.
2. **Pack resistance,** warm, at 10 A.
3. **A printed chest-sized box with a 30 W heater inside,** closed and then with a fan: air and wall temperature.
