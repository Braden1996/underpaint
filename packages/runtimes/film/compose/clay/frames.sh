# Renders the logo being made. frames.sh <python> <out folder> <width> <samples> <glass frames a second> [<jobs>]
export HERE=$(cd "$(dirname "$0")" && pwd) OUT=$2 PY=$1 WIDE=$3 SPP=$4 THREADS=1; mkdir -p "$OUT/clay" "$OUT/glass"
one() { f="$OUT/$1/$2.png"; [ -s "$f" ] || T=$3 "$PY" "$HERE/form.py" "$1" logo "$f" "$WIDE" "$SPP" > "$OUT/$1/$2.log" 2>&1; }
export -f one
{ for i in $(seq 0 31); do printf 'clay %03d %s\n' "$i" "$(awk "BEGIN{print $i/12}")"; done
  for i in $(seq 0 $((4 * $5 - 1))); do printf 'glass %03d %s\n' "$i" "$(awk "BEGIN{print 3+$i/$5}")"; done; } | xargs -P "${6:-4}" -L1 bash -c 'one "$@"' _
echo ALLDONE
