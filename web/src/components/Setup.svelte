<script lang="ts">
  import { tick, untrack } from "svelte";
  import { api, ApiError, errorText } from "../lib/api";
  import { copy } from "../lib/clipboard";
  import { t } from "../lib/i18n.svelte";
  import { prefs } from "../lib/prefs.svelte";
  import { kindLabel, serviceFor, serviceIcon } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { engineId, templateName } from "../lib/templates";
  import type { TestResult } from "../lib/types";
  import { ui } from "../lib/ui.svelte";
  import EngineIcon from "./EngineIcon.svelte";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import TypePicker from "./TypePicker.svelte";

  let { id, serviceId, templateId }: { id?: string; serviceId?: string; templateId?: string } = $props();

  const VLAN_NAME = /^[A-Za-z0-9_-]{1,25}$/;

  // The form edits a snapshot, so a poll cannot overwrite what is being typed
  const tunnel = untrack(() => store.tunnels.find((other) => other.id === id));
  const service = untrack(() =>
    tunnel ? serviceFor(store.services, tunnel.target_host) : store.services.find((other) => other.id === serviceId),
  );
  const template = untrack(() => store.templates.find((other) => other.id === templateId));
  const app = service?.kind === "app";
  const nameless = !tunnel && app && !service?.hostname;

  let name = $state(tunnel?.name ?? service?.name ?? "");
  let host = $state(tunnel?.target_host ?? service?.hostname ?? "");
  let targetPort = $state<number | null>(tunnel?.target_port ?? service?.port ?? (template?.default_port || null));
  let type = $state(
    tunnel
      ? (tunnel.service ?? (service?.engine ? engineId(service.engine) : ""))
      : (template?.id ?? (service?.engine ? engineId(service.engine) : app && service?.hostname ? "web" : "")),
  );
  let chosenPort = $state<number | null>(tunnel?.local_port ?? null);
  let touched = $state(!!tunnel);
  let picking = $state(!tunnel && !template && (app || !service));
  // Set when the VLAN name is left, so the guidance does not vanish under the typing
  let named = $state(!nameless);

  let errors = $state<Record<string, string>>({});
  let failure = $state("");
  let saving = $state(false);
  let testing = $state(false);
  let tested = $state<(TestResult & { target: string }) | null>(null);
  let form: HTMLFormElement;

  const localPort = $derived(touched ? chosenPort : targetPort && store.freePort(targetPort, id));
  const validPort = (port: number | null) => port !== null && Number.isInteger(port) && port >= 1 && port <= 65535;
  const ownerOf = (port: number | null) => store.tunnels.find((other) => other.id !== id && other.local_port === port);
  const owner = $derived(ownerOf(localPort));
  const target = $derived(`${host.trim()}:${targetPort}`);
  const result = $derived(tested?.target === target ? tested : null);
  const canTest = $derived(!!host.trim() && validPort(targetPort));
  const leg = $derived(testing ? "run" : result ? (result.success ? "ok" : "warn") : "");
  const address = $derived(prefs.preferred(store.node ?? store.config)?.host);
  const cluster = $derived(store.discloud?.panel_cluster);
  const chosen = $derived(store.templates.find((other) => other.id === type));
  const icon = $derived(chosen?.icon ?? (service ? serviceIcon(service) : "tcp"));
  const GRID_OWN = 6;
  const own = $derived(
    store.custom.length > GRID_OWN ? [...store.custom].sort((a, b) => a.name.localeCompare(b.name)) : [],
  );
  const options = $derived(
    (own.length ? store.builtins : store.templates).map((other) => ({ id: other.id, icon: other.icon, label: templateName(other) })),
  );
  const settings = $derived(app ? `https://discloud.com/dashboard/app/${service!.id}/settings` : "");

  const facts = $derived.by(() => {
    const kind = chosen ? templateName(chosen) : service ? kindLabel(service, store.templates) : "";
    if (tunnel) return [kind];
    if (template) return [t("setup.fromTemplate", { name: kind })];
    return [kind, cluster ? t("cluster.name", { name: cluster }) : ""];
  });

  const portHint = $derived.by(() => {
    if (tunnel || owner) return "";
    if (!targetPort) return t("setup.portLater");
    const taken = ownerOf(targetPort);
    if (!taken || !localPort || localPort === targetPort) return "";
    return t("setup.portSuggested", { port: targetPort, name: taken.name, free: localPort });
  });

  function pickType(picked: string) {
    // An app's port is its own choice; elsewhere the engine's usual one is a fair start
    if (app) return;
    const usual = store.templates.map((other) => other.default_port);
    if (targetPort && !usual.includes(targetPort)) return;
    targetPort = store.templates.find((other) => other.id === picked)?.default_port || targetPort;
  }

  function useFree() {
    failure = "";
    chosenPort = store.freePort(localPort!, id);
    touched = true;
  }

  async function test() {
    const wanted = target;
    testing = true;
    try {
      const response = await api<TestResult>("/test", "POST", { target_host: host.trim(), target_port: targetPort });
      tested = { ...response, target: wanted };
    } catch (error) {
      failure = errorText(error);
    } finally {
      testing = false;
    }
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;
    failure = "";
    const target_host = host.trim();
    errors = {
      ...(!name.trim() && { name: t("api.error.name_empty") }),
      ...(!target_host
        ? { host: t(nameless ? "validation.vlanNameRequired" : "api.error.target_host_empty") }
        : nameless && !VLAN_NAME.test(target_host) && { host: t("api.error.discloud_hostname_invalid", { max: 25 }) }),
      ...(!validPort(targetPort) && { targetPort: t("api.error.target_port_range") }),
      ...(!validPort(localPort) && { localPort: t("api.error.local_port_range") }),
    };
    if (Object.keys(errors).length || owner) {
      await tick();
      form.querySelector<HTMLInputElement>("[aria-invalid=true]")?.focus();
      return;
    }
    const input = {
      name: name.trim(),
      target_host,
      target_port: targetPort!,
      local_port: localPort!,
      // Left out on edits, so a switch flipped since the form opened is not undone
      ...(!id && { enabled: true }),
      service: type,
    };
    saving = true;
    try {
      const saved = await store.save(input, id, !!id);
      if (nameless) {
        // The tunnel exists by now, so a failure here must not read as a failed creation
        await api(`/discloud/apps/${service!.id}/hostname`, "PUT", { hostname: target_host }).then(
          () => void store.loadDiscloud(),
          (error) => ui.toast(errorText(error), "error"),
        );
      }
      if (id) {
        ui.toast(t("toast.tunnel.updated", { name: saved.name }));
        ui.close();
      } else {
        ui.open({ view: "done", id: saved.id });
      }
    } catch (error) {
      failure = t(id ? "toast.tunnel.updateFail" : "toast.tunnel.createFail", { error: errorText(error) });
      if (error instanceof ApiError && /port_(assigned|in_use)/.test(error.message)) {
        errors = { localPort: errorText(error) };
      }
    } finally {
      saving = false;
    }
  }
</script>

{#snippet types()}
  <div class="sect">
    <TypePicker legend={t("setup.type")} {options} more={own.map((other) => ({ id: other.id, label: other.name }))} moreLabel={t("template.yours")} bind:value={type} onpick={pickType} />
    <p class="meta">{t("setup.typeHelp")}</p>
  </div>
{/snippet}

<Modal title={t(id ? "setup.editTitle" : "setup.title")} kind="mid" onback={id ? undefined : () => ui.open({ view: "new" })}>
  <form id="setup-form" class="fields" novalidate bind:this={form} onsubmit={submit} oninput={() => (failure = "")}>
    {#if service || template || tunnel}
      <div class="who2">
        <span class="chip"><EngineIcon name={icon} /></span>
        <div class="g"><b>{tunnel?.name ?? service?.name ?? templateName(template!)}</b><span class="facts">
            {#each facts as fact}{#if fact}<span>{fact}</span>{/if}{/each}
          </span></div>
        {#if !picking}
          <button type="button" class="btn" onclick={() => (tunnel ? (picking = true) : ui.open({ view: "new" }))}>{t("setup.change")}</button>
        {/if}
      </div>
    {/if}
    <Field label={t("field.name")} placeholder={t("setup.namePlaceholder")} error={errors.name} bind:value={name} />
    {#if picking && !nameless}{@render types()}{/if}

    <div class="route">
      <span class="rail seg {leg}"><span class="nd"><EngineIcon name={icon} size={16} /></span></span>
      <div class="stop">
        <h3>{t("setup.onService")}</h3>
        {#if !named}
          <div class="vl" role="note">
            <h4><Icon name="alert" />{t("vlan.missing")}</h4>
            <p>{t("vlan.why")}</p>
          </div>
          <div class="how">
            <a class="btn start" href={settings} target="_blank" rel="noopener noreferrer">{t("vlan.settings")}<Icon name="ext" size={14} /></a>
            <ol>
              <li>{t("vlan.step.enable")}</li>
              <li>{t("vlan.step.hostname")}</li>
              <li>{t("vlan.step.type")}</li>
            </ol>
          </div>
        {/if}
        <div class="pair">
          <Field
            label={t(nameless ? "vlan.name" : "setup.host")}
            class="input mono"
            placeholder={nameless ? "site-aurora" : "10.0.0.5"}
            help={nameless ? t("vlan.rule") : ""}
            error={errors.host}
            maxlength={nameless ? 25 : undefined}
            list="hostnames"
            spellcheck="false"
            autocapitalize="off"
            title={host}
            bind:value={host}
            onchange={() => (named = !nameless || !!host.trim())}
          />
          <Field
            label={t("setup.appPort")}
            class="input mono"
            type="number"
            min="1"
            max="65535"
            placeholder={String(chosen?.default_port || 3000)}
            error={errors.targetPort}
            bind:value={targetPort}
          />
        </div>
        <datalist id="hostnames">
          {#each store.services as other (other.id)}
            {#if other.hostname}<option value={other.hostname}>{other.name}</option>{/if}
          {/each}
        </datalist>
        {#if nameless}
          {#if named}
            <p class="meta">{t("vlan.saved")}</p>
            <a class="btn start" href={settings} target="_blank" rel="noopener noreferrer">{t("vlan.settings")}<Icon name="ext" size={14} /></a>
          {:else}
            <p class="meta">
              {t("vlan.config")} <code>VLAN=true</code> <code>HOSTNAME=app-name</code>
              <a href="https://docs.discloud.com/platform-features/vlan" target="_blank" rel="noopener noreferrer">{t("other.vlan")}</a>
            </p>
          {/if}
        {/if}
      </div>
      <span class="seg {leg}"></span>
      <div class="leg">
        {#if result}
          <span class={["r", result.success ? "ok" : "warn"]} role="status">
            <Icon name={result.success ? "check" : "alert"} size={14} />
            {result.success ? t("setup.answered", { ms: result.duration_ms }) : t("state.warn")}
          </span>
        {/if}
        <span class="meta">{cluster ? `VLAN ${cluster}` : "VLAN"}</span>
        <span class="sp"></span>
        {#if testing}<span class="meta" role="status">{t("setup.upTo")}</span>{/if}
        <button type="button" class="btn" disabled={testing || !canTest} onclick={test}>
          <Icon name="refresh" spin={testing} />
          {t(testing ? "state.checking" : result ? "setup.testAgain" : "action.test")}
        </button>
        {#if result && !result.success}
          <!-- The panel only creates a tunnel to a silent port if the host itself answers -->
          {const refused = $derived(result.log.endsWith("connection refused"))}
          <div class="note warn" role="alert"><div class="g">{t(refused ? "setup.portClosed" : "setup.unreachable")}<br /><code>{result.log}</code></div></div>
        {/if}
      </div>
      <span class="rail seg net"><span class="nd pa"><Icon name="box" /></span></span>
      <div class="stop"><h3>{t("path.panel")}</h3></div>
      <span class="seg net"></span>
      <div class="leg short"><span class="meta">{t("path.tailnet")}</span></div>
      <span class="rail"><span class="nd"><Icon name="laptop" /></span></span>
      <div class="stop">
        <h3>{t("setup.onComputer")}</h3>
        <div class="pn2">
          <Field
            label={t("setup.localPort")}
            class="input mono"
            type="number"
            min="1"
            max="65535"
            error={owner ? t("setup.portTaken", { port: localPort, name: owner.name }) : errors.localPort}
            bind:value={() => localPort, (port) => ((chosenPort = port), (touched = true), (errors.localPort = ""))}
          />
          <div class="field">
            <span class="label">{t("field.address")}</span>
            <div class="final">
              <code>{address ?? "tailscale"}<b>:{localPort ?? "…"}</b></code>
              <button type="button" class="btn icon" aria-label={t("action.copyWhat", { what: address && localPort ? `${address}:${localPort}` : t("field.address") })} disabled={!address || !localPort} onclick={() => copy(`${address}:${localPort}`)}>
                <Icon name="copy" />
              </button>
            </div>
          </div>
        </div>
        {#if owner}
          <button type="button" class="link start" onclick={useFree}>{t("setup.use", { port: store.freePort(localPort!, id) })}</button>
        {:else if tunnel && localPort && localPort !== tunnel.local_port}
          <p class="meta warn-text"><Icon name="alert" size={13} />{t("setup.addressChanges", { old: tunnel.local_port, port: localPort })}</p>
        {:else if portHint && !errors.localPort}
          <p class="meta">{portHint}</p>
        {/if}
      </div>
    </div>

    {#if picking && nameless}{@render types()}{/if}
    {#if failure}<div class="note err" role="alert" {@attach (note) => note.scrollIntoView({ block: "nearest" })}><Icon name="alert" /><div class="g">{failure}</div></div>{/if}
  </form>
  {#snippet footer()}
    <button type="button" class="btn" onclick={() => ui.close()}>{t("action.cancel")}</button>
    <button type="submit" form="setup-form" class="btn pri" aria-busy={saving}>
      {#if saving}<Icon name="refresh" spin />{/if}{t(id ? (saving ? "setup.saving" : "action.saveChanges") : saving ? "setup.creating" : "action.createTunnel")}
    </button>
  {/snippet}
</Modal>
