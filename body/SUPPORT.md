# Overhead support for the mini

**DO NOT MAKE, DO NOT BUY YET.** This page says what the support has to do. Nothing is designed, ordered or tested. All forces are simulated for a 26 kg robot with a rigid frame, or worked out by hand.

**In short**
- A frame with a clear 0.8 m around the robot, one fixed point above it, and a **stretchy strap with at most 50 mm of slack.** It was 50 to 100 before; with the taller, narrow body a knee touches at 100.
- Every single part in the line carries **1,650 N on its own** as its rated load, at the angle it is really pulled.
- Slow squats: a **winch with its own brake**, cranked from outside the 1.5 m circle while the robot stands still, **hands empty.** **Nobody ever holds the robot's weight or lets strap out by hand.**
- A second, fixed strap catches the robot if the winch slips.

## Drop height, for walking and for holding a pose
**Setting: at most 50 mm of slack, measured with the robot standing, before every session.** Then the trunk drops by up to 150 mm and a knee stays about 70 mm above the floor. Simulated with the narrow body (26.8 kg, lifting eyes about 0.87 m above the floor, anchor 1.0 m above them), motors off, same seven starts and pushes as below, 168 falls per row. Friction in the joints is a guess.

| Slack | Highest pull | Trunk drops | Lowest knee | Lowest hand | Strap tilts against the trunk, sideways / front to back | Touches the floor |
|---|---:|---:|---:|---:|---:|---|
| **50 mm** | 1,107 N | 147 mm | **68 mm** | 237 mm | 14 / 36 degrees | **nothing** |
| 100 mm | 1,313 N | 228 mm | **0** | 141 mm | 22 / 31 | a knee, twice |

Started from standing or from a step, the lowest knee stays at 129 mm. The 68 mm come from the end of a squat.

**So that the head doesn't hit straps or bar** (by hand, from those angles):
- **The spreader bar hangs from the anchor at a fixed length,** at least 0.40 m above the lifting eyes when the straps are tight. The slack is in the two straps below it, or the bar drops onto the head.
- **The straps lean outward by 15 degrees or more,** so the bar is at least 0.45 m wide. That leaves about 25 mm between strap and head in the worst case. **It's tight, and a head that nods or leans in the fall isn't in it.** The test decides.
- **The strap's stretch is measured:** 25 to 50 mm under 100 kg, the whole line.

**When nerv holds a pose** (audit, 2026-12-22: at most 60 s, then motors off): a person takes up the slack with the winch from outside the 1.5 m, then switches off. If nobody comes, it's the drop above.

### Test before the first walk
**Not done. Until it's passed, no walk.** It comes as step 10 of the first tests below. It needs the written procedure and the yes from Cam and audit like every powered run.
- **Robot with a dummy head** of the same size, weight and fixing, both hands empty, padded floor, nobody within 1.5 m. Load cell in the line, two cameras (front and side), a ruler in the picture.
- **Three poses, held by the motors, then off by the stop button:** standing, one foot a step forward with both feet down, squat with the knees at about 85 degrees.
- **Each pose with 20 mm of slack first, then three times with 50.**

| | Pass |
|---|---|
| Lowest point of both knees | at least 40 mm above the floor, every time |
| Dummy head to straps, bar and frame | at least 30 mm, every time |
| Hands, seat | don't touch |
| Pull | at most 1,300 N |
| Afterwards | nothing bent, loose or cracked, strap's stretch unchanged |

If a knee gets lower, less slack, then all of it again. If the head gets closer, a wider or higher bar.

## Falls into the strap, old body
Motors off, pushed at 0.4 m/s in 8 directions, floor friction 0.3 to 2. Seven starts: standing, mid-step (both feet down), on one leg, turning, and 0.9, 1.8 and 2.7 s into the squat. The two walking starts also move forward at 0.3 m/s. 24 falls per start, 168 per row.

| Strap | Slack | Highest pull | Lifting point drops | Swings sideways | What touched the floor |
|---|---|---|---|---|---|
| **30 kN/m** | **50 mm** | **1,070 N** | 144 mm | 302 mm | nothing |
| 30 kN/m | 100 mm | 1,279 N | 234 mm | 322 mm | a knee, 3 times |
| 30 kN/m | 300 mm | 1,432 N | 487 mm | 604 mm | knees and hands often, the seat 19 times |
| stiff, 100 kN/m | 100 mm | **2,149 N** | 222 mm | 357 mm | a knee, 7 times |
| soft, 10 kN/m | 100 mm | 813 N | 264 mm | 339 mm | a knee, twice |
| 30 kN/m + tearing absorber set to 600 N | 100 mm | 600 N | 235 mm | 299 mm | a knee, 5 times |

The drop is counted from the standing height, so squat starts include the squat itself.

- **The stretch matters more than the slack.** 30 kN/m means the whole line stretches 33 mm under 100 kg. Measure it. A stiff steel cable, chain or lifting sling is not allowed on its own.
- **An absorber isn't needed** if the line is stretchy enough. It tore open by at most 39 mm. No product that opens at about 600 N has been found yet, and it would have to be replaced after each fall.
- **Not in the simulation:** the frame bending, a spreader bar with two eyes, the strap wrapping round the head, a second push, faster walking, a person falling against the robot.

## What each part must carry
Highest simulated pull with the allowed strap 1,279 N, times 1.29 for what the simulation leaves out (a guess): **1,650 N rated load.** The rating must be the maker's, with its usual factor of 5 to breaking, so about 8,250 N.

- **One lifting eye and one strap leg must each carry all of it,** because a tilting robot loads one side first.
- **With 300 mm of slack** (second strap, full-speed squat) the pull reaches 1,432 N. That is still under 1,650, but with 15 % to spare instead of 29.
- **Eyes lose rating when pulled sideways.** For one maker's metric eye bolts, pulled at 45 degrees, 30 % is left: M10 gives about 1,880 N, enough. M8 gives about 1,180 N, **not enough.** Straight up, M10 is rated about 6,300 N.
- The chest around the eyes needs the same check. It isn't drawn yet.
- **Two eyes, one each side, and a spreader bar above the head,** so that no strap touches the head or neck. The straps then lean outward about 15 degrees.
- With the absorber the pull stays at 600 N, but the parts keep their 1,650 N: the absorber may be missing or already used.

## The frame
- **Floor: flat and level, checked by a person before each session.** The one wording is box 7 in [`../PRE_SESSION.md`](../PRE_SESSION.md). Why: [`sit/SIT.md`](sit/SIT.md).
- **Fixed point about 1.8 m above the floor:** the lifting points are at about 0.8 m, plus 1.0 m of strap. **With the narrow body it's 0.87 m, so about 1.9 m.** A longer strap swings further.
- **0.8 m clear in every direction** from the point below the anchor, at every height. The body swings up to 0.32 m and the arms stick out. Anything closer gets padding: 50 mm of foam at least, also on the posts behind and beside.
- **Tipping:** the strap pulls at up to 17 degrees from vertical, so up to about 375 N sideways at the top and 1,220 N down.

| Anchor height | Half the width between the feet | Frame weight needed for a margin of 1.5 |
|---|---|---|
| 1.9 m | **0.8 m** | about 12 kg |
| 1.9 m | 0.6 m | about 57 kg |
| 2.08 m | 0.43 m (about the size of the Unitree G1 frame sold by RobotShop) | about 156 kg |

- This takes the highest pull and the largest swing together, which is too strict. It holds for the narrowest direction, for a robot in the middle.
- **So a bought frame of that size isn't enough as it is:** too narrow, and no load rating was given.
- **Wheels locked or removed.** The first walking stays within **0.25 m** of the middle: further out, the strap's slack is used up. Longer walks need a rail or trolley above, which isn't designed.
- **The stop cable** hangs from the top of the frame with a loop of slack. It must not pull on the robot by its weight or when the robot swings.

## Brace for taking off the head or pulling the battery
**Required (audit, 2026-12-22), not drawn, not built. Until brace and block exist, nobody takes a head off a robot or pulls a battery with the head on.** The robot can't stand upright on the straps with its motors off, and a sitting one can tip at 20 N.

**Order:** robot sits, motors and battery off, brace on, block in, only then the head or the battery.

- **It holds the trunk front, back and sideways.** Both straps stay on.
- **It goes on from the side or back,** without anybody reaching between head, neck and chest.
- **Test before use:** pull at shoulder height in every direction with twice the force that head and battery really need to come out, at least 100 N (audit's own figure). The trunk must not tip or slide.
- **It fits the sitting pose:** trunk 10 to 25 degrees forward, up to 8 sideways, simulated figures plus margin. The block at the head has to fit the same range. **Measure the lean on the real robot before anybody relies on the block.**
- **It may only press on frame metal,** not on skin, neck or arms, and must not cover the battery's face, its gas openings or the stop cable's plug. Where it grips is open.

## Strap and winch
| Device | Verdict |
|---|---|
| **Winch with a brake that holds by itself,** hand-cranked | **Yes.** Rated for 1,650 N on the line. If the hand lets go, it stays where it is |
| Fixed strap | Yes, for standing, walking and as the second line |
| Self-locking fall arrester for people | **No.** The US standard covers users of 59 to 140 kg |
| Automatic climbing belay | **No for now.** Some makers allow 10 to 12 kg and up, but it lowers the robot instead of holding it, and it pulls upward all the time. Only with the maker's written agreement |
| Someone holding a rope | **Never** |

**A slow squat goes in steps.** The lifting points sink only 0.23 m in the whole squat, so six steps of about 40 mm are enough:
1. The robot stands still, **both hands empty** (with something in a hand the circle is 2.5 m from the shoulder). Crank out 40 mm, from outside the 1.5 m circle.
2. The robot lowers itself by 40 mm and stops.
3. Look at the load cell, then repeat.

The slack stays between 10 and 50 mm, and nobody has to keep pace with the robot.

**If something fails**
- **The winch jams:** the strap goes tight early and carries the robot. The robot must notice the missing weight or be stopped by the button. Nothing falls.
- **The winch slips or its line breaks:** the second strap catches the robot. It's fixed to its own point on the frame and set 0.3 m longer than the standing height needs, so the robot can sit fully but not fall over. Knees and hands can then touch: padded floor.
- **Power fails in mid-squat:** covered by the falls above, starts at 0.9, 1.8 and 2.7 s.

## Does the strap help too much?
A squat only counts if the robot did it alone. **Load cell in the line, recorded with the motor data.**
- Any pull above **5 N** at any moment (2 % of the weight): the run counts as helped, not as passed. 5 N is a guess at what a cell in this size can resolve.
- Any pull at the end means the robot isn't sitting. At the end the strap must hang visibly loose.

## Order of the first tests
Each step only after the one before has passed.
1. **Support alone.** Hang 170 kg for 10 minutes: nothing bends. Pull sideways at the anchor with 375 N in the narrow direction while the 170 kg hangs: no foot lifts.
2. **Drop 26 kg** through 100 mm of slack, five times. Pull at most 1,650 N each time. Worked out by hand: about 1,520 N at 30 kN/m, about 2,530 N with a stiff strap. A dead weight is harder on the strap than the robot.
3. **Stop button on its cable** tested, as in [`BENCH.md`](BENCH.md), section 8.
4. **Robot hanging, motors off.** Lift it 50 mm, turn it, let it swing gently. Nothing hits the frame, no wire goes tight, no joint is forced past its stop. **Not simulated:** what the limp legs do to their end stops.
5. **Standing, 20 mm of slack.** Motors on, then off by the button.
6. **Slow squats in steps, with most of the weight on the strap.** This needs a soft spring in the line, about 2 kN/m: 180 N then stretches it 90 mm, so the load doesn't jump at every millimetre. The fixed second strap stays beside it.
7. The same with half the weight, then a quarter, then a loose strap.
8. **Powered squat at full speed,** loose strap, 0.3 m of slack, padded floor.
9. **Squat with the power cut at the end,** as the last step. Only after 6 to 8 have passed, several times each.
10. **Drop test before the first walk,** above.
11. Walking.

After every real fall into the strap: check eyes, strap and frame, and look for cracks in the hip arms. Replace the strap if its stretch has changed.

## Still open
- Which frame, winch, strap and load cell. Nothing is chosen or priced.
- The eyes and the chest around them, and the spreader bar.
- A frame that bends: it probably softens the pull but swings longer.
- Falls while someone stands inside the circle. Nobody does while the motors have power.

## Sources
- [ANSI/ASSP Z359.14 questions, MSC](https://www.mscdirect.com/betterMRO/safety/faqs-ansiassp-z35914-2021-safety-requirements-self-retracting-devices-personal-fall-arrest): users of 130 to 310 lb
- [TRUBLUE iQ+](https://headrushtech.com/trublue-iq-plus-auto-belay) and [Perfect Descent](https://perfectdescent.com/?p=2294): smallest user, lowering speed
- [Crosby catalog, p. 417](https://www.thecrosbygroup.com/wp-content/uploads/catalog/2022/en-US/417.pdf) and [lifting point warnings](https://kitocrosby.com/wp-content/uploads/2025/08/17_Warnings-Applications_403_Lifting-Points.pdf): eye bolt ratings and angles
- [Unitree G1 frame, RobotShop](https://www.robotshop.com/products/unitree-g1-gantry-support): size
