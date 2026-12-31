# M464 High Pass / Low Pass Filter: plugin

Manual: [MANUAL.md](MANUAL.md) — the panel, every control, signal flow. Tests: [TEST.md](TEST.md).

The Ward-Beck M464 High Pass / Low Pass Filter (1976|9) as a **VST3 / CLAP plugin** with its front panel, and as
the DSP the **Ward-Beck Audio Tap** can run as an insert.

While an instance is loaded, the plugin checks in with the Ward-Beck Audio Tap on the same computer: every
30 seconds it posts to `http://127.0.0.1:8467/api/daw` an instance id, the module's model and name, the host
program's name, the plugin format and the version. With no Tap running, nothing happens.

**Download** the VST3 / CLAP for Windows, macOS and Linux from this repo's [releases](https://github.com/WardBeckSystems/MODULES.FILTERS.M464-High-Pass-Low-Pass-Filter/releases/latest). All Ward-Beck plugins: [Ward-Beck Plugin Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core#plugins).

| Control | Positions | What it does |
|---|---|---|
| HF CUT (SW2) | 500, 1k, 2k, 3k, 4k, 5k, 6k, 8k, 10k, 12k, 15k Hz | low pass, 18 dB/octave, calibrated at the 3 dB corner |
| HF (SW4) + LED | in / out | inserts the HF cut and lights its LED |
| LF CUT (SW1) | 27, 45, 70, 100, 150, 220, 330, 500, 1k, 2k, 4k Hz | high pass, 18 dB/octave, calibrated at the 3 dB corner |
| LF (SW3) + LED | in / out | inserts the LF cut and lights its LED |

Unity gain. Each cut is a 6 dB/octave section and a 12 dB/octave section in series (as on the schematic),
aligned as a 3rd-order Butterworth so every switch position is its -3 dB point at any sample rate.

```bash
cargo xtask bundle wbs-m464 --release        # target/bundled/wbs-m464.vst3 and wbs-m464.clap
cargo test --locked --no-default-features    # the DSP's tests, as the release runs them (all tests: TEST.md)
python3 tools/build_plugins.py M464          # (from WBSps.ca) build, deploy to ~/.vst3 ~/.clap, load in REAPER
```

**Sources.** Technical data and circuit description (manual pages 1-1, 2-1, 2-2); front panel 464-04-003 issue 2
(the switch positions, layout and insert buttons).

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
