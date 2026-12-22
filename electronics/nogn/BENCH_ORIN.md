# First bench test: Orin NX 16GB on a bought carrier

2026-12-22, asked by rose. Rows 96 and 115 of `BENCH.md`, without any board of ours. **Nothing ordered, nothing run yet.** No robot, no motors.

**It answers three questions:**
1. Does our own 20 W mode hold 20 W?
2. Can the mode change while running, without a restart?
3. Does a 5 ms loop with a walking network run for an hour without a long pause?

## What it needs

| | Requirement | Candidate, read on the maker's page 2026-12-22 |
|---|---|---|
| Module | Jetson Orin NX 16GB | |
| Carrier | takes the bare module, NVMe slot, two camera sockets, fan plug | Seeed reComputer J401: 9 to 19 V, M.2 2280, two 15-pin camera sockets with 2 lanes, 4-pin fan plug (5 V), **USD 119 with a 12 V 5 A supply** |
| SSD | NVMe, 2280, 256 GB or more | any |
| Cooler | made for the Orin NX, with a 5 V 4-pin fan, for 25 W | **not found on Seeed's pages.** To settle before buying |
| Supply | 12 V, 5 A | comes with the J401 (product page; Seeed's wiki says it doesn't) |
| Cameras | two Raspberry Pi v2 (IMX219), 15-pin cables | |
| Meter | DC power meter between supply and carrier | |
| Computer | a real one with Ubuntu 20.04 or 22.04, for the first system install over USB | |

- **Don't use the 40 W mode (`MAXN SUPER`) on the J401.** Seeed warns that its cooling isn't enough and the module can be damaged.
- Seeed has its own system images for JetPack 6. Use that one, **the normal image, not "super".** Write down the version.
- NVIDIA's own developer kit carrier works too, but is only sold with an Orin Nano on it.

## Steps

**1. Set up**
1. Module, cooler, SSD, cameras in. Install the system. Room at 20 to 25 °C, write it down.
2. `sudo nvpmodel -q` and `cat /etc/nv_tegra_release`: write both down.
3. Copy `tools/power_mode_test.rs` and `tools/loop_test.rs` over and build them on the module with `rustc -O -C target-cpu=native`.
4. **Never run `jetson_clocks`.** After it the mode can't be changed until the next restart.

**2. Make our 20 W mode**
1. Copy `/etc/nvpmodel.conf`. Add a mode with a free number: 6 cores, 1.5 GHz, GPU 408 MHz, everything else as in NVIDIA's 25 W mode, above all the same `TPC_PG_MASK`.
2. **No core of the loop under 1.0 GHz** (rose). If it needs less power: fewer cores or a slower GPU first. If the memory clock changes, rose has to know.
3. Load all cores (`stress-ng --cpu 6`) and the GPU (any program that keeps `GR3D_FREQ` in `tegrastats` near 99 %) for 10 minutes. Note `VDD_IN` from `tegrastats`, the meter, and the temperatures.

**3. Change the mode while running (row 115)**
1. Same load, then `sudo ./power_mode_test --high 3 --low <our number> --limit-w 20 --rounds 50 --load 4`.
2. Again with cameras and disk running.

**4. The loop for an hour (row 96)**
1. Add `isolcpus=5 nohz_full=5 rcu_nocbs=5` to the `APPEND` line in `/boot/extlinux/extlinux.conf`, keep the old entry as a second choice, restart. `cat /sys/devices/system/cpu/isolated` has to say 5.
2. Set our 20 W mode. Start the load on the other cores: `stress-ng --cpu 5 --vm 2 --vm-bytes 4G`, the GPU load, both cameras (`nvarguscamerasrc` at 30 pictures per second), and `fio` writing and reading on the SSD.
3. First one minute, to see that it runs: `sudo ./loop_test --core 5 --minutes 1`. It says NOT PASSED because of the short time, everything else has to be ok.
4. Then `--minutes 60`. Keep its output, and `tegrastats --interval 1000 --logfile` beside it.
5. **A second hour with packets** (rose), only after the plain one, or a pause can't be traced. On the setup computer `loop_test --serve 5005`, connected by the carrier's Ethernet, then `sudo ./loop_test --core 5 --minutes 60 --echo <its address>:5005`. One packet of 128 bytes each way per round, the loop never waits for it. The age of the newest answer is only written down: the other computer isn't real-time and may be the slow one.
6. **Starts 15 ms or more after the last one are counted,** no failure by themselves. nerv plans 10 ms late as the limit, so rose needs the number.
7. The network is a stand-in, all **assumed**: 80 inputs, 512, 256, 128 with ELU, 29 outputs, made-up weights. rose expects 13 outputs, twelve leg joints and the waist; 29 is on the safe side. **No trained one exists.** So this shows the time and the pauses, not whether the robot walks.

## When it counts as failed

| | Passed | Failed, and then |
|---|---|---|
| 20 W mode | `VDD_IN` 20 W or less on average over 10 minutes | lower clocks as above, repeat. **If no setting holds it with the loop passing, the robot doesn't walk until that's solved** (coordinator) |
| Mode change | program says PASSED: no restart asked for, right mode read back 50 times, under the limit within 3 s, loop never paused 20 ms | one mode for good, tell rose and the coordinator |
| Network | never over 1 ms | smaller network, or fallback B in `HEAD_SUPERVISOR.md` |
| Loop | never 20 ms or more between two starts, for an hour | find the cause (`trace-cmd`), then a real-time kernel. Tell rose |
| Heat | no slowing down in `tegrastats` or `dmesg` | the test doesn't count, better cooler |
| Any crash or restart | | failed, keep the logs |

**Not covered:** our own supply, our cooler, the closed head, the final cameras, speech with real programs, and CAN.

## How long it takes

The runs themselves: 10 minutes for the 20 W mode, about 20 for the mode changes, 1 minute and two times 1 hour for the loop. A changed mode means all of it again. Setting it up comes on top, no figure for that.

Sources: [Seeed J401](https://www.seeedstudio.com/reComputer-J401-Carrier-Board-for-Jetson-Orin-NX-Orin-Nano-p-5636.html), [Seeed's install guide](https://wiki.seeedstudio.com/reComputer_J4012_Flash_Jetpack/), [NVIDIA's power modes](https://docs.nvidia.com/jetson/archives/r36.4/DeveloperGuide/SD/PlatformPowerAndPerformance/JetsonOrinNanoSeriesJetsonOrinNxSeriesAndJetsonAgxOrinSeries.html).
