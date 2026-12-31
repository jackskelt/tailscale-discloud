<script lang="ts">
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import { api, errorText } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { matches, reachableApps } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import type { Service } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  const PAGE = 50;
  const FILTERS = ["all", "without", "with"] as const;
  type Filter = (typeof FILTERS)[number];

  let query = $state("");
  let filter = $state<Filter>("all");
  let limit = $state(PAGE);
  const drafts = new SvelteMap<string, string>();
  const failures = new SvelteMap<string, string>();
  const saving = new SvelteSet<string>();
  /** Saved rows stay listed, even if the filter no longer takes them, so focus is not lost. */
  const kept = new SvelteSet<string>();

  const fits = (app: Service, wanted: Filter) => wanted === "all" || !!app.hostname === (wanted === "with");
  const apps = $derived(reachableApps(store.services, store.discloud?.panel_app_id));
  const found = $derived(apps.filter((app) => matches(query, app.name, app.hostname ?? "")));
  const shown = $derived(apps.filter((app) => kept.has(app.id) || (found.includes(app) && fits(app, filter))));

  const value = (app: Service) => drafts.get(app.id) ?? app.hostname ?? "";
  const changed = (app: Service) => value(app).trim() !== (app.hostname ?? "");

  function restart() {
    limit = PAGE;
    kept.clear();
  }

  async function save(event: SubmitEvent, app: Service) {
    event.preventDefault();
    const { id } = app;
    if (saving.has(id) || !changed(app)) return;
    const sent = value(app);
    saving.add(id);
    kept.add(id);
    failures.delete(id);
    try {
      await api(`/discloud/apps/${id}/hostname`, "PUT", { hostname: sent.trim() });
      await store.loadDiscloud();
      // Something typed while saving is still unsaved
      if (drafts.get(id) === sent) drafts.delete(id);
      ui.toast(t("toast.saved"));
    } catch (error) {
      failures.set(id, errorText(error));
    } finally {
      saving.delete(id);
    }
  }
</script>

<Modal title={t("discloud.hostnames")} kind="mid">
  <div class="vnames sect">
    <label class="input search">
      <Icon name="search" />
      <span class="sr">{t("discloud.findApp")}</span>
      <input type="search" placeholder={t("discloud.findApp")} bind:value={query} oninput={restart} />
    </label>
    <div class="pills" role="group" aria-label={t("discloud.hostnames")}>
      {#each FILTERS as option (option)}
        <button type="button" class="btn" aria-pressed={filter === option} onclick={() => ((filter = option), restart())}>
          {t(option === "all" ? "filter.all" : `names.${option}`)} {found.filter((app) => fits(app, option)).length}
        </button>
      {/each}
    </div>
    <p class="meta">{t("discloud.hostnamesHelp")}</p>

    {#if shown.length}
      <ul class="lst">
        {#each shown.slice(0, limit) as app (app.id)}
          {const failure = $derived(failures.get(app.id))}
          <li>
            <form onsubmit={(event) => save(event, app)}>
              <label id="app-{app.id}" for="host-{app.id}">{app.name}</label>
              <input
                id="host-{app.id}"
                class="input"
                maxlength="25"
                autocomplete="off"
                autocapitalize="off"
                spellcheck="false"
                aria-invalid={!!failure}
                aria-describedby={failure ? `error-${app.id}` : undefined}
                value={value(app)}
                oninput={(event) => {
                  drafts.set(app.id, event.currentTarget.value);
                  failures.delete(app.id);
                }}
              />
              <!-- aria-disabled keeps the focus on the button once the row is saved -->
              <button type="submit" class="btn" aria-disabled={saving.has(app.id) || !changed(app)} aria-describedby="app-{app.id}">
                {#if kept.has(app.id) && !changed(app) && !saving.has(app.id) && !failures.has(app.id)}<Icon name="tick" />{/if}
                {t("action.save")}
              </button>
              <a
                class="btn icon"
                href="https://discloud.com/dashboard/app/{app.id}/settings"
                target="_blank"
                rel="noopener noreferrer"
                aria-label={t("vlan.settings")}
                aria-describedby="app-{app.id}"
                title={t("vlan.settings")}
              >
                <Icon name="ext" />
              </a>
              {#if failure}
                <div class="errtxt" id="error-{app.id}" role="alert"><Icon name="alert" size={14} />{failure}</div>
              {/if}
            </form>
          </li>
        {/each}
      </ul>
      {#if shown.length > limit}
        <button type="button" class="btn more-row" onclick={() => (limit += PAGE)}>
          <Icon name="down" />{t("action.showMore", { n: Math.min(PAGE, shown.length - limit) })}
        </button>
      {/if}
    {:else if query.trim()}
      <div class="none">
        <b>{t("picker.noMatch", { query: query.trim() })}</b>
        <button type="button" class="btn" onclick={() => ((query = ""), restart())}>{t("picker.clear")}</button>
      </div>
    {:else}
      <p class="meta">{t("picker.nothing")}</p>
    {/if}
    {#if query.trim()}
      <p class="sr" role="status">{t("picker.results", { n: shown.length, total: apps.length })}</p>
    {/if}
  </div>
</Modal>
