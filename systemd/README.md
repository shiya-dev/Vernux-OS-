# systemd integration

`vernux-core.service` is a hardened starting point for a future Linux package.
It assumes the package creates a dedicated unprivileged `vernux` account and
installs the Core binary at `/usr/libexec/vernux-core`.

The service intentionally receives no Linux capabilities and has no writable
filesystem paths. It runs with a restrictive systemd sandbox and restarts after
unexpected failures.

## Current limitations

- This unit is not installed by a package yet.
- The Core API is still unauthenticated and must remain loopback-only.
- The service does not supervise other services or launch apps.
- No SELinux policy, seccomp profile, update agent, or package signature policy
  is shipped yet.
- Validate systemd directive support on the target distribution before enabling
  this unit; do not silently remove sandbox settings to make it start.

Do not enable this service on the physical X6532 device. It is intended for
controlled Linux development/test environments after the binary has passed CI.
