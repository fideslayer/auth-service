#!/usr/bin/env bash
set -euo pipefail

readonly generator_version="0.12.1"
readonly expected_version="openapi-to-rust ${generator_version}"
readonly repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly output_dir="${repository_root}/client/src/generated"
readonly temporary_output_dir="$(mktemp -d)"
trap 'rm -rf "${temporary_output_dir}"' EXIT

if ! command -v openapi-to-rust >/dev/null 2>&1; then
  printf 'Install the pinned generator: cargo install openapi-to-rust --version %s --locked\n' "${generator_version}" >&2
  exit 1
fi

if [[ "$(openapi-to-rust --version)" != "${expected_version}" ]]; then
  printf 'Expected %s; found %s\n' "${expected_version}" "$(openapi-to-rust --version)" >&2
  exit 1
fi

cd "${repository_root}/client"
openapi-to-rust generate ../openapi.json --output-dir "${temporary_output_dir}" --module-name auth_service --quiet
# Generated Result-returning client methods trip clippy::result_large_err; allow it for the generated module only.
mod_file="${temporary_output_dir}/mod.rs"
awk '{ print } /^#!\[allow\(unused_imports\)\]$/ { print "#![allow(clippy::result_large_err)]" }' "${mod_file}" > "${mod_file}.tmp"
mv "${mod_file}.tmp" "${mod_file}"
rustfmt --edition 2021 "${temporary_output_dir}"/*.rs
if ! diff --recursive --brief "${output_dir}" "${temporary_output_dir}"; then
  printf '%s\n' 'Generated Auth Service client is stale. Run ./scripts/generate-auth-service-client.sh.' >&2
  exit 1
fi
