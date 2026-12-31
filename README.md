<div align="center">
  <img src="images/icon.webp" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p>A self-hosted TCP tunnel manager for Tailscale containers, designed to run on <a href="https://discloud.com">Discloud</a>.</p>
  <img src="images/banner.png" alt="Banner" />
</div>

---

## About

Tailscale Tunnel Manager is a lightweight application that lets you create, manage, and monitor TCP tunnels inside a Tailscale-connected container. It exposes local ports on a Tailscale node and forwards traffic to arbitrary hosts and ports, all managed through a web interface and a REST API.

The primary use case is running the manager on a Discloud container so that services deployed alongside it (databases, internal tools) become accessible over your Tailscale network without exposing them to the public internet.

## Features

- **Web dashboard** -- Create, edit, toggle, and delete tunnels from the browser. Includes dark and light themes.
- **Guided creation** -- Pick an app or database from your Discloud account, start from a template or fill in the fields. The port in the app and the port on your computer are separate, and a finished tunnel comes with commands and URLs to connect.
- **Built-in templates** -- PostgreSQL, MySQL, MariaDB, Redis, Valkey, MongoDB, ClickHouse, web app and generic TCP, listed in [`web/static/templates.json`](./web/static/templates.json).
- **Custom templates** -- Save your own connection templates in the panel, shared by every device that opens it. A tunnel records which template it uses (`service`). **Suggest template** opens a prefilled GitHub issue asking for it to become built-in.
- **Connection testing** -- Test target reachability directly from the UI before or after creating a tunnel.
- **Tunnel persistence** -- Tunnel configuration is saved to disk and automatically restored on container restart. Tunnels that fail to restore are disabled instead of retrying indefinitely.
- **Internationalization** -- The interface is available in English, Portuguese (BR), Spanish, French, German, and Japanese.
- **Statically linked binary** -- The API server is compiled for `x86_64-unknown-linux-musl`, producing a fully static binary. HTTPS requests to Discloud rely on the system CA certificates.

## REST API

The API server listens on port `3000` and serves both the static frontend and the following endpoints:

| Method | Endpoint | Description |
| ------ | ---------------- | ---------------------------------------- |
| GET | `/api/config` | Returns the node's MagicDNS names, IPv4 and IPv6 addresses, the panel version and whether access is restricted. |
| GET | `/api/node` | Returns addresses, backend state, key expiry, health warnings and exit node status. |
| PUT | `/api/node/exit-node` | Starts or stops advertising this node as an exit node (`{"advertise": true}`). |
| GET | `/api/tunnels` | Lists all tunnels. |
| POST | `/api/tunnels` | Creates a new tunnel. |
| PUT | `/api/tunnels/:id`| Updates an existing tunnel. |
| DELETE | `/api/tunnels/:id`| Stops and deletes a tunnel. |
| GET | `/api/templates` | Lists the user-made connection templates. |
| POST | `/api/templates` | Creates a template (`name`, `default_port`, `icon` and optionally `command` and `url`). |
| PUT | `/api/templates/:id` | Replaces a template. |
| DELETE | `/api/templates/:id` | Deletes a template. |
| POST | `/api/test` | Tests TCP connectivity to a host:port. |
| GET | `/api/report` | Redacted diagnostics and recent logs for a problem report. |
| GET | `/api/build` | Commit, hashes and target of the running build. |
| GET | `/api/discloud/status` | Discloud connection, account and panel cluster. |
| PUT / DELETE | `/api/discloud/token` | Saves or removes the Discloud API token. |
| PUT | `/api/discloud/panel` | Chooses which Discloud app is this panel. |
| PUT | `/api/discloud/apps/:id/hostname` | Sets the VLAN hostname of an app. |
| GET | `/api/discloud/services` | Lists Discloud databases and apps. |

> **Warning:** the panel has no authentication. Anyone on the tailnet (or on the VLAN, with `BIND_ADDRESS=0.0.0.0`) can use the saved Discloud API token through these endpoints, replace it or remove it. See `PANEL_ALLOWED_IDENTITIES` to restrict the panel.

## Reporting a Problem

`GET /api/report` returns the app version, node diagnostics and recent logs with keys, tokens, login links, emails, addresses and names redacted. Nothing is sent automatically: review the text and paste it into a [new issue](https://github.com/jackskelt/tailscale-discloud/issues/new?template=bug_report.yml). Redaction is best effort, and issues are public. The report also carries the commit, the SHA-256 of the executable and of the panel files, and the target, to tell which build it came from.

## Environment Variables

| Variable | Default | Description |
| -------------------- | ----------------------- | -------------------------------------------------------- |
| `TAILSCALE_AUTHKEY` | *(optional)* | Tailscale auth key used to join the tailnet. Without it, a login URL is printed in the logs. |
| `TAILSCALE_HOSTNAME` | `tailscale-discloud` | Hostname the node will use on the tailnet. |
| `TAILSCALE_ADVERTISE_EXIT_NODE` | *(optional)* | `true` or `false` to advertise (or stop advertising) the node as an exit node on every boot. It still has to be approved in the admin console. The tailnet ACL/grants must also give the client device access to `autogroup:internet`, otherwise the client reports that the node "is not advertising an exit node". Unset keeps the saved setting. |
| `TAILSCALE_ADVERTISE_TAGS` | *(optional)* | Comma separated tags to advertise on every boot, e.g. `tag:server,tag:prod`. The tailnet policy must allow them. Unset keeps the saved setting. |
| `BIND_ADDRESS` | `127.0.0.1` | Address the panel and tunnels listen on. The default is reachable over the tailnet only; use `0.0.0.0` to also allow apps on the same VLAN. |
| `ALLOWED_HOSTS` | *(optional)* | Comma separated host names, without port, that may also be used to open the panel. IP addresses, `localhost` and the node's MagicDNS names are always accepted; other names are rejected to prevent DNS rebinding. |
| `PANEL_ALLOWED_IDENTITIES` | *(optional)* | Comma separated Tailscale logins and tags that may use the panel and its API, e.g. `alice@example.com,tag:admin`. A tagged device has no personal login, so list one of its tags. When set, anyone not listed or not identifiable is denied, including connections from the VLAN. Tunnels are not affected. Unset leaves the panel open. |
| `TAILSCALE_STATE` | `/home/discloud/tailscale.state` | Path to the Tailscale state file. |
| `TUNNELS_PATH` | `/home/discloud/tunnels.json` | Path to the tunnel persistence file. |
| `TEMPLATES_PATH` | `templates.json` next to `TUNNELS_PATH` | File holding the user-made connection templates. |
| `DISCLOUD_TOKEN` | *(optional)* | Discloud API token used to list your databases and apps. A token saved through the panel takes precedence. |
| `DISCLOUD_SETTINGS_PATH` | `discloud.json` next to `TUNNELS_PATH` | File holding the Discloud token, panel app and app hostnames (mode `0600`). |
| `DISCLOUD_API_URL` | `https://api.discloud.app/v2` | Base URL of the Discloud API. |
| `RUST_LOG` | `info` | Log level (`trace`, `debug`, `info`, `warn`, `error` or `off`) of the manager, or a full `tracing` filter directive. |

## Production

### GitHub Releases

Every tagged push (`v*`) triggers the release workflow. It compiles the API binary for `x86_64-unknown-linux-musl` and uploads three archives and their checksums to GitHub Releases:

| Archive | Contents | Use case |
| ------- | -------- | -------- |
| `release.zip` | `api`, `start.sh`, `public/` | Raw build artifacts without Docker or Discloud files. |
| `deploy-remote.zip` | `Dockerfile`, `discloud.config` | Lightweight deploy package. The container downloads the binary from GitHub Releases at build time. |
| `deploy-static.zip` | `Dockerfile` (patched for local mode), `discloud.config`, `api`, `start.sh`, `public/` | Self-contained deploy package. No network access to GitHub is needed during the Docker build. |
| `SHA256SUMS`, `public.sha256sums` | Checksums of the binary, the packages and each panel file | To match the hashes in a report with a release. |

### Dockerfile

The `Dockerfile` supports two build modes controlled by the `BUILD_SOURCE` argument:

| `BUILD_SOURCE` | Behavior |
| -------------- | -------- |
| `remote` (default) | Downloads `release.zip` from GitHub Releases. No local files other than the Dockerfile itself are needed. |
| `local` | Uses `api`, `start.sh`, and `public/` from the build context via `COPY`. |

**Remote mode** (default):

```bash
docker build -t tailscale-discloud .
```

Pin a specific version or point to a different repository:

```bash
docker build --build-arg TUNNEL_MANAGER_VERSION=v0.1.0 -t tailscale-discloud .
docker build --build-arg GITHUB_REPO=your-user/your-fork -t tailscale-discloud .
```

**Local mode** (requires `api`, `start.sh`, and `public/` in the build context):

```bash
docker build --build-arg BUILD_SOURCE=local -t tailscale-discloud .
```

The `mise run package` task automatically produces a `dist/` directory with a patched Dockerfile that defaults to local mode.

### Deploying to Discloud

The easiest way to deploy is to use the official **[Discloud template](https://discloud.com/templates/tailscale-discloud)**. Just click **Host Now**, configure the options to your liking, and deploy — no file downloads required.

Alternatively, you can download one of the ready-made zip files from the [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases) page and upload it through the Discloud dashboard or CLI:

- **`deploy-remote.zip`** -- Contains only the `Dockerfile` and `discloud.config`. The container downloads the binary from GitHub Releases at build time. This is the smallest download but requires network access to GitHub during the Docker build.
- **`deploy-static.zip`** -- Contains the compiled binary, entrypoint, static files, `Dockerfile`, and `discloud.config`. No external downloads happen during the Docker build.

For local development builds, use `mise run zip` to produce an equivalent self-contained zip from your own source tree.

```
TYPE=bot
NAME=Tailscale
AVATAR=https://tailscale.com/favicon.png
MAIN=Dockerfile
RAM=100
VLAN=true
```

Refer to [DISCLOUD.md](./DISCLOUD.md) for detailed deployment instructions.

## Development

Local development uses [mise](https://mise.jdx.dev) to manage the Rust and Node.js toolchains and run project tasks.

### Prerequisites

- [mise](https://mise.jdx.dev) installed and activated in your shell.
- A C linker capable of targeting musl (e.g. `musl-tools` on Debian/Ubuntu).

Install dependencies:

```bash
mise install
```

### Available Tasks

| Command | Description |
| ---------------- | ----------------------------------------------------------- |
| `mise run build` | Compiles the API binary for `x86_64-unknown-linux-musl`. |
| `mise run web` | Type checks the frontend and builds it from `web/` into `public/`. |
| `mise run web-dev` | Serves the frontend with hot reload, sending `/api` to a panel on port `3000`. |
| `mise run package` | Runs `build` and `web`, then assembles a `dist/` directory with the Dockerfile, binary, entrypoint, static files, and Discloud config. |
| `mise run zip` | Runs `package`, then creates `dist/release.zip` ready for deployment. |
| `mise run clean` | Removes the `dist/` directory and all Cargo build artifacts. |

The `dist/` directory mirrors the structure expected by Discloud:

```
dist/
  Dockerfile
  discloud.config
  api
  start.sh
  public/
```

### Adding a Built-in Template

Add one object to [`web/static/templates.json`](./web/static/templates.json), then run `mise run web`:

```json
{ "id": "nats", "name": "NATS", "default_port": 4222, "icon": "tcp", "command": "nats -s nats://{host}:{port} server check", "url": "nats://{host}:{port}" }
```

`command` and `url` may be empty and accept `{host}`, `{port}`, `{user}` and `{database}`. `icon` is a key of `web/src/components/EngineIcon.svelte`, and a `default_port` of `0` means any port.

### Typical Workflow

1. Make changes to the Rust source in `src/` or the frontend (Svelte, TypeScript) in `web/`.
2. Run `mise run package` to compile and assemble everything into `dist/`.
3. Run `mise run zip` to produce a deployment-ready zip.
4. Upload `dist/release.zip` to Discloud for testing.

`public/` holds the built frontend that the server serves. It is not in the repository: `mise run web` creates it, and the release workflow builds its own.

## License

This project is licensed under the [GNU General Public License v2.0](LICENSE). You are free to use, modify, and redistribute this software, provided that all derivative works remain open-source under the same license and give appropriate credit to the original author.

## Disclaimer

This project is not affiliated with, endorsed by, or associated with Tailscale Inc. or the Tailscale brand in any way. "Tailscale" is a registered trademark of Tailscale Inc.
