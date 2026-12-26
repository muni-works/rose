# rook mini: what stands between the drawings and a walking robot

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../electronics/BEFORE_FIRST_SESSION.md).

**Nothing on the mini body can be made today.** State of 2026-12-23.

**Bow and lugs are dropped (Cam, 2026-12-23). A handle for a hoist replaces them. There is no valid support right now:** [`SUPPORT.md`](SUPPORT.md).

> **History on this page:** hart, audit, the panel board and the chest blowers no longer exist. The battery is a bought pack, the coordinator does the safety review.

- **The frame parts of legs and chest are redrawn** as complete parts with motor mounts and screw holes: [`LEG.md`](body/LEG.md), [`CHEST.md`](body/CHEST.md), [`PELVIS.md`](body/PELVIS.md). What is open in each is listed there.
- **All parts with prices:** [`PARTS.md`](PARTS.md). Most of the metal still needs quotes, so there is no total yet. **Weight:** 27.6 kg, [`MASS.md`](mass/MASS.md).
- **In simulation it walks,** slowly, and takes a moderate shove: [`WALK.md`](walk/WALK.md).
- **Before any metal is cut:** measure one real motor of each type and the real battery, review the drawings, and measure each exported file against its drawing. Only that exact file counts.
- **Covers can wait.** The first steps need none.

## Decisions that hold up work
| Who | Decision | Holds up | Suggested |
|---|---|---|---|
| done | Motor that turns the leg at the hip | | **RS06** (Cam) |
| done | Chest shape: **Cam picked E** on 2026-12-22. The depth can still grow by up to 20 mm for the battery | torso frame, battery and board mounts, chest cover | settled. A to D are closed |
| Cam | Shoulder motor | torso side rails, arms | **decided: RS02.** The chest has to carry its heat away with both arms loaded, otherwise arms down after about a minute |
| Cam | Battery on a tray that is also the hatch in the chest's side? | two screw holes in the uprights | see [`chest_hatch.loon`](https://github.com/muni-works/rook/blob/mini-look-locked-2026-12-25/body/loon/mini/chest_hatch.loon) |
| Coordinator | First steps without covers, head and arms, with weights in their place? | the order below | **decided: yes.** The weights go where the real parts sit. The computer rides on the torso or beside the robot |
| Cam | Buy one RS06, one RS02 and one RS05 to measure with a calliper first? Two RS00 are here | cutting any metal | yes: nobody has measured a real motor |

## Safety: walk only under an overhead support
Until the robot is proven to get down safely when its head computer dies, **it walks only under an overhead support that can carry its whole weight.** What that support has to do: [`SUPPORT.md`](SUPPORT.md).
- **If the head stops in mid-step, the robot falls.** nerv can then only hold or damp the joints; the stored squat needs both feet side by side. The support has to catch it.
- **This stays so until a way to get down from mid-step is proven.** An idea to simulate later: a short fixed routine on nerv that puts the swinging foot down, brings the feet side by side and then sits, using only what nerv measures itself. Nothing of it exists yet.
- **The lifting points** are drawn: a bow over the head and two lugs on the neck plate, see [`SUPPORT.md`](SUPPORT.md), "Bow and lugs". Not built.
- **Never lift the robot by its head.** The neck is made to come apart.

**Before it walks or sits without the support, all of this is needed.** None of it is done:
1. A way to get down from mid-step when the head stops, proven.
2. **A number for the load in a fall,** from a drop test or a measured impact. So far there are only simulated ones, up to 4.3 kN on the chest and 189 N.m on a shoulder: [`WALK.md`](walk/WALK.md).
3. **A warning that still sounds with the battery or its lead gone and the head silent,** such as a buzzer with its own small supply. Nothing is planned for it today. Test: pull the battery's lead, and it must be heard. It needs an opening for the sound.
4. A test with a dummy battery that no edge, screw or broken rail is pushed into it in a fall.
5. **An answer for the battery switching itself off in mid-step.** The bought pack has its own protection, and it can do that without a warning. Then the robot falls, whatever the software does.
6. A way to sit down with the arms forward or something in the hands. For now it sits only with the upper arms hanging or up to 30 degrees forward and nothing in the hands (coordinator). **Nor with somebody holding its hand:** in simulation it then mostly falls. A blocked arm has to go limp ([`sit/SIT.md`](sit/SIT.md)).
7. An answer for a robot left standing: nerv's timer cuts the legs 60 to 69 s after the head goes silent, also when the robot can't sit because an arm is blocked.
8. **A jammed leg joint has no way down.** In 108 simulated rises with a hip, knee or ankle jammed it fell in 96 when nerv did nothing, and in 102 when nerv noticed the joint and went back down. For now the support catches that.
   - **A second kind, not simulated: a joint suddenly brakes and no command releases it.** A short inside its drive lets the turning motor feed itself, so it resists strongly when moved fast and little when moved slowly. Its drive goes silent on CAN in the same moment. Switching the power off doesn't help. It isn't locked, so by hand it still moves, slowly. The other joints should keep their supply, not tested. **For now the support catches that too.** Whether the mini's RobStride drives can fail this way isn't known. To simulate: hip, knee and ankle, sitting down, getting up and in mid-step, and an arm that's touching somebody. That needs the braking torque of the motor in question.
9. **An answer for wrong angles from the head while walking.** For getting up and sitting down nerv uses its own stored path. For walking the angles have to come from the head, and 50 ms of wrong ones can tip it over.
10. **A battery that is cut off for certain.** The pack's own cut-off isn't proven. For the first mini a person opens the separate battery cut-off outside the robot.
11. **A waist that holds.** The waist motor's bearing has no rating, and it takes the whole load of falling arms: up to about 97 N.m for one, about 165 for two at once (both scaled to lymb's 199 N.m at the shoulder). By estimate it's good for 50 to 65. Deck, bracket and rear plate hold by calculation, the last two only in 7075. Once the new chest and hips are built, the 70 x 86 mm bearing at the waist takes this load instead of the motor's. The rule of one raised arm at a time stays until that bearing is calculated with its data sheet. See [`CHEST.md`](body/CHEST.md), [`PELVIS.md`](body/PELVIS.md).

**With or without the support: after a fall the robot stays off until a person has checked it.** nerv is to notice the fall and hold it off. nerv's plan: tilted more than 60 degrees for 0.5 s, kept through a power cut, cleared only by a person. Not programmed. A fall that ends below 60 degrees, such as onto the knees, isn't noticed.

## Before the first powered leg
**Two joints have no metal stop, only a limit in software: hip yaw (45 degrees each way) and ankle roll (20 each way).** Past them the legs hit each other or the ankle's rods collide.
- [ ] **Both limits are written into the motors and read back,** on both legs, before any leg motor is enabled. For the ankle, two motors move pitch and roll together, so the program also has to keep the pair inside the range in [`LEG.md`](body/LEG.md).
- [ ] The torque limits below, too.

## The order that gets it walking soonest
"Us" means the rose worker. Steps 1 to 3 can start now.

| Step | Part | State | Still open |
|---:|---|---|---|
| 1 | Pelvis frame, waist motor bracket, hip arms x2 | drawn | review |
| 2 | Shins, ankle crosses, cranks, rods, foot plates | drawn, rod ends and bushings chosen | review, cable clips |
| 3 | Thighs, upper and lower half | drawn | review |
| 4 | Chest: two uprights, deck, neck plate | drawn | the waist motor's own bearing |

**Before cutting any of these:** measure a real motor, get vcad's all-clear for the part, and check the finished drawing against the motor maker's.

## Testing a raised arm
**Planned (coordinator, 2026-12-23), nothing drawn. Not before the first RS02 has passed its brake check** and the other conditions in [`CHEST.md`](body/CHEST.md), "The waist motor's bearing", are met.
- [ ] **The robot sits. Its legs have no power.** One arm at a time, nothing in the hand.
- [ ] **The support's bow and both lugs are off,** with the short screws in. They would be in the arm's way: [`SUPPORT.md`](SUPPORT.md), "Bow and lugs".
- [ ] **A bracket at the back holds the chest to a fixed post.** It uses the rear screw holes of the lugs and passes under the back of the head. It's a tool, not a robot part. It has to hold an arm hitting its stop, 230 N.m, which would tip a seated robot otherwise. Not drawn, not calculated.
- [ ] lymb has checked the arm swinging backward against bracket and post.
- [ ] Nobody within reach of the arm. Own written procedure.

**Walking with a raised arm** comes only once the robot walks safely without the support.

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
| nerv power board | in work, not to be ordered yet | nerv |
| Battery | bought 48 V pack, 12 cells in series, 145 x 120 x 40 mm; not ordered | coordinator |
| Computer | Orin NX on its carrier board, already there | coordinator |
| Walking software for the real weight and motor limits | only a hand-made one for the simulation | coordinator |
| **Torque limits in the motors:** 26 N.m at hip and knee, 8.5 at the waist, set and read back before enabling. Without them one leg can draw 50 A for a moment and trip its port | not written | coordinator |
| **Folding when it falls:** knees give way, elbows bent, motors soft | simulated only, see [`WALK.md`](walk/WALK.md) | coordinator |

Without head, arms and covers the robot is about 9 kg lighter. The walking software must be trained for the weight it really carries, so weights in their place keep the test honest.

## How this was checked
All 39 mini parts were exported to STL and STEP with vcad `510680c3`. For each: open edges, number of separate pieces, through-holes, and whether vcad reported falling back to its mesh method. The mounting faults come from the RobStride manuals; see the top of each `body/*_mech.loon`. Nothing has been measured on a real part.
