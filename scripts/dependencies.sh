#!/usr/bin/env bash
# Looks at the licence, the source and the known faults of everything that Underpaint is built from. It needs the network.
set -euo pipefail

cargo deny check
bun audit --audit-level=high
