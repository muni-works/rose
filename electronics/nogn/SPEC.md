# nogn: head brain (spec, locked 2026-12-17)

Replaces the nx-hat (`electronics/nx-hat`, retired; its routing stopped at 151 open). Outline, holes and art: [../STANDARD.md](../STANDARD.md).
Talks to [nerv](../nerv/SPEC.md) over one PoE cable. Runs alone on a desk from PoE, USB-C or its own battery.

## Front (module side)
- SO-DIMM 260 socket, module centred (70 × 45). **Orin NX only** (coordinator, 2026-12-22): the module gets 9 to 12.6 V, see `MODULE_FIT.md`.
- Placement (skul v2, rose `claude/desk-head` 299e7b9, `head/desk/SKUL-V2.md`): vertical in the head mid-plane, module side +y; board (u, v) -> head x = -52 + u, z = 96 - v. Back-side parts <= 6 mm; module + plate + fan <= 26 mm; 7 mm M3 standoffs from a printed keel.
- Bottom edge (faces down, the neck): RJ45 PoE at u = 36; 2x HFM eye jacks at u 70-82 with the IMU (ISM330DHCX, I2C1 0x6A) beside them.
- Right edge (the face side, 8 mm to the display): HDMI side-entry (+y) or right-angle at v 5-20; privacy LED at v ~52 (light pipe to the chin), hardwired to camera power.
- Left edge (back of head, wall 1-3 mm): USB-C dev (USB device/recovery + PD power in) and recovery/reset pinholes, v 40-54.
- Top edge: fan header (4-pin, PWM + tach; airflow +y to a side vent); ambient light sensor (LTR-303ALS, I2C1 0x29) at u >= 78, light pipe to the brow.

## Back
- NVMe M.2 2242 (M-key, PCIE0 x4). Wi-Fi: **Intel AX210 on M.2 2230 E-key on PCIE1 x1** (pins 167-175, 182/183), 2× U.FL to shell antennas (fallback: Ezurio IF573 solder-down).
- Cameras: two flat-cable sockets with 2 CSI lanes each and a trigger plug beside each, see "Cameras" below. The GMSL2 receiver, its 1.2 V, the coax plugs and the 12 V camera switch are gone (2026-12-22).
- RJ45 with magnetics (see bottom edge). 802.3bt **Type 4** PD (TPS2372-4, class 8, 2 Schottky bridges) feeding the LM5145 54 → 12 V buck **non-isolated** (RTN = board GND). Deviation from 802.3 isolation: fine inside a closed robot and on standard PSEs (their output floats); Cam confirmed non-isolated 2026-12-17. RJ45: Bel 0826-1X1T-HS-F (4PPoE 100 W, 1 A/pair).
- 12 V bus with priority between PoE and USB-C PD; 3S charger + BMS for the head battery (reuse the nx-hat's charger/BMS design); 5 V for the module.
- USB hub → USB mic array (XVF3800 class) + touch; speaker amps ×2 with speaker connectors; touch-pad header.
- RTC: the module PMIC keeps time from PMIC_BBAT (pin 235) on a CR1220 cell; no separate RTC chip. Board-ID EEPROM, SN/board code.

## Display
Waveshare 3.4" 800 × 800 round HDMI (SKU 27478, chosen by skul): short flat HDMI cable from nogn's side-entry HDMI; touch over USB-C from a GH-4 pigtail (hub DN2); 5 V ~300 mA, with a GH-2 power lead fitted in case its power port is separate. The Orin has no DSI, so no bare-panel FPC.

## Power budget (to fill in)
Module mode (15/25/40 W) + display (~3 W) + cameras + charger + amps must fit Type 4 (~71 W at the PD) with margin.

## Cameras (drawn 2026-12-22, not placed, nothing tried or measured)

| | As drawn | Why |
|---|---|---|
| Sockets `J812` left, `J813` right | Hirose FH12-22S-0.5SH(55), contacts at the bottom (maker's catalog, read by kore), numbered like NVIDIA's dev kit: contact 1 is 3.3 V, 22 is ground. A camera board counts the other way round | same cables as on the dev kit |
| Data | left on CSI1, module pins 3/5, 15/17, clock 9/11. Right on CSI2, 22/24, 34/36, clock 28/30 | as the dev kit's cam0 and cam1, which the AR0234 driver uses |
| Supply `CAM_3V3` | `U814` TPS259474L from +3V3: opens over 0.425 to 0.575 A after 0.06 to 0.13 ms, stays off until switched off and on. Rises at about 0.9 V/ms | a shorted or half shorted cable doesn't take +3V3 along, by calculation. Simulation pending |
| Privacy light `D810` | on `CAM_3V3`. Everything a camera gets hangs on it too: run lines, trigger, I2C | no camera runs with the light's supply off. **The light itself can still fail:** module pin 118 reads whether current flows through it, and the program has to switch the cameras off if not. A shorted light isn't seen |
| I2C | `U55` TCA9546A, address 0x70. Cameras off resets it | both sensors answer at 0x10, and a stuck camera is freed by switching off |
| Run lines | module pins 114 and 120, 3.3 V, low until the module says run | the driver's own pins |
| **Trigger** | module pin 228 (GPIO13, a PWM pin) through `U815` to **`J814` and `J815`: contact 1 1.8 V, 2 ground, 3 3.3 V.** Use 1 or 3, never both | one edge for both, from hardware |

- **Fixed on the way: the left camera had CSI0's data with CSI1's clock.** That can't work. It was wrong since the first netlist; the check against the pin table compared names pin by pin and couldn't see it.
- **The driver's two-camera file doesn't fit as it is.** Ours needs 2 lanes on both, `U55` instead of a switch on a GPIO (`nxp,pca9546`, idle state "disconnect", because switching the cameras off resets it), and no swapped lane: the dev kit's file says `lane_polarity = "6"`, this board has none so far. Whether NVIDIA's image has that I2C switch's driver isn't checked.
- **30 pictures per second from the PWM pin:** its divider reaches down to about 9 Hz from the 19.2 MHz clock, but not under about 195 Hz from the 408 MHz one **[C]**. Which one runs has to be checked.
- **Measure the first cable before a camera goes on** (`BENCH.md` row 120). The wrong type, or a plug the wrong way round, puts 3.3 V on the camera's ground: then `U814` opens and nothing else drives the camera. **Right cable:** 22 contacts, 0.5 mm, 0.3 mm thick, contacts on the same side at both ends, gold plated. The socket is made for 20 insertions.
- **Open:** each camera's current (no maker's figure found; both together have to stay under 0.4 A), stock of all plugs, JST's drawing for `J814` and `J815`, the camera board's own socket. The head's look isn't settled, so camera places and windows are open too (coordinator).

### Background and choice
- An IMX219 or IMX708 board fits the sockets too, a sensor on 1 lane as well.
- **The small camera boards (25 × 24 mm each) lie beside this board on a plastic holder.** Two of them don't fit on it. Taking their parts over isn't possible: Arducam publishes neither the sensor plug's pins nor its supplies.
- **Length:** sensor cable 200 mm (B0439, for the Pi V2 and V3 heads) plus a short one to the socket. That's over the coordinator's 15 cm, so it has to run without picture errors on the dev kit first, in the head's position, Wi-Fi sending (bench row 117).
- **No common trigger, and what that does to depth** (coordinator: a reason to choose). The two pictures are up to half a frame apart, 17 ms at 30 per second. Eye distance 60 mm assumed **[E]**, the rest **[C]**, nothing measured:

  | While | The second picture is off by | Depth at 1 m, uncorrected |
  |---|---|---|
  | head turns at 10° per second | 0.17° | about 5 % wrong |
  | head turns at 30° per second | 0.5° | 13 % too near to 17 % too far |
  | head turns at 60° per second | 1°, about 26 pixels | 23 % too near to 41 % too far |
  | robot sways sideways at 0.1 m/s | 1.7 mm | about 3 % |
  | a hand moves sideways at 0.5 m/s | 8.3 mm | about 14 % |

  - At 2 m the errors from turning are about twice as large, at 0.5 m half. Nodding shifts the pictures up and down against each other, then the search for matching points fails altogether.
  - **Turning can mostly be calculated out** with the head's motion sensor and the exact time of each picture. Swaying needs the walk's own estimate as well. **A moving hand can't be corrected.**
  - The rolling shutter comes on top: top and bottom of one picture aren't taken at the same time either.
  - **So with two IMX219: depth is usable while the head is still and nothing moves.** While walking or turning only for rough distances, after that correction. Not for catching or for taking things from a moving hand.
  - **FRAMOS's IMX296 would solve it, if both get the same trigger wire:** it has a trigger input and takes the whole picture at once. The wire has to be drawn on this board and its driver has to support the mode on the Orin NX, both unproven. 33.6 mm deep with that lens.
  - **In between:** 60 pictures per second halve all errors. Or another small sensor with a sync pin, not looked for yet.
- **FRAMOS IMX296 with its lens is deep:** 33.62 mm from the lens's front to the sensor by FRAMOS's own table. That didn't fit any of the three heads.
- **For the final eyes: a shared trigger is needed** (coordinator, 2026-12-22), because the robot has to judge depth while walking, turning and taking things. The IMX219 pair is only for first bench tests. Public pages only, nothing bought or tested:

  | | Size, depth with lens | Colour, view | Trigger, lanes | Driver on the Orin NX | Price |
  |---|---|---|---|---|---|
  | Small head on a flex, OV9782 or OV9282 (Arducam B0421, Luxonis) | 8.5 × 14.7 mm, **depth not stated** | OV9782 colour, OV9282 grey; about 127° across | sensor has one; 2 | **none named.** Ports for the sister sensor OV9281 exist | B0421 is discontinued. Luxonis, grey, on its own board: 95 USD |
  | Kurokesu 234x-CSI, AR0234 | 26 × 26 mm, M12 lens, **about 27 to 29 mm:** board with plugs 6.5, wide lens 18.4 to 18.7 (maker's 3D models), 2 to 4 of gap **[E]** | colour; 100° or 129° across, by lens | yes, 1.8 V, own 5-pin plug, **which most versions come without now;** 2 or 4 | **yes, open source,** JetPack 6.2.1 to 7.2.2. Two cameras: yes. Trigger: yes, one setting for both. **Both at once: not stated by anyone.** Its two-camera file has 2 and 4 lanes, ours needs 2 and 2 | 135.52 EUR with tax, about 30 days |
  | TechNexion TEVS-AR0234, 128° | 24.5 × 24.5 × **19.2 mm** | colour, 128° | not checked | maker names it | not seen |
  | InnoMaker CAM-OV9281RAW V2 | 32 × 32 mm, **over 22 mm** | grey, 118° across | yes, 3.3 to 5 V, own plug; 2 | others' port for JetPack 6.2, Orin NX not named | not seen |

  - **None is shown to meet 10 mm, a trigger and a driver at once.** The small head is the only one that could be 10 mm deep. The others would need about 25 mm.
  - The usual 22-pin camera plug has no pin for a trigger, hence the small plugs.
- **Working choice for the board: the AR0234** (coordinator, 2026-12-22), for trigger, supply and driver. Not fixed, nothing bought. The head's shape is open again, and with it the depth.

## Fab
Stackup and thickness are this board's call. No upload, quote or order without Cam's go.

## Open
- Confirm whether the Waveshare 27478 powers from its touch USB-C (drop J702) or needs the separate lead. HDMI on nogn must be side-entry (6 mm in front of the right edge).
- Which display module exactly (VIEWE vs FanyiTek), mount and cable.
- Head mass and neck sizing (body team).
