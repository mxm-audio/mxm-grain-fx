//! The factory bank: fifty presets, each a sound somebody reaches for, written from the table below.
//!
//! ```bash
//! cargo run -p mxm-grain-fx --release --example build_presets
//! ```
//!
//! **Every patch starts from its purpose**: one sentence saying what it does to which kind of sound,
//! written first and kept beside the values (the owner, 2026-12-01, of a bank built to touch every
//! control: "I dont think the presets are very inspiring. Not quite sure what your goal was with each
//! of them. THey were very much samey samey"). The purposes are written to `tools/data/purposes.tsv`
//! for the listening page, so each sound is judged against what it set out to do. Showing the panel
//! off is the bank's spread, never a patch's checklist.
//!
//! **Most patches are wet**: a granular effect is heard when the grains are, so a sound-design patch
//! sits at 60–100 % Mix. The dry stays only where the patch is an insert that adds to it — a double,
//! a harmony, an echo, a space.
//!
//! **This file is the source; `presets/*.json` and `presets/order.txt` are its output**, as
//! mxm-fx-bucket-verb's and mxm-bucket-delay's banks are. Each value is written in the panel's own
//! words and turned into the stored value by its parameter's own parser, so a value that looks right
//! and is not cannot be typed: a string a parameter refuses is a panic naming the patch, the id and
//! the text. Every patch names Delay variation, so Init's wide spread never leaks into a tight one,
//! and keeps it inside the buffer (no wider than its Read delay, and short of the buffer's far end):
//! a spread past either end piles grains up at that end, where they sum louder than the engine
//! allows for.
//!
//! **Freeze is Off in every patch.** It stops the recording, and a preset inserted on an empty
//! buffer with Freeze on would read silence until it was released; *Freeze pad* is made to be frozen
//! by hand once it has heard something.
//!
//! Regenerating overwrites the files: change a patch here, run this, then render the bank
//! (`grain_fx_preset_renders`), check it for near-duplicates (`tools/distinct.py`), look and listen.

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

/// One patch: a file name, a display name, what it is for, and what it changes about Init.
struct Patch {
    slug: &'static str,
    name: &'static str,
    /// What it does to which kind of sound, in one sentence: the test every value answers to.
    purpose: &'static str,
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

/// A patch: its file, its name, its purpose, and what it changes about Init.
fn patch(
    slug: &'static str,
    name: &'static str,
    purpose: &'static str,
    own: &[(&'static str, &str)],
) -> Patch {
    Patch {
        slug,
        name,
        purpose,
        set: own.iter().map(|(id, v)| (*id, (*v).to_owned())).collect(),
    }
}

/// **Fifty, in nine families**, each family a different thing a granular processor does to a sound:
/// inserts that double and harmonise it, pitch cascades through the loop, clouds and textures,
/// drones, patterns on the host's grid, reversals, glitches, spaces and echoes, and transformations.
fn catalogue() -> Vec<Patch> {
    vec![
        // ---- Doubles and harmonies: inserts, the dry kept, the grains tight behind it.
        patch(
            "wide-double",
            "Wide double",
            "A mono vocal or guitar becomes a wide double-track: two takes' worth of tiny timing and pitch drift, spread apart.",
            &[
                ("size", "60 ms"),
                ("rate", "80 grains/s"),
                ("onsettiming", "Handed over 30 %"),
                ("readdelay", "25 ms"),
                ("delayvar", "± 12 ms"),
                ("pitchvar", "± 6 ct"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "choir",
            "Choir",
            "One singer becomes a section: a dozen copies, each a few cents and milliseconds apart, filling the stereo field.",
            &[
                ("size", "120 ms"),
                ("sizevar", "± 40 ms"),
                ("rate", "45 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "45 ms"),
                ("delayvar", "± 40 ms"),
                ("pitchvar", "± 18 ct"),
                ("levelvar", "0 to -4.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "75 %"),
            ],
        ),
        patch(
            "octave-below",
            "Octave below",
            "Adds the same part an octave down, tight to the source: weight under a voice, a lead or a guitar.",
            &[
                ("transpose", "-12 st"),
                ("size", "90 ms"),
                ("rate", "60 grains/s"),
                ("onsettiming", "Jittered 30 %"),
                ("readdelay", "20 ms"),
                ("delayvar", "± 5 ms"),
                ("shape", "Smooth"),
                ("width", "20 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "octave-above",
            "Octave above",
            "Adds a bright octave up, tight to the source: a twelve-string ring on guitar, a thin high harmony on a voice.",
            &[
                ("transpose", "12 st"),
                ("size", "70 ms"),
                ("rate", "70 grains/s"),
                ("onsettiming", "Jittered 30 %"),
                ("readdelay", "15 ms"),
                ("delayvar", "± 5 ms"),
                ("shape", "Smooth"),
                ("width", "40 %"),
                ("mix", "45 %"),
            ],
        ),
        // ---- Cascades: Feedback granulates the transposed grains again, a step further each pass.
        patch(
            "shimmer",
            "Shimmer",
            "Every pass an octave higher: a held chord blooms into a bright halo that keeps rising after you let go.",
            &[
                ("transpose", "12 st"),
                ("pitchvar", "± 5 ct"),
                ("size", "220 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "300 ms"),
                ("delayvar", "± 250 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "85 %"),
                ("mix", "60 %"),
            ],
        ),
        patch(
            "fifths-ladder",
            "Fifths ladder",
            "Each repeat a fifth higher: a phrase climbs in fifths into a glassy tail.",
            &[
                ("transpose", "7 st"),
                ("size", "180 ms"),
                ("rate", "30 grains/s"),
                ("onsettiming", "Jittered 40 %"),
                ("readdelay", "400 ms"),
                ("delayvar", "± 60 ms"),
                ("shape", "Triangle"),
                ("width", "80 %"),
                ("feedback", "75 %"),
                ("mix", "55 %"),
            ],
        ),
        patch(
            "falling-fourths",
            "Falling fourths",
            "Each repeat a fourth lower: a phrase walks down a staircase into the dark.",
            &[
                ("transpose", "-5 st"),
                ("size", "240 ms"),
                ("rate", "20 grains/s"),
                ("onsettiming", "Jittered 25 %"),
                ("readdelay", "450 ms"),
                ("delayvar", "± 40 ms"),
                ("shape", "Triangle"),
                ("width", "70 %"),
                ("feedback", "70 %"),
                ("mix", "55 %"),
            ],
        ),
        patch(
            "sparkle",
            "Sparkle",
            "Two octaves up, sparse and scattered: glints of bells over the source.",
            &[
                ("transpose", "24 st"),
                ("pitchvar", "± 8 ct"),
                ("size", "50 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "400 ms"),
                ("delayvar", "± 350 ms"),
                ("levelvar", "0 to -9.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "30 %"),
                ("mix", "55 %"),
            ],
        ),
        patch(
            "abyss",
            "Abyss",
            "Two octaves down, smeared and recycled: any sound becomes a slow sub-bass rumble.",
            &[
                ("transpose", "-24 st"),
                ("size", "450 ms"),
                ("rate", "15 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.00 s"),
                ("delayvar", "± 800 ms"),
                ("shape", "Smooth"),
                ("width", "60 %"),
                ("feedback", "40 %"),
                ("mix", "80 %"),
            ],
        ),
        // ---- Clouds and textures: the source dissolved into its own fragments, wet.
        patch(
            "cloud",
            "Cloud",
            "The classic granular cloud: the sound dissolves into a soft, shimmering swarm of its own fragments.",
            &[
                ("size", "120 ms"),
                ("rate", "40 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "600 ms"),
                ("delayvar", "± 500 ms"),
                ("pitchvar", "± 10 ct"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "85 %"),
            ],
        ),
        patch(
            "blur",
            "Blur",
            "Takes the edges off everything: attacks melt into one continuous wash and only the harmony is left.",
            &[
                ("size", "350 ms"),
                ("sizevar", "± 100 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "600 ms"),
                ("delayvar", "± 550 ms"),
                ("shape", "Smooth"),
                ("width", "80 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "swarm",
            "Swarm",
            "A buzzing swarm of short grains at scattered pitches: insects made of your sound.",
            &[
                ("size", "25 ms"),
                ("sizevar", "± 15 ms"),
                ("rate", "250 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.00 s"),
                ("delayvar", "± 900 ms"),
                ("pitchvar", "± 5.0 st"),
                ("levelvar", "0 to -4.0 dB"),
                ("shape", "Triangle"),
                ("width", "100 %"),
                ("mix", "80 %"),
            ],
        ),
        patch(
            "rain",
            "Rain",
            "Sparse droplets of the source at scattered pitches, pattering across the stereo field.",
            &[
                ("size", "18 ms"),
                ("rate", "50 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.20 s"),
                ("delayvar", "± 1.00 s"),
                ("pitchvar", "± 7.0 st"),
                ("levelvar", "0 to -3.0 dB"),
                ("shape", "Smooth"),
                ("width", "40 %"),
                ("mix", "75 %"),
            ],
        ),
        patch(
            "dust",
            "Dust",
            "Crackle made of the material itself: tiny clicks that follow its loudness and its colour.",
            &[
                ("size", "3 ms"),
                ("rate", "250 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "700 ms"),
                ("delayvar", "± 600 ms"),
                ("levelvar", "0 to -12.0 dB"),
                ("shape", "Hard"),
                ("width", "100 %"),
                ("mix", "50 %"),
            ],
        ),
        patch(
            "pitch-cloud",
            "Pitch cloud",
            "Every grain a random pitch up to an octave either way: a melody becomes an atonal haze.",
            &[
                ("pitchvar", "± 12 st"),
                ("size", "90 ms"),
                ("rate", "90 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 400 ms"),
                ("shape", "Smooth"),
                ("width", "60 %"),
                ("mix", "80 %"),
            ],
        ),
        // ---- Drones: the sound held long after it stops.
        patch(
            "endless",
            "Endless",
            "Holds whatever you play as a slowly turning drone that outlasts the notes by many seconds.",
            &[
                ("size", "500 ms"),
                ("rate", "14 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "2.00 s"),
                ("delayvar", "± 1.50 s"),
                ("pitchvar", "± 4 ct"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "88 %"),
                ("mix", "85 %"),
            ],
        ),
        patch(
            "freeze-pad",
            "Freeze pad",
            "Made to be frozen: press Freeze and the last seconds become a still, breathing pad you can play over.",
            &[
                ("size", "450 ms"),
                ("sizevar", "± 100 ms"),
                ("rate", "15 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "800 ms"),
                ("delayvar", "± 700 ms"),
                ("pitchvar", "± 6 ct"),
                ("levelvar", "0 to -4.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "glacier",
            "Glacier",
            "A few very long, slow swells at a time, half of them backwards: the last seconds drift past like ice.",
            &[
                ("size", "500 ms"),
                ("rate", "3.0 grains/s"),
                ("onsettiming", "Jittered 70 %"),
                ("readdelay", "2.00 s"),
                ("delayvar", "± 1.50 s"),
                ("reversechance", "50 %"),
                ("shape", "Smooth"),
                ("width", "60 %"),
                ("feedback", "30 %"),
                ("mix", "90 %"),
            ],
        ),
        // ---- On the grid: both syncs on the host's tempo, Regular onsets so the grid is heard.
        patch(
            "beat-shuffle",
            "Beat shuffle",
            "Re-sequences a drum loop on the sixteenths: each step plays a slice from somewhere in the last two beats.",
            &[
                ("size", "155 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 1.10 s"),
                ("shape", "15 %"),
                ("width", "30 %"),
                ("mix", "100 %"),
            ],
        )
        .rate_on("1/16")
        .delay_on("1/2"),
        patch(
            "triplet-shuffle",
            "Triplet shuffle",
            "Re-cuts a loop into triplets against its own beat: a lopsided, swung re-sequence of slices from the last two beats.",
            &[
                ("size", "205 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 1.10 s"),
                ("shape", "15 %"),
                ("width", "30 %"),
                ("mix", "100 %"),
            ],
        )
        .rate_on("1/8T")
        .delay_on("1/2"),
        patch(
            "rolls",
            "Rolls",
            "Thirty-second-note rolls of slices from the last beat: instant drum fills from any loop.",
            &[
                ("size", "60 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 250 ms"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "Hard"),
                ("width", "50 %"),
                ("mix", "100 %"),
            ],
        )
        .rate_on("1/32")
        .delay_on("1/4"),
        patch(
            "stutter",
            "Stutter",
            "A sixteenth-note slice repeats and decays, the way a sampler stutters a break.",
            &[
                ("size", "140 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "15 %"),
                ("width", "20 %"),
                ("feedback", "85 %"),
                ("mix", "75 %"),
            ],
        )
        .rate_on("1/16")
        .delay_on("1/16"),
        patch(
            "gate",
            "Gate",
            "A hard sixteenth-note gate with random accents: a trance chop for pads and chords.",
            &[
                ("size", "70 ms"),
                ("onsettiming", "Regular"),
                ("readdelay", "0 ms"),
                ("delayvar", "± 0 ms"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "Hard"),
                ("width", "0 %"),
                ("mix", "100 %"),
            ],
        )
        .rate_on("1/16"),
        patch(
            "rising-stutter",
            "Rising stutter",
            "Sixteenth-note repeats that each climb a fifth: a phrase spirals upward on the beat and fades out of hearing.",
            &[
                ("transpose", "7 st"),
                ("size", "130 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "25 %"),
                ("width", "60 %"),
                ("feedback", "70 %"),
                ("mix", "60 %"),
            ],
        )
        .rate_on("1/16")
        .delay_on("1/16"),
        patch(
            "reverse-echo",
            "Reverse echo",
            "Each beat comes back reversed a beat later: the classic backwards echo, in time.",
            &[
                ("reversechance", "100 %"),
                ("size", "500 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "Triangle"),
                ("width", "40 %"),
                ("feedback", "40 %"),
                ("mix", "50 %"),
            ],
        )
        .rate_on("1/4")
        .delay_on("1/4"),
        patch(
            "half-speed",
            "Half speed",
            "Each beat answered by the one before it, an octave down at half speed: a slowed-tape echo on the grid.",
            &[
                ("transpose", "-12 st"),
                ("size", "500 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "70 %"),
                ("width", "30 %"),
                ("mix", "70 %"),
            ],
        )
        .rate_on("1/4")
        .delay_on("1/4"),
        patch(
            "pitch-steps",
            "Pitch steps",
            "Sixteenth notes at random pitches within a fifth: an instant glitchy arpeggio from any sound.",
            &[
                ("size", "140 ms"),
                ("onsettiming", "Regular"),
                ("pitchvar", "± 7.0 st"),
                ("delayvar", "± 60 ms"),
                ("shape", "Triangle"),
                ("width", "80 %"),
                ("mix", "85 %"),
            ],
        )
        .rate_on("1/16")
        .delay_on("1/8"),
        patch(
            "backwards-chop",
            "Backwards chop",
            "The part chopped into eighth-note slices, each played backwards on the grid: a reversed groove that still lands on the beat.",
            &[
                ("reversechance", "100 %"),
                ("size", "280 ms"),
                ("onsettiming", "Regular"),
                ("delayvar", "± 0 ms"),
                ("shape", "15 %"),
                ("width", "20 %"),
                ("mix", "100 %"),
            ],
        )
        .rate_on("1/8")
        .delay_on("1/8"),
        // ---- Backwards: Reverse chance is the probability a grain reads backwards.
        patch(
            "reverse-swell",
            "Reverse swell",
            "Every phrase answered by its own reverse swell: the sound breathes in backwards.",
            &[
                ("reversechance", "100 %"),
                ("size", "450 ms"),
                ("rate", "8.0 grains/s"),
                ("onsettiming", "Jittered 40 %"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 80 ms"),
                ("shape", "Smooth"),
                ("width", "70 %"),
                ("mix", "60 %"),
            ],
        ),
        patch(
            "backwards-cloud",
            "Backwards cloud",
            "A wash of the last two seconds played backwards, like a reversed reverb tail.",
            &[
                ("reversechance", "100 %"),
                ("size", "250 ms"),
                ("rate", "60 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.20 s"),
                ("delayvar", "± 1.00 s"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "35 %"),
                ("mix", "85 %"),
            ],
        ),
        patch(
            "either-way",
            "Either way",
            "Grains play forwards or backwards at random: speech turns into a strange, half-familiar language.",
            &[
                ("reversechance", "50 %"),
                ("size", "120 ms"),
                ("rate", "40 grains/s"),
                ("onsettiming", "Jittered 70 %"),
                ("readdelay", "250 ms"),
                ("delayvar", "± 200 ms"),
                ("shape", "Triangle"),
                ("width", "90 %"),
                ("mix", "80 %"),
            ],
        ),
        patch(
            "reverse-shimmer",
            "Reverse shimmer",
            "Backwards swells an octave up that feed on themselves: a glassy pad rising out of reversed notes.",
            &[
                ("reversechance", "100 %"),
                ("transpose", "12 st"),
                ("size", "300 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "600 ms"),
                ("delayvar", "± 300 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "60 %"),
                ("mix", "65 %"),
            ],
        ),
        // ---- Glitch: hard windows, short grains, the grain clock made audible.
        patch(
            "robot",
            "Robot",
            "The classic sci-fi robot: a voice chopped fifty times a second into a metallic, ring-modulated buzz, the words still clear.",
            &[
                ("size", "10 ms"),
                ("rate", "50 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "0 ms"),
                ("delayvar", "± 0 ms"),
                ("shape", "Smooth"),
                ("width", "0 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "buzz",
            "Buzz",
            "The sound shredded into a gritty spray of tiny hard-edged grains, 220 a second, scattered over the last few hundred milliseconds.",
            &[
                ("size", "2 ms"),
                ("rate", "220 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "200 ms"),
                ("delayvar", "± 150 ms"),
                ("shape", "Hard"),
                ("width", "30 %"),
                ("mix", "80 %"),
            ],
        ),
        patch(
            "ring-mod",
            "Ring mod",
            "Metallic sidebands from grains gated 440 times a second: bells and clangs out of any sound.",
            &[
                ("size", "2 ms"),
                ("rate", "440 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "5 ms"),
                ("delayvar", "± 1 ms"),
                ("shape", "Triangle"),
                ("width", "20 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "broken-cd",
            "Broken CD",
            "Skips and catches like a scratched disc: short slices jump back and forth in time.",
            &[
                ("size", "60 ms"),
                ("sizevar", "± 40 ms"),
                ("rate", "14 grains/s"),
                ("onsettiming", "Jittered 80 %"),
                ("readdelay", "300 ms"),
                ("delayvar", "± 280 ms"),
                ("shape", "5 %"),
                ("width", "0 %"),
                ("feedback", "15 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "scratch",
            "Scratch",
            "Slices dragged forwards and backwards at bent pitches, like a hand on the record.",
            &[
                ("reversechance", "50 %"),
                ("pitchvar", "± 3.0 st"),
                ("size", "110 ms"),
                ("rate", "12 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "400 ms"),
                ("delayvar", "± 300 ms"),
                ("shape", "30 %"),
                ("width", "20 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "data-rot",
            "Data rot",
            "Everything drawn at random at once — pitch, direction, length, level, place: the sound torn into data.",
            &[
                ("size", "40 ms"),
                ("sizevar", "± 35 ms"),
                ("rate", "60 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.50 s"),
                ("delayvar", "± 1.40 s"),
                ("pitchvar", "± 12 st"),
                ("reversechance", "50 %"),
                ("levelvar", "0 to -12.0 dB"),
                ("shape", "Hard"),
                ("width", "100 %"),
                ("mix", "90 %"),
            ],
        ),
        patch(
            "stuck-loop",
            "Stuck loop",
            "A forty-millisecond sliver caught in the buffer, repeating into a metallic drone that won't let go.",
            &[
                ("size", "40 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "40 ms"),
                ("delayvar", "± 0 ms"),
                ("shape", "10 %"),
                ("width", "0 %"),
                ("feedback", "85 %"),
                ("mix", "60 %"),
            ],
        ),
        patch(
            "old-sampler",
            "Old sampler",
            "The gritty, warbling grain of an old sampler time-stretching a loop: thirty-three frames a second, edges showing.",
            &[
                ("size", "30 ms"),
                ("rate", "33 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "10 ms"),
                ("delayvar", "± 2 ms"),
                ("shape", "20 %"),
                ("width", "0 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "random-gate",
            "Random gate",
            "The part let through in short random bursts and silence between: a connection that keeps dropping out.",
            &[
                ("size", "110 ms"),
                ("rate", "4.0 grains/s"),
                ("onsettiming", "Jittered 70 %"),
                ("readdelay", "0 ms"),
                ("delayvar", "± 0 ms"),
                ("shape", "10 %"),
                ("width", "0 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "helicopter",
            "Helicopter",
            "A fast hard flutter, twenty-five cuts a second, like rotor blades chopping through the sound.",
            &[
                ("size", "20 ms"),
                ("rate", "25 grains/s"),
                ("onsettiming", "Regular"),
                ("readdelay", "0 ms"),
                ("delayvar", "± 0 ms"),
                ("shape", "Hard"),
                ("width", "0 %"),
                ("mix", "100 %"),
            ],
        ),
        // ---- Spaces and echoes: inserts behind the sound, and fragments far back in the buffer.
        patch(
            "grain-delay",
            "Grain delay",
            "A dotted-eighth echo for guitar whose repeats are rebuilt from grains: each one a little looser than the last.",
            &[
                ("size", "80 ms"),
                ("rate", "80 grains/s"),
                ("onsettiming", "Handed over 40 %"),
                ("delayvar", "± 8 ms"),
                ("pitchvar", "± 5 ct"),
                ("shape", "Smooth"),
                ("width", "60 %"),
                ("feedback", "50 %"),
                ("mix", "35 %"),
            ],
        )
        .delay_on("1/8."),
        patch(
            "dissolving-echoes",
            "Dissolving echoes",
            "Echoes that fall apart: each repeat more scattered than the last until only dust is left.",
            &[
                ("size", "40 ms"),
                ("rate", "50 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "500 ms"),
                ("delayvar", "± 120 ms"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "65 %"),
                ("mix", "45 %"),
            ],
        ),
        patch(
            "grain-space",
            "Grain space",
            "A reverb grown from grains: a soft, wide space that blooms behind the sound.",
            &[
                ("size", "150 ms"),
                ("rate", "120 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "1.00 s"),
                ("delayvar", "± 900 ms"),
                ("pitchvar", "± 8 ct"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("feedback", "50 %"),
                ("mix", "40 %"),
            ],
        ),
        patch(
            "memory",
            "Memory",
            "Fragments of what was played seconds ago surface at random, like half-remembered phrases.",
            &[
                ("size", "450 ms"),
                ("sizevar", "± 150 ms"),
                ("rate", "2.5 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "3.00 s"),
                ("delayvar", "± 900 ms"),
                ("pitchvar", "± 15 ct"),
                ("reversechance", "25 %"),
                ("levelvar", "0 to -6.0 dB"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "75 %"),
            ],
        ),
        patch(
            "tape-warble",
            "Tape warble",
            "Wow and flutter: the pitch drifts and wobbles like a worn tape machine.",
            &[
                ("pitchvar", "± 30 ct"),
                ("size", "300 ms"),
                ("rate", "12 grains/s"),
                ("onsettiming", "Jittered 20 %"),
                ("readdelay", "60 ms"),
                ("delayvar", "± 20 ms"),
                ("shape", "Smooth"),
                ("width", "10 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "seasick",
            "Seasick",
            "Drunken, wide pitch sway: every grain detuned by up to a semitone and thrown across the field.",
            &[
                ("pitchvar", "± 80 ct"),
                ("size", "220 ms"),
                ("sizevar", "± 60 ms"),
                ("rate", "30 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "80 ms"),
                ("delayvar", "± 60 ms"),
                ("shape", "Smooth"),
                ("width", "100 %"),
                ("mix", "100 %"),
            ],
        ),
        // ---- Transformations: the whole sound remade.
        patch(
            "slow-motion",
            "Slow motion",
            "The sound an octave down and smeared, like a tape at half speed that still keeps time.",
            &[
                ("transpose", "-12 st"),
                ("size", "250 ms"),
                ("rate", "20 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "150 ms"),
                ("delayvar", "± 100 ms"),
                ("shape", "Smooth"),
                ("width", "30 %"),
                ("mix", "100 %"),
            ],
        ),
        patch(
            "chipmunks",
            "Chipmunks",
            "An octave up with a crowd of copies: a cartoon choir from one voice.",
            &[
                ("transpose", "12 st"),
                ("pitchvar", "± 20 ct"),
                ("size", "120 ms"),
                ("rate", "40 grains/s"),
                ("onsettiming", "Random"),
                ("readdelay", "40 ms"),
                ("delayvar", "± 35 ms"),
                ("shape", "Smooth"),
                ("width", "70 %"),
                ("mix", "100 %"),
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
    // row, and two patches with one slug is one file silently overwriting another. Every patch says
    // what it is for.
    for (i, patch) in patches.iter().enumerate() {
        assert!(!patch.purpose.is_empty(), "{} has no purpose", patch.name);
        for other in &patches[i + 1..] {
            assert_ne!(patch.slug, other.slug, "two patches share a file name");
            assert_ne!(patch.name, other.name, "two patches share a display name");
        }
    }

    let host = ApplyingHost;
    let setter = ParamSetter::new(&host);
    let mut order = String::new();
    let mut purposes = String::from("slug\tname\tpurpose\n");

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
        purposes.push_str(&format!(
            "{}\t{}\t{}\n",
            patch.slug, patch.name, patch.purpose
        ));
    }
    std::fs::write(dir.join("order.txt"), order).expect("writing order.txt");
    // The purposes go to the renders' data folder, for the listening page's legend.
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/data");
    std::fs::create_dir_all(&data).expect("the tools data folder");
    std::fs::write(data.join("purposes.tsv"), purposes).expect("writing purposes.tsv");
    println!("{} presets written to {}", patches.len(), dir.display());
}
