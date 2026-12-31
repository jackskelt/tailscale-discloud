<script lang="ts">
  import { tick } from "svelte";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import { ms } from "../lib/motion";
  import { store } from "../lib/store.svelte";
  import { narrow } from "../lib/ui.svelte";
  import type { Health, Tunnel } from "../lib/types";
  import Icon, { type IconName } from "./Icon.svelte";
  import TunnelRow from "./TunnelRow.svelte";

  let { tunnels }: { tunnels: Tunnel[] } = $props();

  const GROUPS: { health: Health; label: string; icon: IconName }[] = [
    { health: "warn", label: "state.warn", icon: "alert" },
    { health: "checking", label: "state.checking", icon: "refresh" },
    { health: "ok", label: "state.ok", icon: "check" },
    { health: "off", label: "filter.off", icon: "off" },
  ];

  const groups = $derived(
    GROUPS.map((group) => ({ ...group, items: tunnels.filter((tunnel) => store.health(tunnel) === group.health) })).filter(
      (group) => group.items.length,
    ),
  );

  // One flat list, so a row that changes group is the same element and can travel there
  const items = $derived(
    groups.flatMap((group) => [
      { key: group.health as string, group, tunnel: undefined },
      ...group.items.map((tunnel) => ({ key: tunnel.id, group: undefined, tunnel })),
    ]),
  );

  let list: HTMLDivElement;

  // A row that changes group is moved, which drops keyboard focus
  $effect.pre(() => {
    void groups;
    const focused = document.activeElement;
    if (!focused?.id || !list?.contains(focused)) return;
    void tick().then(() => {
      // Not on touch layouts, where following the row would drag the page along
      if (document.activeElement === document.body) document.getElementById(focused.id)?.focus({ preventScroll: narrow.current });
    });
  });
</script>

<div class="list" bind:this={list}>
  {#each items as item (item.key)}
    <div
      class="item"
      animate:flip={{ duration: ms(200), easing: cubicOut }}
      in:fade={{ duration: ms(180) }}
      out:fade={{ duration: ms(120) }}
    >
      {#if item.group}
        <h2 class="gh {item.group.health}">
          <Icon name={item.group.icon} size={14} />{t(item.group.label)}<em>{item.group.items.length}</em>
        </h2>
      {:else}
        <TunnelRow tunnel={item.tunnel} />
      {/if}
    </div>
  {/each}
</div>
