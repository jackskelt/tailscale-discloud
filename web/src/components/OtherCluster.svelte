<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import type { Service } from "../lib/types";
  import { ui } from "../lib/ui.svelte";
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
  let limit = $state(PAGE);

  const many = $derived(!searching && items.length >= COLLAPSE_FROM);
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
  <button type="button" class="x-q" aria-label={t("faq.cluster.title")} aria-haspopup="dialog" onclick={() => ui.help()}>?</button>
</div>
{#if !many || open}
  {@render list(items.slice(0, limit))}
  {#if items.length > limit}
    <button type="button" class="btn more-row" onclick={() => (limit += PAGE)}>{t("action.showMore", { n: Math.min(PAGE, items.length - limit) })}</button>
  {/if}
{/if}
