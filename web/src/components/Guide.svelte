<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { fill, type Template } from "../lib/templates";
  import CopyButton from "./CopyButton.svelte";

  let { template, host, port }: { template?: Template; host: string; port: number } = $props();

  const used = $derived(template ?? store.builtins.find((other) => other.id === "tcp"));

  const tabs = $derived.by(() => {
    const { command = "", url = "" } = used ?? {};
    const web = url.startsWith("http");
    const list: { label: string; text: string; web?: boolean }[] = [];
    if (command) list.push({ label: command.split(" ")[0], text: fill(command, host, port), web });
    if (url) {
      const label = web ? t("guide.browser") : url.includes("://") ? "URL" : t("field.address");
      list.push({ label, text: fill(url, host, port), web });
    }
    if (url.includes("://") && !web) list.push({ label: t("guide.other"), text: "" });
    return list;
  });

  let chosen = $state(0);
  const tab = $derived(tabs[chosen] ?? tabs[0]);

  // Only what the open tab shows is worth explaining
  const hint = $derived.by(() => {
    const { text = "", web = false } = tab ?? {};
    const [user, database] = [t("command.user"), t("command.database")];
    if (web) return t("guide.hint.web");
    if (text.includes(database)) return t("guide.hint.user", { user, database });
    if (text.includes(user)) return t("guide.hint.userOnly", { user });
    const secret = !text || text.includes("--askpass") || (text.includes("://") && !text.startsWith("http"));
    return secret ? t("guide.hint.password") : "";
  });
</script>

{#if tab}
  <div class="seg2" role="tablist" aria-label={t("guide.title")}>
    {#each tabs as { label }, index (index)}
      <button type="button" role="tab" aria-selected={tab === tabs[index]} onclick={() => (chosen = index)}>{label}</button>
    {/each}
  </div>
  {#if tab.text}
    <div class="cmd"><pre>{tab.text}</pre><CopyButton text={tab.text} what={tab.label} /></div>
  {:else}
    <dl class="parts">
      <dt>{t("guide.host")}</dt>
      <dd><code>{host.replace(/^\[|\]$/g, "")}</code></dd>
      <dt>{t("guide.port")}</dt>
      <dd><code>{port}</code></dd>
    </dl>
  {/if}
  {#if hint}<p class="meta">{hint}</p>{/if}
{/if}
