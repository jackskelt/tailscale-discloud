<script lang="ts">
  import type { Snippet } from "svelte";
  import { cubicIn } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import { ms } from "../lib/motion";
  import { narrow } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";

  let {
    label,
    title,
    open = $bindable(false),
    id: triggerId,
    triggerClass = "btn quiet",
    align = "right",
    width,
    trigger,
    children,
  }: {
    label: string;
    title?: string;
    open?: boolean;
    id?: string;
    triggerClass?: string;
    align?: "left" | "right" | "center";
    width?: number;
    trigger: Snippet;
    children: Snippet<[() => void]>;
  } = $props();

  let root: HTMLSpanElement;
  let button: HTMLButtonElement;
  let opener: Element | null = null;
  const id = $props.id();

  function close() {
    open = false;
    if (opener instanceof HTMLElement && opener.isConnected) opener.focus();
    else button.focus();
  }

  // On small screens the popover is a sheet over the page, so focus moves into it
  function enter(element: HTMLElement) {
    opener = document.activeElement;
    if (narrow.current) element.querySelector("button")?.focus();
  }

  function leave(_: Element) {
    const sheet = narrow.current;
    return {
      duration: ms(sheet ? 160 : 120),
      easing: cubicIn,
      css: (t: number, u: number) => (sheet ? `translate: 0 ${u * 100}%` : `translate: 0 ${-4 * u}px; opacity: ${t}`),
    };
  }

  function onfocusout(event: FocusEvent) {
    if (event.relatedTarget && !root.contains(event.relatedTarget as Node)) open = false;
  }

  function onkeydown(event: KeyboardEvent) {
    if (open && event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
    }
  }
</script>

<svelte:window
  onclick={(event) => {
    if (open && !event.composedPath().includes(root)) open = false;
  }}
/>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="anchor" bind:this={root} {onfocusout} {onkeydown}>
  <button
    bind:this={button}
    type="button"
    id={triggerId}
    class={triggerClass}
    aria-label={label}
    aria-expanded={open}
    aria-controls={open ? id : undefined}
    onclick={() => (open = !open)}
  >
    {@render trigger()}
  </button>
  {#if open}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="sheetbg" onclick={close} out:fade={{ duration: ms(160) }}></div>
    <div {id} class="pop {align}" style:--pop-width={width ? `${width}px` : undefined} {@attach enter} out:leave>
      {#if narrow.current}
        <div class="sheethead">
          <b>{title ?? label}</b>
          <button type="button" class="btn icon" aria-label={t("action.close")} onclick={close}><Icon name="x" /></button>
        </div>
      {/if}
      {@render children(close)}
    </div>
  {/if}
</span>
