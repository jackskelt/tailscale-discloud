<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { addressList } from "../lib/prefs.svelte";
  import { describe } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { narrow, ui, type Panel } from "../lib/ui.svelte";
  import type { Tunnel } from "../lib/types";
  import AddressRows from "./AddressRows.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  let { tunnel, open: shown = $bindable(false) }: { tunnel: Tunnel; open?: boolean } = $props();

  const id = $derived(tunnel.id);
  const addresses = $derived(addressList(store.node ?? store.config));
  const open = (panel: Panel) => ui.open(panel);
  const entries: { icon: IconName; key: string; run: () => void; danger?: boolean }[] = $derived([
    { icon: "info", key: "menu.details", run: () => open({ view: "detail", id }) },
    ...(tunnel.enabled
      ? [{ icon: "refresh" as const, key: "menu.testNow", run: () => void store.test(tunnel, true) }]
      : []),
    { icon: "edit", key: "action.edit", run: () => open({ view: "setup", id }) },
    { icon: "bug", key: "report.title", run: () => open({ view: "report" }) },
    { icon: "trash", key: "action.delete", run: () => open({ view: "delete", id }), danger: true },
  ]);
</script>

<Popover
  bind:open={shown}
  id="more-{tunnel.id}"
  label={t(narrow.current ? "menu.labelAddresses" : "menu.label", { name: tunnel.name })}
  title={tunnel.name}
  triggerClass={narrow.current ? "btn more" : "btn icon"}
  width={220}
>
  {#snippet trigger()}<Icon name="more" />{/snippet}
  {#snippet children(close)}
    {#if narrow.current}
      <div class="meta sub">{describe(tunnel, store.services, store.templates).label} <code>{tunnel.target_host}:{tunnel.target_port}</code></div>
      {#if addresses.length}
        <div class="pt">{t("menu.copyAddress")}</div>
        <AddressRows port={tunnel.local_port} ondone={close} />
      {/if}
      <div class="pt">{t("menu.tunnel")}</div>
    {/if}
    {#each entries as entry (entry.key)}
      <button
        type="button"
        class={["mi", { danger: entry.danger }]}
        onclick={() => {
          close();
          entry.run();
        }}
      >
        <Icon name={entry.icon} /><span class="g">{t(entry.key)}</span>
      </button>
    {/each}
  {/snippet}
</Popover>
