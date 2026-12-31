<script lang="ts">
  import { i18n, t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { narrow } from "../lib/ui.svelte";
  import type { Tunnel } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { tunnel, full = false }: { tunnel: Tunnel; full?: boolean } = $props();

  const health = $derived(store.health(tunnel));
  const check = $derived(store.check(tunnel));
  const since = $derived(check ? i18n.ago(check.since, Math.max(store.now, check.since)) : "");
  const short = $derived(narrow.current && !full);
</script>

{#if store.isTesting(tunnel)}
  <span class="st checking"><Icon name="refresh" size={14} spin />{t("state.checking")}</span>
{:else if health === "warn"}
  <span class="st warn">
    <Icon name="alert" size={14} />
    {#if short}<span class="sr">{t("state.warn")}</span>{since}{:else}{t("status.silentSince", { when: since })}{/if}
  </span>
{:else if health === "ok"}
  <span class="st ok">
    <Icon name="check" size={14} />
    {#if full || check?.duration_ms === undefined}<span>{t("state.ok")}</span>{/if}
    {#if check?.duration_ms !== undefined}<span>{check.duration_ms} ms</span>{/if}
  </span>
{:else}
  <span class="st off"><Icon name="off" size={14} /><span class="word">{t("state.off")}</span></span>
{/if}
