<script lang="ts">
  import { tick, untrack } from "svelte";
  import { errorText } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { addressList } from "../lib/prefs.svelte";
  import { store } from "../lib/store.svelte";
  import { suggestionUrl } from "../lib/suggestion";
  import { ui } from "../lib/ui.svelte";
  import { ICONS } from "./EngineIcon.svelte";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import TypePicker from "./TypePicker.svelte";

  // Product names read the same in every language
  const NAMES: Record<string, string> = {
    postgresql: "PostgreSQL",
    mysql: "MySQL",
    mariadb: "MariaDB",
    redis: "Redis",
    valkey: "Valkey",
    mongodb: "MongoDB",
    clickhouse: "ClickHouse",
    web: "Web",
    tcp: "TCP",
    app: "App",
  };

  let { id }: { id?: string } = $props();

  const current = untrack(() => store.custom.find((template) => template.id === id));
  let name = $state(current?.name ?? "");
  let port = $state<number | null>(current?.default_port ?? null);
  let icon = $state(current?.icon ?? "db");
  let command = $state(current?.command ?? "");
  let url = $state(current?.url ?? "");

  let confirming = $state(false);
  let errors = $state<Record<string, string>>({});
  let failure = $state("");
  let busy = $state(false);
  let form: HTMLFormElement;

  const input = $derived({ name: name.trim(), default_port: port ?? 0, icon, command: command.trim(), url: url.trim() });
  const options = $derived(ICONS.map((key) => ({ id: key, icon: key, label: NAMES[key] ?? t("template.iconDatabase") })));
  const complete = $derived(!!input.name && input.default_port >= 1 && input.default_port <= 65535);
  // Everything the panel knows a machine by, so none of it leaves in a suggested name
  const known = $derived([
    ...addressList(store.node ?? store.config).map((address) => address.host.replace(/^\[|\]$/g, "")),
    ...store.tunnels.map((tunnel) => tunnel.target_host),
    ...store.services.flatMap((service) => service.hostname ?? []),
  ]);

  const back = () => {
    ui.picker.tab = "template";
    ui.open({ view: "new" });
  };

  async function change(run: () => Promise<void>) {
    busy = true;
    failure = "";
    try {
      await run();
      back();
    } catch (error) {
      failure = errorText(error);
    } finally {
      busy = false;
    }
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    errors = {
      ...(!input.name && { name: t("api.error.name_empty") }),
      ...(!(input.default_port >= 1 && input.default_port <= 65535) && { port: t("api.error.template_port_range") }),
    };
    if (Object.keys(errors).length) {
      await tick();
      form.querySelector<HTMLInputElement>("[aria-invalid=true]")?.focus();
      return;
    }
    void change(() => store.saveTemplate(input, id));
  }
</script>

<Modal title={t(id ? "template.edit" : "template.new")} kind="mid" onback={back}>
  <form id="template-form" class="fields" novalidate bind:this={form} onsubmit={submit} oninput={() => (failure = "")}>
    <div class="pair">
      <Field label={t("field.name")} maxlength={40} error={errors.name} bind:value={name} />
      <Field label={t("template.port")} class="input mono" type="number" min="1" max="65535" error={errors.port} bind:value={port} />
    </div>
    <TypePicker legend={t("template.iconLabel")} {options} bind:value={icon} />
    <Field label={t("template.command")} class="input mono" maxlength={500} placeholder={"psql -h {host} -p {port} -U {user}"} spellcheck="false" autocapitalize="off" bind:value={command} />
    <Field label={t("template.url")} class="input mono" maxlength={500} placeholder={"postgresql://{user}@{host}:{port}"} spellcheck="false" autocapitalize="off" bind:value={url} />
    <p class="meta">{t("template.placeholders", { list: "{host} {port} {user} {database}" })}</p>
    <div class="sect box-line">
      {#if complete}
        <a class="btn start" href={suggestionUrl(input, known)} target="_blank" rel="noopener noreferrer">{t("template.suggest")}<Icon name="ext" size={14} /></a>
      {:else}
        <button type="button" class="btn start" disabled>{t("template.suggest")}<Icon name="ext" size={14} /></button>
      {/if}
      <p class="meta">{t("template.suggestHelp")}</p>
    </div>
    {#if failure}<div class="note err" role="alert"><Icon name="alert" /><div class="g">{failure}</div></div>{/if}
  </form>
  {#snippet footer()}
    {#if id}
      <button type="button" class="btn danger" disabled={busy} onclick={() => (confirming ? change(() => store.removeTemplate(id)) : (confirming = true))}>
        <Icon name="trash" />{t(confirming ? "template.confirmDelete" : "action.delete")}
      </button>
      <span class="sp"></span>
    {/if}
    <button type="button" class="btn" onclick={back}>{t("action.cancel")}</button>
    <button type="submit" form="template-form" class="btn pri" aria-busy={busy}>{t("action.save")}</button>
  {/snippet}
</Modal>
