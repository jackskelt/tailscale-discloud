<script lang="ts">
  import { i18n, t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";
</script>

{#if store.discloudError && store.services.length}
  <div class="note err" role="alert" title={store.discloudError}>
    <Icon name="alert" />
    <div class="g">{t("discloud.stale", { when: i18n.ago(store.servicesAt, Math.max(store.now, store.servicesAt)) })}</div>
  </div>
{/if}
