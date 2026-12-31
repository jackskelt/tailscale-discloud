<script lang="ts">
  import { i18n, t } from "../lib/i18n.svelte";
  import { addressList, prefs } from "../lib/prefs.svelte";
  import { describe, serviceFor } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { narrow, ui } from "../lib/ui.svelte";
  import type { Tunnel } from "../lib/types";
  import AddressRows from "./AddressRows.svelte";
  import Guide from "./Guide.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import Status from "./Status.svelte";
  import Switch from "./Switch.svelte";
  import Trail from "./Trail.svelte";

  let { tunnel }: { tunnel: Tunnel } = $props();

  const health = $derived(store.health(tunnel));
  const check = $derived(tunnel.enabled ? store.check(tunnel) : undefined);
  const target = $derived(describe(tunnel, store.services, store.templates));
  const service = $derived(serviceFor(store.services, tunnel.target_host));
  const node = $derived(store.node ?? store.config);
  const host = $derived(prefs.preferred(node)?.host);
  const tested = $derived(
    check ? t("detail.tested", { when: i18n.ago(check.at, Math.max(store.now, check.at)) }) : "",
  );
  const testing = $derived(store.isTesting(tunnel));
</script>

<Modal title={tunnel.name} back={narrow.current ? t("nav.tunnels") : undefined}>
  {#if narrow.current}<h1>{tunnel.name}</h1>{/if}
  <div class="meta facts type">
    <span>{target.label}</span>
    {#if tested}<span>{tested}</span>{/if}
  </div>
  <div class="state">
    <span class="g" role="status"><Status {tunnel} full /></span>
    <span class="acts">
      {#if tunnel.enabled}
        <button type="button" class="btn" aria-busy={testing} onclick={() => store.test(tunnel, true)}>
          <Icon name="refresh" spin={testing} />{t("action.test")}
        </button>
      {/if}
      <Switch checked={tunnel.enabled} label={t("list.enable", { name: tunnel.name })} onchange={() => store.toggle(tunnel)} />
    </span>
  </div>

  {#if !narrow.current}<Trail {tunnel} {health} icon={target.icon} />{/if}

  {#if health === "warn"}
    <div class="note warn steps">
      <b>{t("fix.title")}</b>
      <ol>
        <li>
          {t("fix.running")}
          <a class="link" href="https://discloud.com/dashboard" target="_blank" rel="noopener noreferrer">{t("discloud.open")}</a>
        </li>
        <li>
          {t("fix.port", { port: tunnel.target_port })}
          <button type="button" class="link" onclick={() => ui.open({ view: "setup", id: tunnel.id })}>{t("action.edit")}</button>
        </li>
        <li>
          {t("fix.still")}
          <button type="button" class="link" onclick={() => ui.open({ view: "report" })}>{t("report.title")}</button>
        </li>
      </ol>
      {#if check}<code>{check.log}</code>{/if}
    </div>
  {:else if tunnel.warning_id && health !== "ok"}
    <div class="note warn">
      <Icon name="alert" />
      <div class="g">{t(tunnel.warning_id, { host: tunnel.target_host, port: tunnel.target_port })}</div>
    </div>
  {/if}
  {#if service?.online === false}
    <div class="note"><Icon name="info" /><div class="g">{t("fix.stopped", { name: service.name })}</div></div>
  {/if}

  {#if narrow.current}
    <section class="sect box">
      <h3>{t("path.label")}</h3>
      <Trail {tunnel} {health} icon={target.icon} />
    </section>
  {/if}

  <section class="sect box">
    <h3>{t("address.title")}</h3>
    {#if addressList(node).length}
      <AddressRows port={tunnel.local_port} boxed />
    {:else}
      <p class="meta">{t("address.unavailable", { port: tunnel.local_port })}</p>
    {/if}
  </section>

  {#if host}
    <section class="sect box">
      <h3>{t("guide.title")}</h3>
      <Guide template={target.template} {host} port={tunnel.local_port} />
    </section>
  {/if}

  {#snippet footer()}
    <button type="button" class="btn danger" onclick={() => ui.open({ view: "delete", id: tunnel.id })}>
      <Icon name="trash" />{t("action.delete")}
    </button>
    <span class="sp"></span>
    <button type="button" class="btn" onclick={() => ui.open({ view: "setup", id: tunnel.id })}>
      <Icon name="edit" />{t("action.edit")}
    </button>
  {/snippet}
</Modal>
