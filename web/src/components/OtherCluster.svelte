<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import type { Service } from "../lib/types";
  import Icon from "./Icon.svelte";

  const COLLAPSE_FROM = 11;
  const PAGE = 50;

  /** Services the panel cannot reach. `searching` keeps the matches open. */
  let {
    items,
    searching = false,
    list,
  }: { items: Service[]; searching?: boolean; list: Snippet<[Service[]]> } = $props();

  let open = $state(false);
  let help = $state(false);
  let limit = $state(PAGE);

  const id = $props.id();
  const many = $derived(!searching && items.length >= COLLAPSE_FROM);
  const cluster = $derived(store.discloud?.panel_cluster ?? "");
  const docs = "https://docs.discloud.com/platform-features";
</script>

<div class={["x-warn", { plain: many && !open }]}>
  {#if many}
    <button type="button" class="x-tog" aria-expanded={open} onclick={() => (open = !open)}>
      <Icon name="down" />
      <span><b>{t("other.count", { n: items.length })}</b>{#if open}{t("other.move")}{/if}</span>
    </button>
  {:else}
    <span>
      <b>{t("other.count", { n: items.length })}</b>{t("other.move")}
    </span>
  {/if}
  <button type="button" class="x-q" aria-label={t("other.title", { name: cluster })} aria-expanded={help} aria-controls={id} onclick={() => (help = !help)}>?</button>
</div>
{#if help}
  <div class="x-help" {id}>
    <b>{t("other.title", { name: cluster })}</b>
    {#if many && !open}<p>{t("other.move")}</p>{/if}
    <ul>
      <li>{t("other.migration")}</li>
      <li>{t("other.dockerfile")}</li>
    </ul>
    <div class="x-links">
      <a href="{docs}/projects" target="_blank" rel="noopener noreferrer">{t("other.projects")}<Icon name="ext" size={14} /></a>
      <a href="{docs}/vlan" target="_blank" rel="noopener noreferrer">{t("other.vlan")}<Icon name="ext" size={14} /></a>
    </div>
  </div>
{/if}
{#if !many || open}
  {@render list(items.slice(0, limit))}
  {#if items.length > limit}
    <button type="button" class="btn more-row" onclick={() => (limit += PAGE)}>{t("action.showMore", { n: Math.min(PAGE, items.length - limit) })}</button>
  {/if}
{/if}
