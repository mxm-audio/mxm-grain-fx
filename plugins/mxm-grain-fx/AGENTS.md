# AGENTS.md — plugins/mxm-grain-fx/

Parent: [`../AGENTS.md`](../AGENTS.md) · The measurements, history and reasoning behind each rule:
[`NOTES.md`](NOTES.md)

# Purpose

The `mxm-grain-fx` CLAP effect: plugin shell, parameters and identity, control map, telemetry and
three-card MXM editor around `crates/mxm-grain-fx-dsp`.

Product plan: `plans/plan-mxm-grain-fx.md` in the private archive. UI brief:
[`../../docs/briefs/mxm-grain-fx.md`](../../docs/briefs/mxm-grain-fx.md).

This is an original design from granular technique rather than a copy of a box. Evidence is in
`research:effects/granular-processing.md` and `research:effects/mutable-clouds.md`.

# Ownership

- `src/lib.rs` — CLAP export, layouts, process/activity contract and DSP adaptation.
- `src/params.rs` — seventeen parameter ids, their defaults and their value text.
- `src/preset.rs` — the `Instrument` impl and `FACTORY_FILES`, the bank as the repository holds it.
- `presets/` — the fifty factory presets and `order.txt`, **generated**: `examples/build_presets.rs`
  is the bank's source, a table in the panel's words; a hand edit to a file is lost on the next run.
- `examples/grain_fx_preset_renders.rs` — every preset rendered through the plugin, on the real
  sources a `sources.tsv` names or on sounds it synthesises, for `../../tools/distinct.py` and the
  listening page (`../../tools/make_page.py`); `tests/the_factory_bank.rs` — the floor every preset
  is held to.
- `src/editor.rs`, `src/editor/` — app bar, paging, bindings, the three cards and the two
  displays in `editor/visuals.rs`.
- `src/telemetry.rs` — lock-free peak, sounding-grain count and the onset ring the timeline draws.
- `control-map.json` — one role, deliberately (below).
- `host-tests/` — the release bundle through MXM Player: discovery and the map's role, every
  parameter read, a changed parameter saved and reopened, the default sound and bypass.
- `README.md` — product documentation; the licence is the repository's root `LICENSE` (`../../LICENSE`).

# Local Contracts

## Identity is permanent; the parameter ids are not, yet

- Product name: `mxm-grain-fx`. CLAP id: `dk.mxm.mxm-grain-fx`. The owner's ruling, 2026-09-09; the
  `-fx` keeps it apart from the granular *instrument* that follows.
- `plugin_name!` in `src/lib.rs` is the one crate-local name literal; the display name and CLAP id
  derive from it, and `bundler.toml` is the one external duplicate with a test pinning agreement.

**The seventeen parameter IDs are provisional until the listening gate.** The unreleased shell exists
because interaction cannot be judged from a rendered file. Once the gate fixes the set, replace this
paragraph with the ordinary permanent-ID contract.

A rename must update three hand-written ID lists; `every_parameter_is_bound_exactly_once` makes an
incomplete change fail in tests. **It also rewrites the factory bank**: rename the id in
`examples/build_presets.rs` and regenerate (it panics on an id it does not know), and the fifty files
follow; `the_factory_bank_is_init_and_fifty` fails on a file naming an id that has gone.

**Two tempo syncs**, each the collection's quarter note beside its knob: `ratesync` on
`params::RATE_SYNC` and `readdelaysync` on `params::READ_DELAY_SYNC`. `process` resolves both once a
block, and both are drawn once per grain at its onset, so a division needs no smoothing
([NOTES.md § Two tempo syncs](NOTES.md#two-tempo-syncs)).

## Audio layouts and Off

Mono input to stereo output, and stereo to stereo. Mono input feeds both wet channels; stereo input
keeps L/R through the dry path. No MIDI input and no developer channel.

**Mix at exactly zero is Off**: the wet fades to *exact* zero — snapped, so the output is dry to the
bit in both layouts — then the buffer and grain pool are emptied once and parked. Re-engaging starts
from empty and fades in; a fade interrupted by the other edge restarts rather than resuming, so
automation crossing zero repeatedly under a live feedback tail cannot expose held state.

## Naming and defaults

- **Scatter, Spray and Random are excluded** as control words. **A variation control sits beside the
  property it varies**; Onset timing is the exception and sits beside Grain rate. This file owns the
  naming rule; `docs/briefs/mxm-grain-fx.md` is the gating layout record
  ([NOTES.md § Vocabulary](NOTES.md#vocabulary-follows-the-property-being-varied)).
- **Density is grains per second**; Length and Density are independent, and overlap is
  `length × density` (`a_longer_grain_at_the_same_density_overlaps_more`).
- **Delay variation starts at 30 %** and **Stereo width at 60 %**: declared deviations from *every
  amount starts at zero*, each asserted above zero with its reason in `every_amount_starts_at_zero`.
  All five variation depths still ship, for the gate
  ([NOTES.md § Density](NOTES.md#density-is-a-rate-and-neither-delay-variation-nor-stereo-width-starts-at-zero)).
- **Pitch variation is skewed** (`FloatRange::Skewed`, `skew_factor(-1.8)`) so a few cents of detune
  are reachable; it reads cents below a semitone and semitones to one decimal above, the unit chosen
  from the *rounded* figure. `a_detune_is_reachable_on_the_pitch_spray` pins both halves. A curve
  change moves saved patches: free now, not after the gate. Delay variation's cramped low end is
  left for the gate ([NOTES.md § Pitch variation](NOTES.md#pitch-variation-is-skewed-because-a-detune-is-a-few-cents)).

## Activity and tail

- Nonzero input, a sustaining texture, or an empty parked engine report `ProcessStatus::Normal`.
- A decaying tail reports `Tail(n)`, recomputed every block and never latched.
- **Sustaining is measured on the signal**, the same way at every sample rate: a host may truncate a
  tail and must not truncate what somebody is holding. The contract and its regression test live in
  `mxm-grain-fx-dsp` ([NOTES.md § Sustain](NOTES.md#sustain-at-every-sample-rate)).
- Reset clears all DSP state. Input scanning flushes non-finite and subnormal values before they
  reach recursion. Empty means no callback work beyond that scan and the mono-output copy.

## The displays and the cards

- Two displays: **the buffer timeline** on Playback (time left to right, buffer age top to bottom)
  and **the grain envelope** on Grain, which reads the DSP's own `window::window`.
- **The marks are real onsets**, carried from the DSP's onset log by a lock-free ring, never a
  pattern computed from the controls.
- Displays are not controls: **neither calls `navigation::at`**. The timeline's axis is in the
  host's seconds: each activation publishes its rate through `Telemetry::sample_rate`
  (`the_timeline_reads_the_activations_rate`).
- **Still deferred:** a live cloud/scatter display; the listening gate must establish a need first
  ([NOTES.md § The two displays](NOTES.md#the-two-displays-and-why-they-draw-real-data)).
- **Every card is a `mxm_ui::tree`**: `sections::card` describes each body once, **floors are
  computed**, and each card is as wide as its floor. `every_card_passes_the_tree_checks_in_every_state`
  holds it ([NOTES.md § Cards as layout trees](NOTES.md#cards-as-layout-trees)).

## The factory bank

- **The bank is approved** (the owner, 2026-12-01: "These are good. Approved"): a change to a patch
  goes back to the owner's ear.
- **Fifty sounds, each with a purpose** (the owner, 2026-12-01: "Not quite sure what your goal was
  with each of them. THey were very much samey samey"): `examples/build_presets.rs` is the bank, each
  patch one sentence of what it does to which sound, then its values in the panel's words through
  each parameter's own parser. Most are wet; the dry stays in the inserts. The bank's spread, not a
  patch's checklist, shows the panel off: every control but Freeze moves somewhere, each sync in
  several, each onset family in one (`every_control_but_freeze_moves_somewhere_in_the_bank`).
- **Judged on real material and against each other**: the renders take a `sources.tsv` of WAVs
  that never enter this repository; `tools/distinct.py` ranks the closest pairs and lists the
  presets more than 6 dB under or 2 dB over their dry; the page's legend gives each purpose.
- **Within what the engine allows** ([NOTES.md § The factory bank](NOTES.md#the-factory-bank)):
  overlaps near four to eight (denser clouds lose level), width down where grains read alike (the
  fold law), every read spread inside the buffer, no pitch claimed for a grain clock, Freeze Off.
- **A synced preset stores the knob where it picks its division** (`Patch::rate_on`, `delay_on`);
  with no host tempo it plays that position's free value, the collection's sync law.
- **The floor** (`tests/the_factory_bank.rs`): on three seconds of a −2 dBFS note at 120 BPM no
  preset clips or goes non-finite, and what each changes is within 20 dB of the dry.

## One control-map role until the gate

- **One control-map role**, in the current `instruments` array schema: Mix fills the existing
  `fx.delay`. The seven performed roles this product wants are **not** authored until the gate
  fixes their ranking ([NOTES.md § One control-map role](NOTES.md#one-control-map-role-until-the-gate)).

## Parameter text

**Parameter text is idempotent through the host's normalized conversion**, held by
`text_round_trips_are_idempotent`. Three rules keep it so
([NOTES.md § Validator quirks](NOTES.md#validator-quirks-this-plugin-met)):

- Every `value_to_string` has a matching `string_to_value`.
- `with_unit` appends to the formatter's output, so a custom parser **strips its own unit**.
- **A reading that changes unit, precision or words chooses the branch from the rounding its finer
  branch prints**, never from the raw value.

- **The engine runs at the host's rate across the DSP's whole range**: the plugin takes its rate
  from `mxm_grain_fx_dsp::sanitise_rate`, never a clamp of its own. It clamped to 8–384 kHz while
  the DSP is built and tested from 1 kHz to 768 kHz, so at the validator's 1 kHz every time ran
  eight times slow (`the_engine_runs_at_the_hosts_rate_across_the_range_the_dsp_is_built_for`).

# Work Guidance

- Measure a closed-loop change; compiling a granular feedback effect proves nothing about character
  or stability. Three design errors here survived every test until they were measured — see the DSP
  crate's Work Guidance.
- The gate can still move the parameter set. Until it passes, treat `src/params.rs` as a draft and
  keep the provisional note above true.

# Verification

```bash
cargo test -p mxm-grain-fx
cargo clippy -p mxm-grain-fx --all-targets
# Every page, light and dark, for review -> target/layout-tree/mxm-grain-fx/<MXM_PICTURES tag>/
MXM_PICTURES=after cargo test -p mxm-grain-fx --lib tree_pictures -- --ignored
cargo xtask bundle mxm-grain-fx --release
clap-validator validate "target/bundled/mxm-grain-fx.clap"
cargo run -p mxm-grain-fx --release --example build_presets   # the table -> presets/
cargo run -p mxm-grain-fx --release --example grain_fx_preset_renders -- tools/data/presets [tools/data/sources/sources.tsv]
python3 tools/distinct.py tools/data/presets                    # the closest pairs, the quiet and the loud
python3 tools/make_page.py tools/data/presets                   # the listening page and sheets
cargo xtask fetch                                       # mxm-mono-01, the source the chain plays
cargo test -p mxm-grain-fx-host-tests --test effect_chain
```

`PARAMETERS` and the Mix default in the host test restate `src/params.rs`: a parameter added,
removed or re-defaulted at the gate fails there by name.

- Rename-sensitive guards: `every_parameter_is_bound_exactly_once`,
  `every_binding_carries_a_description`, `every_card_has_a_body`,
  `the_opening_size_is_the_budget_hugged`, `the_minimum_holds_the_widest_card` and
  `both_themes_paint_every_card_and_control_inside_the_reference_window`. What each holds, and the
  rest of the coverage: [NOTES.md § What the tests cover](NOTES.md#what-the-tests-cover).
- `text_round_trips_are_idempotent` formats with `include_unit: true`, walks `param_map` and probes
  each formatter's branch points; keep it that way.

Run `clap-validator` in debug and release. The debug run also checks that window tables and onset
telemetry are built off the audio thread rather than allocated in `process`.

**Not verified**: the design system's §15 QA gate by eye, a real DAW, and the owner's listening gate,
which is what the shell was built for. Fidelity is UNVERIFIED by the root's default (the monorepo
root's, before the split; the owner's working preference: never imply verification that did not
happen).

# Child DOX Index

No child `AGENTS.md` files.
