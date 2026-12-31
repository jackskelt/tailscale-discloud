# Releases and forks

[Português](../pt-BR/releases.md) | [README](../../README.md)

## Releases

Each release publishes a [container image](./docker.md#container-image) and these files on [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases):

| File | Contents | Use |
| ---- | -------- | --- |
| `release.zip` | `api`, `start.sh`, `public/` | The app itself, which the remote mode downloads. |
| `deploy-remote.zip` | `Dockerfile`, `discloud.config` | Small deploy package. The image build downloads the binary from GitHub Releases. |
| `deploy-static.zip` | `Dockerfile` (local mode), `discloud.config`, `api`, `start.sh`, `public/` | Deploy package with the app included. Nothing is downloaded from this repository. |

## Pre-releases

A tag with a suffix, such as `v0.4.0-rc.1`, is published as a pre-release. `latest` never picks one, so its `deploy-remote.zip` pins that tag. To install one, see [updating](../../DISCLOUD.md#pre-releases).

## Forks

A fork runs with access to your Discloud token and your tailnet, so only use forks you trust. To install one, see [using a fork](../../DISCLOUD.md#6-using-a-fork).

To publish your own:

1. Keep the fork public and enable Actions.
2. Set the version in `Cargo.toml` and push a tag that matches it, such as `v0.3.0`.
3. Publish at least one stable release, which `latest` needs. With only pre-releases, pin the tag.

The fork's container image is `ghcr.io/owner/name`, in lowercase, and starts private: make the package public once, in its settings on GitHub.
