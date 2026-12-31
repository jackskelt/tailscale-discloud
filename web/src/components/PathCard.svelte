<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { narrow, ui } from "../lib/ui.svelte";
  import Help from "./Help.svelte";
  import Icon from "./Icon.svelte";

  const on = $derived(store.tunnels.filter((tunnel) => tunnel.enabled));
  const silent = $derived(on.filter((tunnel) => store.health(tunnel) === "warn"));
  const working = $derived(store.online && on.some((tunnel) => store.health(tunnel) === "ok"));
  const cluster = $derived(store.discloud?.panel_cluster);
  const panel = $derived(store.services.find((service) => service.id === store.discloud?.panel_app_id)?.name);
  const elsewhere = $derived.by(() => {
    const counts = new Map<string, number>();
    for (const service of store.services) {
      if (service.same_cluster !== false) continue;
      const name = service.cluster!;
      counts.set(name, (counts.get(name) ?? 0) + 1);
    }
    return [...counts];
  });
</script>

<section class={["card", "path", { ext: elsewhere.length }]} aria-label={t("path.label")}>
  <div class="br net"><span>{t("path.tailnet")}{#if !narrow.current}<Help about={t("path.tailnet")} text={t("path.tailnetHelp")} />{/if}</span></div>
  <div class="pn me">
    <Icon name="laptop" size={20} />
    <div><b>{t(narrow.current ? "path.you" : "path.computer")}</b></div>
  </div>
  <div class="pw a">{#if working}<i class="flow"></i>{/if}<span>Tailscale</span></div>
  <div class="pn pa">
    <Icon name="box" size={20} />
    <div><b>{t(narrow.current ? "path.panelShort" : "path.panel")}</b><small>{panel ?? "Tunnel Manager"}</small></div>
  </div>
  <div class={["pw", "b", { warn: silent.length }]}>
    {#if working && !silent.length}<i class="flow"></i>{/if}
    {#if silent.length}
      <span><button type="button" class="link" onclick={() => ui.open({ view: "detail", id: silent[0].id })}>{t("path.silent", { n: silent.length })}</button></span>
    {/if}
  </div>
  <div class="pn ap">
    <Icon name="db" size={20} />
    <div>
      <b>{t(narrow.current ? "path.targetsShort" : "path.targets")}</b>
      {#if !narrow.current}
        {#if !on.length}<small>{t("path.none")}</small>{/if}
      {:else if silent.length}
        <small class="fail">{t("path.silent", { n: silent.length })}</small>
      {/if}
    </div>
  </div>
  {#if elsewhere.length}
    <div class="other">
      {#each elsewhere as [name, count] (name)}
        <div>
          <b>{t("cluster.name", { name })}</b>{t("path.unlinked", { n: count })}
          {#if !narrow.current}
            <button type="button" class="q" aria-label={t("faq.cluster.title")} aria-haspopup="dialog" onclick={() => ui.help()}><Icon name="help" size={14} /></button>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
  <div class="br vlan">
    <span>
      {cluster ? t("path.vlanCluster", { name: cluster }) : "Discloud VLAN"}
      {#if !narrow.current}<Help about="VLAN" text={t("path.vlanHelp")} />{/if}
    </span>
  </div>
</section>
