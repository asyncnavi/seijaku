"""Generate docs/soundscapes from specs.py:  python3 tools/soundscapes/build.py"""
import json, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).parent)); sys.dont_write_bytecode = True
from specs import SAFE, SPECS, VARIATIONS

OUT = pathlib.Path(__file__).resolve().parents[2] / "docs/soundscapes"
CATS = {"deep-work": "Deep Work", "debugging": "Debugging", "reading": "Reading", "creative-coding": "Creative Coding"}
SECTIONS = ["Name", "Target activity", "Intended listener experience", "Acoustic design rationale", "Scientific evidence and limitations",
            "Sound layers", "Oscillator types", "Noise characteristics", "Frequency ranges", "Tempo", "Harmonic structure", "Rhythmic complexity",
            "Modulation parameters", "Filter requirements", "Required effects", "Stereo characteristics", "Composition rules", "Randomization boundaries",
            "Evolution over a 90-minute session", "Features explicitly avoided", "Required Rust DSP primitives", "Evaluation criteria"]

def criteria(s):
    t = s["targets"]
    return "\n".join([
        "Measured by `cargo run -p renderer -- --check`, from minute 6 onward:", "",
        "| Measure | Target |", "|---|---|",
        "| Integrated loudness | -23 LUFS, within 1 LU |", "| True peak | at most -1 dBTP |",
        f"| Energy below 200 Hz | at most {t['low']:.0%} |", f"| Spectral centroid | {t['cent'][0]} to {t['cent'][1]} Hz |",
        f"| Left/right correlation | {t['corr'][0]} to {t['corr'][1]} |", f"| Onsets per minute | {t['onsets'][0]} to {t['onsets'][1]} |",
        f"| Loudness spread | at most {t['swing']} LU |", "",
        "Needs human listeners: comfort after 60 minutes, whether anything drew attention, and whether they would choose it again. "
        "Compare with silence where possible."])

def page(s):
    body = [s["name"], s["activity"], s["experience"], s["rationale"], s["evidence"], "\n".join(f"- {x}" for x in s["layers"]), s["osc"], s["noise"],
            s["freq"], s["tempo"], s["harmony"], s["rhythm"], s["mod"], s["filters"], s["effects"], s["stereo"], s["rules"], s["random"],
            s["evolution"], f"{s['avoid']} {SAFE}", "\n".join(f"- {x}" for x in s["prims"]), criteria(s)]
    out = [f"# {s['name']}", "", f"Preset ID: `{s['id']}`. Category: {CATS[s['cat']]}.", "",
           "Generated from `tools/soundscapes/specs.py`. Tags: [E] evidence, [I] inference, [T] taste. Untagged numbers are taste. "
           "Source IDs are in the [bibliography](../../research/06-bibliography.md) and rules R1 to R12 are in the "
           "[literature review](../../research/00-literature-review.md#design-rules).", ""]
    for n, (h, b) in enumerate(zip(SECTIONS, body, strict=True), 1):
        out += [f"## {n}. {h}", "", b, ""]
    if s["id"] in VARIATIONS:
        out += ["## Variations", "", "The listener picks one. All of them meet the targets above. The sections above describe the first. See [variations](../variations.md).", ""]
        out += [f"{n}. {v}." for n, v in enumerate(VARIATIONS[s["id"]], 1)] + [""]
    return "\n".join(out)

def main():
    assert len(SPECS) == 16 and all(sum(s["cat"] == c for s in SPECS) == 4 for c in CATS)
    for s in SPECS:
        d = OUT / s["cat"]; d.mkdir(parents=True, exist_ok=True)
        (d / f"{s['id']}.md").write_text(page(s))
    (OUT / "targets.json").write_text(json.dumps({s["id"]: {"category": s["cat"], **s["targets"]} for s in SPECS}, indent=1) + "\n")
    idx = ["# Soundscapes", "", "Sixteen designs, four per category. None is claimed to improve performance. Silence is an equal option.", ""]
    for c, n in CATS.items():
        idx += [f"## {n}", "", "| Soundscape | Best for | Sound |", "|---|---|---|"]
        idx += [f"| [{s['name']}]({c}/{s['id']}.md) | {s['activity']} | {s['experience']} |" for s in SPECS if s["cat"] == c] + [""]
    (OUT / "README.md").write_text("\n".join(idx))
    assert set(VARIATIONS) <= {s["id"] for s in SPECS}
    prims = sorted({p for s in SPECS for p in s["prims"]}, key=lambda p: (-sum(p in s["prims"] for s in SPECS), p))
    m = ["| Primitive | Uses | " + " | ".join(s["id"] for s in SPECS) + " |", "|---|---|" + "---|" * 16]
    m += [f"| {p} | {sum(p in s['prims'] for s in SPECS)} | " + " | ".join("x" if p in s["prims"] else "" for s in SPECS) + " |" for p in prims]
    (OUT / "dsp-matrix.md").write_text("# DSP dependency matrix\n\nGenerated from `tools/soundscapes/specs.py`. The output limiter is used by all 16.\n\n" + "\n".join(m) + "\n")
    print(f"{len(SPECS)} specifications, {len(prims)} primitives")

main()
