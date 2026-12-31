<div align="center">
  <img src="images/icon.webp" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p><a href="./README.pt-BR.md">Português</a></p>
</div>

Reach your databases and apps on [Discloud](https://discloud.com) from your own computer, without exposing them to the internet. Tailscale Tunnel Manager is a web panel that runs on Discloud, inside your Tailscale network, and forwards TCP ports to them over Discloud's private network.

![The panel's web dashboard](images/banner.png)

To create a tunnel, pick an app or database from your Discloud account, start from a template or type the address. The panel then shows the commands and URLs to connect. There is also a REST API.

## Requirements

- A [Tailscale](https://tailscale.com) account and the client on your computer.
- A Discloud Diamond plan or higher, which the [private network (VLAN)](https://docs.discloud.com/platform-features/vlan) requires.
- The panel and each destination in the same cluster. The VLAN does not cross clusters, even within one account.

## Install

1. Open the [Discloud template](https://discloud.com/templates/tailscale-discloud) and click Hospedar agora (host now).
2. Open the Tailscale login link shown in the app's logs and approve the device.
3. With Tailscale on in your computer, go to `http://tailscale-discloud:3000`.

The [deployment guide](./DISCLOUD.md) has each step with screenshots, the zip upload alternative and [troubleshooting](./DISCLOUD.md#4-troubleshooting).

> The panel has no authentication by default. Anyone on your tailnet can open it and use the saved Discloud API token. To limit it to some users or tags, see [restricting the panel](./DISCLOUD.md#26-restrict-who-can-open-the-panel-optional).

## Documentation

- [Deployment guide](./DISCLOUD.md), with [updating](./DISCLOUD.md#5-updating)
- [Configuration and environment variables](./docs/configuration.md)
- [REST API](./docs/api.md)
- [Dockerfile and container image](./docs/docker.md)
- [Releases and forks](./docs/releases.md)
- [Development](./docs/development.md)

## Reporting a problem

1. In the panel, click "Report a problem" and write what happened.
2. Read the preview, "What goes to GitHub".
3. Click "Open on GitHub", then submit the issue there. You need a GitHub account.

Besides your text, the report has the app version and build, the Tailscale state, how many tunnels you have, your browser and recent logs. You can untick the diagnostics or the logs. The panel replaces keys, addresses and names in the logs, but it can miss some, and your own text goes as written. Issues are public, so check it before you submit.

If the panel does not open, [write the issue on GitHub](https://github.com/jackskelt/tailscale-discloud/issues/new?template=bug_report.yml).

## License

[GNU General Public License v2.0](LICENSE).

This project is not affiliated with or endorsed by Tailscale Inc. "Tailscale" is a registered trademark of Tailscale Inc.
