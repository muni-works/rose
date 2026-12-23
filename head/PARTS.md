# Head and neck: parts and weight

State 23 December 2026. Nothing is ordered. Nothing is weighed yet. The neck isn't drawn to the end, so its metal is a guess.

Weights are guesses unless the line says otherwise.

| Part | How many | Weight each |
|---|---|---|
| Neck motor, RobStride RS05 | 2 | 191 g ±3 (manual) |
| Computer, NVIDIA Jetson Orin Nano Super dev kit with its fan | 1 | about 190 g, guess |
| Cameras, Raspberry Pi Camera Module 2 with the Sony IMX219 sensor, see below | 2 | 3 g, guess |
| Speaker, [Same Sky CES-36269-24-L200](https://www.sameskydevices.com/product/resource/ces-36269-24-l200.pdf) | 1 | about 10 g, guess |
| Sound board with two microphones, [Seeed reSpeaker Lite](https://www.seeedstudio.com/ReSpeaker-Lite-p-5928.html) 107990273, plus an angled USB-C cable | 1 | about 20 g, guess |
| USB to CAN adapter, model open | 1 | about 20 g, guess |
| Frame, printed PA12, two halves | 1 | 10 g, from the drawing's volume |
| Shell, printed PA12, two halves | 1 | about 160 g, from the drawing's volume |
| Cables, plugs, screws | | about 80 g, guess |
| Neck metal and the head's half of the chuk | | about 300 g, guess |

**Cameras:** which sensor a camera has shows in the first test on the computer: if its IMX219 driver finds it, it is the right one.

- **Any spare: only the IMX219 version.** Raspberry Pi is changing this camera to another sensor, Sony IMX355, board revision 3. The computer's software supports the IMX219. Nothing found that says it supports the IMX355.
- **Source not read:** [change notice 62](https://www.mouser.com/PCN/Raspberry_Pi_RP_010498_PC_2_PCN_62___Raspberry_Pi_Camera_Module_2.pdf) was only seen in a search summary, the file did not open here.
- Each camera needs a cable from its 15 pins to the computer's 22.

**Head: about 0.5 kg, somewhere from 0.4 to 0.65.**
**Neck with both motors: about 0.7 kg, somewhere from 0.6 to 0.8.**
**Together: about 1.2 kg.**

For anything about safety, falls and tipping keep counting **1.5 kg** until the real parts are weighed.
