# kywy

A kiwi-congruent desk biped: an egg on legs with a long bill. Design stage only. Every image is a render; nothing is built or ordered.

## Look (v2)

Microduck shows its skeleton and colour-blocks a duck head. kywy goes the other way: **one big egg shell that hides everything**, with honest mechanics only below it.

- **The egg:** a warm-paper cap over a warm-black belly, split by one tilted seam. No wings, no tail, no neck: the egg is the bird.
- **The head:** a smaller paper egg pressed into the front, with two black dot eyes.
- **The bill:** long and warm black. **Its tip is the one orange accent, the pilot light.** It is also the working end (see below).
- **The legs:** exposed servos in warm black, with paper toes that match the cap.
- **Size and servos:** 241 mm standing, 13 servos (5 per leg, plus neck pitch, head pitch and head yaw).

Renders: `renders/kywy-34.png`, `kywy-side.png`, `kywy-front.png` and `kywy-dance-34.png` (the probe pose). To regenerate them:
`uv run --with numpy --with trimesh --with scipy --with matplotlib --with pillow --with shapely python render.py`

## Semi-useful: what the bill could do

A real kiwi probes soil with a bill that has its nostrils at the tip. These ideas keep to that.

| idea | what it does | extra hardware | fit |
|---|---|---|---|
| **plant probe** | Pushes its bill into a desk plant's pot and reads soil moisture. When the plant is dry it taps the desk and looks at you. | capacitive moisture pad in the bill tip, about $1 | the best fit: it's literally what kiwis do |
| **focus timer** | Sits still during a pomodoro, taps twice when it ends, then waddles in place for a break. | none | software only |
| **nudge** | Taps the desk for a calendar event or a long-running build, and turns its head toward you. | none (Wi-Fi) | cheap, and good in videos |
| **phone tapper** | A capacitive bill tip taps a phone lying on the desk: skip a track, answer a call. Never 2FA or payments. | conductive tip | a party trick |
| **bill light** | The orange tip doubles as a warm night light or status light (green CI, red CI). | an LED in the tip | nearly free |
| **sniff** | A gas/VOC sensor in the bill tip, "kywy smells your coffee", or CO₂ to remind you to open a window. | SCD40-class sensor, about $15 | useful, but it adds cost |
| **learn to walk** | An open RL walking stack (Open Duck / microduck lineage), so kids and makers can train their own gait. | none | the community hook |

Recommendation: ship **plant probe + focus timer + bill light** as the "useful" story. All three run on the same MCU and cost about $2 extra. The bill tip carries the moisture pad and the pilot-light LED. Keep the phone tapper and sniff as add-ons or ideas for the community.

## Still open

- **Sizing:** torque against the LX-225. Its specs are still from resellers only.
- **Electronics:** the bill-tip sensor and LED need a cable run through the head-yaw joint.
- **Probe reach:** in the probe pose the bill tip doesn't reach desk height yet. It needs more neck range or a lower head.
- **BOM and price:** not done yet. Pollen's microduck sells for $399.
