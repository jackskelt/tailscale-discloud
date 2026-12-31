<div align="center">
  <img src="images/icon.webp" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p><a href="./README.pt-BR.md">Português</a></p>
</div>

Reach your databases and apps on [Discloud](https://discloud.com) from your own computer, without exposing them to the internet. Tailscale Tunnel Manager is a web panel that runs on Discloud, inside your Tailscale network, and forwards TCP ports to them over Discloud's private network.

![The panel on desktop and phone, with the new tunnel window](images/showcase.png)

To create a tunnel, pick an app or database from your Discloud account, start from a template or type the address. The panel then shows the commands and URLs to connect.

## Requirements

- A [Tailscale](https://tailscale.com) account and the client on your computer.
- A Discloud Diamond plan or higher, which the [private network (VLAN)](https://docs.discloud.com/platform-features/vlan) requires.
- The panel and each destination in the same cluster. The VLAN does not cross clusters, even within one account.

## Install

1. Open the [Discloud template](https://discloud.com/templates/tailscale-discloud) and click Hospedar agora (host now).
2. Open the Tailscale login link shown in the app's logs and approve the device.
3. With Tailscale on on your computer, go to `http://tailscale-discloud:3000`.

The [deployment guide](./DISCLOUD.md) has each step with screenshots, the zip upload alternative and [troubleshooting](./DISCLOUD.md#4-troubleshooting).

> The panel has no authentication by default. Anyone on your tailnet can open it and use the saved Discloud API token. To limit it to some users or tags, see [restricting the panel](./DISCLOUD.md#26-restrict-who-can-open-the-panel-optional).

## Documentation

- [Deployment guide](./DISCLOUD.md), with [updating](./DISCLOUD.md#5-updating)
- [Configuration and environment variables](./docs/en/configuration.md)
- [REST API](./docs/en/api.md)
- [Dockerfile and container image](./docs/en/docker.md)
- [Releases and forks](./docs/en/releases.md)
- [Development](./docs/en/development.md)

## License

[GNU General Public License v2.0](LICENSE).

This project is not affiliated with or endorsed by Tailscale Inc. "Tailscale" is a registered trademark of Tailscale Inc.
