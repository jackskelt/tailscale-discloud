<script lang="ts">
  import { clamp } from "../lib/clamp";
  import { t } from "../lib/i18n.svelte";
  import { kindLabel, serviceIcon, serviceMatches } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import type { Service } from "../lib/types";
  import EngineIcon from "./EngineIcon.svelte";
  import Icon from "./Icon.svelte";
  import OtherCluster from "./OtherCluster.svelte";
  import RefreshDiscloud from "./RefreshDiscloud.svelte";
  import RefreshFailed from "./RefreshFailed.svelte";
  import ServiceFacts from "./ServiceFacts.svelte";

  const TOP = 5;

  let { query = "" }: { query?: string } = $props();

  const cluster = $derived(store.discloud?.panel_cluster);
  const found = (items: Service[]) =>
    items.filter((service) => serviceMatches(query, service, kindLabel(service, store.templates)));
  // Running databases lead: they are what a tunnel is most often for
  const rank = (service: Service) => (service.online === false ? 2 : service.kind === "database" ? 0 : 1);
  const free = $derived(found(store.unlinked).sort((a, b) => rank(a) - rank(b)));
  const other = $derived(found(store.elsewhere));

  const unnamed = (service: Service) => service.kind === "app" && !service.hostname;
  const create = (service: Service) => ui.open({ view: "setup", serviceId: service.id });
</script>

{#snippet row(service: Service, off: boolean)}
  <article class={["st-row", { no: off }]}>
    <span class="chip"><EngineIcon name={serviceIcon(service)} /></span>
    <div class="who">
      <b class="name" {@attach clamp(service.name)}></b>
      <ServiceFacts {service} />
      {#if unnamed(service) && !off}
        <span class="nn"><Icon name="alert" size={13} /><span><b>{t("vlan.missing")}</b> {t("unlinked.noNameWhy")}</span></span>
      {/if}
    </div>
    {#if off}
      <span class="tag2">{t("cluster.name", { name: service.cluster })}</span>
    {:else}
      <button
        type="button"
        class="btn"
        aria-label={t(unnamed(service) ? "unlinked.nameFor" : "unlinked.createFor", { name: service.name })}
        onclick={() => create(service)}
      >
        {#if unnamed(service)}
          <Icon name="edit" />{t("unlinked.name")}
        {:else}
          <Icon name="plus" /><span class="wide-only">{t("action.createTunnel")}</span><span class="small-only">{t("unlinked.createShort")}</span>
        {/if}
      </button>
    {/if}
  </article>
{/snippet}

{#snippet unavailable(items: Service[])}
  <div class="card">
    {#each items as service (service.id)}{@render row(service, true)}{/each}
  </div>
{/snippet}

<div class="sec">
  <h2>{t("unlinked.title")}</h2>
  {#if cluster}<span class="small muted">{t("cluster.name", { name: cluster })}</span>{/if}
  <span class="sp"></span>
  {#if store.discloud?.connected}<RefreshDiscloud />{/if}
</div>

<div class="sect">
  <RefreshFailed />
  {#if store.discloudError && !store.services.length}
    <div class="note warn banner" role="alert">
      <Icon name="alert" />
      <div class="g">{store.discloudError} {t("unlinked.tunnelsKeep")}</div>
      <button type="button" class="btn" onclick={() => store.loadDiscloud(true)}>{t("action.retry")}</button>
    </div>
  {:else if store.servicesLoading && !store.services.length}
    <div class="card" aria-busy="true" aria-label={t("state.loading")}>
      {#each [1, 2, 3] as item (item)}
        <div class="st-row"><div class="chip skel"></div><div><div class="skel" style="width:40%"></div><div class="skel" style="width:60%;margin-top:8px"></div></div><div class="skel" style="width:96px;height:32px"></div></div>
      {/each}
    </div>
  {:else if !store.discloud?.connected}
    <div class="note">
      <Icon name="lock" />
      <div class="g">{t("unlinked.connectHint")}</div>
      <a class="btn" href="#/settings">{t("discloud.connect")}</a>
    </div>
  {:else}
    {#if free.length}
      <div class="card">
        {#each free.slice(0, TOP) as service (service.id)}{@render row(service, false)}{/each}
        {#if free.length > TOP}
          <div class="all"><button type="button" class="btn" onclick={() => ui.create(query)}>{t("unlinked.seeAll", { n: free.length })}</button></div>
        {/if}
      </div>
    {:else if !other.length}
      <p class="meta">{t("unlinked.none")}</p>
    {/if}
    {#if other.length}<OtherCluster items={other} searching={!!query} list={unavailable} />{/if}
    {#if !store.discloud.panel_app_id}
      <p class="meta"><a href="#/settings">{t("unlinked.choosePanel")}</a></p>
    {/if}
  {/if}
</div>
