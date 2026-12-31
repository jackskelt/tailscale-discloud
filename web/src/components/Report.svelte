<script lang="ts">
  import { api } from "../lib/api";
  import { buildLines } from "../lib/build";
  import { copy } from "../lib/clipboard";
  import { draft } from "../lib/draft.svelte";
  import { i18n, t } from "../lib/i18n.svelte";
  import { buildIssue } from "../lib/issue";
  import { store } from "../lib/store.svelte";
  import type { Report } from "../lib/types";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import Redacted from "./Redacted.svelte";

  let { page = false, onclose }: { page?: boolean; onclose?: () => void } = $props();

  let report = $state<Report | null>(null);
  let collecting = $state(true);
  let missing = $state(false);
  let area: HTMLTextAreaElement;

  async function collect() {
    collecting = true;
    report = await api<Report>("/report").catch(() => null);
    collecting = false;
  }
  void collect();

  function environment(data: Report): string {
    const count = (state: string) => store.tunnels.filter((tunnel) => store.health(tunnel) === state).length;
    const exit = data.exit_node;
    return [
      `Version: ${data.version}`,
      ...buildLines(data.build),
      `Tailscale: ${data.backend_state ?? "not answering"}`,
      `Key expiry: ${data.key_expiry ?? "none"}`,
      `Exit node: ${exit ? (exit.advertised ? (exit.approved ? "approved" : "awaiting approval") : "off") : "unknown"}`,
      `Tunnels: ${data.tunnels.total} (${data.tunnels.enabled} enabled, ${count("warn")} not answering)`,
      `Language: ${i18n.code}`,
      `Browser: ${navigator.userAgent}`,
      ...data.health.map((line) => `Health: ${line}`),
    ].join("\n");
  }

  const issue = $derived(
    buildIssue({
      title: draft.title.trim(),
      description: draft.description.trim(),
      environment: draft.withEnvironment && report ? environment(report) : "",
      logs: draft.withLogs && report ? report.logs : { tailscaled: [], app: [] },
    }),
  );

  function send() {
    missing = !draft.description.trim();
    if (missing) {
      area.focus();
      return;
    }
    if (issue.paste) void copy(issue.paste.text, t(issue.paste.kind === "logs" ? "report.copiedLogs" : "report.copiedRest"));
    window.open(issue.url, "_blank", "noopener,noreferrer");
  }
</script>

{#snippet form()}
  <div class="report">
    <div class="fields">
      <Field label={t("report.subject")} bind:value={draft.title} maxlength={120} />
      <div class="field">
        <label for="report-description">{t("report.what")}</label>
        <textarea
          id="report-description"
          class="input"
          rows="5"
          maxlength={20000}
          placeholder={t("report.example")}
          aria-invalid={missing && !draft.description.trim()}
          aria-describedby={missing && !draft.description.trim() ? "report-missing" : undefined}
          bind:this={area}
          bind:value={draft.description}
        ></textarea>
        {#if missing && !draft.description.trim()}
          <div class="errtxt" id="report-missing" role="alert"><Icon name="alert" size={14} />{t("report.missing")}</div>
        {/if}
      </div>
      <div>
        <label class="chk"><input type="checkbox" bind:checked={draft.withEnvironment} />{t("report.withEnvironment")}</label>
        <label class="chk"><input type="checkbox" bind:checked={draft.withLogs} />{t("report.withLogs")}</label>
      </div>
      <div class="note warn"><Icon name="alert" /><div class="g">{t("report.public")}</div></div>
    </div>
    <div class="sect">
      <h3>{t("report.preview")}</h3>
      <div class="small muted">{t("report.redacted")}</div>
      {#if collecting}
        <div class="note" role="status"><Icon name="refresh" spin /><div class="g">{t("report.collecting")}</div></div>
      {:else if !report}
        <div class="note warn" role="alert">
          <Icon name="alert" />
          <div class="g">{t("report.failed")}</div>
          <button type="button" class="btn" onclick={collect}>{t("action.retry")}</button>
        </div>
      {/if}
      {#if issue.paste}
        <div class="note" role="status">
          <Icon name="copy" />
          <div class="g">{t(issue.paste.kind === "logs" ? "report.logsToPaste" : "report.tooLong")}</div>
        </div>
      {/if}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <pre tabindex="0" aria-label={t("report.preview")}><Redacted text={issue.body} /></pre>
    </div>
  </div>
{/snippet}

{#snippet actions()}
  <span class="small muted">{t("report.nothingSent")}</span>
  <span class="sp"></span>
  <button type="button" class="btn" disabled={collecting} onclick={() => copy(issue.body)}>
    <Icon name="copy" />{t("action.copy")}
  </button>
  <button type="button" class="btn pri" disabled={collecting} onclick={send}>
    <Icon name="ext" />{t("report.open")}
  </button>
{/snippet}

{#if page}
  <div class="head" {@attach () => scrollTo(0, 0)}><h1>{t("report.title")}</h1></div>
  <div class="card pad">{@render form()}</div>
  <div class="df">{@render actions()}</div>
{:else}
  <Modal title={t("report.title")} kind="wide" {onclose} footer={actions}>{@render form()}</Modal>
{/if}
