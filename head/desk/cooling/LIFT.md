# Lift path through the pro head, first estimate

By hand, not simulated and not tested. Case: gryp's 1.2 kN steady lift, 600 N per foot. Bending is allowed, letting go is not.

## Load per screw

Per side, the foot pulls at about x 4. The spine screws sit at x 22 (front) and x -54 (rear). By simple levers:

| Screw into the shell, M4 | Lever to the foot | Load |
| --- | --- | --- |
| front, each | 18 mm | **about 460 N** |
| rear, each | 58 mm | about 140 N |

So it isn't 300 N each. The side loads add less: 14 N m at the tilt stop is about 90 N per screw, 175 N at 71 mm about 65 N.

## Weak spots

| Part | Estimate |
| --- | --- |
| Foot screws, three M3 per foot, into metal | 200 N each, far below what they hold |
| 2 mm steel strip, 14 mm wide, foot to screws | up to 8.2 N m, about 880 MPa: **bends for good** |
| 5 mm strip, 14 mm wide | about 140 MPa, holds in steel or 6061 aluminium |
| M4 thread cut into a printed post, 12 mm deep | about 1.1 kN with 15 MPa in shear over half the thread area (guess) |
| Printed post, 66 mm2, pulled across the layers | about 1.3 kN at 20 MPa (guess) |

The printed post would have about 2.4 times the front load, on guessed strengths. That isn't enough to skip the test.

## Consequences

- Strips 5 mm thick, or a foot screw within a few mm of the front post so the strip hardly bends.
- Front posts: metal insert or through-bolt. The rear ones are lightly loaded.
- **Test of the whole path:** the assembled head, feet, strips, spine and shell, lifted with 1.2 kN and held for a minute. The two front screws together see about 920 N of that, 460 N each.
- **Before that, one post alone:** one printed post in the final material and print direction, with its wall and web, pulled along the screw. Hold 920 N (twice the 460 N on one front screw) for a minute, then pull until it breaks. Three samples. Repeat one at 60 C.
- Not covered: how the lifting force gets into the shell, the shell wall itself, ageing, and the mini.

## gryp's new feet

Each foot is now 5 mm metal, x -10 to 26.5, z 48.5 to 53.5, and reaches over the front post. So it replaces my strip.

- **It must end at y 47, not 50,** above z 50.5. The web under my front post comes down there: at y 50 the foot runs into it by 0.3 mm. Between y 47 and 50 it may be 2 mm thick, up to z 50.5. The mesh check found this; the numbers check had left out the lower part of that web.

- One screw goes through foot and spine ear into the front post at (22, +-46). **It should be M4, not M3,** because the post is made for M4.
- Bolted straight to the post, the foot is much stiffer than the printed plate behind it. Until that's calculated, count the whole **600 N on each front screw**, not 460.
- With that, no strip is needed to the rear posts. The single-post test goes up to 1,200 N, twice that load. The test of the whole path stays at 1.2 kN.
- The printed post was estimated at about 1.1 kN, so a thread in plastic probably fails this test. The front gets a through-bolt instead, see below.
- With that change the foot has at least 1.7 mm to the shell by the mesh, and the neck wires fit in the numbers check.

## Front screws: through-bolt, not a thread in plastic

At (22, +-46), one M4 per side, not drawn yet:

- From below: cap head, gryp's foot (5 mm, z 48.5 to 53.5), spine ear (to z 56), printed post (z 56 to 70), 10 mm washer, nut. The hole through the post becomes 4.4 mm instead of the 3.5 mm pilot.
- Lifting pulls the foot down and the shell up, so the washer presses the post together. The layers aren't pulled apart there, which was the weak spot.
- Pressure under a 10 mm washer: about 9 MPa at 600 N and 19 MPa in the 1,200 N test. By hand, a printed PC post should hold that.
- The load then goes sideways through the webs into the wall. At 600 N the 2.5 mm webs see about 9 MPa. With 4 mm it would be about 6.
- The nut and washer have to be in place before the inside goes in: a pocket on top of the post that keeps the nut from turning. They reach about z 75. To be checked in both put-in checks once drawn.
- The bottom plate needs an opening under each head for the screw and the driver.
- A pressed or melted-in insert isn't planned. The 1,200 N single-post test stays.
