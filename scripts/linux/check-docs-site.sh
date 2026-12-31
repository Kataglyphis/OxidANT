#!/usr/bin/env bash
# The docs site as docs.yml builds it, rustdoc under api/, then the link gate. See docs/getting-started.md#api-docs
set -euo pipefail

# shellcheck source=lib/antfrastructure.sh
source "$(dirname -- "${BASH_SOURCE[0]}")/lib/antfrastructure.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"

DOCS_BUILDER=markdown DOCS_API=rustdoc \
  bash third_party/ANTfrastructure/linux/scripts/docs-site.sh build .docs-markdown/html
python3 third_party/ANTfrastructure/linux/scripts/verify_site_links.py \
  .docs-markdown/html --allow docs/site-links.allow
