# Mini motor bench: what to measure, in this order

For one RS06, one RS02 and one RS00. **None are bought yet; that is Cam's decision.** No frame part is cut until section 1 is done.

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

## 2. Under power, normal voltage
1. **RS06 holding torque near standstill,** bolted to a plate the size of the real one, with temperature over time. The hip yaw needs 7.3 to 7.7 N.m on average, and the maker gives 8 for a stalled motor.
2. Supply power at known torques, and winding resistance, cold and warm.
3. What the drive does when CAN messages stop, with no load on the output.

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
- Does the drive stop returning power at its 60 V fault, and how fast?
- Does it do anything between 56 and 60 V?

Until this is measured, no design may count on the drive limiting what it returns.
