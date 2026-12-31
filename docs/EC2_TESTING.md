# EC2/Cuttlefish test preparation

This test runs the Vernux Core development service in a restricted Docker
container on the EC2 host. It does not install or modify Android, Cuttlefish,
boot images, partitions, or the physical X6532.

## Requirements

- Linux x86_64 EC2 host
- Docker Engine
- `curl`
- Repository checked out at `implementation/bootstrap`

## Run

```sh
git checkout implementation/bootstrap
git pull --ff-only
bash scripts/test-ec2.sh
```

The script builds the Core image locally, runs it with host networking so the
Core's existing `127.0.0.1:8787` listener stays loopback-only, and applies
read-only root filesystem, no capabilities, no-new-privileges, PID, memory,
and CPU limits. It checks both API endpoints and removes the temporary
container on exit.

## Expected checks

- `GET /health` returns `status: ok`.
- `GET /v1/system/info` identifies the development phase.
- `privileged_operations_enabled` is false.
- The service is available only through the EC2 host's loopback interface.

## Cuttlefish boundary

This is an EC2-host service test, not an Android guest integration test.
The current Core is a Linux/glibc executable; it is not an Android/Bionic
binary and is not pushed into the Cuttlefish guest. The Qt shell is compiled
and smoke-tested in CI but is not installed into Android.

Do not expose port 8787 in a security group, bind it to a public interface,
or proxy it externally. Do not install the development systemd unit yet.
