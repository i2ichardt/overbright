#!/bin/bash
# reexports.sh [repo]: no re-export at an old path (the crate split, docs/refactor/move-map.tsv).
# When an item moved to its own crate, the old place kept a `pub use` of the new path so code written against the
# old path kept working. Those shims hide which crate a thing lives in, so they are gone and the move map keeps
# the old -> new rows. A shim is, in any `.rs` file of src/, crates/ or build_support/ (comment lines skipped):
#   1. a `use` of a layer crate's path (`ob_*::...`, `::ob_*::...`) at the top level of a crate root (lib.rs) in
#      any visibility: the root names the lower crates' modules for the files below it (`crate::formats::...`);
#   2. a re-export (`pub use`, `pub(crate) use`, `pub(super) use`) of a layer crate's path anywhere else.
# A private `use ob_*::...` inside a module is an ordinary import and is not a shim. The hits left are listed in
# scripts/checks/reexports-allow.txt (`<file><TAB><trimmed first line of the statement><TAB><reason>`, no line
# numbers); a fixed one is taken off it, a new one fails. Prints every hit as file:line and exits 1 on any;
# prints "REEXPORTS: ok (N files, M allowed)" otherwise.
REPO=${1:-$(cd "$(dirname "$0")/../.." && pwd)}
cd "$REPO" || exit 2
exec python3 - "$REPO" <<'PY'
import os, re, sys

REPO = sys.argv[1]
ALLOW_FILE = os.path.join(REPO, "scripts/checks/reexports-allow.txt")
ROOT_USE = re.compile(r'^(?:pub(?:\([a-z]+\))?\s+)?use\s+(?:::)?ob_[a-z_]+\b')
REEXPORT = re.compile(r'^\s*pub(?:\([a-z]+\))?\s+use\s+(?:::)?ob_[a-z_]+\b')


def hits_of(rel, text):
    """(line number, trimmed text) of every shim in one file."""
    out = []
    root = rel.endswith("/lib.rs") or rel == "src/lib.rs"
    for n, line in enumerate(text.split("\n"), 1):
        s = line.strip()
        if s.startswith("//"):
            continue
        if (root and ROOT_USE.match(line)) or REEXPORT.match(line):
            out.append((n, s))
    return out


def selftest():
    f = lambda rel, t: [h[1] for h in hits_of(rel, t)]
    assert f("crates/ob-x/src/lib.rs", "pub(crate) use ob_core::{cache, draw};\n") == ["pub(crate) use ob_core::{cache, draw};"]
    assert f("crates/ob-x/src/lib.rs", "use ob_core::fingerprint;\n") == ["use ob_core::fingerprint;"]
    assert f("crates/ob-x/src/lib.rs", "pub use ob_look as launch;\n") == ["pub use ob_look as launch;"]
    assert f("crates/ob-x/src/a.rs", "pub use ob_map::tools::map::share::*;\n") == ["pub use ob_map::tools::map::share::*;"]
    assert f("crates/ob-x/src/a.rs", "    pub(crate) use ob_core::draw;\n") == ["pub(crate) use ob_core::draw;"]
    assert f("crates/ob-x/src/a.rs", "use ob_core::draw;\n") == []
    assert f("crates/ob-x/src/a.rs", "pub use crate::draw;\n") == []
    assert f("crates/ob-x/src/lib.rs", "    use ob_core::draw;\n") == []
    assert f("crates/ob-x/src/lib.rs", "// pub use ob_core::draw;\n") == []


selftest()
allow = {}
if os.path.exists(ALLOW_FILE):
    for l in open(ALLOW_FILE, encoding="utf-8"):
        l = l.rstrip("\n")
        if l and not l.startswith("#"):
            p = l.split("\t")
            allow[(p[0], p[1])] = False
files, bad = [], []
for base in ["src", "crates", "build_support"]:
    for d, ds, fs in os.walk(os.path.join(REPO, base)):
        ds[:] = sorted(x for x in ds if x != "target")
        for f in sorted(fs):
            if f.endswith(".rs"):
                files.append(os.path.relpath(os.path.join(d, f), REPO))
for rel in files:
    for n, s in hits_of(rel, open(os.path.join(REPO, rel), encoding="utf-8", errors="replace").read()):
        if (rel, s) in allow:
            allow[(rel, s)] = True
        else:
            bad.append(f"{rel}:{n}: {s}")
stale = [f"{k[0]}\t{k[1]}" for k, used in allow.items() if not used]
if bad:
    print("REEXPORTS: a re-export of another crate's path (name the crate the item lives in, or list it in scripts/checks/reexports-allow.txt with its reason):")
    print("\n".join("  " + b for b in bad))
if stale:
    print("REEXPORTS: listed in reexports-allow.txt but gone (take it off the list):")
    print("\n".join("  " + s for s in stale))
if bad or stale:
    sys.exit(1)
print(f"REEXPORTS: ok ({len(files)} files, {len(allow)} allowed)")
PY
