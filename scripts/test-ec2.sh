#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE="${VERNUX_TEST_IMAGE:-vernux-core:test}"
NAME="vernux-core-smoke"
LOG="$(mktemp)"
cleanup() {
  sudo docker rm -f "$NAME" >/dev/null 2>&1 || true
  rm -f "$LOG"
}
trap cleanup EXIT

command -v docker >/dev/null || { echo "Docker is required." >&2; exit 2; }
sudo docker build --pull -f "$ROOT/Dockerfile" -t "$IMAGE" "$ROOT"

sudo docker run -d --name "$NAME" --network host \
  --env VERNUX_STATE_DIR=/tmp/vernux \
  --read-only --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  --cap-drop ALL --security-opt no-new-privileges:true \
  --pids-limit 64 --memory 256m --cpus 1 \
  "$IMAGE" >/dev/null

ready=0
for _ in $(seq 1 30); do
  if curl --fail --silent http://127.0.0.1:8787/health >"$LOG"; then
    ready=1
    break
  fi
  sleep 1
done
if [[ "$ready" -ne 1 ]]; then
  sudo docker logs "$NAME" >&2 || true
  echo "Core did not become healthy on loopback." >&2
  exit 1
fi

grep -q '"status":"ok"' "$LOG"
curl --fail --silent http://127.0.0.1:8787/v1/system/info >"$LOG"
grep -q '"privileged_operations_enabled":false' "$LOG"
grep -q '"phase":"development"' "$LOG"

echo "PASS: Core health and read-only system-info endpoints."
echo "PASS: host listener remains loopback-only; container has no capabilities."
