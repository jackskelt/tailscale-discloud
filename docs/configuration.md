# Configuration

[Português](./configuration.pt-BR.md) | [README](../README.md)

The app reads these environment variables when it starts. On Discloud, set them in the app's [environment variables](https://docs.discloud.com/platform-features/environment-variables) and rebuild, or add `ENV` lines to the `Dockerfile` and deploy it again.

The `TAILSCALE_*` variables other than `TAILSCALE_SOCKET` and `TAILSCALE_STATE` only take effect when the app starts `tailscaled` itself, as it does in the Docker image.

## Tailscale

| Variable | Default | Description |
| -------- | ------- | ----------- |
| `TAILSCALE_AUTHKEY` | unset | Auth key used to join the tailnet. Without it, a login link is printed in the logs. |
| `TAILSCALE_HOSTNAME` | `tailscale-discloud` | Name of the node on the tailnet. |
| `TAILSCALE_ADVERTISE_EXIT_NODE` | unset | `true` or `false` turns exit node advertising on or off at every start. Unset keeps the saved setting. |
| `TAILSCALE_ADVERTISE_TAGS` | unset | Comma separated tags to advertise at every start, such as `tag:server,tag:prod`. The tailnet policy must allow them. Unset keeps the saved setting. |
| `TAILSCALE_SOCKET` | `/var/run/tailscale/tailscaled.sock` | Socket of the `tailscaled` LocalAPI. |
| `TAILSCALE_STATE` | `/home/discloud/tailscale.state` | Tailscale state file. |

An exit node also has to be approved in the Tailscale admin console. The tailnet ACL or grants must give the client device access to `autogroup:internet`, otherwise the client reports that the node "is not advertising an exit node". You can also turn it on in the panel, under Settings.

## Panel and access

| Variable | Default | Description |
| -------- | ------- | ----------- |
| `BIND_ADDRESS` | `127.0.0.1` | Address the panel and tunnels listen on. The default is reachable over the tailnet only. `0.0.0.0` also allows apps on the same VLAN. |
| `ALLOWED_HOSTS` | unset | Comma separated host names, without port, that may also be used to open the panel. IP addresses, `localhost` and the node's MagicDNS names are always accepted. Other names are rejected to prevent DNS rebinding. |
| `PANEL_ALLOWED_IDENTITIES` | unset | Comma separated Tailscale logins and tags that may use the panel and its API, such as `alice@example.com,tag:admin`. |

Without `PANEL_ALLOWED_IDENTITIES`, the panel has no authentication. When it is set, anyone not listed or not identifiable is denied, including connections from the VLAN. Tunnels are not affected. A tagged device has no personal login, so list one of its tags. See [restricting the panel](../DISCLOUD.md#26-restrict-who-can-open-the-panel-optional).

## Files and Discloud

| Variable | Default | Description |
| -------- | ------- | ----------- |
| `TUNNELS_PATH` | `./tunnels.json` | Saved tunnels. The Docker image sets `/home/discloud/tunnels.json`. |
| `TEMPLATES_PATH` | `templates.json` next to `TUNNELS_PATH` | Your own connection templates. |
| `DISCLOUD_SETTINGS_PATH` | `discloud.json` next to `TUNNELS_PATH` | Discloud token, panel app and app hostnames (mode `0600`). |
| `DISCLOUD_TOKEN` | unset | Discloud API token used to list your databases and apps. A token saved in the panel takes precedence. |
| `DISCLOUD_API_URL` | `https://api.discloud.app/v2` | Base URL of the Discloud API. |

## Logs

| Variable | Default | Description |
| -------- | ------- | ----------- |
| `RUST_LOG` | `info` | `trace`, `debug`, `info`, `warn`, `error` or `off`, or a full `tracing` filter directive. |
