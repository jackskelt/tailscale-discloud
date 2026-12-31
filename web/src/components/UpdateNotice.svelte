<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { narrow } from "../lib/ui.svelte";
  import { REPO, updates } from "../lib/update.svelte";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  const label = $derived(t("update.available", { version: updates.release?.latest ?? "" }));
</script>

{#if updates.release && store.config}
  <Popover {label} triggerClass="upd" align="left" width={280}>
    {#snippet trigger()}↑<span class="ver">&nbsp;{updates.release!.latest}</span>{/snippet}
    {#snippet children()}
      {#if !narrow.current}<div class="pt">{label}</div>{/if}
      <div class="tip">
        <p><b>{t("update.installed", { version: store.config!.version })}</b></p>
        <p>{t("update.recommend")}</p>
      </div>
      <a class="mi" href={updates.release!.url} target="_blank" rel="noopener noreferrer">
        <span class="g">{t("update.release")}</span><Icon name="ext" />
      </a>
      <a class="mi" href="https://github.com/{REPO}" target="_blank" rel="noopener noreferrer">
        <span class="g">{t("footer.source")}</span><Icon name="ext" />
      </a>
    {/snippet}
  </Popover>
{/if}
