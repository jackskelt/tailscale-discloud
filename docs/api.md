# REST API

[Português](./api.pt-BR.md) | [README](../README.md)

The server listens on port `3000` and serves both the panel and these endpoints.

By default there is no authentication. Anyone on the tailnet (or on the VLAN, with `BIND_ADDRESS=0.0.0.0`) can use the saved Discloud API token through these endpoints, replace it or remove it. To restrict access, set [`PANEL_ALLOWED_IDENTITIES`](./configuration.md#panel-and-access).

| Method | Endpoint | Description |
| ------ | -------- | ----------- |
| GET | `/api/config` | MagicDNS names, IPv4 and IPv6 addresses, panel version and whether access is restricted. |
| GET | `/api/node` | Addresses, backend state, key expiry, health warnings and exit node status. |
| PUT | `/api/node/exit-node` | Starts or stops advertising the node as an exit node (`{"advertise": true}`). |
| GET | `/api/tunnels` | Lists the tunnels. |
| POST | `/api/tunnels` | Creates a tunnel. |
| PUT | `/api/tunnels/:id` | Updates a tunnel. |
| DELETE | `/api/tunnels/:id` | Stops and deletes a tunnel. |
| GET | `/api/templates` | Lists the user-made connection templates. |
| POST | `/api/templates` | Creates a template (`name`, `default_port`, `icon` and optionally `command` and `url`). |
| PUT | `/api/templates/:id` | Replaces a template. |
| DELETE | `/api/templates/:id` | Deletes a template. |
| POST | `/api/test` | Tests a TCP connection to a host and port. |
| GET | `/api/report` | Diagnostics and recent logs for a problem report. |
| GET | `/api/build` | Commit, hashes and target of the running build. |
| GET | `/api/discloud/status` | Discloud connection, account and panel cluster. |
| PUT, DELETE | `/api/discloud/token` | Saves or removes the Discloud API token. |
| PUT | `/api/discloud/panel` | Sets which Discloud app is this panel. |
| PUT | `/api/discloud/apps/:id/hostname` | Sets the VLAN hostname of an app. |
| GET | `/api/discloud/services` | Lists Discloud databases and apps. Cached for 60 s; `?refresh=true` skips the cache. |

## Problem report

`GET /api/report` returns the app version, node diagnostics and recent logs, with keys, tokens, login links, emails, addresses and names redacted. Redaction is best effort. The report also carries the commit, the SHA-256 of the executable and of the panel files, and the build target, to tell which build it came from.
