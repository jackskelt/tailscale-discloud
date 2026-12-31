<script lang="ts">
  import EngineIcon from "./EngineIcon.svelte";

  let {
    legend,
    options,
    more = [],
    moreLabel = "",
    value = $bindable(),
    onpick,
  }: {
    legend: string;
    options: { id: string; icon: string; label: string }[];
    /** Options too many for the grid, offered in a list under it. */
    more?: { id: string; label: string }[];
    moreLabel?: string;
    value: string;
    onpick?: (id: string) => void;
  } = $props();

  const name = $props.id();
</script>

<fieldset class="types">
  <legend>{legend}</legend>
  {#each options as option (option.id)}
    <label>
      <input type="radio" {name} class="sr" value={option.id} bind:group={value} onchange={() => onpick?.(option.id)} />
      <EngineIcon name={option.icon} size={20} />
      <span>{option.label}</span>
    </label>
  {/each}
  {#if more.length}
    <select
      class="input"
      aria-label={moreLabel}
      value={more.some((option) => option.id === value) ? value : ""}
      onchange={(event) => {
        value = event.currentTarget.value;
        onpick?.(value);
      }}
    >
      <option value="" disabled>{moreLabel}</option>
      {#each more as option (option.id)}<option value={option.id}>{option.label}</option>{/each}
    </select>
  {/if}
</fieldset>
