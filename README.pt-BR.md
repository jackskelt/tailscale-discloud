<div align="center">
  <img src="images/icon.webp" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p><a href="./README.md">English</a></p>
</div>

Acesse do seu computador os bancos e apps que você tem na [Discloud](https://discloud.com), sem expô-los na internet. O Tailscale Tunnel Manager é um painel web que roda na Discloud, dentro da sua rede Tailscale, e encaminha portas TCP até eles pela rede privada da Discloud.

![O painel no computador e no celular, com a tela de novo túnel](images/showcase.pt-BR.png)

Para criar um túnel, escolha um app ou banco da sua conta Discloud, parta de um modelo ou digite o endereço. O painel mostra os comandos e URLs para conectar.

## Requisitos

- Uma conta no [Tailscale](https://tailscale.com) e o cliente no seu computador.
- Plano Diamond ou superior na Discloud, exigido pela [rede privada (VLAN)](https://docs.discloud.com/platform-features/vlan).
- O painel e cada destino no mesmo cluster. A VLAN não cruza clusters, nem dentro da mesma conta.

## Instalação

1. Abra o [template da Discloud](https://discloud.com/templates/tailscale-discloud) e clique em Hospedar agora.
2. Abra o link de login do Tailscale que aparece nos logs do app e aprove o dispositivo.
3. Com o Tailscale ligado no seu computador, acesse `http://tailscale-discloud:3000`.

O [guia de deploy](./DISCLOUD.pt-BR.md) mostra cada passo com capturas de tela, a alternativa por zip e a [solução de problemas](./DISCLOUD.pt-BR.md#4-solução-de-problemas).

> Por padrão, o painel não tem autenticação. Qualquer pessoa na sua tailnet pode abri-lo e usar o token da API da Discloud salvo. Para limitar o acesso a alguns usuários ou tags, veja [como restringir o painel](./DISCLOUD.pt-BR.md#26-restringir-quem-pode-abrir-o-painel-opcional).

## Documentação

- [Guia de deploy](./DISCLOUD.pt-BR.md), incluindo a [atualização](./DISCLOUD.pt-BR.md#5-atualização)
- [Configuração e variáveis de ambiente](./docs/pt-BR/configuration.md)
- [API REST](./docs/pt-BR/api.md)
- [Dockerfile e imagem de container](./docs/pt-BR/docker.md)
- [Releases e forks](./docs/pt-BR/releases.md)
- [Desenvolvimento](./docs/pt-BR/development.md)

## Licença

[GNU General Public License v2.0](LICENSE).

Este projeto não é afiliado à Tailscale Inc. nem endossado por ela. "Tailscale" é marca registrada da Tailscale Inc.
