"""The factory bank's listening page and sheets, from its renders (the workspace's rules: mxm-twf-synth's
tools/page.py for every page where the owner compares sounds, mxm-tools' sheets/sheets.py read before
anything reaches the owner). Run after the renders:

    cargo run -p mxm-grain-fx --release --example grain_fx_preset_renders -- tools/data/presets [sources.tsv]
    python3 tools/make_page.py tools/data/presets

Both tools are run as they are, from their checkouts beside this repository in the workspace; only
the page's header, button names and legend are set here, through the keys page.html reads from
page-data.js (title, eyebrow, lede, names, legend). mxm-fx-bucket-verb's tools/make_page.py is the
same driver for its bank. The legend gives each preset's purpose, from the `purposes.tsv` that
`build_presets` writes beside the data folder, so each sound is judged against what it sets out to do.
"""

import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DATA = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else HERE / "data" / "presets"
WS = HERE.parents[2]
PAGE = WS / "instruments" / "mxm-twf-synth" / "tools" / "page.py"
SHEETS = WS / "tools" / "mxm-tools" / "sheets" / "sheets.py"


def rows(path):
    return [line.split("\t") for line in path.read_text(encoding="utf-8").splitlines()[1:] if line]


def main():
    settings = rows(DATA / "settings.tsv")
    # The sounds the renders used, in their order: the real sources, or the synthesised ones.
    STIMULI = [(s[0], s[1]) for s in rows(DATA / "sounds.tsv")]
    purposes_file = DATA.parent / "purposes.tsv"
    purposes = {r[1]: r[2] for r in rows(purposes_file)} if purposes_file.exists() else {}
    runs = [s[0] for s in settings]
    manifest = DATA / "stimuli.tsv"
    manifest.write_text(
        "# The renders' dry sounds: the real sources it was given, or the ones it synthesised.\n# name\tnote\tstrength\tpath\n"
        + "".join(f"{n}\t{label}\tdry\t{DATA / 'dry' / (n + '.wav')}\n" for n, label in STIMULI),
        encoding="utf-8",
    )
    subprocess.run([sys.executable, "-E", "-P", str(PAGE), str(manifest), str(DATA), *runs], check=True)

    out = DATA / "page"
    js = out / "page-data.js"
    head, body = js.read_text(encoding="utf-8").split("const DATA = ", 1)
    data = json.loads(body.rstrip().rstrip(";"))
    header = DATA / "header.json"
    if header.exists():
        data.update(json.loads(header.read_text(encoding="utf-8")))
    data["names"] = {s[0]: s[1] for s in settings}
    data["legend"] = [["Dry", "The dry input, no grains"]] + [[s[1], purposes.get(s[1]) or s[2] or "—"] for s in settings]
    js.write_text(head + "const DATA = " + json.dumps(data, ensure_ascii=False, indent=1) + ";\n", encoding="utf-8")
    index = out / "index.html"
    index.write_text(index.read_text(encoding="utf-8").replace('["take", "Recording"]', '["take", "Dry"]'), encoding="utf-8")

    sheet_rows = DATA / "sheets.tsv"
    sheet_rows.write_text(
        "row\tcol\treference\tcandidate\n"
        + "".join(f"{s[1]}\t{label}\t{DATA / 'dry' / (n + '.wav')}\t{DATA / s[0] / 'renders' / (n + '.wav')}\n"
                  for s in settings for n, label in STIMULI),
        encoding="utf-8",
    )
    subprocess.run([sys.executable, str(SHEETS), "set", str(sheet_rows), str(DATA / "sheets"), "--title", data["title"],
                    "--names", "Dry,Grains", "--span", "10", "--views", "hz-candidate,level"], check=True)
    print("PAGE:", (out / "index.html").as_uri())


if __name__ == "__main__":
    main()
