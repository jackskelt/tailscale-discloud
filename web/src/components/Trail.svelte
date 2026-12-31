<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import type { IconKind } from "../lib/services";
  import type { Health, Tunnel } from "../lib/types";
  import Icon, { type IconName } from "./Icon.svelte";

  let { tunnel, health, icon }: { tunnel: Tunnel; health: Health; icon: IconKind } = $props();

  const cluster = $derived(store.discloud?.panel_cluster);
  const label = (state: Health) => (state === "ok" || state === "warn" ? `trail.${state}` : `state.${state}`);
  const MARKS: Record<Health, IconName> = { ok: "tick", warn: "alert", off: "off", checking: "refresh" };
</script>

{#snippet node(mark: IconName, name: string, detail = "")}
  <li class="tn">
    <Icon name={mark} size={20} />
    <div><b>{name}</b>{#if detail}<code>{detail}</code>{/if}</div>
  </li>
{/snippet}

{#snippet segment(state: Health, zone: string)}
  <li class="sg {state}">
    <span class="dot">{#if state === "ok" && health === "ok" && store.online}<span class="flow v"></span>{/if}<i><Icon name={MARKS[state]} size={14} /></i></span>
    <div><b>{t(label(state))}</b> {zone}</div>
  </li>
{/snippet}

<ol class="trail" aria-label={t("path.label")}>
  {@render node("laptop", t("path.computer"))}
  {@render segment("ok", t("path.tailnet"))}
  {@render node("box", t("path.panel"), `:${tunnel.local_port}`)}
  {@render segment(health, cluster ? `VLAN ${cluster}` : "VLAN")}
  {@render node(icon, tunnel.name, `${tunnel.target_host}:${tunnel.target_port}`)}
</ol>
