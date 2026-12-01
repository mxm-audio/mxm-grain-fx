//! The factory bank: fifty presets, as widely varied as the panel allows, written from the table
//! below (the owner, 2026-12-01: "It should have 50. Widely varied showing off as many parameters
//! as possible").
//!
//! ```bash
//! cargo run -p mxm-grain-fx --release --example build_presets
//! ```
//!
//! **This file is the source; `presets/*.json` and `presets/order.txt` are its output**, as
//! mxm-fx-bucket-verb's and mxm-bucket-delay's banks are. Each patch says what it is in the panel's
//! own words, and each parameter's own parser turns the words into the stored value, so a value that
//! looks right and is not cannot be typed: a string a parameter refuses is a panic naming the patch,
//! the id and the text. What a patch does not mention keeps **Init**'s value, but every patch names
//! the controls that make it what it is, Delay variation always among them: Init's ± 1.20 s would
//! otherwise smear every patch that means to be tight.
//!
//! **Freeze is Off in every patch.** It stops the recording, and a preset inserted on an empty
//! buffer with Freeze on would read silence until it was released; *Freeze pad* is a patch made to
//! be frozen, by hand, once it has heard something.
//!
//! Regenerating overwrites the files: change a patch here, run this, then render the bank
//! (`grain_fx_preset_renders`) and listen.

use mxm_grain_fx::params::{MxmGrainFxParams, RATE_SYNC, READ_DELAY_SYNC};
use mxm_grain_fx_dsp::BUFFER_S;
use mxm_preset::{Category, Instrument as _, Preset};
use nice_plug::prelude::*;
use std::path::PathBuf;

/// A host that applies what it is asked to.
struct ApplyingHost;

impl nice_plug::context::gui::GuiContextInner for ApplyingHost {
    // A test double has no host to ask for a restart (nice-plug 0.4).
    fn request_restart(&self) {}
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }
    unsafe fn raw_begin_set_parameter(&self, _param: nice_plug::params::internals::ParamPtr) {}
    unsafe fn raw_set_parameter_normalized(
        &self,
        param: nice_plug::params::internals::ParamPtr,
        value: f32,
    ) {
        unsafe {
            param._internal_set_normalized_value(value);
        }
    }
    unsafe fn raw_end_set_parameter(&self, _param: nice_plug::params::internals::ParamPtr) {}
    fn get_state(&self) -> PluginState {
        PluginState {
            version: String::new(),
            params: Default::default(),
            fields: Default::default(),
        }
    }
    fn set_state(&self, _: PluginState) {}
}

/// One patch: a file name, a display name, and what it changes about Init.
struct Patch {
    slug: &'static str,
    name: &'static str,
    /// `(parameter id, the value written the way the panel writes it)`.
    set: Vec<(&'static str, String)>,
}

impl Patch {
    /// One more value, computed rather than typed.
    fn and(mut self, id: &'static str, value: String) -> Self {
        self.set.push((id, value));
        self
    }

    /// **Grain rate synced to `division`**: Grain rate sync on, and the knob where it picks that
    /// division, written as the grains per second it reads there with sync off.
    fn rate_on(self, division: &str) -> Self {
        let division = sync_division(division, RATE_SYNC);
        let params = MxmGrainFxParams::default();
        let hz = params.rate.preview_plain(RATE_SYNC.position(division));
        self.and("ratesync", "On".into())
            .and("rate", format!("{hz:.4} grains/s"))
    }

    /// **Read delay synced to `division`**, the same way: the knob where it picks the division,
    /// written as the delay it reads there with sync off.
    fn delay_on(self, division: &str) -> Self {
        let division = sync_division(division, READ_DELAY_SYNC);
        let params = MxmGrainFxParams::default();
        let fraction = params
            .read_delay
            .preview_plain(READ_DELAY_SYNC.position(division));
        self.and("readdelaysync", "On".into()).and(
            "readdelay",
            format!("{:.3} ms", fraction * BUFFER_S * 1000.0),
        )
    }
}

/// `division` on `ladder`, or a panic naming what the ladder holds.
fn sync_division(division: &str, ladder: mxm_tempo::Ladder) -> mxm_tempo::Division {
    mxm_tempo::Division::parse(division)
        .filter(|&d| ladder.span.contains(d))
        .unwrap_or_else(|| {
            panic!(
                "{division} is not on the ladder, which runs {} to {}",
                ladder.span.shortest().label(),
                ladder.span.longest().label()
            )
        })
}

/// A patch: its file, its name, and what it changes about Init.
fn patch(slug: &'static str, name: &'static str, own: &[(&'static str, &str)]) -> Patch {
    Patch {
        slug,
        name,
        set: own.iter().map(|(id, v)| (*id, (*v).to_owned())).collect(),
    }
}

/// **Fifty, from a breath of detune to a frozen fog**: clouds and washes, pitch and shimmer,
/// thickening and detune, the two tempo syncs, reversal, glitch and grit, the sub-period buzz the
/// shortest grains make, and scatter delays of whole events. Every control but Freeze moves in
/// some patch, and each of the four onset families, Regular to Random, runs in several.
fn catalogue() -> Vec<Patch> {
    vec![
        // ---- Clouds and washes: smooth windows, a stochastic scheduler, a wide read.
        patch(
            "soft-cloud",
            "Soft cloud",
            &[
                ("size", "120 ms"),
                ("rate", "40 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "300 ms"),
                ("delayvar", "± 400 ms"),
                ("pitchvar", "± 6 ct"),
                ("levelvar", "0 to -3.0 dB"),
                ("shape", "Smooth"),
                ("width", "80 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "dense-haze",
            "Dense haze",
            &[
                ("size", "250 ms"),
                ("sizevar", "± 80 ms"),
                ("rate", "120 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 1.50 s"),
                ("pitchvar", "± 15 ct"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "35 %"),
                ("mix", "60 %"),
            ],
        ),
        patch(
            "long-smear",
            "Long smear",
            &[
                ("size", "400 ms"),
                ("rate", "50 grains/s"),
                ("onsettiming", "Handed over 60 %"),
                ("readdelay", "1.00 s"),
                ("delayvar", "± 2.00 s"),
                ("shape", "Smooth"),
                ("width", "90 %"),
                ("feedback", "50 %"),
                ("mix", "55 %"),
            ],
        ),
        patch(
            "evaporate",
            "Evaporate",
            &[
                ("size", "80 ms"),
                ("rate", "90 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "200 ms"),
                ("delayvar", "± 600 ms"),
                ("pitchvar", "± 30 ct"),
                ("levelvar", "0 to -12.0 dB"),
                ("shape", "85 %"),
                ("width", "100 %"),
                ("feedback", "60 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "ambient-bed",
            "Ambient bed",
            &[
                ("size", "300 ms"),
                ("sizevar", "± 100 ms"),
                ("rate", "80 grains/s"),
                ("onsettiming", "Handed over 80 %"),
                ("readdelay", "1.50 s"),
                ("delayvar", "± 2.50 s"),
                ("pitchvar", "± 10 ct"),
                ("reversechance", "30 %"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "45 %"),
                ("mix", "65 %"),
            ],
        ),
        patch(
            "low-fog",
            "Low fog",
            &[
                ("size", "500 ms"),
                ("rate", "60 grains/s"),
                ("onsettiming", "Random"),
                ("transpose", "-12 st"),
                ("pitchvar", "± 5 ct"),
                ("readdelay", "2.00 s"),
                ("delayvar", "± 1.80 s"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "30 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "endless-wash",
            "Endless wash",
            &[
                ("size", "350 ms"),
                ("rate", "100 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.50 s"),
                ("delayvar", "± 1.00 s"),
                ("reversechance", "20 %"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "60 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "freeze-pad",
            "Freeze pad",
            &[
                ("size", "450 ms"),
                ("sizevar", "± 120 ms"),
                ("rate", "70 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.00 s"),
                ("delayvar", "± 1.00 s"),
                ("pitchvar", "± 7 ct"),
                ("levelvar", "0 to -4.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "70 %"),
            ],
        ),
        // ---- Pitch and shimmer: Transpose fixes a grain's pitch for its life, and Feedback
        //      granulates the transposed grains again, a step further each pass.
        patch(
            "octave-halo",
            "Octave halo",
            &[
                ("transpose", "12 st"),
                ("pitchvar", "± 5 ct"),
                ("size", "150 ms"),
                ("rate", "60 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "100 ms"),
                ("delayvar", "± 200 ms"),
                ("shape", "Smooth"),
                ("width", "80 %"),
                ("feedback", "40 %"),
                ("mix", "40 %"),
            ],
        ),
        patch(
            "shimmer-stairs",
            "Shimmer stairs",
            &[
                ("transpose", "12 st"),
                ("size", "200 ms"),
                ("rate", "50 grains/s"),
                ("onsettiming", "Handed over 50 %"),
                ("readdelay", "400 ms"),
                ("delayvar", "± 300 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "70 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "fifth-above",
            "Fifth above",
            &[
                ("transpose", "7 st"),
                ("pitchvar", "± 3 ct"),
                ("size", "100 ms"),
                ("rate", "50 grains/s"),
                ("onsettiming", "Jittered 60 %"),
                ("readdelay", "40 ms"),
                ("delayvar", "± 40 ms"),
                ("shape", "Triangle"),
                ("width", "50 %"),
                ("mix", "40 %"),
            ],
        ),
        patch(
            "sub-octave",
            "Sub octave",
            &[
                ("transpose", "-12 st"),
                ("size", "120 ms"),
                ("rate", "40 grains/s"),
                ("onsettiming", "Jittered 40 %"),
                ("readdelay", "100 ms"),
                ("delayvar", "± 30 ms"),
                ("shape", "Smooth"),
                ("width", "30 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "abyss",
            "Abyss",
            &[
                ("transpose", "-24 st"),
                ("size", "300 ms"),
                ("rate", "30 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "800 ms"),
                ("delayvar", "± 500 ms"),
                ("shape", "Smooth"),
                ("width", "70 %"),
                ("feedback", "25 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "falling-fourths",
            "Falling fourths",
            &[
                ("transpose", "-5 st"),
                ("size", "180 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Jittered 30 %"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 100 ms"),
                ("shape", "Triangle"),
                ("width", "80 %"),
                ("feedback", "65 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "pitch-cloud",
            "Pitch cloud",
            &[
                ("pitchvar", "± 12 st"),
                ("size", "90 ms"),
                ("rate", "80 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "300 ms"),
                ("delayvar", "± 500 ms"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "sparkle",
            "Sparkle",
            &[
                ("transpose", "24 st"),
                ("pitchvar", "± 10 ct"),
                ("size", "60 ms"),
                ("rate", "30 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 1.00 s"),
                ("levelvar", "0 to -9.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "35 %"),
            ],
        ),
        // ---- Thickening and detune: a short read, a few cents of pitch variation, and a
        //      scheduler handed far enough over that the grains stop summing as one.
        patch(
            "gentle-detune",
            "Gentle detune",
            &[
                ("pitchvar", "± 8 ct"),
                ("size", "70 ms"),
                ("rate", "100 grains/s"),
                ("onsettiming", "Handed over 40 %"),
                ("readdelay", "15 ms"),
                ("delayvar", "± 10 ms"),
                ("shape", "Smooth"),
                ("width", "80 %"),
                ("mix", "40 %"),
            ],
        ),
        patch(
            "ensemble",
            "Ensemble",
            &[
                ("pitchvar", "± 15 ct"),
                ("levelvar", "0 to -2.0 dB"),
                ("size", "120 ms"),
                ("rate", "120 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "25 ms"),
                ("delayvar", "± 20 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "wide-double",
            "Wide double",
            &[
                ("pitchvar", "± 4 ct"),
                ("size", "50 ms"),
                ("rate", "80 grains/s"),
                ("onsettiming", "Handed over 20 %"),
                ("readdelay", "30 ms"),
                ("delayvar", "± 8 ms"),
                ("shape", "75 %"),
                ("width", "100 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "seasick",
            "Seasick",
            &[
                ("pitchvar", "± 50 ct"),
                ("size", "200 ms"),
                ("sizevar", "± 60 ms"),
                ("rate", "40 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "50 ms"),
                ("delayvar", "± 60 ms"),
                ("shape", "Smooth"),
                ("width", "70 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "tape-warble",
            "Tape warble",
            &[
                ("pitchvar", "± 25 ct"),
                ("size", "250 ms"),
                ("rate", "16 grains/s"),
                ("onsettiming", "Jittered 20 %"),
                ("readdelay", "80 ms"),
                ("delayvar", "± 15 ms"),
                ("shape", "Smooth"),
                ("width", "20 %"),
                ("mix", "60 %"),
            ],
        ),
        patch(
            "choir-of-one",
            "Choir of one",
            &[
                ("pitchvar", "± 20 ct"),
                ("size", "160 ms"),
                ("sizevar", "± 60 ms"),
                ("levelvar", "0 to -4.0 dB"),
                ("rate", "150 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "40 ms"),
                ("delayvar", "± 80 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "55 %"),
            ],
        ),
        // ---- In time: Grain rate sync and Read delay sync on the host's tempo, Regular onsets
        //      so the grid is heard.
        patch(
            "sixteenth-stutter",
            "Sixteenth stutter",
            &[
                ("size", "60 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "25 %"),
                ("width", "40 %"),
                ("mix", "50 %"),
            ],
        )
        .rate_on("1/16")
        .delay_on("1/8"),
        patch(
            "eighth-chop",
            "Eighth chop",
            &[
                ("size", "120 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 250 ms"),
                ("reversechance", "25 %"),
                ("shape", "25 %"),
                ("width", "70 %"),
                ("mix", "55 %"),
            ],
        )
        .rate_on("1/8")
        .delay_on("1/4"),
        patch(
            "triplet-scatter",
            "Triplet scatter",
            &[
                ("size", "100 ms"),
                ("onsettiming", "Jittered 20 %"),
                ("delayvar", "± 500 ms"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "Triangle"),
                ("width", "100 %"),
                ("mix", "50 %"),
            ],
        )
        .rate_on("1/8T")
        .delay_on("1/4."),
        patch(
            "dotted-echoes",
            "Dotted echoes",
            &[
                ("size", "200 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "Smooth"),
                ("width", "80 %"),
                ("feedback", "50 %"),
                ("mix", "40 %"),
            ],
        )
        .rate_on("1/8.")
        .delay_on("1/8."),
        patch(
            "quarter-repeats",
            "Quarter repeats",
            &[
                ("size", "300 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 5 ms"),
                ("shape", "Triangle"),
                ("width", "60 %"),
                ("feedback", "40 %"),
                ("mix", "40 %"),
            ],
        )
        .rate_on("1/4")
        .delay_on("1/2"),
        patch(
            "glitch-sequencer",
            "Glitch sequencer",
            &[
                ("size", "30 ms"),
                ("sizevar", "± 20 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 800 ms"),
                ("reversechance", "40 %"),
                ("levelvar", "0 to -12.0 dB"),
                ("shape", "Hard"),
                ("width", "100 %"),
                ("mix", "60 %"),
            ],
        )
        .rate_on("1/32")
        .delay_on("1/16"),
        patch(
            "pitch-steps",
            "Pitch steps",
            &[
                ("size", "110 ms"),
                ("onsettiming", "Regular"),
                ("pitchvar", "± 7.0 st"),
                ("delayvar", "± 100 ms"),
                ("shape", "Triangle"),
                ("width", "80 %"),
                ("mix", "50 %"),
            ],
        )
        .rate_on("1/16")
        .delay_on("1/8"),
        patch(
            "bar-behind",
            "Bar behind",
            &[
                ("size", "500 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 50 ms"),
                ("reversechance", "50 %"),
                ("shape", "Smooth"),
                ("width", "50 %"),
                ("feedback", "30 %"),
                ("mix", "45 %"),
            ],
        )
        .rate_on("1/8")
        .delay_on("1/1"),
        // ---- Reversed: Reverse chance is the probability a grain reads backwards.
        patch(
            "reverse-swell",
            "Reverse swell",
            &[
                ("reversechance", "100 %"),
                ("size", "400 ms"),
                ("rate", "10 grains/s"),
                ("onsettiming", "Jittered 40 %"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 100 ms"),
                ("shape", "Smooth"),
                ("width", "60 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "backwards-cloud",
            "Backwards cloud",
            &[
                ("reversechance", "100 %"),
                ("size", "200 ms"),
                ("rate", "60 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "600 ms"),
                ("delayvar", "± 1.00 s"),
                ("pitchvar", "± 10 ct"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "40 %"),
                ("mix", "55 %"),
            ],
        ),
        patch(
            "either-way",
            "Either way",
            &[
                ("reversechance", "50 %"),
                ("size", "150 ms"),
                ("rate", "30 grains/s"),
                ("onsettiming", "Jittered 70 %"),
                ("readdelay", "300 ms"),
                ("delayvar", "± 200 ms"),
                ("levelvar", "0 to -3.0 dB"),
                ("shape", "70 %"),
                ("width", "90 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "reverse-octave",
            "Reverse octave",
            &[
                ("reversechance", "100 %"),
                ("transpose", "12 st"),
                ("size", "250 ms"),
                ("rate", "20 grains/s"),
                ("onsettiming", "Handed over 30 %"),
                ("readdelay", "800 ms"),
                ("delayvar", "± 300 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "45 %"),
                ("mix", "40 %"),
            ],
        ),
        patch(
            "reverse-tape",
            "Reverse tape",
            &[
                ("reversechance", "100 %"),
                ("size", "450 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "Triangle"),
                ("width", "30 %"),
                ("feedback", "35 %"),
                ("mix", "45 %"),
            ],
        )
        .rate_on("1/4")
        .delay_on("1/4"),
        // ---- Glitch and grit: hard windows, short grains, every variation open.
        patch(
            "dust",
            "Dust",
            &[
                ("size", "3 ms"),
                ("rate", "300 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 1.00 s"),
                ("levelvar", "0 to -12.0 dB"),
                ("shape", "Hard"),
                ("width", "100 %"),
                ("mix", "40 %"),
            ],
        ),
        patch(
            "broken-radio",
            "Broken radio",
            &[
                ("size", "12 ms"),
                ("sizevar", "± 10 ms"),
                ("rate", "60 grains/s"),
                ("onsettiming", "Handed over 70 %"),
                ("readdelay", "100 ms"),
                ("delayvar", "± 400 ms"),
                ("pitchvar", "± 3.0 st"),
                ("reversechance", "30 %"),
                ("shape", "Hard"),
                ("width", "50 %"),
                ("feedback", "20 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "shards",
            "Shards",
            &[
                ("transpose", "7 st"),
                ("pitchvar", "± 12 st"),
                ("size", "25 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.00 s"),
                ("delayvar", "± 2.00 s"),
                ("reversechance", "50 %"),
                ("levelvar", "0 to -9.0 dB"),
                ("shape", "Hard"),
                ("width", "100 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "stutter-loop",
            "Stutter loop",
            &[
                ("size", "120 ms"),
                ("rate", "8.0 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "125 ms"),
                ("delayvar", "± 0 ms"),
                ("shape", "10 %"),
                ("width", "20 %"),
                ("feedback", "75 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "grit",
            "Grit",
            &[
                ("size", "6 ms"),
                ("sizevar", "± 3 ms"),
                ("rate", "400 grains/s"),
                ("onsettiming", "Jittered 90 %"),
                ("readdelay", "20 ms"),
                ("delayvar", "± 20 ms"),
                ("pitchvar", "± 1.0 st"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "20 %"),
                ("width", "60 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "swarm",
            "Swarm",
            &[
                ("size", "30 ms"),
                ("sizevar", "± 20 ms"),
                ("rate", "450 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.00 s"),
                ("delayvar", "± 2.00 s"),
                ("pitchvar", "± 5.0 st"),
                ("levelvar", "0 to -12.0 dB"),
                ("shape", "Triangle"),
                ("width", "100 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "square-gate",
            "Square gate",
            &[
                ("size", "30 ms"),
                ("rate", "16 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "0 ms"),
                ("delayvar", "± 0 ms"),
                ("shape", "Hard"),
                ("width", "0 %"),
                ("mix", "100 %"),
            ],
        ),
        // ---- Buzz: grains shorter than a period, started on a clock fast enough to be a pitch.
        patch(
            "buzz-box",
            "Buzz box",
            &[
                ("size", "2 ms"),
                ("rate", "220 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "200 ms"),
                ("delayvar", "± 300 ms"),
                ("shape", "Hard"),
                ("width", "30 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "pulsar",
            "Pulsar",
            &[
                ("size", "8 ms"),
                ("rate", "110 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "50 ms"),
                ("delayvar", "± 50 ms"),
                ("shape", "Smooth"),
                ("width", "40 %"),
                ("feedback", "50 %"),
                ("mix", "55 %"),
            ],
        ),
        patch(
            "ring-buzz",
            "Ring buzz",
            &[
                ("size", "2 ms"),
                ("rate", "440 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "5 ms"),
                ("delayvar", "± 1 ms"),
                ("shape", "Triangle"),
                ("width", "20 %"),
                ("mix", "60 %"),
            ],
        ),
        patch(
            "insect-wings",
            "Insect wings",
            &[
                ("transpose", "12 st"),
                ("pitchvar", "± 2.0 st"),
                ("size", "5 ms"),
                ("rate", "150 grains/s"),
                ("onsettiming", "Jittered 50 %"),
                ("readdelay", "300 ms"),
                ("delayvar", "± 500 ms"),
                ("levelvar", "0 to -8.0 dB"),
                ("shape", "20 %"),
                ("width", "100 %"),
                ("mix", "40 %"),
            ],
        ),
        // ---- Scatter delays: grains long enough to be events, few of them, far back.
        patch(
            "scatter-delay",
            "Scatter delay",
            &[
                ("size", "350 ms"),
                ("rate", "3.0 grains/s"),
                ("onsettiming", "Handed over 50 %"),
                ("readdelay", "750 ms"),
                ("delayvar", "± 600 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "40 %"),
                ("mix", "35 %"),
            ],
        ),
        patch(
            "memory-fragments",
            "Memory fragments",
            &[
                ("size", "500 ms"),
                ("sizevar", "± 200 ms"),
                ("rate", "1.5 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "2.50 s"),
                ("delayvar", "± 1.50 s"),
                ("pitchvar", "± 15 ct"),
                ("reversechance", "30 %"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "25 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "ghost-echoes",
            "Ghost echoes",
            &[
                ("size", "220 ms"),
                ("rate", "4.0 grains/s"),
                ("onsettiming", "Jittered 60 %"),
                ("readdelay", "1.20 s"),
                ("delayvar", "± 200 ms"),
                ("pitchvar", "± 40 ct"),
                ("levelvar", "0 to -9.0 dB"),
                ("shape", "Smooth"),
                ("width", "90 %"),
                ("feedback", "55 %"),
                ("mix", "35 %"),
            ],
        ),
        patch(
            "far-away",
            "Far away",
            &[
                ("size", "450 ms"),
                ("sizevar", "± 50 ms"),
                ("rate", "2.0 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "3.50 s"),
                ("delayvar", "± 400 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "20 %"),
                ("mix", "40 %"),
            ],
        ),
    ]
}

fn main() {
    let patches = catalogue();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("presets");
    std::fs::create_dir_all(&dir).expect("the presets directory");
    // The table is the whole bank: a file it no longer names goes, so a dropped patch cannot linger.
    for entry in std::fs::read_dir(&dir).expect("the presets directory") {
        let path = entry.expect("an entry").path();
        if path.extension().is_some_and(|e| e == "json") {
            std::fs::remove_file(&path).expect("removing an old preset");
        }
    }

    // Every slug and every name its own: two files with one name is a browser with a duplicate
    // row, and two patches with one slug is one file silently overwriting another.
    for (i, patch) in patches.iter().enumerate() {
        for other in &patches[i + 1..] {
            assert_ne!(patch.slug, other.slug, "two patches share a file name");
            assert_ne!(patch.name, other.name, "two patches share a display name");
        }
    }

    let host = ApplyingHost;
    let setter = ParamSetter::new(&host);
    let mut order = String::new();

    for patch in &patches {
        // A fresh Init each time: a preset states its difference from Init.
        let params = MxmGrainFxParams::default();
        let all = params.parameters();
        for (id, text) in &patch.set {
            let (_, param) = all
                .iter()
                .find(|(pid, _)| pid == id)
                .unwrap_or_else(|| panic!("{}: `{id}` is not a parameter", patch.name));
            let normalised = param.parse(text).unwrap_or_else(|| {
                panic!(
                    "{}: `{id}` will not accept {text:?}; it formats as {:?}",
                    patch.name,
                    param.text()
                )
            });
            param.set(&setter, normalised);
        }
        assert!(
            !params.freeze.value(),
            "{}: a factory preset never loads frozen",
            patch.name
        );
        let preset = Preset::capture(patch.name, Category::Fx, &params);
        std::fs::write(dir.join(format!("{}.json", patch.slug)), preset.to_json())
            .expect("writing the preset");
        order.push_str(&format!("{}.json\n", patch.slug));
    }
    std::fs::write(dir.join("order.txt"), order).expect("writing order.txt");
    println!("{} presets written to {}", patches.len(), dir.display());
}
