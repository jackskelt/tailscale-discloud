<script lang="ts">
  import { api, errorText } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { addressList } from "../lib/prefs.svelte";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import ConsoleLink from "./ConsoleLink.svelte";
  import AddressRows from "./AddressRows.svelte";
  import DiscloudCard from "./DiscloudCard.svelte";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";
  import VersionInfo from "./VersionInfo.svelte";

  const addresses = $derived(addressList(store.node ?? store.config));

  const advertised = $derived(!!store.node?.exit_node.advertised);
  const variables = $derived(
    store.discloud?.panel_app_id
      ? `https://discloud.com/dashboard/app/${store.discloud.panel_app_id}/env`
      : "https://discloud.com/dashboard",
  );

  async function advertise(value: boolean) {
    try {
      await api("/node/exit-node", "PUT", { advertise: value });
    } catch (error) {
      ui.toast(errorText(error), "error");
    }
    await store.loadNode();
  }
</script>

<div class="head"><h1>{t("nav.settings")}</h1></div>
<div class="cols2">
  <div class="stack">
    <section class="card pad sect">
      <h2>{t("address.title")}</h2>
      {#if addresses.length}
        <AddressRows boxed />
      {:else}
        <p class="meta">{t("address.none")}</p>
      {/if}
    </section>
    {#if store.node?.health.length}
      <section class="card pad sect">
        <h2>{t("health.title")}</h2>
        {#each store.node.health as line}
          <div class="note warn"><Icon name="alert" /><div class="g">{line}</div></div>
        {/each}
      </section>
    {/if}
  </div>
  <div class="stack">
    <section class="card pad sect">
      <h2>{t("access.title")}</h2>
      <p class="meta">{t("access.text")}</p>
      {#if store.config?.access_restricted}
        <span class="tag ok"><Icon name="check" size={14} />{t("access.on")}</span>
      {:else if store.config}
        <div class="note warn"><Icon name="alert" /><div class="g">{t("access.off")}</div></div>
      {/if}
      <div class="meta"><Icon name="lock" size={14} /> <code>PANEL_ALLOWED_IDENTITIES</code></div>
      <a class="xl" href={variables} target="_blank" rel="noopener noreferrer">
        {t("access.variables")}<Icon name="ext" size={14} />
      </a>
    </section>
    <section class="card pad sect">
      <div class="between">
        <h2>Exit node</h2>
        {#if store.node}
          <Switch checked={advertised} label={t("exit.advertise")} onchange={() => advertise(!advertised)} />
        {/if}
      </div>
      <p class="meta">{t("exit.text")}</p>
      {#if !store.node}
        <p class="meta">{t("exit.unavailable")}</p>
      {:else if store.node.exit_node.advertised && !store.node.exit_node.approved}
        <div class="note warn">
          <Icon name="clock" />
          <div class="g">{t("exit.pending")}<br /><ConsoleLink text={t("exit.approve")} /></div>
        </div>
      {:else if store.node.exit_node.advertised}
        <span class="tag ok"><Icon name="check" size={14} />{t("exit.approved")}</span>
      {/if}
    </section>
    <DiscloudCard />
  </div>
</div>
<VersionInfo />
