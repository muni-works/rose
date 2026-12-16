# nerv NX hat: also cortex's standalone head carrier

Design study, 2026-12-16. Nothing built, ordered or quoted. The request came from the desk-head
session (rose `claude/desk-head`, `head/desk/DESK.md`).

Figures are labelled:
- **page**: read on TI.com product pages, 2026-12-16
- **repo**: from a muni repo
- **est**: my estimate
- **verify**: from memory, check against the datasheet before layout

## Answer: one PCB, two stuffings

One board can serve both roles. The SO-DIMM, NVMe, cameras, display, USB hub and hat header are
common to both. The roles differ only in power entry and the head-only peripherals.

| block | **head** stuffing (cortex) | **on-nerv** stuffing (rose body / frog max) |
|---|---|---|
| power in | USB-C PD (TPS25751) + 3S charger (BQ25713) + dock pads | hat header 5 V + VBAT |
| wide-input buck (dock / VBAT ≤58 V → 12 V) | fitted (dock carries body DC) | fitted (VBAT from nerv) |
| mic mute, I2S amps ×2, XVF3800 USB | fitted | DNP |
| fan, CSI ×2, display, M.2 | fitted | fitted as needed |
| hat header to nerv | DNP (or fitted, unused) | fitted |
| pack connector + BMS interface | fitted | DNP |

The wide-input buck is what makes one board work. The dock pads carry the body's ~48 V bus (per
USB-HEAD.md: "the body bus, about 48 V (≤ 54 V)", repo), and so does nerv's VBAT. So both roles
need the same 9–58 V → 12 V stage, and it is fitted on both.

## Mechanical

- Outline **≤ 100 × 79 mm**. Four M2.5 holes at x {0, 92} × y {0, 58}, the Orin Nano Super devkit
  pattern from NODE-BRIEF v1.11 (repo), so the v1.21 shell doesn't move.
- 260-pin SO-DIMM on top, with the module about 69.6 × 45 mm (verify). M.2 M-key **2230/2242**
  on the bottom; 2280 does not fit beside the module in 79 mm. The fan header sits by the module
  heatsink.
- On nerv, the hat header is a bottom-side board-to-board connector at a fixed nerv position.
  **Open:** nerv v0.3 must reserve this footprint (see decisions.md "v0.3 base-only vs the hats").
  The hat's hole pattern differs from nerv's, so add an adapter plate or match nerv standoffs to
  the {0,92}×{0,58} pattern on v0.3.

## Block diagram

```mermaid
flowchart LR
  PD[USB-C PD in<br/>TPS25751] --> CHG[BQ25713<br/>3S NVDC charger]
  PACK[3S1P 21700<br/>~50 Wh + BMS] <--> CHG
  DOCK[dock pads<br/>body DC ≤54 V, USB 2] --> WB[9–58 V → 12 V buck<br/>~40 W]
  HDR[hat header from nerv<br/>5 V, VBAT, USB, ETH, UART, SPI, sync, e-stop, ID] --> WB
  WB --> OR{ideal-diode OR<br/>LM74700 ×2}
  CHG -->|VSYS 9–12.6 V| OR
  OR --> VSYS[(VSYS)]
  VSYS --> MOD[SO-DIMM 260<br/>Orin Nano 8 GB / NX 16 GB]
  VSYS --> B5[5 V buck<br/>TPS56C215] --> USBH[USB hub, panel, fan]
  B5 --> B3[3.3 V<br/>TPS629210]
  MOD --- NVME[M.2 2242 NVMe]
  MOD --- CSI[2 × CSI 2-lane<br/>IMX219-83 stereo]
  MOD --- DISP[display out → 720×720 panel]
  MOD --- USBH
  USBH --- XVF[XVF3800 mic array]
  MUTE[mic-mute switch] -->|EN, hardware only| LS[TPS22918<br/>XVF3800 power]
  MUTE -->|status, read-only| MOD
  MOD --- AMP[2 × MAX98357A I2S]
```

## Power

- **The module runs on VSYS.** Orin Nano/NX module input is 5–20 V (**verify**, NVIDIA module
  datasheet). If confirmed, VSYS (9–12.6 V from the 3S pack, or 12 V from the buck) feeds the
  module directly, with no extra stage.
- **Budget** (est): Orin Nano Super 25 W mode; NX 16 GB up to 25–40 W. Add NVMe 3 W, panel 2 W,
  amps 3 W, XVF3800 1 W and fan 1 W, giving **~35 W (Nano) to ~50 W (NX max)**.
  - A 65 W PD charger (60 W in, DESK.md) covers Nano with charging headroom, but **not NX max
    plus charging**. NX max should run on dock power, or charge slowly.
- **Wide buck:** at 40–50 W out it is 3.5–4.2 A at 12 V. The LM5164 (1 A) is too small. Use an
  80–100 V synchronous buck controller, or an LMR38020-class part only if its rating holds (verify).
  Unpriced, est $3–5.
- **PD:** TPS25751 is SPR (≤20 V, 100 W), which is enough for a 3S charger. TPS25750 is NRND
  (DESK.md, page).
- **Charger:** BQ25713 is an NVDC buck-boost for 1–4S. Its input range must cover 20 V PD (verify).
- **No power button:**
  - **Wake:** the board powers on when a charger is attached (BQ25713 VBUS detect) or when dock
    power is present (buck PGOOD). Both raise the module's power-enable.
  - **Sleep:** the module suspends on idle.
  - **Battery off:** needs a pack protector with **ship mode** (FETs off until a charger is
    attached). Pick a 3S protector with ship-mode entry by I2C command and exit on charger
    attach. **Open, verify a part.**
- **Pack conflict:** USB-HEAD.md says "Cam's picks: 4S pack + boost" (repo), but this request and
  SPEC.md say 3S1P 21700. This spec follows 3S. **Cam to confirm.**

## Signals

- **Mic mute (hardware):** a DPDT slide switch.
  - **Pole 1** drives the TPS22918 load-switch EN on the XVF3800 supply, through no GPIO. Muted
    means unpowered, so no data can leave it.
  - **Pole 2** gives a status line to a module GPIO, read-only.
  - Software can read mute but has no path to override it.
- **Shutter sense (optional):** a hall sensor or microswitch to a GPIO, read-only.
- **Display:**
  - **Open:** Orin Nano/NX SO-DIMM exposes DP/HDMI and **no DSI** (verify against the Orin pinmux).
  - A 4" 720×720 panel is usually MIPI-DSI or RGB, so it needs an HDMI/DP-to-DSI bridge
    (TC358870-class or LT8912B-class, est $3–6) or a panel with its own HDMI driver board.
  - Pick the panel first.
- **CSI:** two 22-pin 0.5 mm FFC, 2 lanes each, for the IMX219-83 stereo pair (two sensors).
- **Dock pads.** Pick **USB-HEAD.md**: VBUS ×2 (body DC ≤54 V), GND ×2, USB 2 D+/D−, with 2 pads
  reserved for 100BASE-T1 later.
  - Reason: USB 2 works through pogo pins. SPEC.md's 1000BASE-T1 at 20 V needs a T1 PHY and PD on
    the body side, which nerv doesn't have.
- **Hat header (brain-family v3)**, all of which works when stacked:
  - **5 V and VBAT** come up from nerv. The hat uses VBAT through its wide buck. 5 V powers the
    header logic only, because nerv's 5 V rail can't carry 40 W.
  - **USB 2.** nerv's H723 is full-speed only (DS13313 §3.43), so the module is host and nerv a
    FS device.
  - **Ethernet.** nerv's 100M RMII PHY connects to the module's GbE MDI, magnetics-less and
    capacitively coupled board-to-board (verify).
  - **UART / SPI / sync** for S0 ↔ S1 at 1 kHz.
  - **E-stop state**, read-only to the hat.
  - **I2C ID EEPROM** on the hat.

## Cost (hat only; excludes module, NVMe, cameras, panel, mic array, pack, speakers)

| item | q1 | q100 | label |
|---|---:|---:|---|
| TPS25751 | $2.98 | $1.48 | page (1–99 / 1ku) |
| BQ25713 | $2.87 | $1.42 | page |
| TPS56C215 (5 V) | $3.22 | $1.44 | page |
| TPS629210 (3.3 V) | $1.47 | $0.65 | page |
| LM74700-Q1 ×2 | $5.07 | $2.26 | page |
| TPS22918 (mic mute) | $0.48 | $0.17 | page |
| wide buck 9–58 → 12 V, ~4 A + FETs + inductor | $6 | $3.5 | est |
| MAX98357A-class ×2 | $3 | $1.6 | est |
| display bridge (if needed) | $5 | $3 | est |
| SO-DIMM 260, M.2, 2 × CSI FFC, USB-C, pack/fan/hat connectors | $12 | $7 | est |
| USB hub, ESD, switch, passives (~120), shutter sensor | $8 | $4 | est |
| **BOM subtotal** | **≈$50** | **≈$26** | mixed |
| PCB 100 × 79, 6 layer (impedance for PCIe/USB 3/CSI) | ≈$40 | ≈$8 | est |
| assembly + test | ≈$60 | ≈$12 | est |
| **hat total** | **≈$150** | **≈$46** | est |

- Module (CNX Software, 2026-07-22, via DESK.md): Orin Nano 8 GB **$399** 1ku, Orin NX 16 GB
  **$999** 1ku.
- So cortex default compute is about **$445 at q100** (module + hat), before NVMe, cameras, panel,
  mics and pack.
- The nerv max price ($449, BYO module) carries this hat at ~$46 q100 cost, which is fine.

## Decisions for Cam

1. **3S** (this spec, SPEC.md) or **4S + boost** (USB-HEAD.md).
2. **Dock pads:** the USB-HEAD contents (body DC + USB 2, T1 reserved) as picked here, or SPEC's
   20 V + 1000BASE-T1.
3. **Display path:** a panel with HDMI input, or an HDMI/DP-to-DSI bridge on the hat.
4. **NX 16 GB "max"** on battery: accept slow charging under load, or require dock power.
5. **nerv v0.3** reserves the hat header and the {0,92}×{0,58} standoffs now, unpopulated.

## Verify before layout

- Orin module VDD_IN range and SO-DIMM display outputs (no DSI?).
- BQ25713 input range at 20 V and its 3S NVDC settings.
- A 3S protector with ship mode.
- The wide-buck part.
- The magnetics-less board-to-board Ethernet between the LAN8742A and the Orin's PHY.
- M.2 2242 fit beside the SO-DIMM in 79 mm.

## Head stuffing (skul, Cam 2026-12-16: no separate skul power board; nerv + NX hat instead)

**Pack LOCKED: 3S1P 21700 Molicel P50B, 54 Wh.** BQ25713 stays, with no 19 V buck-boost. This closes
decision 1 above (3S).

| block | part | notes |
|---|---|---|
| PD sink | TPS25751 (SPR ≤20 V / 100 W) | page; TPS25750 is NRND |
| charger + power path | BQ25713, 3S NVDC | VSYS 9–12.6 V into the module; verify 20 V input |
| pack protector | 3S AFE with ship mode (BQ7791x / BQ77216 class) | **open, verify a part.** Exit ship mode on charger or dock attach |
| wake | BQ25713 VBUS-present OR dock-buck PGOOD → module power-enable | no button |
| mic mute | DPDT: pole 1 → TPS22918 EN (XVF3800 supply), pole 2 → read-only GPIO | hardware; software can't override |
| audio | 2 × MAX98357A-class I2S | |
| fan | 4-pin PWM + tach header, from 5 V | |

**PD wattage for NX max:**
- 65 W cannot run NX (~50 W) and charge at once.
- **100 W (20 V / 5 A, e-marked cable) is recommended** for NX max. The TPS25751 supports it.
- Nano is fine on 65 W.

**Prototype path (before the hat exists):**
- Devkit carrier P3768 DC jack: **9–20 V (verify against the P3768 carrier spec)**. The devkit
  ships with a 19 V adapter.
- So a 20 V PD trigger into the jack is at the top edge. It works only if the 20 V limit holds,
  and a 15 V trigger would be the safe pick (verify that 15 V × available A covers 25 W).
- **nerv as the bring-up supply:** nerv's planned wide buck (9–58 V → 12 V, ~4 A) gives 12 V,
  inside the devkit's range. That takes v0.3 with the wide-buck stage populated plus a barrel
  pigtail. nerv v0.2 has no such rail. So until v0.3, use the PD trigger.

**Still open:**
- DSI vs HDMI on the Orin SO-DIMM
- VDD_IN 5–20 V
- BQ25713 at 20 V in
- the wide-buck part
- the ship-mode protector
- reserving the hat footprint in nerv v0.3
