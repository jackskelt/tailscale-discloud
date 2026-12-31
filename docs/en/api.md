# REST API

[Português](../pt-BR/api.md) | [README](../../README.md)

The API is on port `3000`, the same as the panel.

By default there is no authentication. Anyone on the tailnet (or on the VLAN, with `BIND_ADDRESS=0.0.0.0`) can use, replace or remove the saved Discloud API token. To restrict access, set [`PANEL_ALLOWED_IDENTITIES`](./configuration.md#panel-and-access).

| Method | Endpoint | Description |
| ------ | -------- | ----------- |
| GET | `/api/config` | MagicDNS names, IPv4 and IPv6 addresses, panel version and whether access is restricted. |
| GET | `/api/node` | Addresses, backend state, key expiry, health warnings and exit node status. |
| PUT | `/api/node/exit-node` | Starts or stops advertising the node as an exit node (`{"advertise": true}`). |
| GET | `/api/tunnels` | Lists the tunnels. |
| POST | `/api/tunnels` | Creates a tunnel (`name`, `local_port`, `target_host`, `target_port` and optionally `enabled`, on by default, and `service`, a template id). |
| PUT | `/api/tunnels/:id` | Updates a tunnel. Only the fields sent are changed. |
| DELETE | `/api/tunnels/:id` | Stops and deletes a tunnel. |
| GET | `/api/templates` | Lists the user-made connection templates. |
| POST | `/api/templates` | Creates a template (`name`, `default_port`, `icon` and optionally `command` and `url`). |
| PUT | `/api/templates/:id` | Replaces a template. |
| DELETE | `/api/templates/:id` | Deletes a template. |
| POST | `/api/test` | Tests a TCP connection (`{"target_host": "...", "target_port": 5432}`). |
| GET | `/api/report` | Diagnostics and recent logs for a problem report. Secrets, addresses and names are redacted, but some can slip through: check before sharing. |
| GET | `/api/build` | Commit, hashes and target of the running build. |
| GET | `/api/discloud/status` | Discloud connection, account and panel cluster. |
| PUT, DELETE | `/api/discloud/token` | Saves (`{"token": "..."}`) or removes the Discloud API token. |
| PUT | `/api/discloud/panel` | Sets which Discloud app is this panel (`{"app_id": "..."}`). |
| PUT | `/api/discloud/apps/:id/hostname` | Sets the VLAN hostname of an app (`{"hostname": "..."}`, empty to erase it). |
| GET | `/api/discloud/services` | Lists Discloud databases and apps. Cached for 60 s; `?refresh=true` skips the cache, at most once every 10 s. |
