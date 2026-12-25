"""Validate the evidence files and generate the matrix and the bibliography.

    python3 -I tools/research/build.py --check   check DOIs against Crossref/DataCite, then generate
    python3 -I tools/research/build.py           generate only
"""
import concurrent.futures as cf, difflib, html, json, pathlib, re, sys, time, unicodedata, urllib.error, urllib.parse, urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "docs/research/evidence"
KEYS = {"id", "authors", "year", "title", "venue", "doi", "url", "design", "n", "population", "read",
        "finding", "effect", "direction", "limitations", "quote", "topics"}

def norm(s):
    s = html.unescape(re.sub(r"<[^>]+>", "", s or ""))
    s = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode().lower()
    return re.sub(r"[^a-z0-9]+", " ", s).strip()

def load():
    sources, topics, errors = {}, {}, []
    for f in sorted(EVIDENCE.glob("[a-z]-*.json")):
        d = json.loads(f.read_text())
        for s in d["sources"]:
            if KEYS - s.keys():
                errors.append(f"{f.name}:{s.get('id')} missing {sorted(KEYS - s.keys())}")
            key = (s.get("doi") or s["url"]).lower()
            directions = {t: s["direction"] for t in s["topics"]}
            prev = sources.get(key)
            if prev is None:
                sources[key] = {**s, "aliases": [], "directions": directions}
                continue
            keep = s if (s["read"], prev["read"]) == ("full-text", "abstract") else prev
            names = {s["id"], prev["id"], *prev["aliases"]} - {keep["id"]}
            sources[key] = {**keep, "aliases": sorted(names), "directions": {**directions, **prev["directions"]}}
            sources[key]["topics"] = sorted(sources[key]["directions"])
        for t in d["topics"]:
            topics[t["slug"]] = t
    rename = {a: s["id"] for s in sources.values() for a in s["aliases"]}
    if rename:
        pat = re.compile(r"\b(" + "|".join(map(re.escape, rename)) + r")\b")
        topics = json.loads(pat.sub(lambda m: rename[m[1]], json.dumps(topics)))
    return list(sources.values()), topics, errors

def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": "citation-check/1.0"})
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.load(r)

def record(doi):
    q = urllib.parse.quote(doi, safe="/")
    try:
        m = get(f"https://api.crossref.org/works/{q}")["message"]
        years = {m[k]["date-parts"][0][0] for k in ("issued", "published-print", "published-online") if m.get(k)} - {None}
        title = " ".join((m.get("title") or [""]) + (m.get("subtitle") or []))
        flags = [u.get("type") for u in m.get("updated-by", [])]
        names = [a.get("family") or a.get("name") or "" for a in m.get("author", []) + m.get("editor", [])]
        return title, years, names, flags
    except urllib.error.HTTPError as e:
        if e.code != 404:
            raise
    m = get(f"https://api.datacite.org/dois/{q}")["data"]["attributes"]
    return m["titles"][0]["title"], {m["publicationYear"]}, [c["name"] for c in m["creators"]], []

def check(s):
    if not s["doi"]:
        return s["id"], "no-doi", ""
    for attempt in range(5):
        try:
            title, years, names, flags = record(s["doi"])
            break
        except Exception as e:
            err = str(e)
            time.sleep(1.5 * 2 ** attempt)
    else:
        return s["id"], "unresolved", err
    a, b, bad = norm(s["title"]), norm(title), []
    if not (a in b or b in a and b) and difflib.SequenceMatcher(None, a, b).ratio() < 0.8:
        bad.append(f"title is '{title}'")
    if years and min(abs(y - s["year"]) for y in years) > 1:
        bad.append(f"year is {sorted(years)}")
    if names and not any(set(norm(n).split()) & set(norm(s["authors"]).split()) for n in names[:1]):
        bad.append(f"first author is {names[0]}")
    notice = [f for f in flags if f and f != "new_version"]
    return s["id"], "MISMATCH" if bad else "ok", "; ".join(bad + ([f"notice: {notice}"] if notice else []))

def cell(x):
    return "not reported" if x in (None, "") else str(x).replace("|", "\\|").replace("\n", " ")

def link(s):
    return f"https://doi.org/{s['doi']}" if s["doi"] else s["url"]

def citations(ids):
    """Every [author-year] reference in the hand-written docs must exist."""
    bad = []
    for f in [*(ROOT / "docs/research").glob("0[0-4]-*.md"), *(ROOT / "docs/soundscapes").glob("*/*.md")]:
        for ref in set(re.findall(r"\[([a-z]+-\d{4}[a-z]?)\]", f.read_text())):
            if ref not in ids or ref == "faerovik-2025" and "etract" not in f.read_text():
                bad.append(f"{f.relative_to(ROOT)}: unknown or unusable source [{ref}]")
    return bad

def main():
    sources, topics, errors = load()
    path = EVIDENCE / "doi-check.json"
    old = json.loads(path.read_text()) if path.exists() else {}
    if "--check" in sys.argv:
        with cf.ThreadPoolExecutor(3) as ex:
            todo = [s for s in sources if old.get(s["id"], {}).get("status") not in ("ok", "no-doi")]
            res = {i: {"status": st, "note": n} for i, st, n in ex.map(check, todo)}
        res = {s["id"]: res.get(s["id"]) or old[s["id"]] for s in sources}
        path.write_text(json.dumps(res, indent=1, sort_keys=True) + "\n")
        for i, r in sorted(res.items()):
            if r["status"] not in ("ok", "no-doi"):
                errors.append(f"{i}: {r['status']} {r['note']}")
            elif r["note"]:
                print(f"note {i}: {r['note']}")
    for x in sources:
        note = json.loads(path.read_text()).get(x["id"], {}).get("note", "") if path.exists() else ""
        cited = any(x["id"] in json.dumps(t) for t in topics.values())
        if "retraction" in note and (x["direction"] != "retracted" or cited):
            errors.append(f"{x['id']}: retracted paper used as evidence")
    errors += citations({x["id"] for x in sources})
    checked = json.loads(path.read_text()) if path.exists() else {}
    sources.sort(key=lambda s: (norm(s["authors"]), s["year"]))
    m = ["# Evidence matrix", "", "Generated by `tools/research/build.py` from `docs/research/evidence/`. Do not edit by hand.", "",
         "Direction is relative to the topic's main claim. \"Read\" says whether the reviewer had the full text or only the abstract.",
         "Confidence is a judgement about the topic as a whole, not a formal GRADE rating.", ""]
    for slug, t in sorted(topics.items()):
        m += [f"## {slug}", "", f"**Confidence: {t['confidence']}.** {t['confidence_why']}", "", t["summary"], "",
              f"**Contradictions.** {t['contradictions']}", "", f"**Gaps.** {t['gaps'] if isinstance(t['gaps'], str) else ' '.join(t['gaps'])}", "",
              "| Source | Design | N | Direction | Effect as reported | Read | Limitations |", "|---|---|---|---|---|---|---|"]
        m += [f"| [{s['id']}]({link(s)}) | {s['design']} | {cell(s['n'])} | {s['directions'][slug]} | {cell(s['effect'])} | {s['read']} | {cell(s['limitations'])} |"
              for s in sources if slug in s["topics"]]
        m += ["", "Design implications:", ""] + [f"- {d}" for d in t["design_implications"]] + [""]
    (ROOT / "docs/research/05-evidence-matrix.md").write_text("\n".join(m))
    b = ["# Bibliography", "", "Generated by `tools/research/build.py`. Do not edit by hand.", "",
         "\"Record checked\" means that the DOI resolved and its title, year and first author match the registry. It does not mean that the finding was replicated.", ""]
    for s in sources:
        st = checked.get(s["id"], {})
        state = {"ok": "record checked", "no-doi": "no DOI", None: "not checked"}.get(st.get("status"), st.get("status"))
        b += [f"### {s['id']}", "", f"{s['authors']} ({s['year']}). *{s['title']}*. {s['venue']}. {link(s)}", "",
              f"- Opened: {s['url']}", f"- {s['design']}, read as {s['read']}, {state}" + (f" ({st['note']})" if st.get("note") else ""),
              f"- Finding: {s['finding']}", f"- Quote: \"{s['quote']}\"" if s["quote"] else "- Quote: none", ""]
    (ROOT / "docs/research/06-bibliography.md").write_text("\n".join(b))
    full = sum(s["read"] == "full-text" for s in sources)
    print(f"{len(sources)} sources ({full} full text, {len(sources) - full} abstract only), {len(topics)} topics")
    print("\n".join(errors))
    sys.exit(bool(errors))

main()
