# lymb mini, 383 mm arm: J1/J2 software limits

Decided by the coordinator, 2026-12-24. Calculated from the drawn metal, covers and the agreed chest. Not measured, not tested. **Replaces all earlier J2 numbers.** -3, -2.5, -172.5, -179 and -189 from older notes don't count any more.

## Which way J2 counts

**More negative = further out.** The arm seen from the front, the body on the left:

```
                 -190  straight up, end of travel
                   |     (tab touches at -190.5)
                   |
   body            |
   ______          |
  |      |         |
  |      |--- J1 --O- - - - - - -  -90  along J1's axis,
  |      |         |\                   out and 10 deg down
  |      |         | \
  |______|         |  \
                   |   -15.5  end of fast movement
                   |-12.5  the arm stands here, the tab touches
                 -10  plumb: BEHIND the tab, can't be reached
                0  solid step closed, 10 deg inward of plumb: only in a hard fall
```

Not to scale. A number closer to zero than -12.5 is never a valid limit: it lies behind the tab.

## J2

| J2 (deg) | |
|---|---|
| -12.5 to -15.5 | slow only, at most 10 deg/s and at most 5 N·m |
| -15.5 to -187 | normal |
| -187 to -190 | slow only, same numbers |

- The program slows J2 down so it enters a slow zone with at most 10 deg/s. **That has to be in before J2 is powered for the first time.**
- When J2 is in the lower slow zone and another arm joint or the body moves fast, J2 goes out to -15.5 first. Arm swing must not knock on the tab.
- **The program has to notice a stuck motor in a slow zone:** the position doesn't follow and the torque is over 5 N·m for longer than 0.2 s. Then it cuts that motor's torque. J2 stays off until someone has looked at the tab.
- **If the motor sticks at its full 17 N·m:** harmless when the arm already lies on the tab. The strip sees 104 MPa at a steady push, its yield is at least 125; if the torque comes suddenly, about 0.06 degrees stay. With a run-up over the 3 degrees it arrives with 0.9 J and the tab stays bent by about 1.3 degrees. At 5 N·m and 10 deg/s nothing stays.
- **Upper end:** the tab touches at -190.5, but the shoulder cover meets the chest at -191.5 (J1 60 to 100) to -192.5 (J1 0). So 3 degrees past vertical, as the K1 does, doesn't fit, and the tab can't bend far there before the covers press on each other.
- Both arms can point straight up at the same time: they stand parallel, 297 mm apart, with the head between them.

## Far end when J1 is turned

| J1 (deg) | J2 at most (deg), the last 3 slow |
|---|---|
| -80 to 105 | -190 |
| 105 to 130 | -186 |
| 130 to 140 | -184 |
| 140 to 150 | -180 |
| 150 to 160 | -178 |
| 160 to 185 | -176 |

At least 1.5 mm between arm cover and chest, elbow straight. Up to J1 105 checked again at -190 in steps of 20 degrees.

**No powered J1 above 105 until the check over all four joints exists.**

- **The four-joint check is still missing.** With the elbow bent the forearm can reach the chest or the head inside these limits, mostly with the arm hanging or straight up. J1 and J2 limits can't prevent that.
- **A limp arm past J1 105 can touch the chest cover.** These are software limits. The metal lets J2 go to -190.5 everywhere.

Check again when the covers or the chest change.
