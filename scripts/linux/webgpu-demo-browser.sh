#!/usr/bin/env bash
# webgpu-demo-browser.sh [webgpu-demo-browser.js options]: builds the site that webgpu-demo-site.sh publishes, then checks it in headless Chrome. See docs/testing.md#the-web-demo-in-a-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${script_dir}/lib/cargo-target.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"

site="$(cargo_target_dir)/webgpu-demo-site"
rm -rf "${site}"
bash "${script_dir}/webgpu-demo-site.sh" "${site}"
exec node "${script_dir}/webgpu-demo-browser.js" "${site}" "$@"
