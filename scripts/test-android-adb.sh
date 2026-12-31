#!/usr/bin/env bash
set -Eeuo pipefail

SERIAL=""
CONFIRMED=0
IMAGE="vernux-core-adb-test:local"
ADB_BIN="${ADB:-}"

usage() {
  cat <<'USAGE'
Usage:
  bash scripts/test-android-adb.sh --serial ADB_SERIAL --confirm [--image IMAGE]

Starts a temporary restricted Vernux Core container on the EC2 host, creates
one temporary ADB reverse mapping, checks the two read-only APIs from the
selected Android guest, then removes only the resources it created.

This does not install an APK or modify Android files, settings, or partitions.
USAGE
}

while (($#)); do
  case "$1" in
    --serial) [[ $# -ge 2 ]] || { usage >&2; exit 2; }; SERIAL="$2"; shift 2 ;;
    --confirm) CONFIRMED=1; shift ;;
    --image) [[ $# -ge 2 ]] || { usage >&2; exit 2; }; IMAGE="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

[[ -n "$SERIAL" ]] || { echo "ERROR: --serial is required; no device will be selected implicitly." >&2; exit 2; }
[[ "$CONFIRMED" -eq 1 ]] || { echo "ERROR: pass --confirm after reviewing the documented temporary ADB reverse mapping." >&2; exit 2; }
if [[ -z "$ADB_BIN" ]]; then
  ADB_BIN="$(command -v adb 2>/dev/null || true)"
fi
if [[ -z "$ADB_BIN" && -x "$HOME/android-sdk/platform-tools/adb" ]]; then
  ADB_BIN="$HOME/android-sdk/platform-tools/adb"
fi
[[ -n "$ADB_BIN" && -x "$ADB_BIN" ]] || {
  echo "ERROR: adb not found. Install platform-tools, add adb to PATH, or set ADB=/path/to/adb." >&2
  exit 2
}
for cmd in docker curl grep tr seq sleep; do
  command -v "$cmd" >/dev/null 2>&1 || { echo "ERROR: missing required command: $cmd" >&2; exit 2; }
done
[[ "$("$ADB_BIN" -s "$SERIAL" get-state 2>/dev/null || true)" == "device" ]] || {
  echo "ERROR: selected ADB serial is not in device state: $SERIAL" >&2
  exit 1
}

# Never overwrite a pre-existing mapping on the selected device.
if "$ADB_BIN" -s "$SERIAL" reverse --list | grep -Eq 'tcp:8787([[:space:]]|$)'; then
  echo "ERROR: tcp:8787 already has an ADB reverse mapping; refusing to change it." >&2
  exit 1
fi

# Include the current process ID so repeated or concurrent runs do not collide.
CONTAINER="vernux-core-adb-${USER:-user}-$$"
DOCKER=(docker)
if ! docker info >/dev/null 2>&1; then
  if sudo -n docker info >/dev/null 2>&1; then
    DOCKER=(sudo -n docker)
  else
    echo "ERROR: Docker access denied. Configure Docker permissions or allow passwordless sudo for docker; no test resources were created." >&2
    exit 2
  fi
fi

CREATED_CONTAINER=0
CREATED_REVERSE=0
cleanup() {
  if [[ "$CREATED_REVERSE" -eq 1 ]]; then
    "$ADB_BIN" -s "$SERIAL" reverse --remove tcp:8787 >/dev/null 2>&1 || true
  fi
  if [[ "$CREATED_CONTAINER" -eq 1 ]]; then
    "${DOCKER[@]}" rm -f "$CONTAINER" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

"${DOCKER[@]}" build -t "$IMAGE" .
"${DOCKER[@]}" run -d --name "$CONTAINER" --network host \
  --read-only --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  --cap-drop ALL --security-opt no-new-privileges:true \
  --pids-limit 64 --memory 256m --cpus 1 \
  "$IMAGE" >/dev/null
CREATED_CONTAINER=1

ready=0
for _ in $(seq 1 30); do
  if curl --fail --silent http://127.0.0.1:8787/health >/dev/null; then
    ready=1
    break
  fi
  sleep 1
done
[[ "$ready" -eq 1 ]] || {
  "${DOCKER[@]}" logs "$CONTAINER" >&2 || true
  echo "ERROR: Core did not become ready on host loopback." >&2
  exit 1
}

"$ADB_BIN" -s "$SERIAL" reverse tcp:8787 tcp:8787
CREATED_REVERSE=1

android_http_get() {
  local path="$1"
  {
    "$ADB_BIN" -s "$SERIAL" shell "printf 'GET $path HTTP/1.0\\r\\nHost: 127.0.0.1\\r\\nConnection: close\\r\\n\\r\\n' | /system/bin/nc -E -w 5 -q 1 127.0.0.1 8787; rc=\\$?; echo __NC_EXIT:\\$rc" 2>&1 || true
  } | tr -d '\r'
}

health="$(android_http_get /health)"
printf '%s\n' "$health" | grep -Eq 'HTTP/1\.[01] 200' && printf '%s\n' "$health" | grep -Eq '"status"[[:space:]]*:[[:space:]]*"ok"' || {
  echo "ERROR: Android guest health check failed. Response: $health" >&2
  echo "ADB reverse mappings:" >&2
  "$ADB_BIN" -s "$SERIAL" reverse --list >&2 || true
  echo "Host Core health:" >&2
  curl --fail --silent --show-error http://127.0.0.1:8787/health >&2 || true
  echo "Check the ADB reverse mapping and guest netcat connection; the diagnostic output above is from the guest." >&2
  exit 1
}

info="$(android_http_get /v1/system/info)"
printf '%s\n' "$info" | grep -q '"os_name"[[:space:]]*:[[:space:]]*"Vernux OS"' || {
  echo "ERROR: Android guest system identity check failed: $info" >&2
  exit 1
}
printf '%s\n' "$info" | grep -q '"privileged_operations_enabled"[[:space:]]*:[[:space:]]*false' || {
  echo "ERROR: Core did not report privileged operations disabled: $info" >&2
  exit 1
}

echo "PASS: Android guest reached Vernux Core through the temporary ADB reverse mapping."
echo "PASS: health and read-only system-info checks succeeded."
echo "CLEANUP: the temporary reverse mapping and Core container will now be removed."
