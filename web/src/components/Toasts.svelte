<script lang="ts">
  import { tick, untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, fly } from "svelte/transition";
  import { clamp } from "../lib/clamp";
  import { t } from "../lib/i18n.svelte";
  import { ms } from "../lib/motion";
  import { narrow, ui, type Toast } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";

  // Re-entering the top layer keeps toasts above an open dialog
  function raise(element: HTMLElement) {
    const home = element.parentElement!;
    $effect(() => {
      const host = ui.dialog ?? home;
      if (element.parentElement !== host) host.append(element);
      if (ui.toasts.length) {
        element.hidePopover();
        element.showPopover();
      }
    });
  }

  // A confirmation with nothing to act on. Under an open sheet or dialog on phones it is only announced
  const passing = (toast: Toast) => toast.kind === "success" && !toast.undo;

  // The page reserves room for toasts that ask for attention, without ever scrolling. Passing confirmations only float over it.
  // Their height is published for the sheets, which stop above them and never move for a passing one
  function reserve(element: HTMLElement) {
    const root = document.documentElement;
    let space = 0;
    function fit() {
      const lasting = ui.toasts.some((toast) => !passing(toast));
      const height = element.offsetHeight;
      root.style.setProperty("--toasts", `${lasting ? height : 0}px`);
      // On phones they sit on the bar, except under an open sheet, which must not change what the page reserves
      const bar = document.querySelector<HTMLElement>(".bar")?.offsetHeight;
      const reach = bar ? height + bar : innerHeight - element.getBoundingClientRect().top;
      const needed = lasting && height ? reach + 8 : 0;
      // Room the page is scrolled into stays until it is scrolled out of, or the content would drop
      const below = Math.max(0, root.scrollHeight - innerHeight - scrollY);
      space = Math.max(needed, space - below);
      root.style.setProperty("--dock", `${space}px`);
    }
    const observer = new ResizeObserver(fit);
    observer.observe(element);
    addEventListener("scroll", fit, { passive: true });
    $effect(() => {
      void ui.toasts;
      void tick().then(() => untrack(fit));
    });
    return () => {
      observer.disconnect();
      removeEventListener("scroll", fit);
    };
  }

  // Not on phones, where the bar and the button below change at once, nor when the same message takes its place
  function leave(element: Element, { text, about }: Toast) {
    const instant = narrow.current || ui.toasts.some((toast) => toast.text === text || (about && toast.about === about));
    return fade(element, { duration: instant ? 0 : ms(120) });
  }

  const hold = (held: boolean) => () => (ui.held = held);
</script>

<div
  class="toasts"
  popover="manual"
  role="group"
  onpointerenter={hold(true)}
  onpointerleave={hold(false)}
  onfocusin={hold(true)}
  onfocusout={hold(false)}
  {@attach raise}
  {@attach reserve}
>
  <div class="stackt" role="status">
    {#each ui.toasts as toast (toast.id)}
      <div class={["toast", toast.kind, { passing: passing(toast) }]} in:fly={{ y: 8, duration: ms(160), easing: cubicOut }} out:leave={toast}>
        <Icon name={toast.kind === "success" ? "tick" : "alert"} />
        <!-- Problems are shown whole; confirmations may cut a long name -->
        {#if toast.kind === "success"}
          <span class="text short" {@attach clamp(toast.text)}></span>
        {:else}
          <span class="text">{toast.text}</span>
        {/if}
        {#if toast.undo}
          <button
            type="button"
            class="btn undo"
            onclick={() => {
              ui.dismiss(toast.id);
              toast.undo!();
            }}
          >
            {t("action.undo")}
          </button>
        {:else}
          <button type="button" class="btn icon" aria-label={t("action.close")} onclick={() => ui.dismiss(toast.id)}>
            <Icon name="x" size={14} />
          </button>
        {/if}
      </div>
    {/each}
  </div>
  {#if narrow.current && ui.toasts.length && ui.route === "tunnels"}
    <button type="button" class="btn pri plus" aria-label={t("action.newTunnel")} onclick={() => ui.create()}>
      <Icon name="plus" size={22} />
    </button>
  {/if}
</div>
