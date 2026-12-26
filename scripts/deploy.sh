#!/usr/bin/env bash
# Puts the public site on https://underpaint.xyz. It needs `bunx wrangler login` once, or a CLOUDFLARE_API_TOKEN.
set -euo pipefail

said="$(mktemp)"
trap 'rm -f "$said"' EXIT
scripts/site.sh | tee "$said"
if grep -q "has no new voices" "$said"; then
  echo "The desk would lack spoken lines, so nothing was uploaded." >&2
  exit 1
fi
cd packages/runtimes/marketing
bunx wrangler@4.177.0 deploy
