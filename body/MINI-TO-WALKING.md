# rose mini: what stands between the drawings and a walking robot

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../electronics/BEFORE_FIRST_SESSION.md).

**Nothing on the mini body can be made today.** Most of what blocks it is our own redraw, and most of that can start now. State of 2026-12-22, main at `bf5fe61`, updated the same day for the pelvis.

- **Every frame part has to be redrawn.** Apart from four holes in the neck flange, no metal part has a screw hole. The thigh frame is drawn as five separate pieces and the shin as three, with gaps between them.
- **Covers can wait.** The robot can take its first steps without them, and they need the most vcad help.
- **Everything made with vcad's cuts or joins stays do-not-make,** with or without a warning from vcad. It can export a wrong shape silently. Each file has to be compared with its drawing, and only that exact file counts.

## Decisions that hold up work
| Who | Decision | Holds up | Suggested |
|---|---|---|---|
| Cam | Motor that turns the leg at the hip | thigh frame, thigh covers | C, the RS06 |
| done | Chest shape: **Cam picked E** on 2026-12-22. The depth can still grow by up to 20 mm for the battery | torso frame, battery and board mounts, chest cover | settled. A to D are closed |
| Cam | Shoulder motor | torso side rails, arms | **decided: RS02.** The chest has to carry its heat away with both arms loaded, otherwise arms down after about a minute |
| Cam | Neck layout | neck flange, chest top | not needed for first steps |
| Coordinator | First steps without covers, head and arms, with weights in their place? | the order below | **decided: yes.** The weights go where the real parts sit. The computer rides on the torso or beside the robot |
| Cam | Buy one RS06, one RS02 and one RS00 to measure first? | cutting any metal | yes: nobody has measured a real motor |

## Safety: walk only under an overhead support
Until the robot is proven to get down safely when its head computer dies, **it walks only under an overhead support that can carry its whole weight.** What that support has to do: [`SUPPORT.md`](SUPPORT.md).
- **If the head stops in mid-step, the robot falls.** nerv can then only hold or damp the joints; the stored squat needs both feet side by side. The support has to catch it.
- **This stays so until a way to get down from mid-step is proven.** An idea to simulate later: a short fixed routine on nerv that puts the swinging foot down, brings the feet side by side and then sits, using only what nerv measures itself. Nothing of it exists yet.
- **The lifting point isn't drawn.** It has to be on the torso frame, for the mini and the full body. It waits for the chest layout.
- **Never lift the robot by its head.** The neck is made to come apart.

**Before it walks or sits without the support, all of this is needed.** None of it is done:
1. A way to get down from mid-step when the head stops, proven.
2. **A number for the load in a fall,** from a drop test or a measured impact. So far there's only an average of about 4.4 kN by hand; the peak is higher. See [`chest-plan/PLAN.md`](chest-plan/PLAN.md).
3. **A warning that still sounds with the battery or its lead gone and the head silent,** such as a buzzer with its own small supply on the panel board. Test: pull the battery's lead, and it must be heard. It needs an opening for the sound.
4. A test with a dummy battery that no edge, screw or broken rail is pushed into it in a fall.
5. **An answer for the battery switching itself off in mid-step.** Any one of a dozen or so small parts in the pack's new protection can do that when it fails, without a warning (hart, from audit). Then the robot falls, whatever the software does.
6. A way to sit down with the arms forward or something in the hands. For now it sits only with the upper arms hanging or up to 30 degrees forward and nothing in the hands (coordinator). **Nor with somebody holding its hand:** in simulation it then mostly falls. A blocked arm has to go limp ([`sit/SIT.md`](sit/SIT.md)).
7. An answer for a robot left standing: nerv's timer cuts the legs 60 to 69 s after the head goes silent, also when the robot can't sit because an arm is blocked.
8. **A jammed leg joint has no way down.** In 108 simulated rises with a hip, knee or ankle jammed it fell in 96 when nerv did nothing, and in 102 when nerv noticed the joint and went back down. For now the support catches that.
   - **A second kind, not simulated: a joint suddenly brakes and no command releases it** (from audit). A short inside its drive lets the turning motor feed itself, so it resists strongly when moved fast and little when moved slowly. Its drive goes silent on CAN in the same moment. Switching the power off doesn't help. It isn't locked, so by hand it still moves, slowly. The other joints should keep their supply, not tested. **For now the support catches that too.** Whether the mini's RobStride drives can fail this way isn't known. To simulate: hip, knee and ankle, sitting down, getting up and in mid-step, and an arm that's touching somebody. That needs the braking torque of the motor in question.
9. **An answer for wrong angles from the head while walking.** For getting up and sitting down nerv uses its own stored path. For walking the angles have to come from the head, and 50 ms of wrong ones can tip it over.
10. **Blowers that stop when nerv is dead.** They run on then, also past a venting battery. Accepted for the first mini under the support, with a person next to it (coordinator). That person switches the pack off with its button, then unplugs it, and charges it the same day. The pack's own cut-off isn't proven yet.
11. **A waist that holds.** The waist deck as drawn fails, the waist motor's bearing has no rating, and the bracket bends from about 0.7 kN from front or back. See [`chest-plan/PLAN.md`](chest-plan/PLAN.md), "Joints and waist".

**With or without the support: after a fall the robot stays off until a person has checked it.** nerv is to notice the fall and hold it off. nerv's plan: tilted more than 60 degrees for 0.5 s, kept through a power cut, cleared only by a person. Not programmed. A fall that ends below 60 degrees, such as onto the knees, isn't noticed.

## The order that gets it walking soonest
"Us" means the rose worker. Steps 1 to 3 can start now.

| Step | Part | What is wrong | Waits for |
|---:|---|---|---|
| 1 | **Pelvis frame** `pelvis-chassis` | redrawn as a flat 3/8" plate, see [`PELVIS.md`](loon/mini/PELVIS.md) | review, a measured motor, vcad |
| 1 | **Waist motor bracket** `pelvis-yaw-cap` | redrawn, now milled; pads for the brake resistors still missing | the same, and nerv's resistor part |
| 1 | **Hip arms** x2 `cnc-hip-arm` | redrawn; inside corner still to be rounded | the same; no usable STEP file yet |
| 2 | **Shin frames** x2 | three loose pieces; stops 20 mm below the knee axis, so it can't reach the knee motor; no ankle motor holes. **Planned, not drawn:** one plate per shin, 4 mm, both RS00 on it by their front (6 x M3 on 50 mm), one above the other, 62 mm apart; edges turned over about 15 mm toward the motors only, 66 mm clear between them if bent (5052-H32), 60 if milled (6061). Strength not calculated | us |
| 2 | **Ankle yokes** x2, **cranks** x4 | no bearings, pins or holes | us |
| 2 | **Foot plates** x2 | no ankle pin holes, no sole | us |
| 2 | **Ankle rods, collars, rod ends** | the rods look usable; the rod ends are bought, not made | the cranks and yokes |
| 3 | **Thigh frames** x2, upper half | loose pieces, no motor holes | us |
| 4 | **Thigh frames** x2, lower half | loose pieces, no mount for the hip-yaw motor | Cam: hip motor. Then us |
| 5 | **Torso side rails** x2 | shoulder motor can't be bolted on; corners stick out of the chest | Cam: chest. Then us |
| 5 | **Torso lower deck** | no holes to the waist motor or the rails | Cam: chest. Then us |
| 5 | **Battery tray, board and brake mounts** | not drawn | Cam: chest; outlines from hart and nerv. Then us |
| 6 | Torso upper deck, neck flange | nothing bolts them together | Cam: neck. Then gryp and us |

**Before cutting any of these:** measure a real motor, get vcad's all-clear for the part, and check the finished drawing against the motor maker's.

## After the first steps
| Part | What is wrong | Waits for |
|---|---|---|
| Pelvis cover | open mesh, 468 open edges | vcad fix, then a new export |
| Chest cover | open mesh, 460 open edges; drawn solid, not hollow | Cam: chest and neck; vcad fix; then us |
| Lower thigh covers x2 | drawn solid; export uses the step that can misplace faces | Cam: hip motor; then us, vcad check |
| Shin covers x2 | drawn solid; same export problem | us, vcad check |
| Upper thigh covers x2 | drawn solid | Cam: hip motor. Then us |
| Waist, ankle and foot covers | drawn solid | us |

**Open before it's a product, not needed for the first steps:** it has to stay put when a child leans on it while it sits. Today 18 to 35 N tips it. A latched parking stand is the best answer on paper: [`sit/SIT.md`](sit/SIT.md), "What it would take to stay put". Any visible change to the foot goes to Cam.

The last motion check had the solid covers blocking the hips: hip pitch reached only -70 to 0 degrees and hip roll 5 degrees inward. It used an older leg length, so it must be rerun with hollow covers.

## Also needed to walk, owned by others
None of these can be ordered today.

| What | State | Owner |
|---|---|---|
| nerv power board | do not order; power copper being redone | nerv |
| Brake resistors and their cut-out | no part chosen; must fit 29 x 28 x 15 mm each | nerv |
| Bus voltage in a fall that pushes every joint | being simulated; must stay under 58 V | multisim, nerv |
| nogn, the brain board | do not order | nogn |
| 216 Wh pack and its electronics | drawings in progress | hart |
| Walking software for the real weight and motor limits | not covered here | coordinator |

Without head, arms and covers the robot is about 9 kg lighter. The walking software must be trained for the weight it really carries, so weights in their place keep the test honest.

## How this was checked
All 39 mini parts were exported to STL and STEP with vcad `510680c3`. For each: open edges, number of separate pieces, through-holes, and whether vcad reported falling back to its mesh method. The mounting faults come from the RobStride manuals; see the top of each `loon/mini/*_mech.loon`. Nothing has been measured on a real part.
