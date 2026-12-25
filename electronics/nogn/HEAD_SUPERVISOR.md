# The head's supervisor

**Requirement and design, 2026-12-22. No code yet, nothing tested.** nogn owns it for now (coordinator). It covers what runs on the head's computer. The walking software itself is rose's, see `body/WALKING-SOFTWARE.md`. Code will be in Rust.

## Requirement

1. **The heartbeat comes only from the control loop.** The supervisor's own sign of life for a restart is a different line, see `HEAD_LFP.md`. The loop raises its counter once per cycle, and only after it has checked all of this in that same cycle:
   - every input it needs is fresh: at most 20 ms old, right checksum, sequence moved on
   - its own timing holds
   - its commands were handed to the CAN bus, and the bus took the previous ones
   - **Every motion target to nerv carries a counter and a checksum,** also while the robot stands still (nerv, 2026-12-22, proposed). 50 ms without a valid new one count as "head gone", even with a good heartbeat on CAN. A healthy head may never leave gaps anywhere near that: bench row 111.
2. **No other thread, timer or program may raise the counter** or drive the ESTOP toggle.
3. **Nothing in the loop can wait for storage, logging, network, or another program.**
4. **After the start the loop doesn't need the disk any more.** It runs on with the disk dead, pulled or full.
5. **A dead disk leads to a controlled sit while the head still works.** Not to a stopped heartbeat: from a half step nerv can only damp then, and the robot falls.
6. **If the supervisor dies, walking ends in order.** If the loop dies, the heartbeat stops. Neither can hide the other.
7. **The head never sends a frame to a motor of the neck.** It asks nerv for an angle (gryp, nerv).
8. **None of this replaces a hardware protection.** `U37`, `U36`, the ESTOP line and nerv's own limits hold whatever the computer does.

## Two kinds of fault

| | The loop can't be trusted | The loop works, something else doesn't |
|---|---|---|
| Examples | sensor old, cycle too long, commands not taken, loop hung or crashed | disk dead, log full, cameras gone, supervisor gone, memory short, too hot |
| Counter | stops at once | goes on |
| Who acts | `U37` after 40 ms, nerv after 50 ms | the loop itself: finish the step, feet side by side, sit |
| In mid-step | **the robot falls into the support** | it sits in order |

**So a fault goes in the left column only if the loop really can't steer any more.** Everything else goes right.

**What must be fresh (rose, 2026-12-22, on paper; `body/WALKING-SOFTWARE.md`, PR #177).** Walking and standing alike, until "sit finished" with the leg motors off:

| Input | Oldest | If older |
|---|---|---|
| tilt sensor in the body | 20 ms | left: counter stops |
| position and speed of every leg and waist motor | 20 ms | left |
| foot contact, if the gait needs it | 20 ms | right if the step can be finished without it, otherwise left |
| next step from the policy | two of its own cycles | the same. **So left in mid-step,** because the loop has nothing else to finish the step |
| pack voltage, nerv's currents | 200 ms | right; count with the lowest voltage allowed until then |
| nerv's status, the supervisor's word | 200 ms | right |
| pack data | 1 s | right |
| arm and neck motors | 200 ms | right |

**What backs the 20 ms:** in rose's simulation getting up and standing still work with a tilt reading 80 ms old (6 of 6); at 100 ms one of 6 kept swaying. For walking there is no simulation, so 20 ms is a cautious guess.

**"End walking" in other moments (rose):** while getting up: finish the rise, stand, then sit. While sitting down: finish the sit.

## Design

**Changing (nerv, rose, 2026-12-22, proposed): nerv runs getting up and sitting down itself,** from a stored path, and ignores the head's joint angles meanwhile. Reason: in rose's simulation wrong angles from the head for 200 ms tipped the robot over in 42 to 60 of 100 runs. The head then only sends a word, `0x012` byte 1: 0 nothing, 1 get up, 2 go on, 3 stop, 4 sit. Where this file says the loop does the sit, it will ask for it. Not rewritten yet, waits for nerv and rose.
- A dead or hung loop is covered by the heartbeat within 50 ms: `U37` says stop 40 to 41 ms after the last count. So "go on" may count as missing after 300 ms.
- **Agreed with nerv (`02eed668` on #50):** a new word goes out at once, not at the next 100 ms. "Get up" counts only from sitting and only after a 0, so a stuck value can't start it again. "Arm blocked" (bit 2) wins over "sit". nerv answers in `0x011`, bits 10-11 of the value in bytes 1-2: 0 none, 1 running, 2 stopped halfway, 3 getting up finished. "Sit finished" stays byte 0, bit 0, and the head's shutdown waits for that one. What "stop" does halfway is open between nerv and rose.

| Part | Core and priority | Does | May wait for |
|---|---|---|---|
| **Control loop** | own core, top real-time priority | sensors, balance, commands, counter, ESTOP toggle, the sit | nothing but its own 5 ms clock and the sensor bus, with a time limit |
| **Supervisor** | another core, lower real-time priority | collects states, decides "may walk", "end walking", "shut down" | nothing on the disk |
| **Disk check** | normal | writes and syncs a small file every 0.5 s, writes the logs | the disk, for ever if need be |
| Cameras, speech, arm policy | normal | | anything |

**Control loop, each 5 ms:**
1. Read the sensors. Too old: keep the last commands for this cycle, don't raise the counter.
2. Read the supervisor's word: a plain value in shared memory with a sequence. Never a lock.
3. Calculate, limit, send.
4. Check: inputs fresh, last cycle at most 20 ms ago, bus took the last commands, result finite and within limits.
5. All right: raise the counter once and send it to `U37`, and move the ESTOP toggle. Otherwise neither.
6. **Send the message to nerv with "squatting", "wants to get up or walk" and "arm blocked, don't sit" (`0x012`, bits 0 to 2), every 100 ms** (rose, nerv). Bit 2 goes out in the same message in which the loop stops a sit because of an arm. The supervisor may fill in the wish, but the loop sends it and sets "squatting" 0.2 s before its own sit. If only the supervisor sent it, a sit after its death would go unannounced, and after 300 ms nerv would hold the arms still while they have to move out of the legs' way.
7. Put one record into a fixed ring in memory. Full: the oldest is overwritten. The disk check empties it, or doesn't.

**The loop decides on the sit by itself.** The supervisor's word is "walking allowed until" a time 200 ms ahead, renewed every 50 ms. If it isn't renewed, the loop ends walking. So a hung supervisor, a crashed one and a "no" all lead to the same thing.

**Timing**

| | |
|---|---|
| Cycle | 5 ms |
| Longest pause that still counts | 20 ms |
| Over 7 ms five times within 1 s | end walking, in order |
| `U37` goes to stop | 40 ms without a new count |
| nerv acts | 50 ms |

5 ms and 20 ms are rose's, 7 ms and "five times" are mine. All to be measured on a real module.

**Free of the disk after the start:**
- Program, libraries, policy weights and all buffers are loaded, touched once and locked in memory before the loop may raise its first count. No swap.
- Every file, socket and device it needs is open by then. It opens, starts and loads nothing later.
- No memory allocation, no log call, no system service in the loop.
- The sit is part of the loop's own program, with its data in memory. So is the request to `U36` for a shutdown.
- **The graphics part may freeze at any time, also after a dead disk, and the loop must not care** (coordinator). The walking controller runs on the processor, see "If the graphics part freezes". The loop takes only a wish for speed and direction from the graphics part and never waits for it. No call into the graphics driver from the loop's thread.
- **If the whole machine hangs, the missing heartbeat stops the robot.**

## If the graphics part freezes

**Requirement: the walking controller runs on the processor, inside the control loop** (coordinator, rose, 2026-12-22). Then the graphics part isn't needed for walking, and nothing has to take over. No such controller exists yet.

- **At most 1 ms for the network, longest time and not average, on the real module.** The rest of the 5 ms is for sensors, limits and CAN. It's a requirement for the training, from the start.
- **It runs in every fourth cycle, 50 times a second** (rose). So "two of its own cycles" is 40 ms.
- **No camera input.** Cameras and everything else on the graphics part only give it a wish: speed and direction. **Wish older than 200 ms: end walking, in order.** The 200 ms are my proposal.
- **A result that isn't finite or lies outside the limits, or a network that hangs:** the counter stops, left column. It runs inside the loop, so a hang stops the loop as well.

| Network, by hand (rose), 1 billion operations a second on one core | Time |
|---|---|
| about 80 inputs, layers of 512, 256, 128 | about 0.4 ms, fits |
| the last 15 readings as input, layers of 1024, 512, 256 | about 3.8 ms, doesn't fit |

**Fallback B, only if a measured network doesn't fit:** a small stand-and-sit controller on the processor, always ready. Its hard part is finishing any step, not the time to take over. Whether a robot in mid-step can be caught after 45 ms on old targets isn't known; standing on one foot, a tipping error grows by about a fifth in that time (rose, rough).

**For B, my numbers:**

| | |
|---|---|
| Runs | all the time, inside the control loop, every 5 ms, on the same inputs. Its output is thrown away until it's needed, so there is nothing to start or load |
| Takes over | in the first cycle in which the newest walking result is older than two of its own cycles (rose), 40 ms at most, or not finite, or outside the limits. So 45 ms after the last good result at the latest **[C]** |
| Until then | the last good targets stay, the counter goes on |
| After that | finish the step if one foot is in the air, feet side by side, stand, sit. Never a new step |
| Way back | none by itself. Only after "sit finished", and a person enables again |
| Calculating time | under 1 ms at worst, together with everything else in the loop under 5 ms |
| Counter | goes on as long as this controller has fresh inputs and its commands go out |

- **Inputs it may use:** tilt sensor and gyro, joint angles, speeds and torques from the motors, nerv's status and voltage, foot contact worked out from these. The last good walking result only to know which foot is in the air.
- **Not allowed:** cameras, anything from the graphics part, disk, network, other programs, memory that has to be requested first.
- **If one of its inputs is old too,** nothing is left that can steer: the counter stops, and nerv acts at 50 ms.
- **Test:** graphics driver frozen at 100 different moments of a step, first in simulation, then in the support (bench row 95). Passes if it never falls in simulation, no count is missed and the switch-over takes at most 45 ms.
- **Before B is chosen,** rose has to simulate that catch.

## Ethernet to the body gone, everything else alive

**The loop doesn't need it to steer.** Joint angles, tilt and targets are planned on the neck's CAN, so this belongs in the right column above: finish the step, feet side by side, sit. Asked by the coordinator, 2026-12-22. **rose agrees, nerv still has to.** Finishing a step and standing takes about 2 to 3 s, with the sit about 10 s (rose, guess).

- **CAN runs through other parts:** own chips and own wires, not through `U851` or `U850`. They share only +3V3_S2, and `U52` keeps a broken `U851` from pulling that down.
- **What it costs on the bus [C]:** 18 frames every 5 ms, 135 bits each at worst, are 2.4 ms at 1 Mbit/s, so 49 %. rose counted 47 %, before status, pack, arms and repeats.
- **Plan (coordinator, 2026-12-22, on the condition that rose confirms 10 ms; so far only for sitting and standing up, see below): the same frames over CAN every 10 ms, always, and every 5 ms over Ethernet as well.** On CAN every 5 ms is too much, the neck's two motors share that bus. nerv's sum: 49 % for our 18 frames, 10 to 13 % for the neck motors, about 2 % for heartbeat and status, 64 % in all. **Every 10 ms: about 39 %.** CAN FD isn't possible there, the RobStride motors don't understand it.
- **Is 10 ms enough? (rose, simulated, 2026-12-22, first runs of a series of 40)**
  - *Sitting down and standing up:* yes so far. 10 of 10 runs, the same as with 5 ms. With 10 ms more delay 8 of 9, with 30 ms more 8 of 9 but at the 22 A current limit, so that's too much.
  - *Finishing a step, and walking:* **not known.** There's no walking simulation of the mini yet. It has to run with targets and joint angles every 10 ms.
  - **Until that's shown, no walking without Ethernet.** If Ethernet goes in mid-step: finish the step, stand, sit. Whether the step can be finished at 10 ms isn't shown either, so walking stays in the support.
- **One counter for both ways.** The same target carries the same number on CAN and on Ethernet, plus the head's own start number, one higher at each start of the control loop. nerv takes the newest valid one. **A new start number means for nerv: head restarted, sit, wait for a person's press.** Old numbers then can't win.
- **The start number has to survive a loss of power,** so the loop writes it to the SSD before the first target. If it can't, no targets.
- **Targets always go over CAN, never only over Ethernet.** Then nothing has to switch over in mid-step. nerv's 50 ms count from the last valid target on either way.
- **If the damage takes CAN too,** for example a crushed neck cable, 50 ms stay as the last step, and the robot falls into the support.
- **Report:** adapter `U850` gone from USB for 2 s while the head runs: "Ethernet to the body is gone until the head is restarted", over CAN and on the head. That's how a switched-off `U52` shows. `U850` there but no link: "no Ethernet link to the body", a cable or nerv. No new walking in both cases until a person has seen to it.

## nerv gone, and back

Coordinator and nerv, 2026-12-22. The head has its own cells, so it can be awake while nerv is off or restarts.

1. **Joint data from nerv older than 20 ms: no more targets,** at once. The loop can't steer without them. Only the `0x011` message missing for 300 ms, joint data still fresh: finish the step, feet side by side.
2. **"Body gone" is stored.** It isn't cleared by nerv's messages coming back.
3. **Everything old is thrown away:** queued targets, the running movement, remote and speech commands, and everything received before the clearance in step 5.
4. **A fast restart counts too:** nerv sends a number that changes at each of its starts. A new number has the same effect as silence. nerv agrees: a second status message `0x013` (*proposed*), every 100 ms and at once on a change. Bytes 0-1 start number, 2-3 presses that enabled the robot since then, 4 port 5 (0 on, 1 off, 2 trying again, 3 off until a person comes), 5-7 version, sequence, checksum.
5. **Cleared only by a new press by a person at nerv,** after it came back. nerv sends a counter of presses; it has to be higher than at the moment of the fault, or the start number is new and the counter over 0. A press before that doesn't count. **After a fall the press alone isn't enough** (rose): the robot stays off until a person has checked it, and says so.
6. **Then the loop starts from the measured pose,** standing or sitting still. Any movement needs a fresh command.

nerv itself comes up with both stops set and needs a press. So two sides hold it. `U37` allows "run" only after a second of fresh counters.
Bench row 114.

## Disk

- **Dead means:** a write or sync takes over 1 s or returns an error, the file system turned read-only, or the drive left the bus. The disk check stamps each success with a time. **The supervisor only looks at the age of that stamp,** so a check that hangs in the kernel counts as dead too.
- **Full** counts as a warning first (under 1 GB), then as dead.
- **Then:** no new walking. If walking: finish the step, feet side by side, sit. At the latest 1.5 s after the disk died the loop knows **[C]**: 0.5 s until the next write, 1 s of waiting. **Fine for the balance (rose),** the loop steers normally meanwhile. At 0.2 m/s the robot goes about half a metre further, which the support has to allow. The sit takes about 3 s more, and power stays on for 4 s after it starts.
- **After "sit finished":** the head stays on and says "storage failed". It doesn't restart by itself, because it couldn't start again.
- **Shutdown with a dead disk:** a normal shutdown may hang, because its programs can't be loaded. The loop's program then asks `U36` for the cut itself, over the line it has open since the start, and only after "sit finished". `U36` doesn't wait for the disk.
- **Logs of the last minutes are lost** then, except for what fits into nerv's messages. Accepted, the alternative would be to wait for the disk.

## What must be true for "may walk"

All of it, each at most 200 ms old in the supervisor, pack data at most 1 s:

- pack message to nerv: bits 0 and 2 (`HEAD_POWER.md`)
- **"48 V good" counts only while the pack also reports no current out of it.** A dead `U3` can hold the signal at "good" for up to 4 s without a 12 V rail (`SAFETY_LATCH.md`). If the two disagree: as with 48 V gone
- **`U37` reports a fault (bit 2): the module stops its ESTOP toggle at once.** That is the second way to take 48 V off `R837`
- 20 W mode read back, all start tests passed, no message from `U36` that ends walking
- **all cameras deliver pictures.** A missing camera is a fault and ends walking, in order (coordinator, 2026-12-22, first asked for the old camera receiver's supply)
- nerv's status fresh, no sit, no motors off. Neck state "hold only", "limp" or missing: no turns, but walking may go on
- disk alive, over 1 GB free, loop on time for the last 10 s
- real-time set-up checked at the start: own core, priority, memory locked

One missing: the loop ends walking. **A person has to enable again.**

## When the 48 V goes

The supervisor brings the pack's current below 7 A within 3 s (`HEAD_POWER.md`, "Less load once the 48 V is gone"): speakers and microphones off, 20 W mode, mode read back, current read from the pack's own frame. Still 7 A or more after 3 s, or no current reading for 1 s: heavy loads off, then sit or shut down, depending on whether nerv says the legs have power. The tables are in `HEAD_POWER.md`. **nerv's messages 300 ms late: the loop ends the step, feet side by side, and stands.** 10 missed in a row, 1 s from the last good one: clean shutdown. The speakers go off in hardware (`Q69`). **The control loop doesn't wait for any of it.** Test: bench row 97. In the cold that comes too late, so the supervisor limits the mode already on 48 V (table "In the cold" there).

## Tests before the first step

| | Test | Passes if |
|---|---|---|
| 1 | SSD made to fail while the loop runs: driver unbound, then an adapter with a switch in its supply. 20 times each, also while a log is written | no missed count, sit requested within 1.5 s plus the step (the robot starts to go down about 9 s later, rose), head stays on |
| 1b | **Disk pulled while the robot stands under the support,** motors on, cameras and arm policy running on the graphics part. Then the graphics driver frozen on purpose | the loop keeps counting and sits in order. If the whole machine hangs: `U37` says stop at 40 to 41 ms, nerv acts at 50 ms |
| 2 | Disk full; file system read-only; a write that hangs for 60 s | the same |
| 3 | Supervisor killed, stopped, and running wild at full load; while walking, standing and getting up | end of walking 200 ms later, no missed count, "squatting" reaches nerv at least 0.2 s before the legs bend |
| 4 | Loop stopped by a debugger, killed, in an endless loop, sensor plug pulled | no further count in every case; `U37` reports stop at 40 to 41 ms |
| 5 | 24 h at full load from cameras, speech, network and disk | longest pause under 20 ms, written down |
| 5b | A network of the first size on one reserved core of the real module, cameras, speech and disk at full load, one hour (rose) | longest time 1 ms or less, written down |
| 6 | Memory filled by another program | that program dies, not the loop |
| 7 | CAN cable pulled and shorted | count stops, although the loop itself runs |

All tests first with the motors off, then in the overhead support.

## Open

- **A stop in mid-step still ends in a fall** (accepted for now, walking stays under the support; rose is asked whether nerv could finish a step).
- **What the loop needs on the neck's CAN (rose, through nerv, 2026-12-22, a proposal):** 12 leg joints, waist and tilt sensor every 5 ms, nothing older than 20 ms counted from the measurement. Arms and neck every 20 ms, up to 200 ms old. nerv packs several joints into each frame: 11 frames up and 7 down, about 47 % of classic CAN at 1 Mbit/s. CAN FD is tried first (bench row 98), packed classic CAN is the fallback. No firmware packs frames yet, and nerv still has to count the motors per CAN line before "all motors read within 1 ms" can be claimed (rose).
- Loop, policy and sensors are rose's. rose has confirmed the split, the 20 ms and that the sit runs inside the loop.
- The pack message `0x010` comes from the supervisor, `0x012` from the loop. **As long as nerv has never had a valid `0x012`,** it holds or damps, doesn't sit by itself and doesn't arm the motors (nerv, 2026-12-22).
- **Counter stops while the robot is getting up:** nerv would start its stored sit from a half-risen pose. Not simulated, on rose's list. Until then it counts as a fall into the support.
- **The walking network doesn't exist,** so its time is only calculated.
- What a dying SSD does to the module's PCIe isn't known. If the module goes down with it, that is a stopped heartbeat, the left column.

## Lean of the head, for nerv to compare (nerv, 2026-12-22, for the program, not written)

Only for walking without the overhead support. **`0x018`, computer to nerv, every 20 ms.** nerv only compares: missing or old means "not compared", never "fine".

| Byte | Content |
|---|---|
| 0-1 | lean forward against gravity, signed, 0.01°, in the head's own axes |
| 2-3 | lean to the side, the same |
| 4 | age of the reading in ms, 255 = older or no reading |
| 5-7 | version, sequence, checksum as in the other messages |

- **Worked out from `U701` alone,** never from nerv's values.
- nerv takes the neck angles off. They come from the motors, so they're wrong after a clutch has slipped. nerv only compares while the position is known.
