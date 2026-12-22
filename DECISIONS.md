# Decisions

**One line per decision: date, what, who, why. A decision that isn't here doesn't exist.** Whoever decides adds it by pull request. If a decision changes, strike the old line through and add a new one, so nobody has to guess which one holds. Details stay in the linked files.

"Lead" is whoever decides on a subject: audit for safety, rose for the body and how it moves. Cam decides on money, orders, looks, outside contact and what gets published.

## Safety: standing rules

These hold until a line below says otherwise. The safety lead (audit) decides whether a condition is met.

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **The first robot is for adults only, on the bench and under the overhead support.** Anything with children near is not allowed | Cam | keeps the first robot small enough to finish |
| 2026-12-22 | **Nobody within reach of the head on the robot, in any pose, motors on or off,** until the protection at the neck has passed a real test | Coordinator | without power the head can fall to its stop and squeeze a finger ([`SIT.md`](body/sit/SIT.md)) |
| 2026-12-22 | **The only exception: taking the head off or pulling the battery.** The robot sits with its straps on, motors and battery off, a brace holds the trunk and a block holds the head before anybody reaches near the neck. **Neither exists yet. Until both are built and tested, no session with a head on the robot** | audit, pose from rose | without power it can't stand, sitting it tips at about 20 N on a slope, and hands can slip |
| 2026-12-22 | **Later the battery may come out with the brace but without the block,** if its handle and a grip for the second hand are at least 200 mm from the nearest gap that can close, with the head in its worst position. Until that's measured on the real part, the line above holds | audit, idea from rose | a hand that slips off then doesn't reach the gap. 200 mm is a judgement, about one hand's length |
| 2026-12-22 | **Mini's flat lock: the bolt may block the latch instead of the lock itself.** Conditions: a latch that isn't fully up is noticed and cuts the head's power; without the latch the head doesn't turn out by itself at 4 Nm, twice the largest load in normal use; the seat contacts open at least 20 ms before the power contacts part, even with one stuck; a stuck seat contact is noticed at the head swap, a stuck bolt at service. Otherwise the bolt has to hold the lock. Holds for the first robot on the bench, looked at again before it walks free. nerv still has to agree | audit, idea from gryp | a bolt on the lock would cost height or width. With this one a broken latch leaves the lock free to turn |
| 2026-12-22 | **Taking the head off: no current when the contacts part, and no contact slides over a neighbour with a different voltage.** The pads are under 10 V within 1 s; with a shorted switch in the head it may take 10 s, and the bolt stays shut until then. The resistor that empties them sits in the head, on the pads; the neck empties its own small capacitors. Every start test shows that the switch opens and the resistor empties. Not seen both seat contacts open for 10 starts: one press and turn before the next | audit, ideas from gryp and nerv | the neck motors' capacitors can keep the pads live |
| 2026-12-22 | **The head's stop line gets no clamp against static. Instead its two transistors are tested one by one after every seating and every power-up,** and nerv doesn't arm before that. Until that program exists, the stop is a switch outside the head | nogn, audit | a shorted clamp would say "run" by itself |
| 2026-12-22 | **Nobody within 1.5 m of the feet while motors are enabled,** in any direction, the person with the stop button included. 2.5 m if the robot holds something | Coordinator | a fall or a swing reaches that far ([`BENCH.md`](body/BENCH.md)) |
| 2026-12-22 | **Nothing gets power without a written procedure and a yes from Cam and from audit** | Cam | nothing has been measured yet |
| 2026-12-22 | **Highest force on a finger: 40 N with adults, 20 N where children can be near.** The peak counts, not the average. Upper bounds, never targets | Coordinator | pain limit from one study of adults, rest is our own judgement ([`LOON.md`](LOON.md)) |
| 2026-12-22 | **On paper the average stays under 20 N until a peak is measured** | Coordinator | the peak can be about twice the average |
| 2026-12-22 | **A hidden fault plus a new one counts as one fault.** It has to stay under the limits too | Coordinator | nobody notices the hidden one before the second comes |
| 2026-12-22 | **A protection that exists only in a program or only in text doesn't count** as the only protection | Coordinator | programs hang, text does nothing |
| 2026-12-22 | **When the next useful fact is a measurement, the owner writes the test and work on paper stops** | Cam | paper figures were corrected again and again |

## Safety: head and neck

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **The nod axis is locked by default.** A person enables it for one session. Locked again at every power-up, after any stop and after every head swap | Coordinator | nobody has to remember it |
| 2026-12-22 | **Nodding ends after 2 hours at most, and after 30 minutes without interaction. No restart:** a person enables it again with the two buttons. The robot's program can't restart either clock | Coordinator | both times are chosen, not calculated |
| 2026-12-22 | **A cut-off in hardware ends too much nod speed,** independent of any program | Coordinator | a clutch limits the motor, not the moving head |
| 2026-12-22 | **Nod at 60°/s, cut-off at 70, never above 80.** Working figure, Cam decides on the look | Coordinator | lower speed, less force, no extra part |
| 2026-12-22 | **No finger closer than 27 mm to the nod axis,** also when it pushes. A soft cover alone doesn't count there | Coordinator | close to the axis the same torque presses hardest |
| 2026-12-22 | **That rule counts wherever a gap can close.** A spot is free if nothing that stands still is within 25 mm of the moving part, in any direction, over the whole travel, or if the gap always stays at 4 mm or less | audit, asked by skul | squeezing a finger takes two surfaces. 25 mm lets a finger through, 4 mm keeps it out |
| 2026-12-22 | **A second chip in the head can lock the nod by itself** | Coordinator | one hung program must not keep it moving |
| 2026-12-22 | **Powered nodding near adults waits for a measured peak force** of 40 N or less, in every run | audit | [#246](https://github.com/muni-works/rose/pull/246) has the test. Parked until the motor exists |
| 2026-12-22 | **No powered nod with people within reach, on the desk either, until the design has passed** the conditions below. That's the state now, no longer the goal | audit | the soft cover that was meant to protect it is out, and a motor that presses slowly gives up to about 58 N, below every cut-off |
| 2026-12-22 | **Goal: the head on the desk turns and nods by motor with people right next to it** | Cam, via skul | "it needs to look around esp while on desk" |
| 2026-12-22 | **To pass on the desk near adults, the head needs both: gaps and force.** Every gap a finger can reach stays at 25 mm or more, or at 4 mm or less, over the whole travel. Within 40 mm of the nod axis without exception; a single spot further out needs audit's yes. And at most 40 N peak anywhere, nodding and turning, measured, limited in hardware, with a stuck clutch or a hung program too. On paper at most 15 N of steady push, gone within 0.5 s. **At most 40°/s,** turning up to 60 if it pushes with 10 N or less. Without power the head doesn't fall, and a person can push it open with at most 20 N | audit, figures from hart | a hand on the desk or round the neck closes a gap the drawing doesn't show. 15 N at 40°/s comes to about 33 N by hand; inertia and the finger's stiffness are guesses |
| 2026-12-22 | **Desk head in a fault: never faster than 50°/s when nodding, never over 40 N. Turning up to 75°/s, but only with at most 0.62 Nm when stuck and at most 30 N on paper,** the delay of the cut-off, the motors' capacitors and the head's own weight included. One failed part may lift one limit only if a second one holds that shares nothing with it. Every start tests each limit alone | audit, asked by nogn and gryp | at 48 V nogn's model gives about 60 N, so the desk needs a lower motor voltage. Planned: 25°/s, cut-off at 30, torque gone within 3 ms. Weigh and swing the real head before 50 is final |
| 2026-12-22 | **Desk head, nod joint: round about the axis with a constant small gap, and a weak clutch.** With it springs that carry the weight, together at most 0.6 Nm. A brake that closes when power goes only if a test shows that the head doesn't stay up by itself. Direction only, not drawn. A slip test at every switch-on instead of a second clutch. With one spring broken at most 0.75 Nm | gryp, limits from audit | close to the axis no force limit is low enough, further out the force limit has to do it. Holds with the base upright only, so the nod is off when the base is lifted or leans |
| 2026-12-22 | **A gap counts from where the finger is, not from a point on the head.** A wedge beside a round joint has to be closed, or open by at least 65 degrees at every finger size from 8 to 20 mm, with a free way out | audit | a flat underside comes closer to a finger that rests on the neck, although the gap looks constant on the head |
| 2026-12-22 | **Turning on the desk is fine on paper** if neck and foot are round and true to the axis, the turn has end stops, and its torque and speed are limited in hardware. **OPEN: turning has no such limit yet** | audit | nothing on the head itself closes, but a wall or a cup next to it can |
| 2026-12-22 | **Cameras are extra protection only.** They may slow the head down or stop it, never make it faster or replace a limit | audit, Coordinator | they can't see under the chin or behind the neck |
| 2026-12-22 | **Order of the desk test:** rods of 4 and 25 mm through every gap without power, then slow pressing on a gauge, then moving hits with the fast sensor from [#246](https://github.com/muni-works/rose/pull/246), then power off, 20 N sideways and loose hair. Nobody within reach | audit | a hand-held gauge can miss the peak |
| 2026-12-22 | **On the first robot a whole hand doesn't have to fit between head and chest** | audit | nobody is within reach there. It counts again before people may be |
| 2026-12-22 | **For heads that people may later get close to: 43.3 mm on paper between head and chest at the hard stops,** 40 for a large man's flat hand and 3.3 of tolerance. With a chin 12 mm longer that means 17 degrees down and 16 back. 20 and 19 only once a 40 mm block slides through freely on the real parts, with 50 N against the stop. **The first robot doesn't need it,** but its hard stops are separate parts that can be swapped | audit, figures from rose | the 37 mm in the source may be rounded by 3. Thumb and fist need more, so the gap alone doesn't make the spot safe |
| 2026-12-22 | **Parked on paper: nod force, friction ring, balance of the head** | Coordinator | only a measurement moves them now |
| 2026-12-22 | **No battery cells in a head near people, in the hand or charging indoors** until the full gas test has passed | Coordinator | a failing cell gives off toxic gas |
| 2026-12-22 | **On its desk base the head must not tip below 20 N,** pushed sideways at its highest point, in the worst pose and direction. On paper at least 22 N. The real one is pushed with a scale before anybody uses it | audit, goal from skul | our own judgement, no standard behind it. The base alone is about 4 kg of steel, so it must not come off a desk easily |

## Safety: arms

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **Near a head no part of the arm moves faster than 0.1 m/s, and it stops at the first touch.** Both are needed. Until that's shown on a bench, only the 1.5 m distance protects people | Coordinator | speed covers the hit, the stop covers the press |
| 2026-12-22 | **J1 and J2 run in position mode (CSP) for the first tests, nobody within reach of the arm.** Near a head only operation control mode counts, and only after a bench test shows that the motor limits its own speed there. If it doesn't, the arm doesn't move near a head | audit | in CSP the motor itself limits the speed, but only the other mode can let go after a touch |
| 2026-12-22 | **In normal use the arm doesn't touch the robot's own head** | Coordinator | a push goes straight to the neck |

## Safety: power

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **nerv's main breaker: a clamp from ground to each gate pad (15 V TVS plus diode), with a PNP at each pad.** The circuit may be drawn. **No routing until two more runs have passed:** a shorted TVS, and a gate line that broke before the short | audit | simulated with 10 and 20 nH, cold and hot: at most 88.2 V, chip pin at worst -25.1 V |
| 2026-12-22 | **A gate line that breaks at the very moment of a short needs no extra circuit.** After every trip the breaker has to show that it can open before anything is armed | audit | two separate events within microseconds, and hart's trip and fuse stand behind it |
| 2026-12-22 | **OPEN: nerv's ports fail a close short as drawn. No motor on any port until that's solved.** After a hard short on the bus no port is used until each has shown that it switches off and trips | audit | simulated with 10 nH: the chip's pins go to -59 V and -18 V, the sheet allows -30 and -1, and the transistor sees up to 107 V of its 100 |
| 2026-12-22 | **First choice for the ports: a fixed coil of 0.5 uH or more behind each port's clamp, towards the plug.** Not drawn before the simulation is read. The breaker's gate clamp alone isn't enough at the ports | audit | with 0.5 uH in the short's path the same runs show -21.9 V, +27 V, 72 V, and 194 A instead of about 740 |
| 2026-12-22 | **hart HV: the 90 V limit stays. The path of clamp `D25` has at most 10 nH, the whole way round at most 20,** over an unbroken return plane. It has to pass at 20; 30 is run as well | audit, proposal and figures from hart | worked out by hand to about 50 %. Without the plane the bar alone would be far more |
| 2026-12-22 | **hart HV: every earlier pass on voltage or on the transistors' load is withdrawn** until the runs with the whole way round are read | audit | those runs left out the bar, transistors, shunts and clamps, so their voltages are too low |
| 2026-12-22 | **hart HV: distance from `F.Cu` to the plane on `In1.Cu` is 0.30 mm, at most 0.40; thinner is fine down to 0.20.** No slot and no via under the bar or within 3 mm beside it | hart, checked by audit | the bar's share stays at about 5 nH or less. 0.20 can hardly be bought with 2 oz inside: PCBWay lists 0.29 to 0.34 mm (hart). The fab's own figure goes into the order notes |
| 2026-12-22 | **nerv's breaker: everything hanging on the gate supply is designed for at most 40 uA at 125 °C, and may measure at most 50.** Highest measured values added up, at least 5 parts of each type. The readback taps stay. Replaces the fixed 40 uA | audit | 40 was audit's own factor of two. TI guarantees 80 uA from -40 to 125 °C. Over 50 the parts change, not the limit |
| 2026-12-22 | **nerv's breaker: a floating supply of 12 to 13 V feeds the gate supply,** never above 15 V even in a fault, found dead before every arming. The 50 uA stay for the case that it fails | nerv, audit | the parts' sheets allow more leakage than the chip's own supply can be shown to carry |
| 2026-12-22 | **nerv's breaker shows before every arming that it blocks, closes and opens.** Both fast trips are tested after a trip, one per normal start, taking turns | audit, procedure from nerv | its two transistors are in parallel, so a single shorted one means it can't open |
| 2026-12-22 | **torc: three bus clamps in parallel, so one missing clamp does no harm.** Nothing more is drawn before the simulation is read. At the transistor's pins, spike included: at most 90 V with three, at most 100 V with two, up to 59 A; at most 100 V with one, at 45 A. Replaces two clamps | torc, audit | by hand 87, 90 and 96 V, not simulated yet. A circuit that finds a missing clamp would raise every peak by about 1 V |
| 2026-12-22 | **An emergency stop never waits for the drives, and it doesn't lock them.** A drive that goes silent while the others keep running is recorded, not locked | audit, advice from the Coordinator | a lock after every emergency stop would be bypassed |
| 2026-12-22 | **torc's clamps: solder joints measured every 100 operating hours or 6 months. All three replaced** after an overcurrent cut-off, or when a drive went silent on its own | audit | judgement, not calculated. A clamp burnt open inside can't be found with a meter while the others sit beside it |
| 2026-12-22 | **When a port with torc drives has cut off, every drive on it is measured before the port goes on again:** VM to ground without power, then the clamps' service test on all of them, not only on the shorted one. A shorted drive gets three new clamps; still shorted without them, the drive is replaced. nerv keeps the port off, also after a restart, until a person confirms the measurement | audit, idea from torc | the surge that broke one clamp went through the others on that port too |
| 2026-12-22 | **A torc drive that only restarted by its watchdog keeps its clamps.** Only if the watchdog is the sole reset cause, the port didn't trip, nerv was sampling its current the whole time and saw at most 20 A, and no USB was plugged in. Anything not known counts as an event. A second one before the next service: the drive is out until the cause is found. Doesn't count until firmware reports all causes, nerv samples, `U7` stays off after a trip, and the drive itself reports an open `U7` by comparing supply and VM with the motor standing still, shown on the bench | audit, wording from torc | accepted gap: a clamp that shorts for under 0.15 ms or below 20 A and burns open goes unseen. Two are left, and the service test finds it |
| 2026-12-22 | **nerv's 3.3 V line can go to 5 V by one fault (`U6` shorted or `R26` open): `U60` and the overhead support are enough for the first board.** `U60`'s cut-off is tested before the first run with motors and at every service. The board is scrap afterwards. **Before a robot walks without support, a switch in front of `U6` has to cut that voltage off** | audit, found by nerv | the stop works by its own supply, but the processor and other chips are lost |
| 2026-12-22 | **OPEN: how little resistance a pack may have on nerv.** At least 60 mΩ warm and full, and 70 mΩ at its coldest temperature: both provisional, neither proven for 90 V. **No powered test of nerv on a hart HV pack until that's simulated and measured,** warm or cold | audit | earlier runs left out most of the current's path. Even so, with 10 to 20 nH, 60 mΩ gave up to 92.4 V when cold |
| 2026-12-22 | **A motor port that has cut off stays off until a person acts** | Coordinator | the fault may still be there |
| 2026-12-22 | **No single contact may end all braking** | Coordinator | one loose plug must not raise the bus voltage |
| 2026-12-22 | **All motors together push back at most 0.11 J after 60 V,** until nerv's clamps have been measured | audit | the clamps share only partly, and their limit is read from a graph |
| 2026-12-22 | **Panel supply: 5.0 V module (THR 10-4811WI), cut-off at 5.29 to 5.49 V.** Its crowbar has to survive 2 hours on the bench | audit | the blowers never see more than 5.5 V for long |
| 2026-12-22 | **A burning half-on `Q44` on nogn is ended by the heat line,** if the bench shows it within 1 s | audit | the voltage cut can't see that case |
| 2026-12-22 | **A walk ends while every joint can still take the worst sit.** The slow sit after walking isn't shown yet | audit | one ankle motor may not have enough heat reserve left |
| 2026-12-22 | **A sit that isn't simulated (knees outside 20 to 30 degrees, or in mid-step): nerv holds the last angles it measured itself, at most 60 s, and raises an alarm.** A person pulls the support tight from outside the 1.5 m and switches off. If nobody comes, the motors go off and the robot drops into the support. **So no walk without the overhead support set and tested for that drop** | audit, idea from nerv, question from rose | no path has been shown for those poses. 60 s is a judgement |
| 2026-12-22 | **No drop into the support from a held squat, except in the drop test itself, until that test is passed.** After that only with the strap tight and the knees at most 80 degrees | audit, figures from rose | with 20 mm of slack a knee came to 8 mm above the floor in deep squats, simulated without joint friction |
| 2026-12-22 | **Every squat and every sit: one person stays at the winch, outside the 1.5 m, with the stop button in hand.** If the robot stops halfway, they tighten the strap until the load cell shows a pull, then press stop. nerv doesn't wait for a confirmation. Nobody acts for 60 s: motors off. That drop can damage the robot, so padded floor, and nobody within 1.5 m | audit, asked by nerv | holding longer overheats motors or empties the pack. The distance protects people, not the strap |
| 2026-12-22 | **A sit that goes wrong:** head silent, or an arm or waist motor failed: finish the sit. A leg motor limp or jammed: motors off at once. All motors fine but it can't go on: hold, as above. Never back up from halfway | rose, checked by audit | simulated: a limp waist makes no difference, with a limp leg it topples in about 0.6 s |
| 2026-12-22 | **A leg motor fails while standing or in mid-step: all motors off at once too,** as long as the robot is under the overhead support. Looked at again before it walks without | audit, asked by nerv | it falls either way. The drop with everything off is simulated, a fall with stiff joints isn't |
| 2026-12-22 | **nerv's tilt sensor missing, frozen or impossible: all motors off at once,** as long as the robot is under the overhead support. No crouch there. Without the support the crouch comes back into question, with many more simulated starts | audit, asked by nerv | a crouch would sink into the strap halfway and end in a held squat, neither is covered |
| 2026-12-22 | **A real head or a battery in the head only once it's shown that the head touches nothing in every one of these drops,** the ones with 0.3 m of slack included | audit | the figures so far count knees, hands and seat, not the head |
| 2026-12-22 | **OPEN, no firmware for it: what "damping only" does,** until nerv, brake and rose have one answer in one place | Coordinator | three documents disagree |

## Safety: test rigs and parts screwed into motors

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **Screw depth is recalculated from the drawing, never from the text,** and counted from the surface the part sits on | Coordinator | a stop was passed with screws 1 mm deeper than its text said |
| 2026-12-22 | **At most the hole's depth minus 1.5 mm at an output, minus 1.0 at a front or back,** without counting on a washer | audit | a screw that touches the bottom breaks the motor |
| 2026-12-22 | **The stop for the temperature test passes on paper** at `aa0d2d58`, 3.0 mm in the output | audit | recalculated from the drawing |
| 2026-12-22 | **The load box for the 60 V test passes on paper** at `668b6d02`, the circuit only. Ratings, fuses and clamp are still open before anything is bought | audit | read against the makers' sheets |

## Body: how the mini sits and gets up

Simulated only. Details in `body/sit/SIT.md`, newest state in [#192](https://github.com/muni-works/rose/pull/192).

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **Forward falls count as solved,** 0 of 105 random starts. First accepted with the old, fast settings (2.8 s), where 102 sat | Coordinator | those who missed stayed upright, no difference in safety |
| 2026-12-22 | **Accepted for now, not a pass: 101 of 105 sit by the strict rule** with the final settings, 8.4 s on the way down. 0 fall, four miss, two of them still move slowly and don't count as at rest. **The aim stays 103,** and the runs are repeated with the measured friction | Coordinator | simulated, rests on a guessed 2 N.m of joint friction |
| 2026-12-22 | **The sit takes about 8 s on the way down,** not 3 | Coordinator | with little friction a fast one arrives with too much speed and tips forward |
| 2026-12-22 | **End stops at hip, knee and ankle within ±1° of the drawing** | Coordinator | uneven stops tipped a robot over sideways |
| 2026-12-22 | **Left and right stops within 1° of each other. The stop sits directly between the two leg parts, never through the motor's screws, no rubber** | rose, with lymb | the difference is what tips it, and screw holes alone allow almost 1° |
| 2026-12-22 | **Hip stop at 95°,** ankle 45, knee 124 | rose | 99° left too little margin to the toes |
| 2026-12-22 | **Balance on the way down: 0.05 s of tilt-rate correction. Never back to 0.1** | rose | 0.1 made it shake and fall |
| 2026-12-22 | **The final sit has to hold by shape, without power and without friction.** Direction: rests that only touch when the leg is folded, and a small catch at the waist. Not drawn | Coordinator; direction rose | friction changes with wear and warmth |
| 2026-12-22 | **A sitting robot is never left free:** overhead support or a stand | Coordinator | 20 N, a light push, can tip it |
| 2026-12-22 | **Overhead support, standing and walking: at most 50 mm of slack,** measured in the pose the robot is held in. No longer 50 to 100 | rose | at 100 a knee hit the floor in 2 of 168 simulated falls with the taller body. At 50, without any joint friction, the lowest knee stays 119 mm up |
| 2026-12-22 | **A held squat only with the strap tight, so that the load cell shows a pull, and with the knees bent at most 80 degrees.** Deeper is never held. Squat tests with their own written procedure and a dummy head may have more slack while the robot moves | rose, limit of 60 mm from audit | tight, the lowest knee stays 95 mm up in 48 simulated drops without joint friction. With 20 mm of slack only 63, and past 90 degrees less than 60 even when tight |
| 2026-12-22 | **A stiff, hinged bow over the head instead of a spreader bar.** Direction only, not drawn | rose | a bar 0.45 m wide leaves about 6 mm to the head, the bow 57 on paper. A wider bar pulls the eyes too far sideways |
| 2026-12-22 | **No walk before the drop test is passed:** motors off from three held poses, with a dummy head. Knees stay 40 mm above the floor, head 30 mm from line, bow and frame, and nothing is much worse than the figures written down before | rose, on audit's request | only simulated so far, steps in `body/SUPPORT.md` in [#192](https://github.com/muni-works/rose/pull/192) |
| 2026-12-22 | **A person checks the floor before each session,** box 7 in [`PRE_SESSION.md`](PRE_SESSION.md) | rose, nerv, kore | the robot can't measure it well enough |
| 2026-12-22 | **No more sit simulations until joint friction is measured.** Then they run again with that figure | Coordinator | every result so far rests on a guessed friction |

## Body: mountings and places in the mini

On paper, nothing drawn for making. Details in `body/chest-plan/NARROW.md` in [#192](https://github.com/muni-works/rose/pull/192).

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **Both ankle motors of a leg sit on one 4 mm aluminium plate along the shin,** one above the other, 62 mm apart, held by their front with 6 x M3 on 50 mm. Edges turned toward the motors only, 66 mm clear between them if bent, 60 if milled | rose, with lymb | fits the motors, leaves the cranks free, spreads the heat |
| 2026-12-22 | **Test plate for one ankle motor: 60 x 60 x 4 mm** | rose, with lymb and brake | about one motor's share of that shin |
| 2026-12-22 | **Four steel posts, 12 x 6 mm, carry shoulders and neck plate** | rose | enough on paper with lymb's screw places and loads |
| 2026-12-22 | **Power module's tray lies flat behind the neck, its board's tray stands in front of the neck on the left, the panel stands upright on the upper back, left** | rose, with kore and brake | the only arrangement found where all three fit |
| 2026-12-22 | **nerv: 90 x 110 mm at the front** | rose, with nerv | fits, 19 mm to the left post |
| 2026-12-22 | **The neck plate comes off upward with the head off** | rose, with gryp | the neck's catch only comes out with it |
| 2026-12-22 | **OPEN, working basis: neck plate and skin near it.** With skul's slim neck, Cam's best so far but not final: the neck stands on the skin, not sunk in, the plate's top is 19.5 mm below the skin's top, hole 80 in the plate and 84 in the skin, foot 75 across | rose, with gryp | fits on paper; the plate at its old height stuck out of the skin at the sides |
| 2026-12-22 | **OPEN: narrow shoulders** | Cam | picture shown, no answer yet |

## Looks

| Date | Decision | Who | Why |
|---|---|---|---|
| 2026-12-22 | **No ribbed soft cover at the neck.** The protection there gets redrawn | Cam | doesn't like the look |
| 2026-12-22 | **Neck: direction B, flared, one smooth piece.** Best so far: the slim long curve with a 75 mm foot. Not confirmed as final. gryp may draw the inside of the lock on that basis, nothing gets made | Cam; drawing: Coordinator | picked from skul's drawings, then "a more elegant neck" |
| 2026-12-22 | **Chin: 12 mm longer, underside straight and level.** The rest of the head's shell changes once more | Cam, via skul | "12, then let's make the next shell a bit more elegant" |
| 2026-12-22 | **OPEN: gap between chin and neck.** At least 25 mm over the whole travel, or never more than 4. skul checks it once the shell's surface has settled | audit | in between, a finger can get squeezed |
| 2026-12-22 | **Desk base: the flat 20 mm disc.** Replaces "much thinner than 56 mm" | Cam, via skul | chosen from skul's drawings: "2, with a more elegant neck" |
