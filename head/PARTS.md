# Head and neck: parts, price, weight

State 23 December 2026. Nothing is ordered. Nothing is weighed yet. The neck isn't drawn to the end, so its metal is a guess.

"seen" = price on a shop or maker page. "guess" = nobody has quoted it.

| Part | How many | Price | Weight each |
|---|---|---|---|
| Neck motor, RobStride RS05 | 2 | about $70 ex factory (CNY 499 in RobStride's price list, July). Shops take about 1.8 to 3 times as much, no shop price seen | 191 g ±3 (manual) |
| Computer, NVIDIA Jetson Orin Nano Super dev kit with its fan | 1 | $249, NVIDIA's list price, not checked again | about 190 g, guess |
| Cameras, Raspberry Pi Camera Module 2 with the Sony IMX219 sensor, see below | 2 | Cam has two (about $20 each, guess) | 3 g, guess |
| Speaker, [Same Sky CES-36269-24-L200](https://www.sameskydevices.com/product/resource/ces-36269-24-l200.pdf) | 1 | $6.87, seen | about 10 g, guess |
| Sound board with two microphones, [Seeed reSpeaker Lite](https://www.seeedstudio.com/ReSpeaker-Lite-p-5928.html) 107990273, plus an angled USB-C cable | 1 | $22 to $25, seen, cable about $8, guess | about 20 g, guess |
| USB to CAN adapter | 1 | Cam has one | about 20 g, guess |
| Frame, printed PA12, two halves | 1 | about $25, guess | 10 g, from the drawing's volume |
| Shell, printed PA12, two halves | 1 | about $120, guess | about 150 g: 125 from the drawing, 25 for bosses, guess |
| Cables, plugs, screws | | about $40, guess | about 80 g, guess |
| Neck metal and the head's half of the chuk | | about $250, guess | about 300 g, guess |

**Cameras: Cam already has two Camera Module 2, nothing to buy.** Which sensor they have shows in the first test on the computer: if its IMX219 driver finds them, they are the old ones and fine.

- **Any spare: only the IMX219 version.** Raspberry Pi is changing this camera to another sensor, Sony IMX355, board revision 3. The computer's software supports the IMX219. Nothing found that says it supports the IMX355.
- **Source not read:** [change notice 62](https://www.mouser.com/PCN/Raspberry_Pi_RP_010498_PC_2_PCN_62___Raspberry_Pi_Camera_Module_2.pdf) was only seen in a search summary, the file did not open here.
- Each camera needs a cable from its 15 pins to the computer's 22.

**Head: about 0.5 kg, somewhere from 0.4 to 0.65.** About $520.
**Neck with both motors: about 0.7 kg, somewhere from 0.6 to 0.8.** About $390 with motors at the factory price, $500 to $670 at shop prices.
**Together: about 1.2 kg, and $910 to $1,190.**

For anything about safety, falls and tipping keep counting **1.5 kg** until the real parts are weighed.

Grippers are separate: `arm/tool/fab4/QUOTE.md`, estimates only, about $224 per gryp mini for the first one, motor (EL05, $82 seen) included. 440 g with its half of the chuk.
