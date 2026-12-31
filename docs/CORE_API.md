# Vernux Core API

The development API binds only to `127.0.0.1:8787`. It is not a network service
and must not be exposed beyond loopback until authentication and authorization
are implemented and reviewed.

All responses include `Cache-Control: no-store` and baseline browser security
headers. The current API is read-only.

## GET /health

Returns service name, version, and health status.

## GET /v1/system/info

Returns the OS identity, Core/API versions, development phase, and whether
privileged operations are enabled. Privileged operations remain disabled.

## GET /v1/system/config

Returns the persisted, non-secret system preferences:

- `schema_version`: configuration format version (currently 1).
- `revision`: monotonically managed state revision.
- `preferences.theme`: `system`, `light`, or `dark`.
- `preferences.locale`: bounded ASCII language tag.
- `preferences.reduce_motion`: user interface motion preference.

The Core loads this file at startup from `VERNUX_STATE_DIR`, then
`$XDG_STATE_HOME/vernux`, then `$HOME/.local/state/vernux`. The directory is
created with owner-only permissions on Unix. Existing state files are restricted to
owner read/write permissions on Unix. `XDG_STATE_HOME` must be an absolute path.
The state file is bounded to 64 KiB and writes use a same-directory temporary
file, file sync, and atomic rename.

Unknown schema versions, unknown JSON fields, invalid values, symlink/non-file
state paths, and oversized files fail closed; the Core does not silently reset
or overwrite unrecognized user state.

There is intentionally no HTTP write endpoint yet. State mutation will remain
unavailable until authentication, authorization, validation, and concurrency
semantics are implemented.
