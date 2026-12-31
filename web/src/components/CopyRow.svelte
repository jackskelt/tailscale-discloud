<script lang="ts">
  import type { Snippet } from "svelte";
  import { copy } from "../lib/clipboard";
  import { t } from "../lib/i18n.svelte";
  import Icon from "./Icon.svelte";

  let {
    label,
    value,
    shown = value,
    boxed = false,
    selected,
    onpick,
    ondone,
    children,
  }: {
    label: string;
    /** What is copied; `shown` may abbreviate it. */
    value: string;
    shown?: string;
    boxed?: boolean;
    selected?: boolean;
    onpick?: () => void;
    ondone?: () => void;
    children?: Snippet;
  } = $props();

  let copied = $state(false);

  async function copyValue() {
    if (await copy(value)) {
      copied = true;
      setTimeout(() => (copied = false), 1500);
    }
    ondone?.();
  }

  function pick() {
    onpick?.();
    ondone?.();
  }
</script>

{#snippet text()}
  <span class="k">{label}</span>
  <code>{shown}</code>
  {@render children?.()}
{/snippet}

{#if onpick}
  <!-- Choosing the row and copying it are separate buttons -->
  <div class={["mi split", { boxed, on: selected }]}>
    <button type="button" class="choose" aria-pressed={selected} onclick={pick}>
      {@render text()}
      {#if selected}<Icon name="tick" />{/if}
    </button>
    <button type="button" class="btn icon" aria-label={t("action.copyWhat", { what: `${label} ${shown}` })} data-copied={copied || undefined} onclick={copyValue}>
      <Icon name={copied ? "tick" : "copy"} />
    </button>
  </div>
{:else}
  <button type="button" class={["mi", { boxed }]} aria-label={t("action.copyWhat", { what: `${label} ${shown}` })} data-copied={copied || undefined} onclick={copyValue}>
    {@render text()}
    <Icon name={copied ? "tick" : "copy"} />
  </button>
{/if}
