//! Every factory preset, rendered through the plugin itself, for the owner's ear: each preset loaded
//! as a host loads it, on each sound, one in, two out, at that sound's tempo, so a synced preset
//! plays on its division.
//!
//! ```bash
//! cargo run -p mxm-grain-fx --release --example grain_fx_preset_renders -- tools/data/presets [sources.tsv]
//! python3 tools/distinct.py tools/data/presets
//! python3 tools/make_page.py tools/data/presets
//! ```
//!
//! **Real material when it is given**: `sources.tsv` lists `id`, `label` and `tempo` per line, each
//! a mono 48 kHz WAV `<id>.wav` beside it (a sung lead, a drum break, a guitar, a piano: a granular
//! bank cannot be judged on test tones). They are never part of this repository. Without them the
//! sounds are synthesised here, so the renders need nothing outside it: a plucked arpeggio, a drum
//! loop and a held chord. The held chord is rendered with real material too, as the pad.
//!
//! Prints each preset's peak on each sound; `tests/the_factory_bank.rs` holds the floor (no clip,
//! nothing inaudible), this is what the bank is chosen by.

use mxm_grain_fx::{MxmGrainFx, preset};
use nice_plug::prelude::*;
use std::path::Path;

const FS: f32 = 48_000.0;
/// How long each render runs past the end of its sound: the farthest read is four seconds back.
const TAIL_S: f32 = 5.0;
/// The tempo the host reports for the synthesised sounds.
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

/// A plugin with a preset loaded as a host loads one, then activated, one in, two out.
fn load(json: &str) -> MxmGrainFx {
    let mut plugin = MxmGrainFx::default();
    let parsed = preset::Preset::parse(json, mxm_grain_fx::CLAP_ID).expect("a factory preset");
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

/// One sound through the plugin at `tempo`, in blocks of 256, the left channel carrying the mono
/// input.
fn render(plugin: &mut MxmGrainFx, dry: &[f32], tempo: f64) -> (Vec<f32>, Vec<f32>) {
    let n = dry.len() + (TAIL_S * FS) as usize;
    let mut input = dry.to_vec();
    input.resize(n, 0.0);
    let (mut out_l, mut out_r) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for block in input.chunks(256) {
        let mut l = block.to_vec();
        let mut r = vec![0.0f32; block.len()];
        {
            let mut channels: Vec<&mut [f32]> = vec![&mut l, &mut r];
            plugin.process_block_for_test(&mut channels, Some(tempo));
        }
        out_l.extend_from_slice(&l);
        out_r.extend_from_slice(&r);
    }
    (out_l, out_r)
}

/// A small deterministic noise source, so every render of the drums is the same drums.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// A plucked saw arpeggio, a note every eighth at the tempo: pitch, transients and gaps.
fn arpeggio() -> Vec<f32> {
    let notes = [
        220.0f32, 261.63, 329.63, 440.0, 329.63, 261.63, 220.0, 174.61,
    ];
    let step = (FS * 0.25) as usize;
    let mut out = vec![0.0f32; step * notes.len()];
    for (k, freq) in notes.iter().enumerate() {
        let mut phase = 0.0f32;
        for i in 0..step {
            let t = i as f32 / FS;
            phase = (phase + freq / FS).fract();
            let env = (-t * 7.0).exp() * (1.0 - (-t * 400.0).exp());
            out[k * step + i] = (phase * 2.0 - 1.0) * env * 0.5;
        }
    }
    out
}

/// Two bars of drums at the tempo: kick on one and three, snare on two and four, eighth hats,
/// peaking near −5 dBFS, as the other two sounds do (−7 and −5).
fn drums() -> Vec<f32> {
    let beat = (FS * 60.0 / TEMPO as f32) as usize;
    let mut out = vec![0.0f32; beat * 8];
    let mut noise = Noise(0x9e37_79b9);
    let mut add = |at: usize, len: usize, f: &mut dyn FnMut(f32) -> f32| {
        for i in 0..len.min(out.len() - at) {
            out[at + i] += f(i as f32 / FS);
        }
    };
    for b in 0..8 {
        let at = b * beat;
        if b % 2 == 0 {
            let mut phase = 0.0f32;
            add(at, beat, &mut |t| {
                phase += (50.0 + 110.0 * (-t * 30.0).exp()) / FS;
                (core::f32::consts::TAU * phase).sin() * (-t * 9.0).exp() * 0.8
            });
        } else {
            add(at, beat / 2, &mut |t| {
                let body = (core::f32::consts::TAU * 190.0 * t).sin() * (-t * 25.0).exp();
                (0.35 * body + 0.45 * noise.next() * (-t * 18.0).exp()) * 0.9
            });
        }
        for h in 0..2 {
            let mut last = 0.0f32;
            add(at + h * beat / 2, beat / 4, &mut |t| {
                let n = noise.next();
                let high = n - last;
                last = n;
                high * (-t * 60.0).exp() * 0.18
            });
        }
    }
    for sample in &mut out {
        *sample *= 0.5;
    }
    out
}

/// A held minor chord of three saws, slow in and slow out: a texture to smear and to detune.
fn chord() -> Vec<f32> {
    let n = (FS * 3.0) as usize;
    let freqs = [146.83f32, 174.61, 220.0, 293.66];
    let mut phases = [0.0f32; 4];
    (0..n)
        .map(|i| {
            let t = i as f32 / FS;
            let env = (t / 0.08).min(1.0) * ((3.0 - t) / 0.4).clamp(0.0, 1.0);
            let mut v = 0.0;
            for (p, f) in phases.iter_mut().zip(freqs) {
                *p = (*p + f / FS).fract();
                v += *p * 2.0 - 1.0;
            }
            v * env * 0.15
        })
        .collect()
}

/// A stereo or mono WAV through the collection's encoder, 24-bit.
fn write_wav(path: &Path, channels: &[&[f32]]) {
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
    let frames = channels.iter().map(|c| c.len()).min().unwrap_or(0);
    let interleaved: Vec<f32> = (0..frames)
        .flat_map(|i| channels.iter().map(move |c| c[i]))
        .collect();
    mxm_audio_file::write(
        path,
        &interleaved,
        channels.len() as u16,
        FS as u32,
        mxm_audio_file::Target::Wav(mxm_audio_file::Bits::TwentyFour),
    )
    .expect("writing a WAV");
}

/// The real sounds `sources.tsv` lists, `(id, label, tempo, samples)`, each read from `<id>.wav`
/// beside it.
fn sources(list: &Path) -> Vec<(String, String, f64, Vec<f32>)> {
    let folder = list.parent().expect("the sources folder");
    let text = std::fs::read_to_string(list).expect("sources.tsv");
    text.lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split('\t');
            let id = fields.next().expect("an id").to_owned();
            let label = fields.next().expect("a label").to_owned();
            let tempo: f64 = fields
                .next()
                .and_then(|t| t.trim().parse().ok())
                .expect("a tempo");
            let decoded = mxm_audio_file_decode::decode_file(
                folder.join(format!("{id}.wav")),
                &mxm_audio_file_decode::Limits::new(
                    60 * FS as usize,
                    mxm_audio_file_decode::AtLimit::Stop,
                    mxm_audio_file_decode::Keep::First(1),
                ),
            )
            .unwrap_or_else(|e| panic!("{id}.wav: {e:?}"));
            assert_eq!(decoded.sample_rate, FS as u32, "{id}.wav is not at 48 kHz");
            (id, label, tempo, decoded.interleaved)
        })
        .collect()
}

fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// What the page's legend says of a preset: the controls that make it what it is, as the panel
/// reads them.
fn what(json: &str) -> String {
    let Ok(preset) = preset::Preset::parse(json, mxm_grain_fx::CLAP_ID) else {
        return String::new();
    };
    let read = |id: &str| preset.params.get(id).map(|v| v.text.clone());
    let on = |id: &str| preset.params.get(id).is_some_and(|v| v.v > 0.5);
    let mut parts = vec![
        format!("size {}", read("size").unwrap_or_default()),
        if on("ratesync") {
            "rate synced".to_owned()
        } else {
            format!("rate {}", read("rate").unwrap_or_default())
        },
        read("onsettiming").unwrap_or_default(),
        if on("readdelaysync") {
            "delay synced".to_owned()
        } else {
            format!("delay {}", read("readdelay").unwrap_or_default())
        },
    ];
    for (id, label, rest) in [
        ("transpose", "transpose", "0 st"),
        ("pitchvar", "pitch", "± 0 ct"),
        ("delayvar", "delay var", "± 0 ms"),
        ("reversechance", "reverse", "0 %"),
        ("feedback", "feedback", "0 %"),
    ] {
        if let Some(text) = read(id).filter(|t| t != rest) {
            parts.push(format!("{label} {text}"));
        }
    }
    parts.push(format!("shape {}", read("shape").unwrap_or_default()));
    parts.push(format!("mix {}", read("mix").unwrap_or_default()));
    parts.join(", ")
}

fn main() {
    let root = std::env::args()
        .nth(1)
        .expect("usage: grain_fx_preset_renders <data dir>");
    let root = Path::new(&root);
    let mut sounds: Vec<(String, String, f64, Vec<f32>)> = match std::env::args().nth(2) {
        Some(list) => sources(Path::new(&list)),
        None => vec![
            ("arp".into(), "Arpeggio".into(), TEMPO, arpeggio()),
            ("drums".into(), "Drum loop".into(), TEMPO, drums()),
        ],
    };
    // The synthesised chord is the pad either way: nothing sustained is among the recordings.
    let pad_tempo = sounds.first().map_or(TEMPO, |s| s.2);
    sounds.push(("chord".into(), "Held chord".into(), pad_tempo, chord()));
    let mut manifest = String::from("id\tlabel\ttempo\n");
    for (id, label, tempo, dry) in &sounds {
        write_wav(&root.join("dry").join(format!("{id}.wav")), &[dry]);
        manifest.push_str(&format!("{id}\t{label}\t{tempo}\n"));
    }
    std::fs::write(root.join("sounds.tsv"), manifest).expect("sounds.tsv");
    let mut table = String::from("id\tname\twhat\n");
    println!(
        "{:<20} {}",
        "preset",
        sounds
            .iter()
            .map(|(_, l, _, _)| format!("{l:>16}"))
            .collect::<String>()
    );
    for (name, json) in preset::FACTORY_FILES.iter() {
        let id = slug(name);
        let mut peaks = String::new();
        for (sid, _, tempo, dry) in &sounds {
            let mut plugin = load(json);
            let (l, r) = render(&mut plugin, dry, *tempo);
            assert!(
                l.iter().chain(&r).all(|s| s.is_finite()),
                "{name} on {sid}: not finite"
            );
            let peak = l.iter().chain(&r).fold(0f32, |m, s| m.max(s.abs()));
            peaks.push_str(&format!("{:>11.1} dBFS", 20.0 * peak.max(1e-9).log10()));
            write_wav(
                &root.join(&id).join("renders").join(format!("{sid}.wav")),
                &[&l, &r],
            );
        }
        table.push_str(&format!("{id}\t{name}\t{}\n", what(json)));
        println!("{name:<20}{peaks}");
    }
    std::fs::write(root.join("settings.tsv"), table).expect("settings.tsv");
    std::fs::write(
        root.join("header.json"),
        r#"{"title": "Grain fx: the factory bank", "eyebrow": "mxm-grain-fx · fifty presets, each with its purpose", "lede": "Each factory preset loaded as a host loads it, through the plugin, on each sound at its tempo; the legend gives what each preset sets out to do. Mono here (the page sums the two outputs); the stereo files are in each preset's renders folder."}"#,
    )
    .expect("header.json");
}
