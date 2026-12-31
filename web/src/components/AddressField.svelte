<script lang="ts">
  import { copy } from "../lib/clipboard";
  import { t } from "../lib/i18n.svelte";
  import { prefs } from "../lib/prefs.svelte";
  import { store } from "../lib/store.svelte";
  import AddressRows from "./AddressRows.svelte";
  import CopyButton from "./CopyButton.svelte";
  import Cut from "./Cut.svelte";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  /** `onopen` replaces the field's own menu where another one already lists the addresses. */
  let { port, name, onopen }: { port: number; name: string; onopen?: () => void } = $props();

  const preferred = $derived(prefs.preferred(store.node ?? store.config));
  const value = $derived(`${preferred?.host}:${port}`);
  const label = $derived(t("address.open", { address: value, name }));
</script>

{#snippet text()}
  <code><Cut text={preferred!.host} suffix=":{port}" /></code>
{/snippet}

{#if !preferred}
  <div class="addr"><code class="muted">{t("address.unavailable", { port })}</code></div>
{:else}
  <div class="addr">
    {#if onopen}
      <button
        type="button"
        class="show"
        aria-label={label}
        onclick={(event) => {
          // The page closes open menus on any click outside them
          event.stopPropagation();
          onopen();
        }}
      >
        {@render text()}
      </button>
      <button type="button" class="btn icon" aria-label={t("action.copyWhat", { what: value })} onclick={() => copy(value)}>
        <Icon name="copy" />
      </button>
    {:else}
      <Popover {label} title={name} triggerClass="show" width={420}>
        {#snippet trigger()}
          {@render text()}
          <Icon name="down" />
        {/snippet}
        {#snippet children(close)}
          <div class="pt">{t("address.copyAs")}</div>
          <AddressRows {port} ondone={close} />
        {/snippet}
      </Popover>
      <CopyButton text={value} />
    {/if}
  </div>
{/if}
