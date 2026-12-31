# Releases and forks

[Português](./releases.pt-BR.md) | [README](../README.md)

## Releases

Pushing a tag `v*` that matches the version in `Cargo.toml` runs the release workflow. It publishes a [container image](./docker.md#container-image) and these files on [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases):

| File | Contents | Use |
| ---- | -------- | --- |
| `release.zip` | `api`, `start.sh`, `public/` | The build output, without Docker or Discloud files. |
| `deploy-remote.zip` | `Dockerfile`, `discloud.config` | Small deploy package. The image build downloads the binary from GitHub Releases. |
| `deploy-static.zip` | `Dockerfile` (local mode), `discloud.config`, `api`, `start.sh`, `public/` | Deploy package with the app included. Nothing is downloaded from this repository. |
| `SHA256SUMS`, `public.sha256sums` | Checksums of the binary, the packages and each panel file | To match the hashes in a report with a release. |

## Pre-releases

A tag with a suffix, such as `v0.4.0-rc.1`, is published as a pre-release. It is never "latest", so its `deploy-remote.zip` pins that tag. A panel running a pre-release shows a "beta" badge and is told when the final version is out. To install one, see [updating](../DISCLOUD.md#pre-releases).

## Forks

A fork runs with access to your Discloud token and your tailnet, so only use forks you trust. To install one, see [using a fork](../DISCLOUD.md#6-using-a-fork).

To publish your own:

1. Keep the fork public and enable Actions.
2. Set the version in `Cargo.toml` and push a tag that matches it, such as `v0.3.0`.
3. Publish at least one stable release, which `latest` needs. With only pre-releases, pin the tag.

The packages and the update notice of a fork's release point to the fork. Its container image is `ghcr.io/owner/name`, in lowercase, and starts private: make the package public once, in its settings on GitHub.
