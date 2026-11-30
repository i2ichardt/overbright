#!/bin/bash
# The merge gate's base-binary cache (docs/developing/checks.md "Base binary cache").
#
#   base_cache.sh key REPO COMMIT RECIPE...   print the cache key of COMMIT built by the RECIPE files
#   base_cache.sh inputs REPO COMMIT RECIPE... the lines the key is the sha256 of (what changes the binary)
#   base_cache.sh get CACHE KEY DEST FILE... -- BUILD_CMD...
#                                             put FILE... (names) of entry KEY into DEST: from the cache when the
#                                             entry is complete and every sha256 matches, else run BUILD_CMD (which
#                                             must leave FILE... in DEST) and store them as the entry.
#
# The key covers the base's source tree (the commit's git tree: every file the build can read, Cargo.lock included),
# the build recipe (the RECIPE files, e.g. perf.sh's build step), the toolchain (rustc -vV, cargo -V, the C linker's
# version), the cargo configuration outside the tree (CARGO_HOME/config.toml) and the build environment left after
# perf.sh's own unsets (CARGO_*, RUST*, CC/CXX/AR, *FLAGS, PKG_CONFIG*; not the target dir, job count, wrapper or
# runtime-only variables). A base that is a folder has no key (it never uses the cache).
#
# get: one lock per key (flock): a second gate missing the same key waits for the first one's build and then hits.
# An entry is a folder CACHE/KEY with the files (read only) and MANIFEST (their sha256s); it is written to a temporary
# folder and renamed into place only when complete. A hit hard-links (or copies) the files into DEST and checks every
# sha256 there; a missing file, a mismatch or no MANIFEST is reported, the entry dropped and the base rebuilt, never
# used. After a store the cache keeps the GATE_BASE_CACHE_KEEP (default 10) most recently used entries; an entry
# whose key is locked (in use) is never removed.
# Prints one line: "hit KEY" (with "(waited N s for another gate's build of it)" after a wait on the lock), "miss KEY"
# or "miss KEY (bad entry: WHY)". Exit status: BUILD_CMD's on a miss that
# failed (nothing stored), else 0; 2 on a usage error.
set -u -o pipefail

recipe_lines() {
  local f
  for f in "$@"; do
    case $f in
      # perf.sh: only its build step (harness_features .. the end of cmd_build), not the rest of the harness.
      */perf.sh) printf 'recipe %s ' "${f##*/}"; sed -n '/^harness_features()/,/^cmd_build()/p; /^cmd_build()/,/^}/p' "$f" | sha256sum | cut -c1-64 ;;
      *) printf 'recipe %s ' "${f##*/}"; sha256sum < "$f" | cut -c1-64 ;;
    esac
  done
}

inputs() {
  local repo=$1 commit=$2; shift 2
  local tree; tree=$(git -C "$repo" rev-parse --verify -q "$commit^{tree}") || { echo "base_cache: $commit is not a commit" >&2; return 2; }
  echo "tree $tree"
  echo "lock $(git -C "$repo" show "$commit:Cargo.lock" 2> /dev/null | sha256sum | cut -c1-64)"
  recipe_lines "$@"
  rustc -vV | sed 's/^/rustc /'
  echo "cargo $(cargo -V)"
  echo "cc $(${CC:-cc} --version 2> /dev/null | head -1)"
  local c
  for c in "${CARGO_HOME:-$HOME/.cargo}/config.toml" "${CARGO_HOME:-$HOME/.cargo}/config"; do
    [ -f "$c" ] && echo "cargo-config $(sha256sum < "$c" | cut -c1-64)"
  done
  # The environment cargo and rustc see in perf.sh build (it unsets the fast-build profile, the target RUSTFLAGS and
  # the wrapper, and sets the target dir and job count itself: none of those is part of the key).
  env | LC_ALL=C sort | grep -E '^(CARGO_|RUST|CC=|CXX=|AR=|CFLAGS|CXXFLAGS|LDFLAGS|PKG_CONFIG|TARGET_CC|HOST_CC)' \
    | grep -vE '^(CARGO_TARGET_DIR|CARGO_BUILD_JOBS|CARGO_HOME|CARGO_PROFILE_RELEASE_(LTO|CODEGEN_UNITS|INCREMENTAL)|CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS|RUSTC_WRAPPER|RUST_TEST_THREADS|RUST_BACKTRACE|RUST_LOG|RUST_LIB_BACKTRACE|RUST_MIN_STACK)=' \
    | grep -vE '^CARGO_PROFILE_' ; env | LC_ALL=C sort | grep -E '^CARGO_PROFILE_RELEASE_' | grep -vE '^CARGO_PROFILE_RELEASE_(LTO|CODEGEN_UNITS|INCREMENTAL)='
  return 0
}

# verify DIR FILE...: DIR/MANIFEST names exactly FILE... and every sha256 matches. Prints why not.
verify() {
  local d=$1; shift
  [ -s "$d/MANIFEST" ] || { echo "no MANIFEST"; return 1; }
  local f
  for f in "$@"; do
    [ -f "$d/$f" ] || { echo "$f missing"; return 1; }
    grep -q "  $f\$" "$d/MANIFEST" || { echo "$f not in MANIFEST"; return 1; }
  done
  [ "$(wc -l < "$d/MANIFEST")" = $# ] || { echo "MANIFEST lists other files"; return 1; }
  local bad; bad=$(cd "$d" && sha256sum --quiet -c MANIFEST 2>&1) || { echo "sha256 mismatch: $(tr '\n' ' ' <<< "$bad")"; return 1; }
}

prune() {
  local cache=$1 keep=${GATE_BASE_CACHE_KEEP:-10}
  exec 7> "$cache/.prune.lock"; flock 7
  local n=0 e k
  # Newest first (a hit touches its entry); only folders named like a key, never a temporary or foreign folder.
  for e in $(ls -t "$cache" 2> /dev/null); do
    [[ $e =~ ^[0-9a-f]{32}([0-9a-f]{32})?$ ]] && [ -d "$cache/$e" ] || continue
    n=$((n + 1)); [ $n -gt "$keep" ] || continue
    k="$cache/locks/$e.lock"
    if [ -e "$k" ]; then
      exec 6< "$k"; flock -n 6 || { exec 6<&-; continue; }   # in use by another gate
    fi
    chmod -R u+w "$cache/$e" 2> /dev/null; rm -rf -- "${cache:?}/$e"   # its lock file stays (empty; removing it races)
    exec 6<&- 2> /dev/null
  done
  exec 7>&-
}

get() {
  local cache=$1 key=$2 dest=$3; shift 3
  local files=()
  while [ $# -gt 0 ] && [ "$1" != -- ]; do files+=("$1"); shift; done
  [ "${1:-}" = -- ] && [ $# -ge 2 ] && [ ${#files[@]} -ge 1 ] || { echo "usage: base_cache.sh get CACHE KEY DEST FILE... -- BUILD_CMD..." >&2; return 2; }
  shift
  [[ $key =~ ^[0-9a-f]{64}$ ]] || { echo "base_cache: bad key '$key'" >&2; return 2; }
  mkdir -p "$cache/locks" "$dest" || return 2
  local e="$cache/$key" f why=""
  exec 8> "$cache/locks/$key.lock"
  local waited=""
  if ! flock -n 8; then
    local w0; w0=$(date +%s); flock 8; waited=", waited $(( $(date +%s) - w0 )) s for another gate's build of it"
  fi
  if [ -e "$e" ]; then
    if why=$(verify "$e" "${files[@]}"); then
      local ok=1
      for f in "${files[@]}"; do
        rm -f -- "$dest/$f"
        ln "$e/$f" "$dest/$f" 2> /dev/null || cp "$e/$f" "$dest/$f" || { ok=0; break; }
      done
      # Checked again where the gate reads it (a copy, or a link whose entry changed under it).
      if [ $ok = 1 ] && why=$(verify_dest "$e" "$dest" "${files[@]}"); then
        touch "$e"; echo "hit $key${waited:+ (${waited#, })}"; exec 8>&-; return 0
      fi
      [ $ok = 1 ] || why="placing the files failed"
    fi
    chmod -R u+w "$e" 2> /dev/null; rm -rf -- "$e"
    for f in "${files[@]}"; do rm -f -- "$dest/$f"; done
  fi
  local rc=0
  "$@" 8>&- || rc=$?
  [ $rc != 0 ] || store "$cache" "$key" "$dest" "${files[@]}" || echo "base_cache: storing $key failed (the build is used, not cached)" >&2
  echo "miss $key${why:+ (bad entry: $why)}"
  exec 8>&-
  [ $rc = 0 ] && prune "$cache"
  return $rc
}

# store CACHE KEY DEST FILE...: DEST's files as entry KEY (a temporary folder renamed into place when complete).
store() {
  local cache=$1 key=$2 dest=$3; shift 3
  local t="$cache/.tmp-$key-$$" f
  rm -rf -- "$t"; mkdir -p "$t" || return 1
  for f in "$@"; do cp "$dest/$f" "$t/$f" || { rm -rf -- "$t"; return 1; }; done
  if (cd "$t" && sha256sum "$@" > MANIFEST && sha256sum --quiet -c MANIFEST && chmod a-w "$@" MANIFEST) && mv -T "$t" "$cache/$key"; then return 0; fi
  chmod -R u+w "$t" 2> /dev/null; rm -rf -- "$t"; return 1
}

verify_dest() {
  local e=$1 d=$2; shift 2
  local bad; bad=$(cd "$d" && sha256sum --quiet -c "$e/MANIFEST" 2>&1) || { echo "sha256 mismatch in place: $(tr '\n' ' ' <<< "$bad")"; return 1; }
}

cmd=${1:-}; shift || true
case $cmd in
  inputs) [ $# -ge 2 ] || { echo "usage: base_cache.sh inputs REPO COMMIT RECIPE..." >&2; exit 2; }; inputs "$@" ;;
  key) [ $# -ge 2 ] || { echo "usage: base_cache.sh key REPO COMMIT RECIPE..." >&2; exit 2; }
    I=$(inputs "$@") || exit 2; sha256sum <<< "$I" | cut -c1-64 ;;
  get) get "$@" ;;
  *) echo "usage: base_cache.sh key|inputs|get ..." >&2; exit 2 ;;
esac
