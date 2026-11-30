#!/usr/bin/env python3
"""docs_later.py [repo] [--list]: every deferral in the public docs names an open issue.

Scans README.md and docs/**/*.md (minus the paths private.list moves to the private repo, as the public tree
does) for the phrases of docs-later-phrases.txt.  The unit around a hit (a list item, a table row, or the
paragraph) must hold an issue reference: `#123` or a github issues URL; else it is reported as FILE:LINE: text,
unless docs-later-allow.txt lists it.  Fenced code is skipped.  Exit 1 on any unreferenced hit."""
import os, re, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REF = re.compile(r"(?<![\w&])#\d+\b|/issues/\d+")
ITEM = re.compile(r"^\s*(?:[-*+]|\d+[.)])\s|^\s*\|")


def read_list(p):
    return [l.rstrip("\n") for l in p.read_text(encoding="utf-8").splitlines() if l.strip() and not l.lstrip().startswith("#")] if p.exists() else []


def files(root):
    try:
        out = subprocess.run(["git", "-C", str(root), "ls-files", "-z"], capture_output=True, check=True).stdout
        fs = [f for f in out.decode("utf-8", "surrogateescape").split("\0") if f]
    except (subprocess.CalledProcessError, FileNotFoundError):
        fs = [str(p.relative_to(root)) for p in root.rglob("*.md")]
    fs = [f for f in fs if (f == "README.md" or f.startswith("docs/")) and f.endswith(".md") and (root / f).is_file()]
    skip = [l.strip() for l in read_list(HERE / "docs-later-skip.txt")]
    fs = [f for f in fs if not any(f == s or (s.endswith("/") and f.startswith(s)) for s in skip)]
    rel = root / "scripts/release"
    if (rel / "scan.py").exists() and (rel / "private.list").exists():
        sys.path.insert(0, str(rel))
        import scan
        priv = scan.load_private(rel / "private.list")
        fs = [f for f in fs if not scan.under(f, priv)]
    return sorted(fs)


def units(text):
    """-> [(first line number, [lines])]: list items, table rows and paragraphs outside fenced code."""
    out, cur, fence = [], None, False
    for n, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith(("```", "~~~")):
            fence = not fence
            cur = None
            continue
        if fence:
            continue
        if not line.strip():
            cur = None
        elif ITEM.match(line) or cur is None:
            cur = (n, [line]); out.append(cur)
        else:
            cur[1].append(line)
    return out


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    root = Path(args[0] if args else HERE.parent.parent).resolve()
    phr = [re.compile(p, re.I) for p in read_list(HERE / "docs-later-phrases.txt")]
    allow = [tuple(l.split("\t", 1)) for l in read_list(HERE / "docs-later-allow.txt") if "\t" in l]
    bad, total, ok = [], 0, 0
    for f in files(root):
        text = (root / f).read_text(encoding="utf-8", errors="replace")
        for n, lines in units(text):
            body = " ".join(l.strip() for l in lines)
            hit = next((m for p in phr for m in [p.search(body)] if m), None)
            if not hit:
                continue
            total += 1
            if REF.search(body) or any(re.fullmatch(af, f) and re.search(ar, body, re.I) for af, ar in allow):
                ok += 1
                continue
            # the line of the hit within the unit
            at = next((n + i for i, l in enumerate(lines) if any(p.search(l) for p in phr)), n)
            bad.append((f, at, body))
    for f, at, body in bad:
        print(f"{f}:{at}: {body[:200]}")
    print(f"DOCS LATER: {'ok' if not bad else 'FAIL'}: {total} deferrals, {ok} with an issue or allowed, {len(bad)} without")
    sys.exit(1 if bad else 0)


main()
