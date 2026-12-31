# Development

[Português](./development.pt-BR.md) | [README](../README.md)

The server is written in Rust (`src/`) and the panel in Svelte and TypeScript (`web/`).

## Setup

You need [mise](https://mise.jdx.dev), installed and activated in your shell, and a C linker that can target musl (`musl-tools` on Debian and Ubuntu). Then install the toolchains:

```bash
mise install
```

To work on the server, `cargo build` is enough. Without `--prod` it does not start `tailscaled` and uses the one at `TAILSCALE_SOCKET`. Run it from the repository root, after `mise run web` has created `public/` with the panel. `public/` is not in the repository.

## Tasks

| Command | Description |
| ------- | ----------- |
| `mise run build` | Compiles the server for `x86_64-unknown-linux-musl`, as a static binary. |
| `mise run web` | Type checks the panel and builds it from `web/` into `public/`. |
| `mise run web-dev` | Serves the panel with hot reload, sending `/api` to a server on port `3000`. |
| `mise run package` | Runs `build` and `web`, then assembles `dist/` with the `Dockerfile`, `discloud.config`, `api`, `start.sh` and `public/`. |
| `mise run zip` | Runs `package`, then creates `dist/release.zip`, which you can upload to Discloud to test. |
| `mise run clean` | Removes `dist/` and the Cargo build output. |

## Checks

Pull requests run these, plus a review of changed dependencies for known high-severity vulnerabilities:

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
mise run web   # type check and build
(cd web && npm test)   # runs the frontend tests
```

Interface text goes in every language in `web/static/i18n`.

## Adding a built-in template

Add one object to [`web/static/templates.json`](../web/static/templates.json), then run `mise run web`:

```json
{ "id": "nats", "name": "NATS", "default_port": 4222, "icon": "tcp", "command": "nats -s nats://{host}:{port} server check", "url": "nats://{host}:{port}" }
```

`command` and `url` may be empty and accept `{host}`, `{port}`, `{user}` and `{database}`. `icon` is a key of `web/src/components/EngineIcon.svelte`, and a `default_port` of `0` means any port.
