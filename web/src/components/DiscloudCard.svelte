<script lang="ts">
  import { api, errorText } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { reachableApps } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";
  import RefreshDiscloud from "./RefreshDiscloud.svelte";
  import TokenForm from "./TokenForm.svelte";

  let failure = $state("");
  let busy = $state(false);
  let confirming = $state(false);

  const status = $derived(store.discloud);
  const apps = $derived(store.services.filter((service) => service.kind === "app"));
  const reachable = $derived(reachableApps(store.services, status?.panel_app_id));
  const named = $derived(reachable.filter((app) => app.hostname).length);

  async function change(run: () => Promise<unknown>) {
    busy = true;
    failure = "";
    try {
      await run();
      await store.loadDiscloud();
      return true;
    } catch (error) {
      failure = errorText(error);
      return false;
    } finally {
      busy = false;
    }
  }

  function removeToken() {
    if (!confirming) return void (confirming = true);
    confirming = false;
    void change(() => api("/discloud/token", "DELETE"));
  }
</script>

<section class="card pad sect">
  <div class="between">
    <h2>Discloud</h2>
    {#if status?.connected}<span class="tag ok"><Icon name="check" size={14} />{t("discloud.connected")}</span>{/if}
  </div>

  {#if failure || store.discloudError}
    <div class="note err" role="alert"><Icon name="alert" /><div class="g">{failure || store.discloudError}</div></div>
  {/if}

  {#if status?.connected}
    <RefreshDiscloud />
    <div class="meta">{t("discloud.account", { name: status.username ?? "?", plan: status.plan ?? "?" })}</div>
    <div class="field">
      <label for="panel-app">{t("discloud.panelApp")}</label>
      <select
        id="panel-app"
        class="input"
        disabled={busy}
        value={status.panel_app_id ?? ""}
        onchange={(event) => {
          const app_id = event.currentTarget.value || null;
          void change(() => api("/discloud/panel", "PUT", { app_id }));
        }}
      >
        <option value="">{t("discloud.choose")}</option>
        {#each apps as app (app.id)}<option value={app.id}>{app.name}</option>{/each}
      </select>
      <div class="meta">
        {status.panel_cluster ? t("cluster.name", { name: status.panel_cluster }) : t("discloud.panelHelp")}
      </div>
    </div>
    {#if reachable.length}
      <div class="between">
        <div class="g">
          <h3 id="vlan-names">{t("discloud.hostnames")}</h3>
          <div class="meta">{t("names.count", { named, nameless: reachable.length - named })}</div>
        </div>
        <button type="button" class="btn" aria-describedby="vlan-names" onclick={() => ui.open({ view: "names" })}>
          {t("action.manage")}
        </button>
      </div>
    {/if}
  {:else}
    <TokenForm />
  {/if}

  {#if status?.token_source === "saved"}
    <button type="button" class="btn danger start" disabled={busy} onclick={removeToken} onblur={() => (confirming = false)}>
      {t(confirming ? "discloud.confirmRemove" : "discloud.removeToken")}
    </button>
  {:else if status?.token_source === "env"}
    <div class="meta"><Icon name="lock" size={14} /> {t("discloud.fromEnv")}</div>
  {/if}
</section>
