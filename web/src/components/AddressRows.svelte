<script lang="ts">
  import { copy } from "../lib/clipboard";
  import { t } from "../lib/i18n.svelte";
  import { addressList, type Address, type AddressKind } from "../lib/prefs.svelte";
  import { store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  let {
    port,
    selected,
    boxed = false,
    onpick,
    ondone,
  }: {
    port?: number;
    /** Marks the format shown in the panel. */
    selected?: AddressKind;
    boxed?: boolean;
    onpick?: (address: Address) => void;
    ondone?: () => void;
  } = $props();

  let copied = $state("");

  async function pick(address: Address, value: string) {
    onpick?.(address);
    if (await copy(value)) {
      copied = address.key;
      setTimeout(() => (copied = ""), 1500);
    }
    ondone?.();
  }
</script>

{#each addressList(store.node ?? store.config) as address (address.key)}
  {@render row(address, port ? `${address.host}:${port}` : address.host)}
{/each}

{#snippet row(address: Address, value: string)}
  <button
    type="button"
    class={["mi", { boxed, on: address.key === selected }]}
    aria-pressed={selected ? address.key === selected : undefined}
    aria-label={t("action.copyWhat", { what: `${address.label} ${value}` })}
    onclick={() => pick(address, value)}
  >
    <span class="k">{address.label}</span>
    <code>{value}</code>
    {#if address.key === selected}<Icon name="tick" />{/if}
    <Icon name={copied === address.key ? "tick" : "copy"} />
  </button>
{/snippet}
