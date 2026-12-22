# badj

![badj rev 0.1, front, with the e-paper panel in position (render)](render/badj_epd.png)

badj is a design for the name badge on [rose](../../README.md), Muni's humanoid: an 85 × 56 mm, 4-layer board that carries a 2.13" black/white/red e-paper panel, which keeps its image with the power off. An STM32G031 takes commands from the robot's [`nerv`](../nerv) board over I2C and drives the panel over SPI, with the panel's boost supply on board. badj stacks on `nerv` through a 2×4 header or sits remotely on an 8-pin JST GH cable, and the stop and power lines run straight through it without touching the microcontroller. It is drawn in matte black solder mask with orange silkscreen and ENIG, and the schematic is written as code in [loon](https://vcad.io). Status: rev 0.1 is routed and passes KiCad ERC and DRC with 0 errors, but it has not been fabricated, there is no firmware for it in this repo, and the fit of the panel cable has only been checked on drawings, not on a real panel ([open findings](fab/FAB_README.md#open-pre-fab-findings)).

| Back, parts side | Front |
| --- | --- |
| ![Back, angled (render)](render/badj_hero.png) | ![Front, angled (render)](render/badj_angle.png) |
| ![Back (render)](render/badj_bottom.png) | ![Front (render)](render/badj_top.png) |

All images are KiCad renders of the design, and the screen content is a mock-up. More: [spec](SPEC.md), [BOM](BOM.md), [fab package](fab/FAB_README.md).
