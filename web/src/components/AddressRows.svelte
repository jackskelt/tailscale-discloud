<script lang="ts">
  import { addressList, type Address, type AddressKind } from "../lib/prefs.svelte";
  import { store } from "../lib/store.svelte";
  import CopyRow from "./CopyRow.svelte";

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
</script>

{#each addressList(store.node ?? store.config) as address (address.key)}
  <CopyRow
    label={address.label}
    value={port ? `${address.host}:${port}` : address.host}
    {boxed}
    selected={selected ? address.key === selected : undefined}
    onpick={onpick && (() => onpick(address))}
    {ondone}
  />
{/each}
