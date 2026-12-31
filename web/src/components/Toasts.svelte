<script lang="ts">
  import { tick } from "svelte";
  import { clamp } from "../lib/clamp";
  import { t } from "../lib/i18n.svelte";
  import { narrow, ui } from "../lib/ui.svelte";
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

  // The page reserves room for toasts that ask for attention, and stays at its end if it was there. Passing confirmations only float over it
  function reserve(element: HTMLElement) {
    const root = document.documentElement;
    const observer = new ResizeObserver(async () => {
      const atEnd = scrollY > 0 && innerHeight + scrollY >= root.scrollHeight - 8;
      const lasting = ui.toasts.some((toast) => toast.undo || toast.kind !== "success");
      const space = lasting && element.offsetHeight ? innerHeight - element.getBoundingClientRect().top + 8 : 0;
      root.style.setProperty("--dock", `${space}px`);
      await tick();
      if (atEnd) scrollTo(0, root.scrollHeight);
    });
    observer.observe(element);
    return () => observer.disconnect();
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
      <div class="toast {toast.kind}">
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
  {#if narrow.current && ui.toasts.length && !ui.panel && ui.route === "tunnels"}
    <button type="button" class="btn pri plus" aria-label={t("action.newTunnel")} onclick={() => ui.create()}>
      <Icon name="plus" size={22} />
    </button>
  {/if}
</div>
