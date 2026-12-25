# Pumpkin Connect

An experimental Rust project for connecting Minecraft servers running [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) to a public edge.

> **Status: scaffold only.** Minekube Connect's edge/protocol client is not implemented yet. This project does not currently create a public tunnel or proxy Minecraft traffic.

## Current functionality

- Rust command-line application.
- Configurable local Pumpkin backend address (default: `127.0.0.1:25566`).
- Optional TCP connectivity check for that backend.
- GitHub Actions CI and tagged cross-platform release builds.

## Build

Requires a stable Rust toolchain.

```sh
cargo build --release
```

## Usage

Show available options:

```sh
./target/release/pumpkin-connect --help
```

Check that the local Pumpkin server accepts TCP connections:

```sh
./target/release/pumpkin-connect --backend 127.0.0.1:25566 --check-backend
```

The TCP check only verifies that the local backend is reachable. It is **not** a Minecraft proxy or Minekube Connect tunnel.

See [config.example.toml](config.example.toml) for the intended initial configuration shape.

## Releases

Push a version tag such as `v0.1.0` to trigger the release workflow. It builds Linux x86_64/ARM64, Windows x86_64, and macOS x86_64/ARM64 archives and attaches them to a GitHub Release.

## License

MIT. See [LICENSE](LICENSE).
