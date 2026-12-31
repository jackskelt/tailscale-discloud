<script module lang="ts">
  /** The next dialog takes the place of one just closed, so its backdrop is already there. */
  let swapped = false;
</script>

<script lang="ts">
  import { cubicIn } from "svelte/easing";
  import { untrack, type Snippet } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import { ms } from "../lib/motion";
  import { narrow, ui } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";

  let {
    title,
    kind = "drawer",
    back,
    onback,
    onclose = () => ui.close(),
    flush = false,
    children,
    footer,
  }: {
    title: string;
    kind?: "drawer" | "wide" | "mid" | "small";
    /** Name of the page a back arrow returns to; the content then shows the title itself. */
    back?: string;
    /** A step before this one, reached by an arrow next to the title. */
    onback?: () => void;
    onclose?: () => void;
    /** The content brings its own padding and scrolling. */
    flush?: boolean;
    children: Snippet;
    footer?: Snippet;
  } = $props();

  const id = $props.id();

  const openedOn = untrack(() => ui.panel);
  let release = () => {};

  function show(dialog: HTMLDialogElement) {
    const under = untrack(() => ui.dialog);
    dialog.classList.toggle("swap", swapped);
    swapped = false;
    dialog.showModal();
    ui.dialog = dialog;
    release = () => {
      release = () => {};
      if (untrack(() => ui.dialog) === dialog) ui.dialog = under?.open ? under : null;
      dialog.close();
    };
    return () => release();
  }

  // Closed right away, so focus and the page are free; what fades out is an inert popover
  function leave(dialog: HTMLDialogElement) {
    release();
    const replaced = ui.panel !== null && ui.panel !== openedOn;
    if (replaced) swapped = true;
    const duration = replaced ? 0 : ms(160);
    if (duration) {
      dialog.classList.add("leaving");
      dialog.popover = "manual";
      dialog.showPopover();
    }
    const sheet = kind === "small" && narrow.current;
    return {
      duration,
      easing: cubicIn,
      css: (t: number, u: number) =>
        kind === "drawer" ? `translate: ${u * 100}% 0` : sheet ? `translate: 0 ${u * 100}%` : `translate: 0 ${u * 16}px; opacity: ${t}`,
    };
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  {@attach show}
  out:leave|global
  class={kind}
  aria-labelledby={back ? undefined : id}
  aria-label={back ? title : undefined}
  oncancel={(event) => {
    event.preventDefault();
    onclose();
  }}
  onclick={(event) => {
    if (event.target === event.currentTarget) onclose();
  }}
>
  <div class="panel">
    <header class="dh">
      {#if back}
        <button type="button" class="btn icon" aria-label={t("action.back")} onclick={() => ui.close()}>
          <Icon name="left" />
        </button>
        <h2>{back}</h2>
      {:else}
        {#if onback}
          <button type="button" class="btn icon" aria-label={t("action.back")} onclick={onback}>
            <Icon name="left" />
          </button>
        {/if}
        <h2 {id}>{title}</h2>
        <button type="button" class="btn icon" aria-label={t("action.close")} onclick={onclose}>
          <Icon name="x" />
        </button>
      {/if}
    </header>
    <div class={["db", { flush }]}>{@render children()}</div>
    {#if footer}<footer class="df">{@render footer()}</footer>{/if}
  </div>
</dialog>
