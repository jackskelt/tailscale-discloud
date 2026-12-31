<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import Icon from "./Icon.svelte";

  let {
    label,
    value = $bindable(),
    error = "",
    help = "",
    ...rest
  }: { label: string; value: string | number | null; error?: string; help?: string } & Omit<HTMLInputAttributes, "value"> =
    $props();

  const id = $props.id();
</script>

<div class="field">
  <label for={id}>{label}</label>
  <input
    {id}
    class="input"
    autocomplete="off"
    bind:value
    aria-invalid={!!error}
    aria-describedby={error || help ? `${id}-note` : undefined}
    {...rest}
  />
  {#if error}
    <div class="errtxt" id="{id}-note" role="alert"><Icon name="alert" size={14} />{error}</div>
  {:else if help}
    <div class="meta" id="{id}-note">{help}</div>
  {/if}
</div>
