"""Which factory presets sound alike: every render described by what an ear notices, and the closest
pairs ranked, so near-duplicates are caught before the owner listens (the owner, 2026-12-01, of a
bank whose sounds were "very much samey samey"). Run after the renders:

    cargo run -p mxm-grain-fx --release --example grain_fx_preset_renders -- tools/data/presets [sources.tsv]
    python3 tools/distinct.py tools/data/presets

Each render (`<preset>/renders/<sound>.wav`) is compared with its dry (`dry/<sound>.wav`) on:

  colour    the level change per third-octave band against the dry (a transposition, a buzz, a
            low rumble), and how noise-like the spectrum is
  motion    how the level moves: the envelope's modulation in octave bands from 0.5 to 64 Hz (a
            gate, a stutter, a swell, a flutter)
  presence  how much of the output is the dry itself while the sound plays
  tail      how long and loud it rings after the sound stops
  space     how alike the two channels are

and on its level against the dry while the sound plays (the first 50 ms left out: the wet fades in
from an empty buffer), listed apart rather than compared: a wet preset far under its dry sounds weak
whatever it does.

Each feature is standardised across the bank, the sounds are concatenated, and the distance between
two presets is the root mean square difference. It ranks; it does not judge: the closest pairs are
the ones to listen to side by side. Writes `distinct.tsv` (each preset's nearest neighbour) and
prints the closest pairs. Needs numpy; reads 16- and 24-bit PCM WAV.
"""

import sys
import wave
from pathlib import Path

import numpy as np

FS = 48000


def read(path):
    with wave.open(str(path)) as w:
        n, ch, width = w.getnframes(), w.getnchannels(), w.getsampwidth()
        raw = w.readframes(n)
    if width == 2:
        x = np.frombuffer(raw, dtype="<i2").astype(np.float64) / 32768.0
    elif width == 3:
        b = np.frombuffer(raw, dtype=np.uint8).reshape(-1, 3).astype(np.int32)
        v = b[:, 0] | (b[:, 1] << 8) | (b[:, 2] << 16)
        x = np.where(v >= 1 << 23, v - (1 << 24), v).astype(np.float64) / float(1 << 23)
    else:
        raise SystemExit(f"{path}: {8 * width}-bit WAV is not read here")
    return x.reshape(-1, ch)


def bands(x):
    """Mean power in third-octave bands from 50 Hz to 16 kHz, in dB."""
    frame = 4096
    hop = 2048
    if len(x) < frame:
        x = np.pad(x, (0, frame - len(x)))
    win = np.hanning(frame)
    frames = np.lib.stride_tricks.sliding_window_view(x, frame)[::hop] * win
    power = (np.abs(np.fft.rfft(frames, axis=1)) ** 2).mean(axis=0)
    freqs = np.fft.rfftfreq(frame, 1 / FS)
    edges = 50 * 2 ** (np.arange(0, 25) / 3)
    out = []
    for lo, hi in zip(edges[:-1], edges[1:]):
        sel = (freqs >= lo) & (freqs < hi)
        out.append(10 * np.log10(power[sel].mean() + 1e-12))
    flatness = np.exp(np.mean(np.log(power[1:] + 1e-12))) / (power[1:].mean() + 1e-12)
    return np.array(out), 10 * np.log10(flatness + 1e-12)


def motion(x):
    """The level envelope's modulation in octave bands from 0.5 to 64 Hz, in dB against its mean."""
    hop = FS // 200
    env = np.sqrt(np.convolve(x**2, np.ones(hop) / hop, mode="same")[::hop] + 1e-12)
    env = env - env.mean()
    spec = np.abs(np.fft.rfft(env * np.hanning(len(env)))) ** 2
    freqs = np.fft.rfftfreq(len(env), 1 / 200)
    total = spec[1:].sum() + 1e-12
    out = []
    for lo in [0.5, 1, 2, 4, 8, 16, 32]:
        sel = (freqs >= lo) & (freqs < 2 * lo)
        out.append(10 * np.log10(spec[sel].sum() / total + 1e-9))
    return np.array(out)


def level(dry, out):
    """The output's level against the dry's while the sound plays and a second after, in dB."""
    skip = FS // 20
    o = out.mean(axis=1)[skip:len(dry) + FS]
    return 10 * np.log10(np.mean(o**2) + 1e-12) - 10 * np.log10(np.mean(dry[skip:] ** 2) + 1e-12)


def describe(dry, out):
    n = len(dry)
    mono = out.mean(axis=1)
    during = mono[:n]
    dry_bands, _ = bands(dry)
    out_bands, flat = bands(during)
    colour = (out_bands - out_bands.max()) - (dry_bands - dry_bands.max())
    presence = (during @ dry) ** 2 / ((dry @ dry) * (during @ during) + 1e-12)
    after = mono[n:]
    loud = 10 * np.log10(np.mean(during**2) + 1e-12)
    tail = [10 * np.log10(np.mean(after[i * FS:(i + 1) * FS] ** 2) + 1e-12) - loud for i in range(4)]
    l, r = out[:, 0], out[:, 1] if out.shape[1] > 1 else out[:, 0]
    space = (l @ r) / (np.sqrt((l @ l) * (r @ r)) + 1e-12)
    return np.concatenate([colour, [flat], motion(during), [presence], np.maximum(tail, -60), [space]])


def main():
    data = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path(__file__).resolve().parent / "data" / "presets"
    settings = [l.split("\t") for l in (data / "settings.tsv").read_text(encoding="utf-8").splitlines()[1:] if l]
    sounds = [l.split("\t")[0] for l in (data / "sounds.tsv").read_text(encoding="utf-8").splitlines()[1:] if l]
    names = [s[1] for s in settings]
    dries = {s: read(data / "dry" / f"{s}.wav").mean(axis=1) for s in sounds}
    feats = []
    levels = []
    for preset in settings:
        outs = {s: read(data / preset[0] / "renders" / f"{s}.wav") for s in sounds}
        feats.append(np.concatenate([describe(dries[s], outs[s]) for s in sounds]))
        levels.append(np.mean([level(dries[s], outs[s]) for s in sounds]))
    f = np.array(feats)
    z = (f - f.mean(axis=0)) / (f.std(axis=0) + 1e-9)
    d = np.sqrt(((z[:, None, :] - z[None, :, :]) ** 2).mean(axis=2))
    np.fill_diagonal(d, np.inf)
    nearest = d.argmin(axis=1)
    rows = ["preset\tnearest\tdistance\tlevel_db"]
    for i, j in enumerate(nearest):
        rows.append(f"{names[i]}\t{names[j]}\t{d[i, j]:.2f}\t{levels[i]:+.1f}")
    (data / "distinct.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")
    pairs = sorted({(min(i, j), max(i, j)) for i in range(len(names)) for j in range(len(names)) if i != j},
                   key=lambda p: d[p])
    finite = d[np.isfinite(d)]
    print(f"distance between presets: median {np.median(finite):.2f}, closest {finite.min():.2f}")
    print("closest pairs (listen to these side by side):")
    for i, j in pairs[:12]:
        print(f"  {d[i, j]:.2f}  {names[i]}  ~  {names[j]}")
    quiet = sorted((levels[i], names[i]) for i in range(len(names)) if levels[i] < -6)
    print("more than 6 dB under the dry:", ", ".join(f"{n} {l:+.1f}" for l, n in quiet) or "none")
    loud = sorted(((levels[i], names[i]) for i in range(len(names)) if levels[i] > 2), reverse=True)
    print("more than 2 dB over the dry:", ", ".join(f"{n} {l:+.1f}" for l, n in loud) or "none")
    print("WROTE:", data / "distinct.tsv")


if __name__ == "__main__":
    main()
