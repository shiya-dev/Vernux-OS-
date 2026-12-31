# Android guest ADB integration test

This is an opt-in, non-installing integration test for an already-running
Android guest. It starts a temporary Vernux Core container on the EC2 host,
then forwards the guest's loopback port 8787 to the host's loopback port 8787
using ADB reverse.

## Requirements

- Linux x86_64 EC2 host with Docker Engine
- Android SDK Platform Tools (\`adb\`) and \`curl\`
- A booted Android guest already visible to ADB
- Repository checked out at \`implementation/bootstrap\`

## Review the target first

List connected devices and copy the exact serial:

\`\`\`sh
adb devices -l
\`\`\`

Do not use an implicit device selection. This script requires an explicit
serial and a separate \`--confirm\` flag.

## Run

\`\`\`sh
bash scripts/test-android-adb.sh --serial YOUR_ADB_SERIAL --confirm
\`\`\`

The script:
1. Refuses to proceed if the selected serial is not in ADB's \`device\` state.
2. Refuses to overwrite an existing reverse mapping for TCP port 8787.
3. Builds the repository's Core Docker image and starts one temporary,
   restricted container using host networking.
4. Creates only the selected device's temporary
   \`tcp:8787 -> tcp:8787\` ADB reverse mapping.
5. Requests \`/health\` and \`/v1/system/info\` from inside the Android guest.
6. Removes only the reverse mapping and container it created.

The script does not install an APK, write guest files, change Android settings,
modify boot properties, or touch partitions. It does not create, delete,
restart, or reconfigure a Cuttlefish instance. It does not expose port 8787
outside host loopback.

## Important limits

This validates network reachability from an Android guest to the Linux Core
development service. It does not make Core an Android/Bionic binary, install
the Qt shell, validate Android compatibility, or demonstrate a bootable
Vernux OS. Run it only when the intended guest is explicitly selected and
available for testing.
