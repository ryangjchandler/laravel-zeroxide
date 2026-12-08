# Distribution

## Building a release binary

```shell
cargo build --release
```

The binary is written to `target/release/<package name>`. It needs no Rust toolchain or other files to run, so you can copy it to any machine with the same operating system and CPU architecture. The release profile in `Cargo.toml` strips debug symbols and uses thin link-time optimization to keep the binary small.

## Publishing releases on GitHub

`.github/workflows/release.yml` builds and publishes binaries when you push a version tag:

```shell
git tag v1.0.0
git push origin v1.0.0
```

The workflow creates a GitHub release with generated notes and attaches an archive for each platform:

| Platform | Target | Archive |
| --- | --- | --- |
| Linux, x86_64 | `x86_64-unknown-linux-gnu` | `.tar.gz` |
| Linux, arm64 | `aarch64-unknown-linux-gnu` | `.tar.gz` |
| macOS, Apple silicon | `aarch64-apple-darwin` | `.tar.gz` |
| Windows, x86_64 | `x86_64-pc-windows-msvc` | `.zip` |

Each archive is named `<package>-<tag>-<target>`. The workflow finds the binary by the package name in `Cargo.toml`, so if you add a `[[bin]]` section with a different name, update the workflow to match. Add or remove targets in the workflow's `matrix`.

The workflow builds with `--locked`, so commit `Cargo.lock`.

## Before you ship

- Bump `version` in `Cargo.toml` to match your tag. `--version` prints it.
- Decide whether your binary should read `.env` from the directory it runs in. A tool other people run usually shouldn't. See [Ignoring `.env` in a distributed binary](configuration.md#ignoring-env-in-a-distributed-binary).
- macOS shows a warning for unsigned binaries downloaded from the internet. Users can clear it with `xattr -d com.apple.quarantine <binary>`, or you can sign and notarize the binary in the workflow.
