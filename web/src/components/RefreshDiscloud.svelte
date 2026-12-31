<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  // Not `disabled`, which would drop keyboard focus
  function refresh() {
    if (!store.servicesLoading) void store.loadDiscloud(true);
  }
</script>

<button type="button" class="btn quiet" aria-busy={store.servicesLoading} onclick={refresh}>
  <Icon name="refresh" spin={store.servicesLoading} />
  {t(store.servicesLoading ? "discloud.refreshing" : "discloud.refresh")}
</button>
<span class="sr" role="status">{store.servicesLoading ? t("discloud.refreshing") : ""}</span>
