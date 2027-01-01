# Vernux Core API

The development API binds only to `127.0.0.1:8787`. It is not a network service
and must not be exposed beyond loopback until authentication and authorization
are implemented and reviewed.

All responses include `Cache-Control: no-store` and baseline browser security
headers. System configuration remains read-only.

## Public endpoints

### GET /health

Returns service name, version, and health status.

### GET /v1/system/info

Returns the OS identity, Core/API versions, development phase, and whether
privileged operations are enabled. Privileged operations remain disabled.

### GET /v1/system/config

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

## Protected endpoint

### GET /v1/session/whoami

Requires exactly one `Authorization` header in the form
`Bearer <token>`. The token must be a valid, unexpired session in the in-memory
registry. A successful response returns the authenticated `user_id`. Missing,
malformed, duplicate, expired, and revoked credentials receive HTTP 401 with a
Bearer `WWW-Authenticate` challenge.

The middleware stores no token in request context; it passes only the resolved
authenticated user identity to the handler. Tokens are 256-bit random values;
only SHA-256 digests are retained by the session registry.

Session creation remains an internal library operation. The executable does not
yet expose login, logout, enrollment, or token issuance, so no external client can
currently obtain a session through the HTTP API. Sessions are in-memory and are
lost on restart. The Core now opens a persistent local identity store at `accounts.json` in the
same state directory. Account records use Argon2id password hashes with random
salts; plaintext passwords are not stored. The file is bounded to 256 KiB and
uses owner-only permissions and atomic replacement on Unix.

The identity library supports local enrollment and password verification. The
`vernux-admin bootstrap <user-id>` command provides the first-account path: it
prompts for the password twice without terminal echo, requires matching input,
serializes bootstrap attempts with an OS file lock, and refuses to proceed when
an account already exists. It is a local administrative operation, not an HTTP
route. Run it only from a trusted local administrative session with access to
the owner-only state directory. Additional account enrollment and invitations
are not implemented. A future login handler must
also use a uniform failure response, perform a dummy password verification for
unknown users, rate-limit attempts, and issue bearer tokens only after
successful verification. No login, enrollment, or token-issuance route exists
yet.

No HTTP write endpoint exists. Authentication here is a foundational boundary,
not a complete identity or authorization system. State mutation remains disabled
until identity enrollment, secure token delivery, authorization policy, request
validation, rate limiting, concurrency-safe persistence, and security review are
implemented. The API remains loopback-only.
