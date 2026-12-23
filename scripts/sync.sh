#!/bin/bash
set -uo pipefail
export PATH="$HOME/.radicle/bin:$HOME/.cargo/bin:$PATH"
if ! rad node status --only nid >/dev/null 2>&1; then
  RAD_PASSPHRASE="$(cat "$HOME/.radicle/device-passphrase")" rad node start || exit 1
  trap 'rad node stop >/dev/null 2>&1 || :' EXIT
  sleep 6
fi
for attempt in 1 2 3; do
  timeout -k 10s 120s rad sync --fetch --replicas 1 --max-replicas 5 --timeout 30s --signed-refs-feature-level parent rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b && exit 0
  echo "同步第 $attempt 次失败"
  if ((attempt < 3)); then sleep $((attempt * 10)); fi
done
exit 1
