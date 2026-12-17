# skul's software = ipse: what exists, what's missing (2026-12-16)

Cam: consider ipse alone as skul's software. Read on ipse main @ 718f727f6 (2026-12-10) and frog's
`crates/node-face`.

**Correction to DESK.md §1.** It said wake word, STT and TTS were "nothing in any repo". That was
wrong. ipse's README is out of date: a talking frog head already runs on a Jetson Orin with an
XVF3800, all on-device. It's the closest thing to skul that exists.

## What already runs (ipse main)

| piece | crate / file | state |
|---|---|---|
| speech loop: mic → ASR → LLM → TTS → speaker, with barge-in | `crates/broca` (`docs/broca.md`) | runs on the K1, and on "the head (frog, Jetson Orin)": `crates/broca/head/head.sh`, `--features orin,local-llm-cuda` |
| streaming ASR | `crates/hear` (NeMo FastConformer CTC ported to tang, CC-BY-4.0) | measured on the K1: p50 95 ms per 160 ms chunk |
| TTS | `crates/ribt` (RIBT-2, our own, on tang) | TTFA 214 ms, RTF 0.46 warm (K1 numbers) |
| local LLM | broca `--llm local:` (tang-llm in process) | the head runs **Qwen3 1.7B 4-bit** on the GPU; or any OpenAI-compatible URL |
| XVF3800 mic array + its on-chip AEC | `head.sh`, `asoundrc.head` | working recipe (keepalive playback, `--no-aec`) |
| face | frog `crates/node-face` (`--broca` follows broca over UDP; `--camera`: webcam face tracking) | running in the head's kiosk session |
| wake word "hey frog" | `crates/wake`: ~75k params, enrolls a new phrase on the Jetson | 95.6% recall, 1.86 false wakes/h at 0.95 (README) |
| memory / recall | broca `memory.rs`: "do you remember…" from its own logs | on main |
| persona | `crates/broca/head/system.txt` ("You are Frog, a robot head…") | on main |
| stereo depth, calibration | `ipse-sense` stereo (`docs/stereo.md`), 60 mm baseline | built for the K1 head pair |

## What skul still needs from ipse

1. **Speed on the Nano.** With hear, RIBT and the LLM sharing the GPU, end of speech → first
   audio is **~6 s** at `--hear-ctx 1` (broca.md). Measured on whichever Orin the head had (not
   stated). Options: send the LLM to the frog pool (broca's `--llm URL` already does that;
   K1 + mew: 1.37 s), move hear to the CPU, or make NX 16 GB the default. **This is the main gap.**
2. **Wake word in the loop.** `wake` exists but broca doesn't use it; today broca opens on voice
   activity. Wire `wake listen` in as broca's gate, enroll "hey skul" (or keep "hey frog": Cam's call).
3. **skul's hardware, not the dev head's:**
   - the IMX219-83 stereo camera is on CSI. node-face's camera is a V4L2 webcam (nokhwa), so it needs a CSI/Argus
     path, or a GStreamer `nvarguscamerasrc` → v4l2loopback bridge.
   - the speakers are I2S amps (MAX98357A) on the hat, not a USB speaker. The XVF3800 still needs an AEC
     reference: route playback through it, or feed it the I2S stream.
   - the 4" HDMI panel as the kiosk display (node-face fullscreen; the panel is 720×720).
4. **Mute and shutter in software.** broca and node-face must read the mute status line (the hat's
   GPIO, or in the prototype a USB-VBUS-gone event on the XVF), show "muted" on the face, and never
   treat a vanished mic as an error. The shutter sense is optional.
5. **The frog pool and agents.** broca's `--llm URL` reaches a tang node only with a bearer key:
   implement frog's node-protocol pairing (6-digit SPAKE2, `node-protocol.md` §4) in broca, or
   pair through frog. The "needs you" link to frog's Pond chief doesn't exist (Pond is a plan).
   For an ipse-only v1, drop it and ship skul as a companion that talks, sees and remembers, with frog
   pool inference as an option.
6. **Product packaging.** `head.sh` is a dev kiosk script with home-dir paths. skul needs:
   - systemd units (broca, node-face, keepalive)
   - a model fetch on first boot (hear, RIBT voice, Qwen3 1.7B, wake pack)
   - first-run on the face (Wi-Fi, pairing)
   - log rotation
   - an update path (apt repo or A/B image)
   - a factory image for the Orin Nano.
7. **Persona.** `system.txt` says "lives with Cam in Cleveland". A shipped skul needs a neutral persona
   and its own name, learned at setup.
8. **Records and privacy.** broca logs every turn to `~/broca/logs/*.tsv` (that's how recall works).
   The listing must not promise "nothing recorded". Give the user a way to see and delete the logs,
   and say plainly that skul keeps a conversation log on the device. ipse's commitment to keep
   experience versioned and separate fits that, if it's disclosed.
9. **Body = none.** broca is audio-only and sends no motor commands. Check that it starts cleanly with
   no K1 body (`abilities`/`cortex_link` off). On rose the same head gets the body through the dock.

## Recommendation

ipse alone is a better v1 than frog for skul: the voice, face, wake, memory and local LLM already
run on an Orin head. The frog-pool and Pond links become later features. Order:
(1) the head's latency on the Nano, (3) skul's camera/audio/panel, (2) wake, (4) mute, (6) packaging,
(7)/(8) persona and disclosure. The listing should then name ipse as the software, with no
measured claims until the skul prototype is measured.
