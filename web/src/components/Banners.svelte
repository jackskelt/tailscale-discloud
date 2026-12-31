<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import ConsoleLink from "./ConsoleLink.svelte";
  import Icon from "./Icon.svelte";

  const WARN_DAYS = 30;

  const days = $derived.by(() => {
    if (!store.node?.key_expiry) return null;
    return Math.ceil((Date.parse(store.node.key_expiry) - store.now) / 86_400_000);
  });
  const stopped = $derived(store.node && store.node.backend_state !== "Running" ? store.node.backend_state : "");
</script>

<!-- Before the first answer the page itself says so -->
{#if store.unreachable && store.loaded}
  <div class="note err banner" role="alert">
    <Icon name="alert" />
    <div class="g"><b>{t("down.title")}</b><br />{t("down.text")}</div>
    <button type="button" class="btn" onclick={() => store.poll()}>{t("action.retry")}</button>
  </div>
{/if}
{#if stopped}
  <div class="note warn banner" role="alert">
    <Icon name="alert" />
    <div class="g">{t("banner.backend", { state: stopped })}</div>
    <ConsoleLink text={t("action.openConsole")} />
  </div>
{/if}
{#if days !== null && days <= WARN_DAYS}
  <div class="note warn banner" role="status">
    <Icon name="clock" />
    <div class="g">{days > 0 ? t("banner.expires", { n: days }) : t("banner.expired")}</div>
    <ConsoleLink text={t("action.openConsole")} />
  </div>
{/if}
