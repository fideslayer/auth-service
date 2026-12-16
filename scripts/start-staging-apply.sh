#!/usr/bin/env bash
# Starts the infrastructure staging apply. Used by staging-image.yml.
# Reads GH_TOKEN from the environment. Pass --dry-run to print the command only.
set -euo pipefail

dry_run=false
if [ "${1:-}" = "--dry-run" ]; then
  dry_run=true
fi

cmd=(gh workflow run gcp-staging.yml --repo fideslayer/infrastructure --ref develop)

if [ -z "${GH_TOKEN:-}" ]; then
  echo "::notice::INFRA_DISPATCH_TOKEN is not set. Skipping the staging apply."
  exit 0
fi

if [ "$dry_run" = true ]; then
  echo "${cmd[*]}"
  exit 0
fi

"${cmd[@]}" || echo "::warning::staging apply start failed; run gcp-staging.yml by hand"
