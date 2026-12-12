#!/usr/bin/env bash
# Fails if anything that belongs to the private Skycord-Core repository
# appears in this public repository. Run in CI and before every push.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
status=0
forbidden_paths='^(crates/|apps/|src-tauri/|.*skycord-core|.*skycord-discord|.*skycord-security|.*/bridge/loader\.js|.*map\.css$)'
if git ls-files | grep -E "$forbidden_paths"; then
  echo "error: core files must stay in the private Skycord-Core repository" >&2
  status=1
fi
# Markers that only exist in proprietary sources.
if git grep -n -E 'skycord_core::|skycord_discord::|skycord_security::|BRIDGE_VERSION' -- ':!scripts/check-public-tree.sh' ; then
  echo "error: proprietary source code detected" >&2
  status=1
fi
# Never commit private keys.
if git grep -n -E 'BEGIN (RSA |EC |OPENSSH |)PRIVATE KEY|untrusted comment: minisign encrypted secret key' -- ':!scripts/check-public-tree.sh' ; then
  echo "error: private key material detected" >&2
  status=1
fi
[ "$status" -eq 0 ] && echo "public tree check: ok"
exit "$status"
