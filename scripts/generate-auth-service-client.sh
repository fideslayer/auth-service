#!/usr/bin/env bash
set -euo pipefail

readonly generator_version="0.12.1"
readonly expected_version="openapi-to-rust ${generator_version}"
readonly repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly output_dir="${repository_root}/client/src/generated"

if ! command -v openapi-to-rust >/dev/null 2>&1; then
  printf 'Install the pinned generator: cargo install openapi-to-rust --version %s --locked\n' "${generator_version}" >&2
  exit 1
fi

if [[ "$(openapi-to-rust --version)" != "${expected_version}" ]]; then
  printf 'Expected %s; found %s\n' "${expected_version}" "$(openapi-to-rust --version)" >&2
  exit 1
fi

cd "${repository_root}/client"
openapi-to-rust generate ../openapi.json --output-dir "${output_dir}" --module-name auth_service
# Generated Result-returning client methods trip clippy::result_large_err; allow it for the generated module only.
mod_file="${output_dir}/mod.rs"
awk '{ print } /^#!\[allow\(unused_imports\)\]$/ { print "#![allow(clippy::result_large_err)]" }' "${mod_file}" > "${mod_file}.tmp"
mv "${mod_file}.tmp" "${mod_file}"
rustfmt --edition 2021 "${output_dir}"/*.rs
