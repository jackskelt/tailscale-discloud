<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { byReadiness, kindLabel, serviceIcon, serviceMatches } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import type { Service } from "../lib/types";
  import EngineIcon from "./EngineIcon.svelte";
  import Icon from "./Icon.svelte";
  import OtherCluster from "./OtherCluster.svelte";
  import RefreshDiscloud from "./RefreshDiscloud.svelte";
  import RefreshFailed from "./RefreshFailed.svelte";
  import ServiceFacts from "./ServiceFacts.svelte";

  const PAGE = 50;
  const FILTERS = ["all", "database", "app"] as const;

  const picker = $derived(ui.picker);
  const connected = $derived(store.discloud?.connected);
  const cluster = $derived(store.discloud?.panel_cluster);
  const searching = $derived(picker.query.trim() !== "");
  const found = (items: Service[]) =>
    items.filter((service) => serviceMatches(picker.query, service, kindWords(service), store.tunnelFor(service)));
  const ofKind = (items: Service[]) => items.filter((service) => picker.filter === "all" || service.kind === picker.filter);
  const free = $derived(found(store.unlinked));
  const mine = $derived(ofKind(found(store.linked)));
  const other = $derived(ofKind(found(store.elsewhere)));
  const shown = $derived(ofKind(free).sort(byReadiness));
  const total = $derived(store.unlinked.length + store.linked.length + store.elsewhere.length);
  // A long list would bury what comes after it
  const long = $derived(store.unlinked.length > 10);
  const count = (filter: (typeof FILTERS)[number]) =>
    filter === "all" ? free.length : free.filter((service) => service.kind === filter).length;

  let limit = $state(PAGE);
  let mineOpen = $state<boolean | null>(null);
  const showMine = $derived(searching || (mineOpen ?? (!long && store.linked.length <= 3)));

  function kindWords(service: Service) {
    return `${kindLabel(service, store.templates)} ${t(`picker.filter.${service.kind}`)}`;
  }

  function choose(service: Service) {
    ui.open({ view: "setup", serviceId: service.id });
  }
</script>

{#snippet face(service: Service)}
  <span class="chip"><EngineIcon name={serviceIcon(service)} /></span>
  <span class="who">
    <b title={service.name}>{service.name}</b>
    <ServiceFacts {service} />
    {#if service.kind === "app" && !service.hostname && service.same_cluster !== false}
      <span class="nn"><Icon name="alert" size={13} /><span><b>{t("vlan.missing")}</b> {t("unlinked.noNameWhy")}</span></span>
    {/if}
  </span>
{/snippet}

{#snippet unavailable(items: Service[])}
  <ul class="lst" aria-label={t("other.label")}>
    {#each items as service (service.id)}
      <li>
        <div class="opt no">
          {@render face(service)}
          <span class="tag2">{t("cluster.name", { name: service.cluster })}</span>
        </div>
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet linked()}
  {#if mine.length}
    <button type="button" class="x-line" aria-expanded={showMine} onclick={() => (mineOpen = !showMine)}>
      <Icon name="down" />{t("picker.linked", { n: mine.length })}
    </button>
    {#if showMine}
      <ul class="lst" aria-label={t("picker.linkedLabel")}>
        {#each mine.slice(0, PAGE) as service (service.id)}
          {const tunnel = $derived(store.tunnelFor(service)!)}
          <li class="t-row">
            <span class="chip"><EngineIcon name={serviceIcon(service)} /></span>
            <span class="who">
              <b>{service.name}</b>
              <ServiceFacts {service} {tunnel} />
            </span>
            <span class="t-act">
              <button type="button" class="btn" aria-label={t("picker.viewFor", { name: service.name })} onclick={() => ui.open({ view: "detail", id: tunnel.id })}>
                {t("picker.view")}
              </button>
              <button type="button" class="link" aria-label={t("picker.anotherFor", { name: service.name })} onclick={() => choose(service)}>
                {t("action.createAnother")}
              </button>
            </span>
          </li>
        {/each}
      </ul>
      {#if mine.length > PAGE}<p class="meta">{t("picker.refine", { n: mine.length - PAGE })}</p>{/if}
    {/if}
  {/if}
{/snippet}

{#snippet elsewhere()}
  {#if other.length}<OtherCluster items={other} {searching} list={unavailable} />{/if}
{/snippet}

<div class="x-head">
  <h3 class="wide-only">{t("picker.discloud")}</h3>
  <span class="meta g">{cluster ? t("cluster.name", { name: cluster }) : ""}</span>
  {#if connected}<RefreshDiscloud />{/if}
</div>
<RefreshFailed />

{#if store.servicesLoading && !store.services.length}
  <ul class="lst" aria-busy="true" aria-label={t("state.loading")}>
    {#each [1, 2, 3, 4, 5] as item (item)}
      <li class="opt"><span class="chip skel"></span><span><span class="skel" style="display:block;width:50%"></span><span class="skel" style="display:block;width:70%;margin-top:8px"></span></span></li>
    {/each}
  </ul>
  <p class="meta" role="status">{t("picker.loading")}</p>
{:else if store.discloudError && !store.services.length}
  <div class="note err" role="alert"><Icon name="alert" /><div class="g">{store.discloudError}</div></div>
  <button type="button" class="btn start" onclick={() => store.loadDiscloud(true)}><Icon name="refresh" />{t("action.retry")}</button>
{:else if !connected}
  <div class="none">
    <Icon name="lock" size={24} />
    <b>{t("picker.offline")}</b>
    <span class="meta">{t("picker.offlineText")}</span>
    <a class="btn" href="#/settings">{t("discloud.connect")}</a>
  </div>
{:else if !total}
  <div class="none">
    <Icon name="db" size={24} />
    <b>{t("picker.empty")}</b>
    <span class="meta">{t("picker.emptyText")}</span>
    <a class="btn" href="https://discloud.com/dashboard" target="_blank" rel="noopener noreferrer"><Icon name="ext" />{t("discloud.open")}</a>
  </div>
{:else}
  <label class="input search">
    <Icon name="search" />
    <span class="sr">{t("picker.search")}</span>
    <input type="search" placeholder={t("picker.search")} title={t("picker.searchHelp")} bind:value={picker.query} oninput={() => (limit = PAGE)} />
  </label>
  <div class="pills" role="group" aria-label={t("filter.label")}>
    {#each FILTERS as filter (filter)}
      <button type="button" class="btn" aria-pressed={picker.filter === filter} onclick={() => ((picker.filter = filter), (limit = PAGE))}>
        {t(filter === "all" ? "filter.all" : `picker.filter.${filter}`)} {count(filter)}
      </button>
    {/each}
  </div>
  {#if long && !searching}
    {@render linked()}
    {@render elsewhere()}
  {/if}
  {#if shown.length}
    <h4 id="available">{t("picker.available", { n: shown.length })}</h4>
    <ul class="lst" aria-labelledby="available">
      {#each shown.slice(0, limit) as service (service.id)}
        <li>
          <button type="button" class="opt" onclick={() => choose(service)}>
            {@render face(service)}
          </button>
        </li>
      {/each}
    </ul>
  {:else if searching && !mine.length && !other.length}
    <div class="none">
      <b>{t("picker.noMatch", { query: picker.query.trim() })}</b>
      <button type="button" class="btn" onclick={() => (picker.query = "")}>{t("picker.clear")}</button>
    </div>
  {:else}
    <p class="meta">{t(mine.length || other.length ? "picker.nothingFree" : "picker.nothing")}</p>
  {/if}
  {#if !long || searching}
    {@render linked()}
    {@render elsewhere()}
  {/if}
  {#if searching}
    <p class="sr" role="status">{t("picker.results", { n: free.length + mine.length + other.length, total })}</p>
  {/if}
  {#if !store.discloud?.panel_app_id}
    <p class="meta"><a href="#/settings">{t("unlinked.choosePanel")}</a></p>
  {/if}
  {#if shown.length > limit}
    <div class="x-more">
      <span role="status">{t("picker.shown", { n: limit, total: shown.length })}</span>
      <button type="button" class="btn" onclick={() => (limit += PAGE)}>
        <Icon name="down" />{t("action.showMore", { n: Math.min(PAGE, shown.length - limit) })}
      </button>
    </div>
  {/if}
{/if}
