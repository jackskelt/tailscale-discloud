<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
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

  let list: HTMLDivElement;

  // A row that changes group is moved or rebuilt, which drops keyboard focus
  $effect.pre(() => {
    void groups;
    const focused = document.activeElement;
    if (!focused?.id || !list?.contains(focused)) return;
    void tick().then(() => {
      if (document.activeElement === document.body) document.getElementById(focused.id)?.focus();
    });
  });
</script>

<div class="list" bind:this={list}>
  {#each groups as group (group.health)}
    <section aria-label={t(group.label)}>
      <h2 class="gh {group.health}">
        <Icon name={group.icon} size={14} />{t(group.label)}<em>{group.items.length}</em>
      </h2>
      <div class="rows">
        {#each group.items as tunnel (tunnel.id)}
          <TunnelRow {tunnel} />
        {/each}
      </div>
    </section>
  {/each}
</div>
