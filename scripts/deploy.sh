#!/usr/bin/env bash
# Puts the public site on https://underpaint.xyz. It needs `bunx wrangler login` once, or a CLOUDFLARE_API_TOKEN.
set -euo pipefail

scripts/site.sh
cd packages/runtimes/marketing
bunx wrangler@4.177.0 deploy
