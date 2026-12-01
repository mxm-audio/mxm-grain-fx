//! Every factory preset, played, and held to what a factory preset owes a player: none may clip on
//! program material at −2 dBFS, none may be non-finite, none may be inaudible.
//!
//! `preset.rs`'s own tests read the files. This one **renders** them, as mxm-fx-bucket-verb's
//! `tests/the_factory_bank.rs` does, because the ways a preset fails are not in its numbers: a
//! transposed cloud with feedback can sum hotter than Mix suggests, and a sparse scatter reading
//! far back can play nothing at all. `examples/grain_fx_preset_renders.rs` is what the bank is
//! chosen by; this is the floor under it.

use mxm_grain_fx::{MxmGrainFx, preset};
use nice_plug::prelude::*;

const FS: f32 = 48_000.0;
/// The tempo the host reports, so a synced preset plays on its division.
const TEMPO: f64 = 120.0;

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

/// A plugin with a factory preset loaded as a host loads one, then activated, one in, two out.
fn load(text: &str) -> MxmGrainFx {
    let mut plugin = MxmGrainFx::default();
    let parsed = preset::Preset::parse(text, mxm_grain_fx::CLAP_ID).expect("a factory preset");
    let host = ApplyingHost;
    let setter = ParamSetter::new(&host);
    let (writes, problems) = parsed.resolve(&*plugin.params);
    assert!(problems.is_empty(), "{}: {problems:?}", parsed.name);
    for (_, param, value) in writes {
        param.set(&setter, value);
    }
    plugin.prepare_for_test(FS, 1, 256);
    plugin
}

/// Both outputs, the input on the left, at [`TEMPO`]: `(left, right)`.
fn run(plugin: &mut MxmGrainFx, input: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let (mut out_l, mut out_r) = (Vec::with_capacity(input.len()), Vec::new());
    for block in input.chunks(256) {
        let mut l = block.to_vec();
        let mut r = vec![0.0f32; block.len()];
        {
            let mut channels: Vec<&mut [f32]> = vec![&mut l, &mut r];
            plugin.process_block_for_test(&mut channels, Some(TEMPO));
        }
        out_l.extend_from_slice(&l);
        out_r.extend_from_slice(&r);
    }
    (out_l, out_r)
}

/// A held note at −2 dBFS with twelve harmonics, three seconds of it, so a loop has time to build
/// (a second let *Endless wash* through at +2 dBFS on a held chord), then silence long enough for
/// the farthest read (*Far away*, three and a half seconds back) to reach it: **program material,
/// not a pure tone**, which would sum coherently through overlapping grains as nothing played does.
fn held_note() -> Vec<f32> {
    let n = (3.0 * FS) as usize;
    let norm: f32 = (1..=12).map(|h| 1.0 / h as f32).sum();
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / FS;
            let wave: f32 = (1..=12)
                .map(|h| (core::f32::consts::TAU * 220.0 * h as f32 * t).sin() / h as f32)
                .sum();
            0.8 * wave / norm
        })
        .collect();
    out.resize(n + (4.5 * FS) as usize, 0.0);
    out
}

/// **No factory preset clips on program material at −2 dBFS**, none is ever non-finite, and **every
/// one is audibly different from the dry**: what it changes, against the dry it would have passed
/// at Mix zero (the input on both sides, which `mix_zero_is_the_dry_to_the_bit_in_both_layouts`
/// holds), is no quieter than a tenth of the dry.
#[test]
fn every_factory_preset_is_audible_and_none_clips() {
    let input = held_note();
    let dry_power: f32 = input.iter().map(|x| x * x).sum();
    assert_eq!(preset::FACTORY_FILES.len(), 50);
    for (name, text) in preset::FACTORY_FILES.iter() {
        let (l, r) = run(&mut load(text), &input);
        assert!(
            l.iter().chain(&r).all(|s| s.is_finite()),
            "{name}: not finite"
        );
        let peak = l.iter().chain(&r).fold(0.0f32, |m, &x| m.max(x.abs()));
        assert!(
            peak < 1.0,
            "{name} peaks at {peak} on a note at -2 dBFS, over full scale"
        );
        let changed: f32 = l
            .iter()
            .zip(&r)
            .zip(&input)
            .map(|((a, b), d)| 0.5 * ((a - d).powi(2) + (b - d).powi(2)))
            .sum();
        let ratio = (changed / dry_power).sqrt();
        assert!(
            ratio > 0.1,
            "{name} is nearly the dry: what it changes is {:.1} dB under it",
            20.0 * ratio.log10()
        );
    }
}
