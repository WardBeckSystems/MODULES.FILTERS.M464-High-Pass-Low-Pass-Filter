// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Ward-Beck M464 High Pass / Low Pass Filter (1976).
//!
//! `dsp` is the signal path on its own (used by the Ward-Beck Audio Tap). With the default feature `vst`
//! this crate is also a full VST3 / CLAP (CLever Audio Plug-in) plugin whose editor is the M464 front panel (drawing 464-04-003).

pub mod dsp;
pub mod filter;

#[cfg(feature = "vst")]
mod editor;
#[cfg(feature = "vst")]
pub use plugin::*;

#[cfg(feature = "vst")]
mod plugin {
    use crate::dsp::{Settings, HF_HZ, LF_HZ, M464};
    use nih_plug::prelude::*;
    use std::sync::Arc;

    fn frequency_label(frequency: f32) -> String {
        if frequency >= 1000.0 {
            format!("{} kHz", frequency / 1000.0)
        } else {
            format!("{frequency} Hz")
        }
    }

    #[derive(Params)]
    pub struct Params464 {
        #[persist = "editor-state"]
        pub editor_state: Arc<wbs_panel::nih_plug_egui::EguiState>,
        #[id = "hf_in"]
        pub hf_in: BoolParam,
        #[id = "hf"]
        pub hf: IntParam,
        #[id = "lf_in"]
        pub lf_in: BoolParam,
        #[id = "lf"]
        pub lf: IntParam,
    }

    impl Default for Params464 {
        fn default() -> Self {
            let defaults = Settings::default();
            Params464 {
                editor_state: crate::editor::default_state(),
                hf_in: BoolParam::new("HF CUT IN", defaults.hf_in),
                hf: IntParam::new("HF CUT", defaults.hf as i32, IntRange::Linear { min: 0, max: 10 })
                    .with_value_to_string(Arc::new(|position| frequency_label(HF_HZ[position.clamp(0, 10) as usize]))),
                lf_in: BoolParam::new("LF CUT IN", defaults.lf_in),
                lf: IntParam::new("LF CUT", defaults.lf as i32, IntRange::Linear { min: 0, max: 10 })
                    .with_value_to_string(Arc::new(|position| frequency_label(LF_HZ[position.clamp(0, 10) as usize]))),
            }
        }
    }

    impl Params464 {
        pub fn settings(&self) -> Settings {
            Settings { lf_in: self.lf_in.value(), lf: self.lf.value() as usize, hf_in: self.hf_in.value(), hf: self.hf.value() as usize }
        }

        /// The same settings from plain parameter values looked up by parameter id (boolean 0 / 1, integer and enumeration as
        /// their index): how a host outside nih-plug (the Pro Tools build) drives the DSP (Digital Signal Processing).
        pub fn settings_from(value_of: &dyn Fn(&str) -> f32) -> Settings {
            Settings { lf_in: (value_of("lf_in") > 0.5), lf: (value_of("lf").round() as i32) as usize, hf_in: (value_of("hf_in") > 0.5), hf: (value_of("hf").round() as i32) as usize }
        }
    }

    pub struct Plugin {
        params: Arc<Params464>,
        dsp: M464,
        /// The check-in with the Audio Tap on this computer (None until the host first initialises the plug-in).
        check_in: Option<wbs_panel::CheckIn>,
    }

    impl Default for Plugin {
        fn default() -> Self {
            Plugin { params: Arc::new(Params464::default()), dsp: M464::new(48000.0), check_in: None }
        }
    }

    impl nih_plug::prelude::Plugin for Plugin {
        const NAME: &'static str = "WBS M464 Hi Pass Lo Pass Filter";
        const VENDOR: &'static str = "Ward-Beck Systems";
        const URL: &'static str = "https://ward-beck.ca";
        const EMAIL: &'static str = "info@ward-beck.ca";
        const VERSION: &'static str = env!("CARGO_PKG_VERSION");

        const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
            AudioIOLayout { main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() },
            AudioIOLayout { main_input_channels: NonZeroU32::new(1), main_output_channels: NonZeroU32::new(1), ..AudioIOLayout::const_default() },
        ];
        const SAMPLE_ACCURATE_AUTOMATION: bool = false;
        type SysExMessage = ();
        type BackgroundTask = ();

        fn params(&self) -> Arc<dyn Params> {
            self.params.clone()
        }

        fn editor(&mut self, _asynchronous_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
            crate::editor::create(self.params.clone())
        }

        fn initialize(&mut self, _layout: &AudioIOLayout, configuration: &BufferConfig, context: &mut impl InitContext<Self>) -> bool {
            // once for each instance: a plug-in running in a DAW (Digital Audio Workstation) checks in with the local
            // Audio Tap, so that the Tap can list it (the posts run on their own thread, never the audio thread)
            if self.check_in.is_none() {
                self.check_in = Some(wbs_panel::CheckIn::start("M464", "Hi Pass Lo Pass Filter", wbs_panel::format_of(context.plugin_api()), Self::VERSION));
            }
            self.dsp.set_sample_rate(configuration.sample_rate);
            true
        }

        fn reset(&mut self) {
            self.dsp.reset();
        }

        fn process(&mut self, buffer: &mut Buffer, _auxiliary: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
            self.dsp.set(self.params.settings());
            self.dsp.process(buffer.as_slice());
            ProcessStatus::Normal
        }
    }

    impl ClapPlugin for Plugin {
        const CLAP_ID: &'static str = "ca.ward-beck.m464";
        const CLAP_DESCRIPTION: Option<&'static str> = Some("Ward-Beck M464 High Pass / Low Pass Filter (1976): 11-step LF and HF cuts, 18 dB/octave");
        const CLAP_MANUAL_URL: Option<&'static str> = Some("https://wardbecksystems.github.io/WBSps.ca/PAGES/M464.html");
        const CLAP_SUPPORT_URL: Option<&'static str> = None;
        const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono, ClapFeature::Filter];
    }

    impl Vst3Plugin for Plugin {
        const VST3_CLASS_ID: [u8; 16] = *b"WBS-M464-HpLpFlt";
        const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Filter];
    }

    #[cfg(test)]
    mod settings_from_tests {
        use super::*;

        #[test]
        fn settings_from_matches_settings() {
            let parameters = Params464::default();
            let map = parameters.param_map();
            let value_of = |id: &str| {
                let (_, pointer, _) = map.iter().find(|(parameter_id, _, _)| parameter_id == id).expect(id);
                unsafe { pointer.unmodulated_plain_value() }
            };
            assert_eq!(format!("{:?}", Params464::settings_from(&value_of)), format!("{:?}", parameters.settings()));
        }
    }

    nih_export_clap!(Plugin);
    nih_export_vst3!(Plugin);
}
