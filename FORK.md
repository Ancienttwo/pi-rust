# About this fork

`Ancienttwo/pi-rust` is a fork of [`bigfish1913/pi-rust`](https://github.com/bigfish1913/pi-rust) (MIT), which is a Rust port of [Pi](https://github.com/earendil-works/pi) (MIT). The original copyright notices stay in `LICENSE` and `NOTICE`.

Requirements are in [docs/prd.md](docs/prd.md).

Officers and byok-sdk run it as a child process in RPC mode (`rpi --mode rpc`). It serves users who have no agent CLI. It connects to local models and to API keys. It adds no account login.

## Branches

- `aimpact/main` is the default branch. It started at the upstream tag `v1.4.0`.
- `main` mirrors the upstream branch. Do not commit to it.

Take an upstream change by cherry-picking its commit onto a branch from `aimpact/main`. Offer general fixes to upstream first.

## Differences from upstream

- **Licenses.** `deny.toml` lists the accepted licenses. Run `cargo deny --locked check licenses sources bans` before you merge a dependency change. ISC, MPL-2.0, BSL-1.0 and CDLA-Permissive-2.0 are not accepted.
  - HTTPS uses the TLS library of the operating system (`native-tls`): Schannel on Windows, Secure Transport on macOS and OpenSSL on Linux. Secure Transport supports TLS 1.2 at most, so on macOS a server that accepts only TLS 1.3 cannot be reached.
  - SHA-256 uses `sha2`, plugins load through `dlopen2`, and the home directory comes from the standard library.
  - The built-in terminal UI has no system clipboard. It can still copy through OSC 52.
- **CI.** The `CI` workflow runs only when you start it by hand: `gh workflow run ci.yml --ref <branch>`.
- **Releases.** The upstream release and publishing workflows are removed.
