<div align="center">
  <img src="images/icon.webp" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p><a href="./README.md">English</a></p>
</div>

Acesse do seu computador os bancos e apps que você tem na [Discloud](https://discloud.com), sem expô-los na internet. O Tailscale Tunnel Manager é um painel web que roda na Discloud, dentro da sua rede Tailscale, e encaminha portas TCP até eles pela rede privada da Discloud.

![O painel web](images/banner.png)

Para criar um túnel, escolha um app ou banco da sua conta Discloud, parta de um modelo ou digite o endereço. O painel mostra os comandos e URLs para conectar. Há também uma API REST.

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
- [Configuração e variáveis de ambiente](./docs/configuration.pt-BR.md)
- [API REST](./docs/api.pt-BR.md)
- [Dockerfile e imagem de container](./docs/docker.pt-BR.md)
- [Releases e forks](./docs/releases.pt-BR.md)
- [Desenvolvimento](./docs/development.pt-BR.md)

## Relatar um problema

1. No painel, clique em "Reportar problema" e escreva o que aconteceu.
2. Leia a prévia, "O que vai para o GitHub".
3. Clique em "Abrir no GitHub" e envie a issue lá. É preciso ter uma conta no GitHub.

Além do seu texto, o relatório leva a versão e o build do app, o estado do Tailscale, quantos túneis você tem, seu navegador e logs recentes. Dá para desmarcar o diagnóstico ou os logs. O painel troca chaves, endereços e nomes nos logs, mas pode deixar passar algum, e o seu texto vai como está. As issues são públicas, então confira antes de enviar.

Se o painel não abrir, [escreva a issue direto no GitHub](https://github.com/jackskelt/tailscale-discloud/issues/new?template=bug_report.yml).

## Licença

[GNU General Public License v2.0](LICENSE).

Este projeto não é afiliado à Tailscale Inc. nem endossado por ela. "Tailscale" é marca registrada da Tailscale Inc.
