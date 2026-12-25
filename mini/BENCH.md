# What gets measured on the mini

**Bought motors get no bench tests (Cam, 2026-12-23): published data counts.** Two things are left: the calliper lists, and what is measured on the finished robot in its support.

> **History:** older versions of this page had motor tests for heat, friction, braking and voltages above 58 V, tests with nogn, and gryp's neck, blower and heated box tests. hart, nogn, gryp, audit, the panel board, the chest blowers and the brake plugs no longer exist, so those sections are gone. They stay in git before this change. Older pages that point to "section 2" mean the friction test.

**Keep clear: nobody stands within 1.5 m of the robot's feet, in any direction, while motors are enabled,** the person with the stop button included. **With anything in a hand, at any arm height: nobody within 2.5 m of that shoulder.** Without power the hand may let go. In tests the load is also tied to the arm with a short cord, and it's soft or unbreakable. Where both distances apply, the larger one counts.

## 1. Calipers, no power
**One list per motor: [`../shared/motors/`](../shared/motors/README.md).** Two RS00 are here, the others aren't. Buying them is Cam's decision. No frame part is cut before its motor was measured.

## Open risks, because nobody measures them
| Not known | Best value today | What we do about it |
|---|---|---|
| **Joint friction without power.** The squat that rests without power needs about 2 N.m per joint | RS02 about 0.6 N.m (hint from its data sheet). RS06 and RS00: no figure | Don't count on the unpowered sit. The robot stays in its support, sitting too |
| **How warm the RS06 gets** at knee and hip roll, 10 to 12 N.m on average while walking | the maker's ratings, +-30 % in our sum ([`POWER.md`](power/POWER.md)) | read the motor's own temperature on the finished robot, start with short walks |
| **Whether an unpowered motor brakes itself** | not known | nothing counts on it |
| **What the drive does above 58 V** | not known | nothing counts on it, nerv's brake holds the bus below |
| **How much tilt the waist motor's bearing takes** | 50 to 65 N.m by estimate, about 97 can arrive from one arm (scaled to lymb's 199 N.m at the shoulder) | the rules in [`CHEST.md`](body/CHEST.md), and its play measured after every fall with a raised arm |

**Later, no hurry:** turn one RS06 without power by hand, once with nothing connected and once right after its power was cut, and note whether it gets harder. It shows whether RobStride's own brake does anything. Nothing waits for it.

## 8. Whole robot, under the overhead support
(The number stays, other pages point to it.)

**A separate way to cut the pack, for all first tests** (required by the coordinator). A switch or pull-out plug in the pack lead, outside the robot, within reach of a person who does nothing else. It has to break the full current at 58 V DC, not just carry it. Before each session: pull it once with a small load and check that the motors lose power. The robot's own stop button doesn't replace it.

- **For choosing the part later:** 40 A lasting (nerv's fuse), 58 V DC. A dead short can reach several hundred amps, but the fuse has to break that, not the switch. An ordinary battery plug isn't rated for being pulled under load.

**Before each session, tick [`PRE_SESSION.md`](../PRE_SESSION.md).** One box you can't tick: no session.

**Not before a stop button on a cable exists,** used from outside the 1.5 m circle, or 2.5 m from the shoulder with something in the hand. Test it first, with the motors unloaded: press it, and also pull its plug. Both must stop the robot.

- **Before 48 V goes into the robot: is all its metal joined?** Motors and bearings don't count as a contact between two parts.
  - Rule: every metal part that a person can touch, or that a 48 V wire can chafe on, is joined to the frame by a wire or a screw contact, or insulated from both.
  - **Measure first, on each motor type:** is the motor's housing connected to its minus wire? If it is, this plan has to change, so no bonding wire gets drawn or sized before that.
  - Then, with a four-wire meter: under 0.1 ohm from each foot, each leg part and each arm part to nerv's one tie point, **while every joint moves through its range.** Watch for jumps: a broken strand shows up only in some positions.
  - Again after the first hours of running, after every fall and at every service. That's how a broken bonding wire is found.
- **First the support itself, before the robot goes under it:** steps 1 and 2 in [`SUPPORT.md`](SUPPORT.md), which also has the order of the first squats. Drop 28 kg through the 100 mm of slack, five times: at most 1,850 N. When the 60 s timer or the stop button cuts power in mid-step, the support has to catch the whole robot.
- **Look for cracks in both hip arms,** at the inside corner between leg and foot, with a magnifier and dye: after the first 10 minutes of walking, after 1 hour, then every 5 hours. Also after every fall into the support. The intervals are a guess; the arms are 7075 now, with about 1.6 against fatigue by hand, but the step loads are guessed and 7075 cracks more easily at notches.
- **Open: the waist motor's own bearing** carries the whole chest, up to about 165 N.m of tilt when two raised arms fall (149 simulated with the older 180 N.m per shoulder, scaled to lymb's 199). RobStride gives no rating for it; by estimate it's good for 50 to 65 ([`CHEST.md`](body/CHEST.md)). So one raised arm at a time, only in the support (**right now not at all,** there's no valid support until the handle is calculated and tested), with nothing in the hand. Measure the play with the calliper when new and after every fall with a raised arm ([line 13](../shared/motors/RS02.md)). **That's the old waist.** Once the new chest and hips are built, the 70 x 86 mm bearing at the waist takes this load instead of the motor's. The rule of one raised arm at a time stays until that bearing is calculated with its data sheet.
- **Acceleration at the chest, unfiltered,** from nerv's motion sensor: walking, squatting, getting up, a gentle push. It shows whether the simulated loads are about right.
