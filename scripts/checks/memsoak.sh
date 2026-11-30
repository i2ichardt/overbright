#!/bin/bash
# Memory soak (docs/developing/checks.md "Memory soak"): `game --bench soak CYCLES` — cycles of a new car from the
# car lot, two trades at the lot, free roam, the body shop's part lists (parts bought), rims, paints and vinyls, the performance shop, the
# dyno, a race's start, the map and the SMS mailbox — with the memory the game holds (NFSU2_ALLOC_COUNT=1: what it
# allocated and did not free), the process's resident memory and the GPU memory the device allocated sampled after
# each cycle. The growth over the cycles after the warm-up is fitted; the run fails when the held memory grows more
# than MAX_MB per cycle (default 10) or the GPU's more than MAX_GPU_MB (default 2), on a non-zero exit, a panic /
# validation error, or no SOAK line. The resident memory is reported only (the allocators' own reuse moves it). The sounds play on the offline mixer (NFSU2_BENCH_AUDIO; nothing is heard; AUDIO=0: none).
#
#   memsoak.sh GAME OUTDIR       CYCLES (default 12), WARMUP (default 2), OPTIONS (an options.txt to play with)
set -u -o pipefail
. "$(dirname "$0")/../lib/common.sh"
ck_local_env
G=$(readlink -f "${1:?usage: memsoak.sh GAME OUTDIR}"); OUT=${2:?usage: memsoak.sh GAME OUTDIR}; mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd)
[ -x "$G" ] || ck_die "no binary $G"
ck_need_root
export NFSU2_HEADLESS_ONLY=1
# The game's asset cache: the caller's NFSU2_CACHE_DIR, else a folder of this run (never the player's cache).
export NFSU2_CACHE_DIR="${NFSU2_CACHE_DIR:-$OUT/cache}"
log=$OUT/memsoak.log; t=$(date +%s)
# The bench's data folder (NFSU2_FLOW_DATA): options.txt there is the one it plays with.
mkdir -p "$OUT/xdg/overbright"; [ -z "${OPTIONS:-}" ] || cp "$OPTIONS" "$OUT/xdg/overbright/options.txt"
snd=(); [ "${AUDIO:-1}" = 0 ] || snd=(NFSU2_BENCH_AUDIO=1)
env "${snd[@]}" NFSU2_ALLOC_COUNT=1 NFSU2_FLOW_DATA="$OUT/xdg" TMPDIR="$OUT" NFSU2_BENCH_SIZE=1280x720 NFSU2_BENCH_GPU=0 NFSU2_SOAK_WARMUP="${WARMUP:-2}" \
  NFSU2_SOAK_MAX_MB="${MAX_MB:-10}" NFSU2_SOAK_MAX_GPU_MB="${MAX_GPU_MB:-2}" NFSU2_SOAK_PHASES="${PHASES:-}" \
  timeout 1800 "$G" --bench soak "${CYCLES:-12}" > "$log" 2>&1 &
pid=$!; echo "$pid memsoak" >> "$OUT/pids.log"; wait $pid; rc=$?
bad=$(grep -ciE "$CK_PANIC_RE" "$log")
line=$(grep -E '^SOAK: [0-9]+ cycles' "$log" | tail -1)
grep -E '^soak (start|cycle)' "$log" | cut -c1-200
echo "memsoak: rc $rc, panic/validation $bad, $(( $(date +%s) - t )) s"
if [ "$rc" = 0 ] && [ "$bad" = 0 ] && [ -n "$line" ]; then
  echo "MEMSOAK: PASS ${line#SOAK: }" | cut -c1-300
else
  echo "MEMSOAK: FAIL ${line:-(no SOAK line)} $(grep -E '^Error|SOAK: .* grows' "$log" | tail -1)" | cut -c1-300
  exit 1
fi
