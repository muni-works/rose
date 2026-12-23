# Turning and nodding next to people without a motor board
23 December 2026, gryp, second version. **On paper only: calculated with `neck_slow.mjs` and `neck_oil.mjs`, nothing drawn, measured or ordered.** For the coordinator, audit and skul.

**Short answer: a clutch alone can't do it. Best on paper is an extra gear behind each RS05, so the head can't get fast at all. It covers a failed part, but it needs about 10 to 12 mm more room per axis, so the outside changes.**

## Why a clutch isn't enough
It limits how hard the motor pushes, not how fast the head gets. With a hung program and a good clutch a finger gets about 214 N nodding (31 mm from the axis) and 465 N turning (55 mm). hart gets about 190 for the nod on another way.

## The two ways

| | **A: extra gear, two clutches in series** (my recommendation) | **B: oil dampers, two clutches in series** |
|---|---|---|
| Worst force, program hung | 26 N nod, 28 N turning at 48 V. 18 and 16 N on the desk | 14 N nod, 10 N turning |
| One clutch stuck as well | the same | the same |
| Another part failed as well | gear breaks or jams: no push. Motor at 60 V and 10 % fast: 31 and 36 N | half the oil gone: 37 and 32 N |
| Top speed nod / turning | desk 15 / 24°/s, robot 36 / 58°/s | about 5 / 5°/s, cold 3 / 3°/s |
| From the middle to the side, 90° | about 4 to 5 s on the desk | about 18 s |
| Room | about 10 to 12 mm more per axis (estimate): neck taller, nod wider | nod: two discs of 40 mm on each side, all the way round. **Doesn't fit,** skul has only the part above the axis |
| Biggest doubt | noise, and whether so flat a gear exists | the oil itself, it thins when warm and when moved fast |

- **B is slower than my first version said.** Thick oil thins sooner than I had counted. With one oil chamber instead of two it reaches about 12°/s, but doesn't survive a failed part.
- **Both clutches are set alike,** 0.30 to 0.36 Nm nod, 0.36 to 0.42 turning. My first version set the second one higher. Alike is better: the lasting push doesn't rise if one sticks.

## A in detail
- **Motor stays the RS05** (Cam's rule). Extra gear about 80:1 for the nod, 50:1 for turning. The clutches sit behind the gear, so it only ever carries their 0.4 Nm.
- **The speed limit is the motor's own top speed,** 480 rpm at 48 V without load by the maker, taken as proportional to the voltage. No program can raise the supply. **Unknown:** whether the motor's own electronics can push it beyond that. Has to be measured.
- **Above 60 V** the motor is outside its list. At 94 V (dead brake board, robot only) it would be 38 N nodding and **48 N turning, so over the limit.** A turning gear of about 65:1 fixes that and costs about a quarter of the turning speed.
- **By hand:** the head can always be turned against the slipping clutches, about 4 N at 100 mm. The gear itself can't be turned from outside. The angle sensor has to sit on the head's side, as planned.
- **Without power** the clutches hold the head as well as the springs do.
- **Jammed gear:** the head stops, doesn't fall, and can still be moved by hand.
- **Both clutches stuck:** then the gear makes it far worse than today, thousands of newtons until something breaks. So the start test and measuring each clutch at service stay a must.
- **Heat:** a slipping clutch gets under 0.5 W. With the bare RS05 it would be up to 21.
- **Noise:** at 10°/s nodding the RS05 turns at about 130 rpm, its inside at about 1,000. Probably audible, not known.
- **Smoothness:** better than today, because the motor no longer has to creep.
- **Gear:** none chosen. Flat strain wave gears of 40 mm across and 11.5 thick are listed, whether one fits our load, ratio and weight isn't checked. It would be bought or made by us.
- **A small motor of another make** would need less room, but none I know runs from 20 to 48 V with its electronics inside. It would need a converter or a driver, so a new board again. And it would need Cam's yes.

## Power and stopping, same for both
- **Desk:** the charger's 20 V go straight to the motors through their own contacts in the lock. **Robot:** the 48 V of port 6. A plain fuse in each motor's wire, on the desk about 2 A for both so the charger doesn't switch off the computer too (skul).
- **Latch:** its switch sits directly in the motors' plus wire, no board. It needs one for about 2 A, not chosen, bigger than the tiny ones drawn now. On the desk about 0.02 s until there's no torque. On the robot about 0.3 s (capacitors guessed), the rule says 0.1, so there nerv cuts port 6 through `SEAT1`.
- **The motors' contacts don't part under load:** while the head turns in the lock, its ring keeps the latch pressed, so the switch stays open until the head is off or fully seated.
- **After letting go** only the program keeps the 20 seconds and the signal.
- **Pulling the plug** stops everything.

## For audit
1. **A hung program keeps pushing,** about 13 N nodding and 8 turning, until someone presses the latch. That's under the 15 N, but it doesn't end after 0.5 s.
2. **The start test only shows that one of the two clutches slips.** A single stuck one is found only at service, by measuring each. Is that enough?
3. Is the motor's top speed allowed to count as the limit, once it's measured at 60 V?

**Guessed:** head's inertia 0.0056 kg m2, finger 75 N per mm. With 1.5 times the inertia A gives 29 to 33 N at 48 V.
