# M464 Hi Pass Lo Pass Filter — plugin manual

The Ward-Beck M464 High Pass / Low Pass Filter (1976|9) is a unity-gain filter module: a LOW FREQUENCY CUT (high
pass) and a HIGH FREQUENCY CUT (low pass), each on an eleven-position switch calibrated at the −3 dB corner,
18 dB/octave, each put in by its own push-button that lights its LED. Its front panel is drawing 464-04-003
(issue 2, 1977|10). The plugin is that module as a VST3 / CLAP plugin and a standalone program, with the front
panel as its window.

## Install

Free. No key, no account, no activation.

| | VST3 | CLAP |
|---|---|---|
| Linux | `~/.vst3/wbs-m464.vst3` | `~/.clap/wbs-m464.clap` |
| Windows | `C:\Program Files\Common Files\VST3\` | `C:\Program Files\Common Files\CLAP\` |
| macOS | `/Library/Audio/Plug-Ins/VST3/` or `~/Library/Audio/Plug-Ins/VST3/` | `/Library/Audio/Plug-Ins/CLAP/` or `~/Library/Audio/Plug-Ins/CLAP/` |

Download the bundles from the repo's releases, copy them into the folder, then rescan plug-ins in the host. The
host lists it as **WBS M464 Hi Pass Lo Pass Filter** (vendor Ward-Beck Systems).

Standalone, no host needed:

```bash
wbs-m464-standalone                      # JACK if it is running, else no audio (dummy)
wbs-m464-standalone --backend alsa       # Linux without JACK (also: coreaudio on macOS, wasapi on Windows)
wbs-m464-standalone --backend dummy      # the panel only, no audio device
wbs-m464-standalone --help               # sample rate, period size, devices, JACK connections
```

Build from source (in this folder):

```bash
cargo xtask bundle wbs-m464 --release                               # target/bundled/wbs-m464.vst3 and .clap
cargo run --release --features standalone --bin wbs-m464-standalone
```

## The panel

![The M464 panel at its default settings, controls numbered](manual/panel.png)

The panel stands upright as in the console: WBS and M464 at the top, the HF cut with its key and LED, then the LF
cut with its key and LED. The WBS logo bottom right opens ward-beck.ca.

## Controls

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | HF CUT (Hz) | 500, 1k, 2k, 3k, 4k, 5k, 6k, 8k, 10k, 12k, 15k | 10 kHz | Corner of the low pass, 18 dB/octave, −3 dB at the mark. Works only with key 2 in. 10 to 15 kHz for hiss, 3 kHz and under for a narrow, distant sound. |
| 2 | HF (HF CUT IN) | in / out | out | Puts the HF cut in. |
| 3 | HF LED (red) | on / off | off | Lit while the HF cut is in. |
| 4 | LF CUT (Hz) | 27, 45, 70, 100, 150, 220, 330, 500, 1k, 2k, 4k | 100 Hz | Corner of the high pass, 18 dB/octave, −3 dB at the mark. Works only with key 5 in. 27 to 45 Hz for subsonic thumps, 70 to 150 Hz for rumble and wind. |
| 5 | LF (LF CUT IN) | in / out | out | Puts the LF cut in. |
| 6 | LF LED (red) | on / off | off | Lit while the LF cut is in. |

## Pressed in

![The M464 panel with both cuts pressed in](manual/panel-pressed.png)

Both keys are in and both LEDs lit: at the default switch settings the module is now a 100 Hz to 10 kHz band pass.

## Signal flow

```mermaid
flowchart LR
  IN[Input] --> LFK{LF key}
  LFK -- in --> LF[LF CUT high pass 18 dB/oct]
  LFK -- out --> HFK{HF key}
  LF --> HFK
  HFK -- in --> HF[HF CUT low pass 18 dB/oct]
  HFK -- out --> OUT[Output]
  HF --> OUT
```

With both keys out the signal passes untouched. Each cut is a 6 dB/octave section and a 12 dB/octave section in
series, as on the schematic.

## Operating tips

- Knobs: drag up or down to turn; hold Shift for fine travel; the scroll wheel moves a switch one position per
  notch; double-click returns it to its default.
- The push-buttons latch: click to toggle; pressed in = on, the cap sits lower and darker.
- Set the frequency with the key out, then press it in to hear the cut; press it again for before / after.
- A cut switched in starts from rest, as the hardware's did, so switching in mid-signal is clean of old filter
  state.
- For dialogue, LF 100 Hz in and HF 10 kHz in is a safe start. Raise LF CUT until the voice thins, then back one step.

## In the Ward-Beck Audio Tap

The same DSP (this crate with `default-features = false`) runs as the **M464** insert in Ward-Beck-Plugin-Core
`inserts`: the Audio Tap's `/api/inserts` chains and `/api/racks`, and the XTM's FILTERS rack. Its settings are
`lf_in`, `hf_in`, `lf` and `hf` (0 … 10); the Hz of each position is reported read only. In the XTM the first
FILTERS rack holds four M464, each beside an M462. The insert filters the first eight channels of a stream; more
channels pass through.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Formats | VST3, CLAP, standalone (Linux, Windows, macOS) |
| Channels | stereo 2 in / 2 out (default), mono 1 in / 1 out; each channel processed alike |
| Sample rates | any the host runs; corners pre-warped so each mark is −3 dB at any rate, clamped below 0.45 × the rate |
| Latency | 0 samples |
| Gain | unity |
| Filters | 3rd-order Butterworth, 18 dB/octave |
| Parameters | 4: HF CUT IN, HF CUT, LF CUT IN, LF CUT (all stepped) |
| Window | 214 × 893 px |
| Version | 26.12.30 |
| IDs | CLAP `ca.ward-beck.m464`; VST3 class `WBS-M464-HpLpFlt` |

## Troubleshooting

- **The host does not list it.** Check the bundle is in the VST3 or CLAP folder above itself, then rescan.
- **Turning a knob does nothing.** Its key is out (LED dark). Press it in.
- **15 kHz HF CUT does little at 44.1 kHz.** The corner sits close to the top of the band; the cut is there, but
  there is little above it to take away.
- **Little or no sound.** Both cuts in and overlapping (LF CUT above HF CUT, e.g. 4k against 500). Open one.
- **Standalone runs but is silent.** With no JACK server the default backend falls back to dummy (no audio). Start
  JACK, or run with `--backend alsa` (Linux), `coreaudio` (macOS) or `wasapi` (Windows), and pick devices with
  `--input-device` / `--output-device`.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
