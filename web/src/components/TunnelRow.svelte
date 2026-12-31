<script lang="ts">
  import { clamp } from "../lib/clamp";
  import { t } from "../lib/i18n.svelte";
  import { describe } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { narrow, ui } from "../lib/ui.svelte";
  import type { Tunnel } from "../lib/types";
  import AddressField from "./AddressField.svelte";
  import Cut from "./Cut.svelte";
  import EngineIcon from "./EngineIcon.svelte";
  import Icon from "./Icon.svelte";
  import RowMenu from "./RowMenu.svelte";
  import Status from "./Status.svelte";
  import Switch from "./Switch.svelte";

  let { tunnel }: { tunnel: Tunnel } = $props();

  const health = $derived(store.health(tunnel));
  const target = $derived(describe(tunnel, store.services, store.templates));
  const icon = $derived(target.template?.icon ?? target.icon);
  let menu = $state(false);
  const open = () => ui.open({ view: "detail", id: tunnel.id });

  // Pointer shortcut; keyboard users have the name button
  function onclick(event: MouseEvent) {
    if (!(event.target as Element).closest("button, a, .pop, .sheetbg")) open();
  }
</script>

{#snippet toggle()}
  <Switch id="sw-{tunnel.id}" checked={tunnel.enabled} label={t("list.enable", { name: tunnel.name })} onchange={() => store.toggle(tunnel)} />
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<article class="row {health}" {onclick}>
  {#if !narrow.current}<span class="chip"><EngineIcon name={icon} /></span>{/if}
  <div class="who">
    <h3>
      <button type="button" class="open" id="open-{tunnel.id}" aria-label={t("list.openDetails", { name: tunnel.name })} onclick={open}>
        <b {@attach clamp(tunnel.name)}></b>
        {#if narrow.current}<Icon name="right" size={14} />{/if}
      </button>
    </h3>
    <div class="meta line">
      {#if !(narrow.current && health === "warn")}<Status {tunnel} />{/if}
      {#if narrow.current}
        <span class="kind" role="img" aria-label={target.label}><EngineIcon name={icon} size={14} /></span>
      {:else}
        <span>{target.label}</span>
      {/if}
      <code><Cut text={tunnel.target_host} suffix=":{tunnel.target_port}" /></code>
      {#if health === "warn" && !narrow.current}<button type="button" class="link" onclick={open}>{t("list.howToFix")}</button>{/if}
    </div>
  </div>
  {#if narrow.current}
    <div class="acts">{@render toggle()}</div>
    {#if health === "warn"}
      <div class="why">
        <Status {tunnel} full />
        <button type="button" class="link" onclick={open}>{t("list.howToFix")}<Icon name="right" size={14} /></button>
      </div>
    {/if}
    <div class="use">
      <AddressField port={tunnel.local_port} name={tunnel.name} onopen={() => (menu = true)} />
      <RowMenu {tunnel} bind:open={menu} />
    </div>
  {:else}
    <AddressField port={tunnel.local_port} name={tunnel.name} />
    <div class="acts">
      {@render toggle()}
      <RowMenu {tunnel} />
    </div>
  {/if}
</article>
