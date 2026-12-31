<script lang="ts">
  import { i18n, t } from "../lib/i18n.svelte";
  import { kindLabel, matches, serviceMatches } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { narrow, ui } from "../lib/ui.svelte";
  import CreateButton from "./CreateButton.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import PathCard from "./PathCard.svelte";
  import TokenForm from "./TokenForm.svelte";
  import TunnelList from "./TunnelList.svelte";
  import Unlinked from "./Unlinked.svelte";

  const TOOLS_FROM = 9;

  type Filter = "all" | "warn" | "off";

  let query = $state("");
  let chosen = $state<Filter>("all");

  const tools = $derived(store.tunnels.length >= TOOLS_FROM);
  const filter = $derived(tools ? chosen : "all");
  const wanted = $derived(tools ? query.trim() : "");

  const shown = $derived(
    store.tunnels.filter(
      (tunnel) =>
        (filter === "all" || store.health(tunnel) === filter) &&
        matches(wanted, tunnel.name, `${tunnel.target_host}:${tunnel.target_port}`, tunnel.local_port),
    ),
  );
  const unlinked = $derived(
    [...store.unlinked, ...store.elsewhere].filter((service) =>
      serviceMatches(wanted, service, kindLabel(service, store.templates)),
    ),
  );
  const showUnlinked = $derived(filter === "all" && (!wanted || unlinked.length > 0));

  const count = (health: string) => store.tunnels.filter((tunnel) => store.health(tunnel) === health).length;
  const filters: { id: Filter; key: string; n: number }[] = $derived([
    { id: "all", key: "filter.all", n: store.tunnels.length },
    { id: "warn", key: "state.warn", n: count("warn") },
    { id: "off", key: "filter.off", n: count("off") },
  ]);

  const summary = $derived.by(() => {
    if (!store.loaded) return store.unreachable ? "" : t("state.loading");
    const on = store.tunnels.filter((tunnel) => tunnel.enabled).length;
    if (store.testingAll) return t("list.testingAll", { n: on });
    if (!store.lastCheck || !on) return "";
    const when = i18n.ago(store.lastCheck, Math.max(store.now, store.lastCheck));
    return t("list.summary", { ok: count("ok"), total: on, when });
  });

  // Keeps focused rows from ending up under the sticky title
  function pinned(element: HTMLElement) {
    const root = document.documentElement;
    const observer = new ResizeObserver(() => {
      root.style.scrollPaddingTop = getComputedStyle(element).position === "sticky" ? `${element.offsetHeight + 8}px` : "";
    });
    observer.observe(element);
    return () => {
      observer.disconnect();
      root.style.scrollPaddingTop = "";
    };
  }
</script>

{#if !store.loaded && store.unreachable}
  <section class="down" role="alert">
    <Icon name="alert" size={32} />
    <h1>{t("down.title")}</h1>
    <p class="muted">{t("down.text")}</p>
    <button type="button" class="btn pri" onclick={() => store.poll()}><Icon name="refresh" />{t("action.retry")}</button>
    <a class="xl" href="https://discloud.com/dashboard" target="_blank" rel="noopener noreferrer">
      {t("discloud.open")}<Icon name="ext" size={14} />
    </a>
  </section>
{:else}
  <div class="head" {@attach pinned}>
    <div class="title">
      <h1>{t("nav.tunnels")}</h1>
      <span class="summary" role={store.testingAll ? "status" : undefined}>{summary}</span>
    </div>
    <span class="sp"></span>
    {#if tools && !narrow.current}
      <label class="input search">
        <Icon name="search" />
        <span class="sr">{t("list.searchHint")}</span>
        <input type="search" placeholder={t("list.search")} bind:value={query} />
      </label>
    {/if}
    {#if store.tunnels.length}
      <button
        type="button"
        class={narrow.current ? "btn icon" : "btn"}
        aria-label={t(store.testingAll ? "state.checking" : "list.testAll")}
        aria-busy={store.testingAll}
        onclick={() => store.testAll()}
      >
        <Icon name="refresh" spin={store.testingAll} />
        {#if !narrow.current}{t(store.testingAll ? "state.checking" : "list.testAll")}{/if}
      </button>
    {/if}
    {#if !narrow.current}
      <CreateButton />
    {:else}
      <button type="button" class="btn icon" aria-label={t("faq.title")} aria-haspopup="dialog" onclick={() => ui.help()}>
        <Icon name="help" size={20} />
      </button>
    {/if}
  </div>

  {#if tools && narrow.current}
    <label class="input search">
      <Icon name="search" />
      <span class="sr">{t("list.searchHint")}</span>
      <input type="search" placeholder={t("list.searchHint")} bind:value={query} />
    </label>
  {:else if store.loaded && store.tunnels.length}
    <PathCard />
  {/if}

  {#if tools}
    <div class="filters" role="group" aria-label={t("filter.label")}>
      {#each filters as option (option.id)}
        <button type="button" class="btn" aria-pressed={filter === option.id} onclick={() => (chosen = option.id)}>
          <span>{t(option.key)}</span> <b>{option.n}</b>
        </button>
      {/each}
    </div>
  {/if}

  {#if !store.loaded}
    <div class="list loading" aria-busy="true" aria-label={t("state.loading")}>
      <div class="rows">
        {#each [1, 2, 3] as item (item)}
          <div class="row"><div class="skel"></div><div class="who"><div class="skel" style="width:40%"></div><div class="skel" style="width:60%;margin-top:8px"></div></div><div class="skel" style="height:34px"></div><div class="skel" style="width:64px"></div></div>
        {/each}
      </div>
    </div>
  {:else if !store.tunnels.length}
    <section class="card empty">
      <Logo />
      <h2>{t("tunnels.empty.title")}</h2>
      <p class="muted">{t("tunnels.empty.text")}</p>
      {#if store.discloudError && !store.discloud?.connected}
        <div class="note warn" role="alert"><Icon name="alert" /><div class="g">{store.discloudError}</div></div>
      {/if}
      {#if store.discloud && !store.discloud.connected}
        <TokenForm />
        <button type="button" class="btn" onclick={() => ui.open({ view: "setup" })}>
          <Icon name="plus" />{t("tunnels.empty.manual")}
        </button>
      {:else}
        <CreateButton label={t("tunnels.empty.create")} />
      {/if}
    </section>
  {:else if shown.length}
    <TunnelList tunnels={shown} />
  {:else if !showUnlinked || !unlinked.length}
    <p class="meta hint" role="status">{t("list.noMatch")}</p>
  {/if}

  {#if showUnlinked && store.loaded && (store.tunnels.length || store.discloud?.connected)}
    <Unlinked query={wanted} />
  {/if}
{/if}
