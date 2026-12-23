# Mini motor bench: what to measure, in this order

**The most important number: does every joint have at least 2 N.m of friction when its motor has no power?** The squat that lets the robot sit without power depends on it, and so far it's an assumption ([`sit/SIT.md`](sit/SIT.md)). **That's meant to end: the sit gets rests that hold without friction.** Until they exist, the friction counts. To pass, the bench has to show 2.5. Limits for each joint: section 2.

**Keep clear:** a motor on the bench needs the distance in its own section. **For a whole robot, nobody stands within 1.5 m of its feet, in any direction, while motors are enabled,** the person with the stop button included. **With anything in a hand, at any arm height: nobody within 2.5 m of that shoulder.** Without power the hand may let go. In tests the load is also tied to the arm with a short cord, and it's soft or unbreakable. Where both distances apply, the larger one counts. Ends only when the brake test has passed for the motor really used at J2 and it's known whether the gripper holds without power (`arm/build/MINI-POWER.md`).

For one RS06, one RS02 and one RS00. **Two RS00 are here, an RS06 and an RS02 aren't.** Buying them is Cam's decision. No frame part is cut until section 1 is done.

**Also needed:** a USB-CAN adapter (check whether Cam has one), a supply with an adjustable current limit, calipers, a lever arm with known weights, and a way to log speed, voltage and temperature.

## 1. Calipers, no power
All three motors:
- thread depth on every face, hole circles, and their angle from the connector
- ring and output height and diameter; which disc turns
- body and lug length, pin holes, weight
- connector type, and how far a plugged-in connector sticks out

| Motor | Also |
|---|---|
| RS06 | what the unclear "3 +-0.1" on the maker's drawing spans |
| RS02 | play and tilt at the output, with a sideways load. In the waist this bearing carries the whole upper body, up to 72 N.m of tilt |
| RS02 | **side load from the J1 end stop,** as the last test on that motor: 1,300 N, later 1,600 and once 2,200 N sideways on the output, 15 mm in front of the front face, 20 times. Before and after: play, and torque to turn it by hand. RobStride gives no limit for it |

## 2. Under power, normal voltage
1. **RS06 holding torque near standstill,** bolted to a plate the size of the real one, with temperature over time. The hip yaw needs 7.3 to 7.7 N.m on average, and the maker gives 8 for a stalled motor.
   - **The same while turning back and forth,** about +-20 degrees once a second, at 6, 8, 10 and 12 N.m rms, until the temperature stands still or reaches the limit. Knee and hip roll need 10 to 12 while walking, +-30 %, see [`power/POWER.md`](power/POWER.md). **This decides how long the mini may walk.**
   - **From that warm state: one slow sit,** about 10 N.m rms and 15 at most over 14 s. How warm does it get?
   - **The same turning test with an RS00** (ankle) at 3.5, 4.5 and 5.2 N.m rms.
   - **Before that, for each motor: is the temperature it reports real?** Steps: `electronics/brake/BENCH.md` (#222). Required before any sit (coordinator). It can start with an RS00.
2. Supply power at known torques, and winding resistance, cold and warm.
3. What the drive does when CAN messages stop, with no load on the output.
4. **Friction of an unpowered motor, RS06, RS02 and RS00:** torque to start turning and to keep turning, both directions, cold and warm, at several output positions, and again after some hours of running. **The lowest reading counts.**

| Joint | Motor | Simulated with, at the joint | **Pass: lowest reading at the motor** |
|---|---|---:|---:|
| Hip roll, hip pitch, knee | RS06 | 2 N.m | **2.5 N.m** |
| Hip yaw, waist | RS02 | 2 N.m | **2.5 N.m** |
| Ankle pitch and roll | two RS00 through rods | 2 N.m | **1.5 N.m each** |

**How, with lymb's drum (100 mm radius, `arm/build/BRAKE-TEST.md`), motor unpowered and its input open:** no weight on the cord. Pull it with a luggage scale in line with the cord, slowly: 5 cm of cord a second is 0.5 rad/s, stay well below 1.5. Note the pull at which it starts, and the pull that keeps it moving. Both ways round, at eight positions of the output, three times each. **N.m = newtons x 0.1,** so 2.5 N.m is 25 N or 2.5 kg on the scale. lymb needs the second value too, to take friction out of the brake test.

**Don't expect the 2.5 from an RS02:** its no-load current of 0.5 A is worth about 0.6 N.m (lymb, a hint from the data sheet, at full speed and with power). **The sit depends mostly on the hip roll and ankle roll, and those are RS06 and RS00,** so an RS02 alone can't answer it.

- **The pass limit has a quarter on top** for wear, temperature and spread between motors. That quarter is a guess, so measure more than one motor of each type if there is one.
- **Ankles:** the two motors share the load, and as drawn the rods pass on 0.82 of their torque. So 1.5 N.m each gives about 2.5 at the joint.
- **Below the pass limit but above 2 N.m** (1.2 at each ankle motor): don't decide by feel. Rerun the squat with the measured numbers.
- **Below that:** friction rings at hip roll and ankle roll, made to give at least 3 N.m when worn. That only works if every other joint reads at least 1.25 N.m (0.75 at each ankle motor). In simulation that sits in 101 of 105 runs, about half of them with an arm resting on a leg.
- **If the other joints read less than that,** rings at the rolls alone aren't enough, and the squat needs another answer.
- **1.5 N.m everywhere is a fail,** even though 187 of 210 runs sit: in most of them an arm rests on a leg.

## 3. Does an unpowered motor brake itself? (RS02; RS03 when there is one)
Motor bolted down, lever and known weight on the output. Let it fall and log speed and voltage, up to 10 rad/s. **Keep people clear of the lever.** At steady speed, braking torque is weight x lever arm at that angle, minus friction.
1. Motor unplugged from its driver: friction only.
2. Unpowered, `damper` = 0 (the default), supply terminals open. Log the voltage at the terminals.

Later, because these can push the supply voltage up:

3. Unpowered, terminals connected to the bus.
4. Powered, after CAN messages stop.

Nothing in the design counts on this braking.

## 4. Last: above 58 V
**This can destroy the drive.** One motor only, on a current-limited supply, after sections 1 and 2 are done and written down.
- **Steps: `electronics/brake/BENCH.md` (#222).** A second motor drives the tested one, no falling weight (brake, lymb, rose). Top speed 13 rad/s, an assumption, not a simulated fall.
- Does the drive stop returning power at its 60 V fault, and how fast?
- Does it do anything between 56 and 60 V?

Until this is measured, no design may count on the drive limiting what it returns.

## 5. Head computer, with nogn. No motors needed
- **Longest pause of the control loop,** for at least an hour with everything running: cameras, speech, arm policy, logging, network. It must stay under 20 ms; nerv acts at 50.
- **Air temperature in the chest,** once there is one, with pack and brake working. The neck motor is calculated for 60 C, which is an assumption.

## 6. Neck, from gryp. No motor power
- **Tilt motor's bearing, pull test:** a real EL05, held by its case, pulled straight at its output with 360 N for one minute. The head hangs on that bearing when both the bolt and the bracket are broken.
- **Break bolt, shake test:** 5.1 N.m sideways, 10,000 times, on five bolts. **Pass:** none breaks or comes loose.

- **First edge ring, before the neck goes in:** the edge round the neck is its own part, pinned to the neck plate and not part of the chest shell: a hard ring with a soft ring on top. Measure its shape (0.3 mm allowed) and its position to the neck plate (0.5 mm allowed). The ball needs 1.97 mm of gap and has 2.0.

- **Every assembled neck:** a 1.2 mm gauge has to fit between ball and edge all the way round, without pushing the edge aside: its top 13.5 mm is a soft ring that gives way under a finger. Check once more with the ring warm, at 45 °C.
- **Edge round the neck, sagging:** measure its height and outside diameter new, and again after four weeks with the head on, once at room temperature and once warm. If it settles upward or outward, the gap to the nodding head gets smaller. **Pass:** aged and warm, it has grown by at most 0.5 mm outward or upward, in front and behind (gryp). The mini's head nods to 30 degrees at most, that's decided
- **Edge round the neck, knock test:** on a test piece, break the bolt with a knock of 3 J, three times. **Pass:** no loose piece, no sharp edge a finger can reach, nothing fallen into the neck. That goes for the hard ring under the soft one too: by gryp's estimate up to 2 J can reach it. Both rings may be damaged and get replaced after such a knock; the neck plate and the chest shell may not be damaged. Then look at the coil and the strips next to it: with the head nodded down, the coil can touch the ring.
- **Lock with its release button fitted.** Weigh the button's moving parts: 4 g at most. Press at the rod's end: 13 N at most when the lever is fully pressed, and never more than 40 N, however hard the button is pushed. Then knock the test piece as in a forward fall, 200 g measured on it, ten times. **Pass:** the switch SEAT never opens and the latch stays shut. The limits come from hand calculations by gryp and rose.

- **Chest air, both quiet 5 V blowers, before the chest cover is final:** in a printed chest with foam filter, outlet and the neck's wires in, 31 W of heaters and the head's fan running.
  - **Flow and noise of the pair,** with the head straight, looking up 20 degrees and turned to both sides. Expected about 3 CFM and 32 dB(A) at 1 m; only an estimate until there's a maker's sheet. **Pass:** at least 2.5 CFM and at most 35 dB(A). Under 2.5, ask the coordinator.
  - **Air at the neck: at most 10 C above the room.** Both inlets, chest and head, stay within 1 C of the room.
  - **One blower stopped,** with and without the flaps: flow, and air at the neck and leaving the chest. Then both stopped: how fast the chest warms up. One sensor beside nerv, above the battery plug, where the panel's power module may go, one at each shoulder motor and one on the plastic beside it. **Then the rule for dead blowers:** 31 W for one more minute, then 6 W. Expected about 55 C in a 35 C room; the plastic stays at 70 C or below.
  - **Control wire open, shorted to minus and shorted to plus:** the blower must run at full speed each time. Also start current, current when blocked, and whether it starts again by itself.
- **Heated box for nerv's board, before the breaker is final.** No board of ours, no motor. A fake board, 80 x 110 mm, with 11 resistors: 6 W at 12.1 V, 1.1 W of it on the breaker's 40 x 25 mm. In a cardboard channel, 11 mm of air in front and 10 behind, with the air arriving at the breaker first.
  - **Air:** 3 CFM and 2 CFM, each all in front and split front and back. Measured by the time a 30 litre bag takes to fill: 21 and 32 s.
  - **Result:** how much warmer the spot is than the incoming air. **Pass:** at most 28 C, that's 70 C with 42 C air in the chest. Over 38 C the robot would sit down by itself.
  - **Blower off:** time until the spot is 28, 38 and 53 C above the incoming air (70, 80, 95 C in the robot).
  - **If that's too warm:** the same with the front plate 8 and 18 C above the air (50 and 60 C in the robot), with and without the raised spot and its pad.
  - Not covered: 28 A for 5 s, nerv still gives the heat for that.
- **RS06, and every other motor type: current it draws when enabled and commanded to zero,** at 36, 48 and 50 V, and at 5 to 10 V. nerv uses it to notice a hidden fault in a port. We plan with 18 mA. For the RS06 that's a guess; we haven't found the figure in a public manual.
- **Every motor type on 58 V through 2.2 kilohm** (at most 27 mA), output free and then turned by hand: it must neither move nor hold. A double fault in nerv's port test could leave that on a plug after a stop

Keep clear of the line of pull and wear eye protection: parts can fly when something breaks. Details: `arm/tool/neck/BENCH.md`, pull request #70.

## 7. Bonding contacts: 50 A for half a second. No motor power
On a test piece with the real parts: bare plate, 1 mm2 wire, crimped lug, toothed washer, M3 screw at its real torque. Then the same with 20 AWG, and with the chuk's contact ring locked. **Not connected to any motor, board or battery pack.** Use a supply of a few volts that is limited to 50 A and switches off by itself.
1. Measure each contact with a four-wire meter: lug to plate, motor housing to plate, chuk ring to ring.
2. Send 50 A through it for 0.5 s. Let it cool. Do this three times. For the housing, only from housing to plate with the motor unplugged, never through its bearing or connector.
3. Measure again, then shake it and measure once more. For the chuk, also after 1,000 changes.

**Pass:** lug to plate 3 milliohm or less, chuk ring 10 or less, housing to plate under 100. None may rise by more than a fifth, and nothing is burnt, welded or loose. The 3 milliohm, the fifth and the three repeats are lymb's proposals.

## 8. Whole robot, under the overhead support
**A separate way to cut the pack, for all first tests** (required by the coordinator). A switch or pull-out plug in the pack lead, outside the robot, within reach of a person who does nothing else. It has to break the full current at 58 V DC, not just carry it. Before each session: pull it once with a small load and check that the motors lose power. The robot's own stop button doesn't replace it. **This goes for every test on this page that uses a pack.**

- **For choosing the part later:** 40 A lasting (nerv's fuse), 58 V DC. A dead short can reach several hundred amps, but the fuse has to break that, not the switch. An ordinary battery plug isn't rated for being pulled under load.

**Before each session, tick [`PRE_SESSION.md`](../PRE_SESSION.md).** One box you can't tick: no session.

**Not before a stop button on a cable exists,** used from outside the 1.5 m circle, or 2.5 m from the shoulder with something in the hand. Test it first, with the motors unloaded: press it, and also pull its plug. Both must stop the robot.

- **Before 48 V goes into the robot: is all its metal joined?** Motors and bearings don't count as a contact between two parts.
  - Rule: every metal part that a person can touch, or that a 48 V wire can chafe on, is joined to the frame by a wire or a screw contact, or insulated from both.
  - **Measure first, on each motor type:** is the motor's housing connected to its minus wire? If it is, this plan has to change, so no bonding wire gets drawn or sized before that.
  - Then, with a four-wire meter: under 0.1 ohm from each foot, each leg part and each arm part to nerv's one tie point, **while every joint moves through its range.** Watch for jumps: a broken strand shows up only in some positions.
  - Again after the first hours of running, after every fall and at every service. That's how a broken bonding wire is found.
- **First the support itself, before the robot goes under it:** steps 1 and 2 in [`SUPPORT.md`](SUPPORT.md), which also has the order of the first squats. Drop 28 kg through the 100 mm of slack, five times: at most 1,650 N. When the 60 s timer or the stop button cuts power in mid-step, the support has to catch the whole robot.
- **Look for cracks in both hip arms,** at the inside corner between leg and foot, with a magnifier and dye: after the first 10 minutes of walking, after 1 hour, then every 5 hours. Also after every fall into the support. The intervals are a guess; the calculated stress in the corner is above what 6061 takes for long.
- **Open: the waist motor's own bearing** carries the whole chest, up to 149 N.m of tilt when two raised arms fall. RobStride gives no rating for it; by estimate it's good for 50 to 65 ([`CHEST.md`](loon/mini/CHEST.md)). Find a way to test one RS02 for this before the first raised arm.
- **Acceleration at the chest, unfiltered,** from nerv's motion sensor: walking, squatting, getting up, a gentle push. gryp wants to know whether 2 g is a sensible limit for checking the neck's spring.
